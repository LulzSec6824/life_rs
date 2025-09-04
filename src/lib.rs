pub mod board;
pub mod drawing;
pub mod game;
pub mod gui;
pub mod input;

pub const WINDOW_WIDTH: i32 = 1000;
pub const WINDOW_HEIGHT: i32 = 800;
pub const CELL_SIZE: i32 = 10;

pub use board::Board;
pub use drawing::draw_game;
pub use game::Game;
pub use gui::{GuiState, draw_gui};
pub use input::handle_input;
