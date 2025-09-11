use rustlife::{
    Game, GuiState, PerformanceMetrics, WINDOW_HEIGHT, WINDOW_WIDTH, draw_game, draw_gui, handle_input,
};

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life in Rust")
        .build();

    let mut metrics = PerformanceMetrics::default();
    let gui_state = GuiState::new(&mut rl, &thread);
    let mut game = Game::new(gui_state);

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();
        metrics.start_frame();

        handle_input(&rl, &mut game.board);
        game.update(dt);

        let mut d = rl.begin_drawing(&thread);
        draw_game(&mut d, &game.board, &game.gui_state);
        draw_gui(&mut d, &mut game.board, &mut game.gui_state, &metrics);
        metrics.end_frame();
    }
}
