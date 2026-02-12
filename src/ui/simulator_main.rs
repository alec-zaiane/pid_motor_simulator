use super::motor_settings;
use super::pid_weights_entry;
use super::simulator_event_creator;
use super::simulator_plot;
use crate::motor_controller::{MotorController, Target};
use crate::physical_motor::PhysicalMotor;
use iced::Element;
use iced::widget::{button, column, container, radio, row, slider, text};
use iced::{Renderer, Theme};

use super::{SimulationResult, SimulatorState};

use plotters_iced::ChartWidget;

#[allow(clippy::enum_variant_names)]
pub enum SimulatorMessage {
    EventCreatorMessage(simulator_event_creator::Message),
    VelocityPidMessage(pid_weights_entry::PidWeightsEntryMessage),
    PositionPidMessage(pid_weights_entry::PidWeightsEntryMessage),
    PlotMessage(simulator_plot::Message),
    MotorSettingsMessage(motor_settings::MotorSettingsMessage),
}

#[derive(Debug, Clone)]
pub struct SimulatorMain {
    state: SimulatorState,
    event_creator_state: simulator_event_creator::SimulatorEventCreatorState,
    velocity_pid_state: pid_weights_entry::PidWeightsEntryState,
    position_pid_state: pid_weights_entry::PidWeightsEntryState,
    motor_settings_state: motor_settings::MotorSettingsState,

    pub motor_controller: Option<MotorController>,
    last_simulation: SimulationResult,
}

impl Default for SimulatorMain {
    fn default() -> SimulatorMain {
        const SIM_TIME_SECONDS: f64 = 50.0;
        SimulatorMain {
            state: SimulatorState {
                events: Vec::new(),
                length_seconds: SIM_TIME_SECONDS,
                simulation_hz: 100.0,
                pid_update_hz: 50.0,
            },
            event_creator_state: simulator_event_creator::SimulatorEventCreatorState::default(),
            motor_settings_state: motor_settings::MotorSettingsState::default(),
            velocity_pid_state: pid_weights_entry::PidWeightsEntryState::default(),
            position_pid_state: pid_weights_entry::PidWeightsEntryState::default(),
            motor_controller: None,
            last_simulation: SimulationResult::empty(SIM_TIME_SECONDS),
        }
    }
}
pub fn view(state: &SimulatorMain) -> iced::Element<'_, SimulatorMessage> {
    let title = text("Motor PID Simulator").size(40);

    let event_creator_view =
        simulator_event_creator::view(&state.event_creator_state, state.state.length_seconds)
            .map(SimulatorMessage::EventCreatorMessage);

    let pids_view = row![
        column![
            text("Velocity PID"),
            pid_weights_entry::view(&state.velocity_pid_state)
                .map(SimulatorMessage::VelocityPidMessage)
        ]
        .spacing(5),
        column![
            text("Position PID"),
            pid_weights_entry::view(&state.position_pid_state)
                .map(SimulatorMessage::PositionPidMessage)
        ]
        .spacing(5),
    ]
    .spacing(50);

    let motor_settings_view = column![
        text("Motor Settings"),
        super::motor_settings::view(&state.motor_settings_state)
            .map(SimulatorMessage::MotorSettingsMessage)
    ];

    let plot_view = state
        .last_simulation
        .view()
        .map(SimulatorMessage::PlotMessage);

    column![
        title,
        motor_settings_view,
        pids_view,
        event_creator_view,
        plot_view
    ]
    .spacing(30)
    .into()
}

pub fn update(state: &mut SimulatorMain, message: SimulatorMessage) {
    match message {
        SimulatorMessage::EventCreatorMessage(msg) => {
            if let Some(event_msg) =
                simulator_event_creator::update(&mut state.event_creator_state, msg)
                && let simulator_event_creator::Message::EventCreated(event) = event_msg
            {
                state.state.add_event(event.at_time_seconds, event.target);
                dbg!("Added event", &event);
                println!(
                    "{} event(s) in the simulator state",
                    state.state.events.len()
                );
            }
        }
        SimulatorMessage::VelocityPidMessage(msg) => {
            pid_weights_entry::update(&mut state.velocity_pid_state, msg);
            if let Some(motor_controller) = &mut state.motor_controller {
                motor_controller.velocity_pid.weight.kp = state.velocity_pid_state.p_weight;
                motor_controller.velocity_pid.weight.ki = state.velocity_pid_state.i_weight;
                motor_controller.velocity_pid.weight.kd = state.velocity_pid_state.d_weight;
            }
        }
        SimulatorMessage::PositionPidMessage(msg) => {
            pid_weights_entry::update(&mut state.position_pid_state, msg);
            if let Some(motor_controller) = &mut state.motor_controller {
                motor_controller.position_pid.weight.kp = state.position_pid_state.p_weight;
                motor_controller.position_pid.weight.ki = state.position_pid_state.i_weight;
                motor_controller.position_pid.weight.kd = state.position_pid_state.d_weight;
            }
        }
        SimulatorMessage::MotorSettingsMessage(msg) => {
            motor_settings::update(&mut state.motor_settings_state, msg);
            if let Some(motor_controller) = &mut state.motor_controller {
                motor_controller.motor.friction_drag = state.motor_settings_state.friction_drag;
                motor_controller.motor.angular_moment_kgm2 =
                    state.motor_settings_state.angulat_moment_kgm2;
                motor_controller.power_limit_watts = state.motor_settings_state.max_power_watts;
            }
        }
    }

    // update the simulation here, I know it's yucky
    if let Some(motor_controller) = &mut state.motor_controller {
        let simulation_result = state.state.simulate(motor_controller);
        state.last_simulation = simulation_result;
    } else {
        println!("No motor controller set, skipping simulation");
    }
}
