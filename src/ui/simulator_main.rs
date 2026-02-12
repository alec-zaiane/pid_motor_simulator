use super::simulator_event_creator;
use super::pid_weights_entry;
use super::simulator_plot;
use iced::widget::{button, column, radio, row, slider, text, container};
use crate::motor_controller::{MotorController, Target};
use crate::physical_motor::PhysicalMotor;
use iced::{Theme, Renderer};

use super::{SimulatorState, SimulationResult};

use plotters_iced::ChartWidget;


pub enum SimulatorMessage {
    EventCreatorMessage(simulator_event_creator::Message),
    VelocityPidMessage(pid_weights_entry::PidWeightsEntryMessage),
    PositionPidMessage(pid_weights_entry::PidWeightsEntryMessage),
    PlotMessage(simulator_plot::Message),
}

#[derive(Debug, Clone)]
pub struct SimulatorMain {
    state: SimulatorState,
    event_creator_state: simulator_event_creator::SimulatorEventCreatorState,
    velocity_pid_state: pid_weights_entry::PidWeightsEntryState,
    position_pid_state: pid_weights_entry::PidWeightsEntryState,
    
    pub motor_controller: Option<MotorController>,
    last_simulation: Option<SimulationResult>,

}

impl Default for SimulatorMain {
    fn default() -> SimulatorMain {
        SimulatorMain {
            state: SimulatorState{
                events: Vec::new(),
                length_seconds: 50.0,
                simulation_hz: 100.0,
                pid_update_hz: 50.0,
            },
            event_creator_state: simulator_event_creator::SimulatorEventCreatorState::default(),
            velocity_pid_state: pid_weights_entry::PidWeightsEntryState::default(),
            position_pid_state: pid_weights_entry::PidWeightsEntryState::default(),
            motor_controller: None,
            last_simulation: None,
        }
    }
    
}
pub fn view<'a>(state: &'a SimulatorMain) -> iced::Element<'a, SimulatorMessage> {
    let title = text("Motor PID Simulator").size(40);
    
    let event_creator_view = simulator_event_creator::view(&state.event_creator_state, state.state.length_seconds)
    .map(|msg| SimulatorMessage::EventCreatorMessage(msg));

    let pids_view = row![
        column![text("Velocity PID"), pid_weights_entry::view(&state.velocity_pid_state).map(|msg| SimulatorMessage::VelocityPidMessage(msg))].spacing(5),
        column![text("Position PID"), pid_weights_entry::view(&state.position_pid_state).map(|msg| SimulatorMessage::PositionPidMessage(msg))].spacing(5),
    ].spacing(50);

    let plot_view: iced::Element<'a, SimulatorMessage> = if let Some(ref result) = state.last_simulation {
        let chart: iced::Element<'a, simulator_plot::Message> = ChartWidget::new(result.clone())
            .height(iced::Length::Fixed(400.0))
            .width(iced::Length::Fill)
            .into();
        chart.map(|msg| SimulatorMessage::PlotMessage(msg))
    } else {
        text("Run a simulation to see the plot").into()
    };

    column![title, event_creator_view, pids_view, plot_view].spacing(30).into()
    
}

pub fn update(state: &mut SimulatorMain, message: SimulatorMessage) {
    match message {
        SimulatorMessage::EventCreatorMessage(msg) => {
            if let Some(event_msg) = simulator_event_creator::update(&mut state.event_creator_state, msg) {
                match event_msg {
                    simulator_event_creator::Message::EventCreated(event) => {
                        state.state.add_event(event.at_time_seconds, event.target);
                        dbg!("Added event", &event);
                        println!("{} event(s) in the simulator state", state.state.events.len());
                    }
                    _ => {}
                }
            }
        }
        SimulatorMessage::VelocityPidMessage(msg) => {
            pid_weights_entry::update(&mut state.velocity_pid_state, msg);
            if let Some(motor_controller) = &mut state.motor_controller {
                motor_controller.velocity_pid.weight.kp = state.velocity_pid_state.p_weight;
                motor_controller.velocity_pid.weight.ki = state.velocity_pid_state.i_weight;
                motor_controller.velocity_pid.weight.kd = state.velocity_pid_state.d_weight;
            }
        },
        SimulatorMessage::PositionPidMessage(msg) => {
            pid_weights_entry::update(&mut state.position_pid_state, msg);
            if let Some(motor_controller) = &mut state.motor_controller {
                motor_controller.position_pid.weight.kp = state.position_pid_state.p_weight;
                motor_controller.position_pid.weight.ki = state.position_pid_state.i_weight;
                motor_controller.position_pid.weight.kd = state.position_pid_state.d_weight;
            }
        },
    };

    // update the simulation here, I know it's yucky
    if let Some(motor_controller) = &mut state.motor_controller {
        let simulation_result = state.state.simulate(motor_controller);
        state.last_simulation = Some(simulation_result);
    } else {
        println!("No motor controller set, skipping simulation");
    }
        

}