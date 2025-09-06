use crate::{Board, WINDOW_HEIGHT, gui::state::GuiState};
use raylib::{
    prelude::{RaylibDrawHandle, Rectangle},
    rgui::RaylibDrawGui,
};

pub fn draw_controls(d: &mut RaylibDrawHandle, board: &mut Board, state: &mut GuiState) {
    let start_text: &str = if state.paused { "START" } else { "PAUSE" };
    if d.gui_button(
        Rectangle::new(450.0, (WINDOW_HEIGHT - 50) as f32, 100.0, 40.0),
        start_text,
    ) {
        state.paused = !state.paused;
    }

    if d.gui_button(
        Rectangle::new(570.0, (WINDOW_HEIGHT - 50) as f32, 100.0, 40.0),
        "NEXT",
    ) && state.paused
    {
        board.step();
    }

    if d.gui_button(
        Rectangle::new(690.0, (WINDOW_HEIGHT - 50) as f32, 100.0, 40.0),
        "CLEAR",
    ) {
        board.clear();
        state.paused = true;
    }

    d.gui_button(
        Rectangle::new(210.0, (WINDOW_HEIGHT - 50) as f32, 140.0, 40.0),
        "EXPLANATION",
    );
}
