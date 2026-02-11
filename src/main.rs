#![allow(dead_code)]
mod motors;
use motors::{MotorController, PhysicalMotor, Target};
use std::fmt::Display;

use inquire::Select;
use std::vec;

use uom::si::f64::*;

use uom::si::angle::radian;
use uom::si::angular_velocity::radian_per_second;
use uom::si::power::watt;
use uom::si::time::{millisecond, second};

use plotly::Plot;

struct PidWeight {
    kp: f64,
    ki: f64,
    kd: f64,
}

struct PidController {
    weight: PidWeight,
    previous_error: Option<f64>,
    integral_error: f64,
}

struct PidReturn {
    p: f64,
    i: f64,
    d: f64,
    total: f64,
}

impl PidController {
    pub fn new(kp: f64, ki: f64, kd: f64) -> PidController {
        PidController {
            weight: PidWeight { kp, ki, kd },
            previous_error: None,
            integral_error: 0.0,
        }
    }

    pub fn update(&mut self, error: f64, dt_seconds: f64) -> PidReturn {
        // Proportional term
        let p = self.weight.kp * error;

        // Integral term
        self.integral_error += error * dt_seconds;
        self.integral_error *= 0.9999; // decay integral error to prevent windup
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
        println!("PID terms: P: {:.3}, I: {:.3}, D: {:.3}", p, i, d);
        PidReturn {
            p,
            i,
            d,
            total: p + i + d,
        }
    }
}

#[derive(Debug)]
enum MenuChoice {
    ControlVelocity {
        target: AngularVelocity,
        duration: Time,
    },
    ControlPosition {
        target: Angle,
        duration: Time,
    },
    Quit,
}

impl Display for MenuChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MenuChoice::ControlVelocity { .. } => write!(f, "Control Velocity"),
            MenuChoice::ControlPosition { .. } => write!(f, "Control Position"),
            MenuChoice::Quit => write!(f, "Quit"),
        }
    }
}

fn get_choice() -> Option<MenuChoice> {
    let empty_time = Time::new::<second>(0.0);
    let empty_velocity = AngularVelocity::new::<radian_per_second>(0.0);
    let empty_angle = Angle::new::<radian>(0.0);
    let options = vec![
        MenuChoice::ControlVelocity {
            target: empty_velocity,
            duration: empty_time,
        },
        MenuChoice::ControlPosition {
            target: empty_angle,
            duration: empty_time,
        },
        MenuChoice::Quit,
    ];

    let choice = Select::new("Choose a control mode:", options).prompt();
    match choice {
        Ok(MenuChoice::ControlVelocity { .. }) => {
            // choose velocity and duration
            let velocity_input = inquire::Text::new("Enter target velocity (rad/s):").prompt();
            let duration_input = inquire::Text::new("Enter duration (ms):").prompt();
            if let (Ok(vel_str), Ok(dur_str)) = (velocity_input, duration_input) {
                if let (Ok(vel), Ok(dur)) = (vel_str.parse::<f64>(), dur_str.parse::<f64>()) {
                    println!("Chosen velocity: {} rad/s for {} seconds", vel, dur);
                    return Some(MenuChoice::ControlVelocity {
                        target: AngularVelocity::new::<radian_per_second>(vel),
                        duration: Time::new::<millisecond>(dur),
                    });
                } else {
                    println!("Invalid input for velocity or duration.");
                    return None;
                }
            } else {
                println!("Failed to read input.");
                return None;
            }
        }
        Ok(MenuChoice::ControlPosition { .. }) => {
            // choose position and duration
            let position_input = inquire::Text::new("Enter target position (rad):").prompt();
            let duration_input = inquire::Text::new("Enter duration (ms):").prompt();
            if let (Ok(pos_str), Ok(dur_str)) = (position_input, duration_input) {
                if let (Ok(pos), Ok(dur)) = (pos_str.parse::<f64>(), dur_str.parse::<f64>()) {
                    println!("Chosen position: {} rad for {} seconds", pos, dur);
                    return Some(MenuChoice::ControlPosition {
                        target: Angle::new::<radian>(pos),
                        duration: Time::new::<millisecond>(dur),
                    });
                } else {
                    println!("Invalid input for position or duration.");
                    return None;
                }
            } else {
                println!("Failed to read input.");
                return None;
            }
        }
        Ok(MenuChoice::Quit) => Some(MenuChoice::Quit),
        Err(_) => {
            println!("No selection made.");
            None
        }
    }
}

fn main() {
    println!("Hello, world!");
    let mut motor = PhysicalMotor::default();

    let mut controller = MotorController::new(&mut motor, Power::new::<watt>(10.0));
    // Use Instant for timing
    let mut last_update_time = std::time::Instant::now();

    let mut plot_pids: Vec<(f64, f64, f64)> = vec![];
    let mut plot_wattage: Vec<f64> = vec![];
    let mut plot_motor_state: Vec<(f64, f64)> = vec![];
    loop {
        let choice = get_choice();
        let mut sim_duration = 0.0;
        match choice {
            Some(MenuChoice::ControlVelocity { target, duration }) => {
                controller.target = Target::Velocity(target);
                println!("Controlling velocity to {:?} for {:?}", target, duration);
                sim_duration = duration.get::<second>();
            }
            Some(MenuChoice::ControlPosition { target, duration }) => {
                controller.target = Target::Position(target);
                println!("Controlling position to {:?} for {:?}", target, duration);
                sim_duration = duration.get::<second>();
            }
            Some(MenuChoice::Quit) => {
                println!("Exiting...");
                break;
            }
            None => {
                println!("Invalid choice, please try again.");
                continue;
            }
        }
        last_update_time = std::time::Instant::now();
        let sim_end = std::time::Instant::now() + std::time::Duration::from_secs_f64(sim_duration);

        let mut iters = 0;
        while std::time::Instant::now() < sim_end {
            // sim loop:
            let now = std::time::Instant::now();
            let dt = now.duration_since(last_update_time);
            last_update_time = now;
            // run the sim loop many times with a small dt to simulate continuous updates
            const SIM_LOOP_SUB_ITERS: i32 = 50;
            let dt_secs = dt.as_secs_f64() / SIM_LOOP_SUB_ITERS as f64;
            for _ in 0..SIM_LOOP_SUB_ITERS {
                controller.tick_motor(Time::new::<second>(dt_secs));
            }
            // now the controller can update based on the new motor state
            let update = controller.update(Time::new::<second>(dt.as_secs_f64()));
            if iters % 100 == 0 {
                plot_pids.push((update.p, update.i, update.d));
                plot_wattage.push(controller.motor.applied_power.get::<watt>());
                plot_motor_state.push((
                    controller.motor.position.get::<radian>(),
                    controller.motor.angular_velocity.get::<radian_per_second>(),
                ));
            }
            // Print current state
            controller.print_state();
            iters += 1;
        }

        // plot the results
        let mut all_plot = Plot::new();
        let x_axis = (0..plot_pids.len()).collect::<Vec<usize>>();
        let p = plot_pids.iter().map(|(p, _, _)| *p).collect::<Vec<f64>>();
        let i = plot_pids.iter().map(|(_, i, _)| *i).collect::<Vec<f64>>();
        let d = plot_pids.iter().map(|(_, _, d)| *d).collect::<Vec<f64>>();
        all_plot.add_trace(plotly::Scatter::new(x_axis.clone(), p).name("P"));
        all_plot.add_trace(plotly::Scatter::new(x_axis.clone(), i).name("I"));
        all_plot.add_trace(plotly::Scatter::new(x_axis.clone(), d).name("D"));
        all_plot.add_trace(
            plotly::Scatter::new(x_axis.clone(), plot_wattage.clone()).name("Applied Power (W)"),
        );
        let pos = plot_motor_state
            .iter()
            .map(|(pos, _)| *pos)
            .collect::<Vec<f64>>();
        let vel = plot_motor_state
            .iter()
            .map(|(_, vel)| *vel)
            .collect::<Vec<f64>>();
        all_plot.add_trace(plotly::Scatter::new(x_axis.clone(), pos).name("Position (rad)"));
        all_plot.add_trace(plotly::Scatter::new(x_axis.clone(), vel).name("Velocity (rad/s)"));
        all_plot.write_html("plot.html".to_owned());
    }
}
