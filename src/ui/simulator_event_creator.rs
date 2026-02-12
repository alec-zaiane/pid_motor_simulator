/// Creator for a simulator event, has a slider for the time, radio buttons for the type of event, and a number input for the target value
use iced::Element;
use iced::widget::{button, column, radio, row, slider, text};
use iced_aw::NumberInput;

use super::SimulatorEvent;
use crate::motor_controller::Target;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SimulatorEventType {
    #[default]
    PositionTarget,
    VelocityTarget,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SimulatorEventCreatorState {
    // TODO use the actual at_time for this instead of 0.0..=100.0
    at_time_seconds_slider: f64,
    type_of_event: SimulatorEventType,
    target_value: f64,
}

#[derive(Debug, Clone)]
pub enum Message {
    TimePercentChanged(f64),
    RadioChanged(SimulatorEventType),
    TargetValueChanged(f64),
    CreateButtonPressed,
    EventCreated(SimulatorEvent),
}

pub fn view(state: &SimulatorEventCreatorState, true_time_max_seconds:f64) -> Element<'_, Message> {
    let target_label = match state.type_of_event {
        SimulatorEventType::PositionTarget => "Target Angle (rad)",
        SimulatorEventType::VelocityTarget => "Target Angular Velocity (rad/s)",
    };

    let time_slider = slider(
        0.0..=true_time_max_seconds,
        state.at_time_seconds_slider,
        Message::TimePercentChanged,
    );
    let pos = radio(
        "Position",
        SimulatorEventType::PositionTarget,
        Some(state.type_of_event),
        Message::RadioChanged,
    );
    let vel = radio(
        "Velocity",
        SimulatorEventType::VelocityTarget,
        Some(state.type_of_event),
        Message::RadioChanged,
    );
    let value_entry: NumberInput<'_, f64, Message> =
        NumberInput::new(&state.target_value, .., Message::TargetValueChanged).into();

    let value_entry_labeled = row![value_entry, text(target_label)].spacing(10);

    let create_button:iced::widget::Button<'_, Message> = button("Create Event")
        .on_press(Message::CreateButtonPressed)
        .into();

    column![time_slider, pos, vel, value_entry_labeled, create_button].into()
}

pub fn update(state: &mut SimulatorEventCreatorState, message: Message) -> Option<Message> {
    match message {
        Message::TimePercentChanged(value) => {
            state.at_time_seconds_slider = value;
            None
        }
        Message::RadioChanged(event_type) => {
            state.type_of_event = event_type;
            match event_type {
                SimulatorEventType::PositionTarget => {
                    state.target_value = 0.0;
                }
                SimulatorEventType::VelocityTarget => {
                    state.target_value = 0.0;
                }
            }
            None
        }
        Message::TargetValueChanged(value) => {
            state.target_value = value;
            None
        }
        Message::CreateButtonPressed => {
            let target = match state.type_of_event {
                SimulatorEventType::PositionTarget => Target::Position {
                    target_angle_rad: state.target_value,
                },
                SimulatorEventType::VelocityTarget => Target::Velocity {
                    target_angular_velocity_rad_s: state.target_value,
                },
            };
            let event = SimulatorEvent {
                at_time_seconds: state.at_time_seconds_slider, // TODO convert this to actual time
                target,
            };
            Some(Message::EventCreated(event))
        }
        Message::EventCreated(event) => {
            None
        }
    }
}