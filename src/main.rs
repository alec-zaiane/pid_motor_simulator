#![warn(clippy::all, clippy::pedantic)]

mod motor_controller;
mod physical_motor;
mod pid_controller;
mod simulator;
mod ui;
use motor_controller::MotorController;
use physical_motor::PhysicalMotor;

use ui::simulator_main::{SimulatorMain, SimulatorMessage};

use iced::application::BootFn;

impl BootFn<SimulatorMain, SimulatorMessage> for SimulatorMain {
    fn boot(&self) -> (SimulatorMain, iced::Task<SimulatorMessage>) {
        (self.clone(), iced::Task::none())
    }
}

fn main() -> iced::Result {
    let motor = PhysicalMotor::default();

    let controller = MotorController::new(motor, 10.0);

    let mut initial_state = SimulatorMain::default();
    initial_state.motor_controller = Some(controller);

    iced::application(
        initial_state,
        ui::simulator_main::update,
        ui::simulator_main::view,
    )
    .theme(iced::theme::Theme::Dark)
    .centered()
    .window_size((1200, 1000))
    .run()
}
