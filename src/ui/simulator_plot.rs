use iced::Element;
use plotters_iced::{Chart, ChartBuilder, ChartWidget, DrawingBackend};

use crate::motor_controller::Target;
use crate::simulator::SimulationResult;

pub enum Message {}

impl Chart<Message> for SimulationResult {
    type State = ();
    fn build_chart<DB: DrawingBackend>(&self, _state: &Self::State, mut chart: ChartBuilder<DB>) {
        use plotters::prelude::*;

        let x_range = 0.0..self.total_time_seconds;
        let y_range = -15.0..15.0;

        let velocity_style = ShapeStyle::from(&BLUE).stroke_width(2);
        let position_style = ShapeStyle::from(&RED).stroke_width(2);

        let mut chart = chart
            .x_label_area_size(40)
            .y_label_area_size(40)
            .margin(10)
            .build_cartesian_2d(x_range, y_range.clone())
            .expect("Failed to build chart");

        // Fill the plotting area with a white background
        chart
            .plotting_area()
            .fill(&WHITE.mix(0.1))
            .expect("Failed to fill plotting area background");

        chart
            .configure_mesh()
            .x_desc("Time (s)")
            .y_desc("Value")
            .draw()
            .expect("Failed to draw mesh");

        chart
            .draw_series(LineSeries::new(
                self.time_steps
                    .iter()
                    .map(|step| (step.time_seconds, step.position_rad)),
                position_style.clone(),
            ))
            .expect("Failed to draw position line")
            .label("Position (rad)")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED));

        chart
            .draw_series(LineSeries::new(
                self.time_steps
                    .iter()
                    .map(|step| (step.time_seconds, step.velocity_rad_s)),
                velocity_style.clone(),
            ))
            .expect("Failed to draw velocity line")
            .label("Velocity (rad/s)")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], BLUE));

        chart
            .draw_series(LineSeries::new(
                self.time_steps
                    .iter()
                    .map(|step| (step.time_seconds, step.applied_power_watts)),
                &GREEN,
            ))
            .expect("Failed to draw power line")
            .label("Applied Power (W)")
            .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], GREEN));

        chart
            .configure_series_labels()
            .background_style(WHITE)
            .border_style(BLACK)
            .draw()
            .expect("Failed to draw legend");

        // Draw events
        for event in &self.events {
            let x = event.at_time_seconds;
            let y = &y_range.end - 1.0; // place event markers near the top of the chart
            chart
                .draw_series(std::iter::once(PathElement::new(
                    vec![(x, y), (x, y - 2.0)],
                    match event.target {
                        Target::Position { .. } => position_style.clone(),
                        Target::Velocity { .. } => velocity_style.clone(),
                    },
                )))
                .expect("Failed to draw event marker");
        }
    }
}

impl<'a> SimulationResult {
    pub fn view(&'a self) -> Element<'a, Message> {
        ChartWidget::new(self)
            .height(iced::Length::Fixed(400.0))
            .width(iced::Length::Fill)
            .into()
    }
}
