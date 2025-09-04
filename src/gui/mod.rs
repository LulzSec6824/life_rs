use crate::Board;
use raylib::drawing::RaylibDrawHandle;

pub mod controls;
pub mod responsive;
pub mod sliders;
pub mod state;
pub mod widgets;

pub use state::GuiState;

pub fn draw_gui(d: &mut RaylibDrawHandle, board: &mut Board, state: &mut GuiState) {
    sliders::draw_sliders(d, board, state);
    controls::draw_controls(d, board, state);
}
