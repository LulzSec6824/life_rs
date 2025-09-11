use crate::{Board, CELL_SIZE, GuiState, WINDOW_HEIGHT, WINDOW_WIDTH};

pub struct Game {
    pub board: Board,
    pub gui_state: GuiState,
    accumulator: f32,
}

impl Default for Game {
    fn default() -> Self {
        panic!("Game requires a GuiState to initialize. Use Game::new() instead.");
    }
}

impl Game {
    pub fn new(gui_state: GuiState) -> Self {
        let grid_width = WINDOW_WIDTH;
        let grid_height = WINDOW_HEIGHT - 120;
        let grid_cols = (grid_width / CELL_SIZE) as usize;
        let grid_rows = (grid_height / CELL_SIZE) as usize;

        let mut board = Board::new(grid_cols, grid_rows);
        board.randomize(gui_state.cell_density);

        Self {
            board,
            gui_state,
            accumulator: 0.0,
        }
    }
    pub fn update(&mut self, dt: f32) {
        if !self.gui_state.paused {
            let tick = 1.0 / self.gui_state.updates_per_second;
            self.accumulator += dt;
            while self.accumulator >= tick {
                self.board.step();
                self.accumulator -= tick;
            }
        }
    }
}
