#[derive(Debug, Clone, Copy)]
pub struct PhysicalMotor {
    pub position_rad: f64,
    angular_moment_kgm2: f64,
    pub angular_velocity_rad_s: f64,
    pub applied_power_watts: f64,
    pub friction_coefficient: f64,
}

impl Default for PhysicalMotor {
    fn default() -> Self {
        PhysicalMotor {
            position_rad: 0.0,
            angular_moment_kgm2: 1.0,
            angular_velocity_rad_s: 0.0,
            applied_power_watts: 0.0,
            friction_coefficient: 0.4,
        }
    }
}

impl PhysicalMotor {
    /// Update the motor's state based on the applied power and the time step.
    pub fn tick(&mut self, dt_seconds: f64) {
        let angular_acceleration_rad_s2 = self.applied_power_watts / self.angular_moment_kgm2; // in rad/s^2

        self.angular_velocity_rad_s += angular_acceleration_rad_s2 * dt_seconds;
        self.angular_velocity_rad_s *= 1.0 - self.friction_coefficient * dt_seconds;
        self.position_rad += self.angular_velocity_rad_s * dt_seconds;
    }
}
