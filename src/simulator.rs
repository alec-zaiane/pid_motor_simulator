use crate::motor_controller::{MotorController, Target};
use crate::pid_controller::PidReturn;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct SimulatorState {
    pub events: Vec<SimulatorEvent>,
    pub length_seconds: f64,

    pub simulation_hz: f64,
    pub pid_update_hz: f64,
}

#[derive(Debug, Clone)]
pub struct SimulatorEvent {
    pub at_time_seconds: f64,
    pub target: Target,
}

#[derive(Debug, Clone)]
pub struct MotorControlTimeStep {
    pub time_seconds: f64,
    pub position_rad: f64,
    pub velocity_rad_s: f64,
    pub applied_power_watts: f64,
    pub pid_return: PidReturn,
}

#[derive(Debug, Clone)]
pub struct SimulationResult {
    pub total_time_seconds: f64,
    pub time_steps: Vec<MotorControlTimeStep>,
}

impl SimulationResult {
    pub fn empty(length_seconds: f64) -> SimulationResult {
        SimulationResult {
            total_time_seconds: length_seconds,
            time_steps: Vec::new(),
        }
    }
}

impl SimulatorState {
    pub fn new(length_seconds: f64) -> SimulatorState {
        SimulatorState {
            events: Vec::new(),
            length_seconds,
            simulation_hz: 100.0,
            pid_update_hz: 50.0,
        }
    }

    pub fn add_event(&mut self, at_time_seconds: f64, target: Target) {
        self.remove_event(at_time_seconds); // Ensure only one event per time, janky but simple
        self.events.push(SimulatorEvent {
            at_time_seconds,
            target,
        });
    }

    pub fn remove_event(&mut self, at_time_seconds: f64) {
        const EPSILON: f64 = 1e-9;
        self.events
            .retain(|event| (event.at_time_seconds - at_time_seconds).abs() > EPSILON);
    }

    pub fn simulate(&self, motor_controller: &mut MotorController) -> SimulationResult {
        let mut time_steps = Vec::new();
        let dt_seconds = 1.0 / self.simulation_hz;
        let pid_update_interval = 1.0 / self.pid_update_hz;
        let mut elapsed_time_seconds = 0.0;
        let mut time_since_last_pid = 0.0;

        let mut motor_controller = motor_controller.clone(); // work on a copy to avoid mutating the original

        let sim_start = Instant::now();

        // deterministic stepping loop
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = (self.length_seconds / dt_seconds).ceil() as usize;
        let mut last_pid_return = PidReturn {
            p: 0.0,
            i: 0.0,
            d: 0.0,
            total: 0.0,
        };

        // Sorting each simulation isn't super efficient :( TODO move to sort on insert
        let sorted_events = {
            let mut events = self.events.clone();
            events.sort_by(|a, b| a.at_time_seconds.partial_cmp(&b.at_time_seconds).unwrap());
            events
        };
        let mut events_iter = sorted_events.iter().peekable();

        for _ in 0..steps {
            // apply any active target for the current time
            if let Some(next_event) = events_iter.peek() {
                if next_event.at_time_seconds <= elapsed_time_seconds + 1e-12 {
                    motor_controller.target = next_event.target;
                    events_iter.next();
                }
            }

            // advance physics every dt
            motor_controller.tick_motor(dt_seconds);

            // update PID only when pid interval elapsed
            time_since_last_pid += dt_seconds;
            if time_since_last_pid + 1e-12 >= pid_update_interval {
                // pass the accumulated time since last PID update
                last_pid_return = motor_controller.update(time_since_last_pid);
                time_since_last_pid = 0.0;
            }

            elapsed_time_seconds += dt_seconds;

            time_steps.push(MotorControlTimeStep {
                time_seconds: elapsed_time_seconds,
                position_rad: motor_controller.motor.position_rad,
                velocity_rad_s: motor_controller.motor.angular_velocity_rad_s,
                applied_power_watts: motor_controller.motor.applied_power_watts,
                pid_return: last_pid_return,
            });

            if elapsed_time_seconds >= self.length_seconds {
                break;
            }
        }

        SimulationResult {
            total_time_seconds: elapsed_time_seconds,
            time_steps,
        }
    }
}
