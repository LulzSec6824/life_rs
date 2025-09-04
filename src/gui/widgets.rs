use raylib::{
    prelude::{RaylibDrawHandle, Rectangle},
    rgui::RaylibDrawGui,
};

pub fn draw_button(
    d: &mut RaylibDrawHandle,
    text: &str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> bool {
    d.gui_label_button(Rectangle::new(x, y, width, height), text)
}
