use crate::physical_motor::PhysicalMotor;

use crate::pid_controller::{PidController, PidReturn};

#[derive(Clone, Copy, Debug)]
pub enum Target {
    Position { target_angle_rad: f64 },
    Velocity { target_angular_velocity_rad_s: f64 },
}

#[derive(Debug, Clone)]
pub struct MotorController {
    pub motor: PhysicalMotor,
    pub target: Target,
    previous_target: Option<Target>,
    pub power_limit_watts: f64,
    pub velocity_pid: PidController,
    pub position_pid: PidController,
}

impl MotorController {
    pub fn new(motor: PhysicalMotor, power_limit_watts: f64) -> MotorController {
        MotorController {
            motor,
            target: Target::Position {
                target_angle_rad: 0.0,
            },
            previous_target: None,
            power_limit_watts,
            velocity_pid: PidController::new(1.0, 0.0, 0.0),
            position_pid: PidController::new(1.0, 0.0, 0.0),
        }
    }

    /// Update the motor controller's and apply power based on PID control to reach the target.
    pub fn update(&mut self, dt_seconds: f64) -> PidReturn {
        match self.target {
            Target::Position { target_angle_rad } => {
                let error_radians = target_angle_rad - self.motor.position_rad;
                let power_output =
                    self.position_pid
                        .update(error_radians, dt_seconds, self.power_limit_watts);
                let limited_power = power_output
                    .total
                    .clamp(-self.power_limit_watts, self.power_limit_watts);
                self.motor.applied_power_watts = limited_power;
                self.previous_target = Some(self.target);
                power_output
            }
            Target::Velocity {
                target_angular_velocity_rad_s,
            } => {
                let error_rad_per_sec =
                    target_angular_velocity_rad_s - self.motor.angular_velocity_rad_s;
                let power_output =
                    self.velocity_pid
                        .update(error_rad_per_sec, dt_seconds, self.power_limit_watts);
                let limited_power = power_output
                    .total
                    .clamp(-self.power_limit_watts, self.power_limit_watts);
                self.motor.applied_power_watts = limited_power;
                self.previous_target = Some(self.target);
                power_output
            }
        }
    }

    pub fn tick_motor(&mut self, dt_seconds: f64) {
        self.motor.tick(dt_seconds);
    }

    pub fn print_state(&self) {
        println!(
            "Position: {:.2} rad, Velocity: {:.2} rad/s, Applied Power: {:.2} W",
            self.motor.position_rad,
            self.motor.angular_velocity_rad_s,
            self.motor.applied_power_watts
        );
    }
}
