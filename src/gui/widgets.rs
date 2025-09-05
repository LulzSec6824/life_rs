use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use raylib::prelude::{Color, RaylibDraw as _, RaylibDrawHandle};

use super::metrics::PerformanceMetrics;

pub fn get_responsive_x(x: f32) -> f32 {
    (x / 1280.0) * (WINDOW_WIDTH as f32)
}

pub fn draw_metrics(d: &mut RaylibDrawHandle, metrics: &PerformanceMetrics) {
    let fps = d.get_fps();
    let metrics_text = metrics.get_performance_info(fps.try_into().unwrap());

    d.draw_text(
        metrics_text.as_str(),
        803,
        WINDOW_HEIGHT - 110,
        10,
        Color::BLACK,
    );
}
