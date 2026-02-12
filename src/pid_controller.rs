#[derive(Debug, Clone, Copy)]
pub struct PidWeight {
    pub kp: f64,
    pub ki: f64,
    pub kd: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct PidController {
    pub weight: PidWeight,
    previous_error: Option<f64>,
    integral_error: f64,
}

#[allow(unused)]
#[derive(Debug, Clone, Copy)]
pub struct PidReturn {
    pub p: f64,
    pub i: f64,
    pub d: f64,
    pub total: f64,
}

impl PidController {
    pub fn new(kp: f64, ki: f64, kd: f64) -> PidController {
        PidController {
            weight: PidWeight { kp, ki, kd },
            previous_error: None,
            integral_error: 0.0,
        }
    }

    pub fn update(&mut self, error: f64, dt_seconds: f64, max_output: f64) -> PidReturn {
        // Proportional term
        let p = self.weight.kp * error;

        // Integral term
        if let Some(prev_error) = self.previous_error
            && prev_error.abs() < max_output
        {
            // only integrate error if we're not saturated, to prevent integral windup
            self.integral_error += error * dt_seconds;
        }
        self.integral_error *= 0.999; // decay integral error to prevent windup
        let i = self.weight.ki * self.integral_error;

        // Derivative term
        let d = if let Some(prev_error) = self.previous_error {
            self.weight.kd * (error - prev_error) / dt_seconds
        } else {
            0.0
        };

        // Save current error for next derivative calculation
        self.previous_error = Some(error);

        // Total PID output
        // println!("PID terms: P: {:.3}, I: {:.3}, D: {:.3}", p, i, d);
        PidReturn {
            p,
            i,
            d,
            total: p + i + d,
        }
    }
}
