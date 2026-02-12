use iced::Element;
use iced::widget::{column, row, slider, text};

#[derive(Debug, Clone, Copy)]
pub struct MotorSettingsState {
    pub max_power_watts: f64,
    pub friction_drag: f64,
    pub angulat_moment_kgm2: f64,
}

impl Default for MotorSettingsState {
    fn default() -> MotorSettingsState {
        MotorSettingsState {
            max_power_watts: 10.0,
            friction_drag: 0.4,
            angulat_moment_kgm2: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum MotorSettingsMessage {
    MaxPower(f64),
    FrictionDrag(f64),
    AngularMoment(f64),
}

pub fn view(state: &MotorSettingsState) -> Element<'_, MotorSettingsMessage> {
    let max_power_slider = slider(
        0.1..=15.0,
        state.max_power_watts,
        MotorSettingsMessage::MaxPower,
    )
    .step(0.1);
    let friction_drag_slider = slider(
        0.0..=1.0,
        state.friction_drag,
        MotorSettingsMessage::FrictionDrag,
    )
    .step(0.01);
    let angular_moment_slider = slider(
        0.1..=5.0,
        state.angulat_moment_kgm2,
        MotorSettingsMessage::AngularMoment,
    )
    .step(0.1);

    column![
        row![
            text("Max Power (W)"),
            max_power_slider,
            text(format!("{:.1}", state.max_power_watts))
        ]
        .spacing(10),
        row![
            text("Friction Drag"),
            friction_drag_slider,
            text(format!("{:.2}", state.friction_drag))
        ]
        .spacing(10),
        row![
            text("Angular Moment (kg*m^2)"),
            angular_moment_slider,
            text(format!("{:.1}", state.angulat_moment_kgm2))
        ]
        .spacing(10),
    ]
    .spacing(5)
    .into()
}

pub fn update(state: &mut MotorSettingsState, message: MotorSettingsMessage) {
    match message {
        MotorSettingsMessage::MaxPower(value) => state.max_power_watts = value,
        MotorSettingsMessage::FrictionDrag(value) => state.friction_drag = value,
        MotorSettingsMessage::AngularMoment(value) => state.angulat_moment_kgm2 = value,
    }
}
