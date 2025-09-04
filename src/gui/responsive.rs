use crate::WINDOW_WIDTH;

pub fn get_responsive_x(x: f32) -> f32 {
    (x / 1280.0) * (WINDOW_WIDTH as f32)
}
