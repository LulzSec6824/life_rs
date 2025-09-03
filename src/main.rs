use game::gui::{GuiState, draw_and_update_gui};
use game::*;
use raylib::prelude::*;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life")
        .build();

    let grid_width = WINDOW_WIDTH;
    let grid_height = WINDOW_HEIGHT - 120;
    let grid_cols = (grid_width / CELL_SIZE) as usize;
    let grid_rows = (grid_height / CELL_SIZE) as usize;

    let mut board = Board::new(grid_cols, grid_rows);
    let mut gui_state = GuiState::new();
    board.randomize(gui_state.cell_density);

    let mut accumulator = 0.0;

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        let mouse = rl.get_mouse_position();
        let grid_rect = Rectangle::new(0.0, 60.0, grid_width as f32, grid_height as f32);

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

        if !gui_state.paused {
            let tick = 1.0 / gui_state.updates_per_second;
            accumulator += dt;
            while accumulator >= tick {
                board.step();
                accumulator -= tick;
            }
        }

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::DARKGRAY);

        d.draw_rectangle(0, 0, WINDOW_WIDTH, 60, Color::new(60, 90, 140, 255));
        d.draw_text("Conway's Game of Life", 20, 15, 30, Color::WHITE);

        d.draw_rectangle_rec(grid_rect, Color::GRAY);

        for y in 0..board.height {
            for x in 0..board.width {
                if board.get(x, y) {
                    d.draw_rectangle(
                        (x as i32) * CELL_SIZE,
                        60 + (y as i32) * CELL_SIZE,
                        CELL_SIZE,
                        CELL_SIZE,
                        Color::YELLOW,
                    );
                }
            }
        }

        for x in 0..=board.width {
            d.draw_line(
                x as i32 * CELL_SIZE,
                60,
                x as i32 * CELL_SIZE,
                60 + grid_height,
                Color::LIGHTGRAY,
            );
        }
        for y in 0..=board.height {
            d.draw_line(
                0,
                60 + y as i32 * CELL_SIZE,
                grid_width,
                60 + y as i32 * CELL_SIZE,
                Color::LIGHTGRAY,
            );
        }

        d.draw_rectangle(0, WINDOW_HEIGHT - 60, WINDOW_WIDTH, 60, Color::DARKGRAY);

        draw_and_update_gui(&mut d, &mut board, &mut gui_state);
    }
}
