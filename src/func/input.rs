use crate::{Board, CELL_SIZE, WINDOW_HEIGHT, WINDOW_WIDTH};
use raylib::prelude::*;

pub fn handle_input(rl: &RaylibHandle, board: &mut Board) {
    let mouse = rl.get_mouse_position();
    let grid_rect = Rectangle::new(
        0.0,
        60.0,
        (WINDOW_WIDTH) as f32,
        (WINDOW_HEIGHT - 120) as f32,
    );

    if grid_rect.check_collision_point_rec(mouse) {
        let cx = (mouse.x as i32 / CELL_SIZE) as usize;
        let cy = ((mouse.y - 60.0) as i32 / CELL_SIZE) as usize;
        if cx < board.width && cy < board.height {
            if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
                board.set(cx, cy, true);
            } else if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT) {
                board.set(cx, cy, false);
            }
        }
    }
}
