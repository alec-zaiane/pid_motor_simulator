extern crate uom;

use uom::si::{
    angle::radian, angular_velocity::radian_per_second, f64::*,
    moment_of_inertia::kilogram_square_meter, power::watt, time::second,
};

use crate::{PidController, PidReturn};

pub struct PhysicalMotor {
    pub position: Angle,
    angular_moment: MomentOfInertia,
    pub angular_velocity: AngularVelocity,
    pub end_stops: (Option<Angle>, Option<Angle>),
    pub applied_power: Power,
    pub friction_coefficient: f64,
}

impl Default for PhysicalMotor {
    fn default() -> Self {
        PhysicalMotor {
            position: Angle::new::<radian>(0.0),
            angular_moment: MomentOfInertia::new::<kilogram_square_meter>(1.0),
            angular_velocity: AngularVelocity::new::<radian_per_second>(0.0),
            end_stops: (None, None),
            applied_power: Power::new::<watt>(0.0),
            friction_coefficient: 0.1,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Target {
    Position(Angle),
    Velocity(AngularVelocity),
}
pub struct MotorController<'a> {
    pub motor: &'a mut PhysicalMotor,
    pub target: Target,
    previous_target: Option<Target>,
    pub power_limit: Power,
    pub velocity_pid: PidController,
    pub position_pid: PidController,
}

impl<'a> MotorController<'a> {
    pub fn new(motor: &'a mut PhysicalMotor, power_limit: Power) -> MotorController<'a> {
        MotorController {
            motor,
            target: Target::Position(Angle::new::<radian>(0.0)),
            previous_target: None,
            power_limit,
            velocity_pid: PidController::new(2.3, 8.5, 0.8),
            position_pid: PidController::new(2.2, 0.9, 1.25),
        }
    }

    /// Update the motor controller's and apply power based on PID control to reach the target.
    pub fn update(&mut self, dt: Time) -> PidReturn {
        match self.target {
            Target::Position(target_pos) => {
                let current_pos = self.motor.get_position();
                let error_radians = (target_pos - current_pos).get::<radian>();
                let power_output = self.position_pid.update(error_radians, dt.get::<second>());
                let limited_power = power_output.total.clamp(
                    -self.power_limit.get::<watt>(),
                    self.power_limit.get::<watt>(),
                );
                self.motor
                    .set_applied_power(Power::new::<watt>(limited_power));
                self.previous_target = Some(self.target);
                power_output
            }
            Target::Velocity(target_vel) => {
                let current_vel = self.motor.angular_velocity;
                let error_rad_per_sec = (target_vel - current_vel).get::<radian_per_second>();
                let power_output = self
                    .velocity_pid
                    .update(error_rad_per_sec, dt.get::<second>());
                let limited_power = power_output.total.clamp(
                    -self.power_limit.get::<watt>(),
                    self.power_limit.get::<watt>(),
                );
                self.motor
                    .set_applied_power(Power::new::<watt>(limited_power));
                self.previous_target = Some(self.target);
                power_output
            }
        }
    }

    pub fn tick_motor(&mut self, dt: Time) {
        self.motor.tick(dt);
    }

    pub fn print_state(&self) {
        println!(
            "Position: {:.2} rad, Velocity: {:.2} rad/s, Applied Power: {:.2} W",
            self.motor.position.get::<radian>(),
            self.motor.angular_velocity.get::<radian_per_second>(),
            self.motor.applied_power.get::<watt>()
        );
    }
}

impl PhysicalMotor {
    /// Update the motor's state based on the applied power and the time step.
    pub fn tick(&mut self, dt: Time) {
        let power_watts = self.applied_power.get::<watt>(); // in Kg m^2 s^-3
        let inertia_kg_m2 = self.angular_moment.get::<kilogram_square_meter>() / 1.0; // in Kg m^2
        let angular_acceleration_rad_s2 = power_watts / inertia_kg_m2; // in rad/s^2

        let dt_seconds = dt.get::<second>();
        self.angular_velocity +=
            AngularVelocity::new::<radian_per_second>(angular_acceleration_rad_s2 * dt_seconds); // in rad/s
        self.angular_velocity *= 1.0 - self.friction_coefficient * dt_seconds; // simple friction model
        self.position +=
            Angle::new::<radian>(self.angular_velocity.get::<radian_per_second>() * dt_seconds); // in rad
    }

    pub fn get_position(&self) -> Angle {
        self.position
    }

    pub fn get_applied_power(&self) -> Power {
        self.applied_power
    }

    pub fn set_applied_power(&mut self, power: Power) {
        self.applied_power = power;
    }
}
