use raylib::prelude::*;

pub fn load_embedded_font(rl: &mut RaylibHandle, thread: &RaylibThread) -> Font {
    // Load the font directly from the TTF file
    let font_path = "src/resource/Ubuntu-Regular.ttf";
    
    // Load the font using the provided raylib handle
    rl.load_font(thread, font_path)
        .expect("Failed to load font")
}
