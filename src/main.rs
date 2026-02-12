#![allow(dead_code, unused)]
#![warn(clippy::all, clippy::pedantic)]

mod motor_controller;
mod physical_motor;
mod pid_controller;
mod simulator;
mod ui;
use motor_controller::{MotorController, Target};
use physical_motor::PhysicalMotor;

use ui::simulator_main::{SimulatorMain, SimulatorMessage};

use iced::application::BootFn;
use iced::{Result, run};

impl BootFn<SimulatorMain, SimulatorMessage> for SimulatorMain {
    fn boot(&self) -> (SimulatorMain, iced::Task<SimulatorMessage>) {
        (self.clone(), iced::Task::none())
    }
}

fn main() {
    let mut motor = PhysicalMotor::default();

    let mut controller = MotorController::new(motor, 50.0);

    let mut initial_state = SimulatorMain::default();
    initial_state.motor_controller = Some(controller);

    iced::application(
        initial_state,
        ui::simulator_main::update,
        ui::simulator_main::view,
    )
    .theme(iced::theme::Theme::Dark)
    .centered()
    .run();
}
