pub mod func;
pub mod gui;

pub use func::board::Board;
pub use func::control::draw_controls;
pub use func::game::Game;
pub use func::input::handle_input;
pub use func::metrics::PerformanceMetrics;
pub use gui::drawing::{draw_game, draw_gui};
pub use gui::state::GuiState;

pub const WINDOW_WIDTH: i32 = 1000;
pub const WINDOW_HEIGHT: i32 = 800;
pub const CELL_SIZE: i32 = 10;
