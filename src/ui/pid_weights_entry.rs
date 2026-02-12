use iced::Element;
use iced::widget::{column, row, text};
use iced_aw::NumberInput;

#[derive(Debug, Clone, Copy)]
pub struct PidWeightsEntryState {
    pub p: f64,
    pub i: f64,
    pub d: f64,
}

impl Default for PidWeightsEntryState {
    fn default() -> PidWeightsEntryState {
        PidWeightsEntryState {
            p: 1.0,
            i: 0.0,
            d: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum PidWeightsEntryMessage {
    P(f64),
    I(f64),
    D(f64),
}

pub fn view(state: &PidWeightsEntryState) -> Element<'_, PidWeightsEntryMessage> {
    let p_entry = NumberInput::new(&state.p, .., PidWeightsEntryMessage::P).step(0.1);
    let i_entry = NumberInput::new(&state.i, .., PidWeightsEntryMessage::I).step(0.1);
    let d_entry = NumberInput::new(&state.d, .., PidWeightsEntryMessage::D).step(0.1);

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
        PidWeightsEntryMessage::P(value) => state.p = value,
        PidWeightsEntryMessage::I(value) => state.i = value,
        PidWeightsEntryMessage::D(value) => state.d = value,
    }
}
