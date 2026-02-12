use iced::Element;
use iced::widget::{column, row, text};
use iced_aw::NumberInput;

#[derive(Debug, Clone, Copy)]
pub struct PidWeightsEntryState {
    pub p_weight: f64,
    pub i_weight: f64,
    pub d_weight: f64,
}

impl Default for PidWeightsEntryState {
    fn default() -> PidWeightsEntryState {
        PidWeightsEntryState {
            p_weight: 1.0,
            i_weight: 0.0,
            d_weight: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PidWeightsEntryMessage {
    PWeightChanged(f64),
    IWeightChanged(f64),
    DWeightChanged(f64),
}

pub fn view(state: &PidWeightsEntryState) -> Element<'_, PidWeightsEntryMessage> {
    let p_entry =
        NumberInput::new(&state.p_weight, .., PidWeightsEntryMessage::PWeightChanged).step(0.1);
    let i_entry =
        NumberInput::new(&state.i_weight, .., PidWeightsEntryMessage::IWeightChanged).step(0.1);
    let d_entry =
        NumberInput::new(&state.d_weight, .., PidWeightsEntryMessage::DWeightChanged).step(0.1);

    row![
        column![text("P"), p_entry].spacing(5),
        column![text("I"), i_entry].spacing(5),
        column![text("D"), d_entry].spacing(5),
    ]
    .spacing(20)
    .into()
}

pub fn update(state: &mut PidWeightsEntryState, message: PidWeightsEntryMessage) {
    match message {
        PidWeightsEntryMessage::PWeightChanged(value) => state.p_weight = value,
        PidWeightsEntryMessage::IWeightChanged(value) => state.i_weight = value,
        PidWeightsEntryMessage::DWeightChanged(value) => state.d_weight = value,
    }
}
