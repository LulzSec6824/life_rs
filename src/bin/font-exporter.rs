use raylib::ffi::{ExportFontAsCode, LoadFontEx, UnloadFont};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const FONT_FILE: &str = "src/resource/Ubuntu-Regular.ttf";
    const FONT_EXPORT: &str = "src/gui/font_ubuntu.rs";

    // Check if font file exists
    if !Path::new(FONT_FILE).exists() {
        return Err("Font file not found".into());
    }

    let (_rl, _thread) = raylib::init().size(1, 1).title("Resource Exporter").build();

    // Convert font path to CString, handle potential errors
    let font_path = std::ffi::CString::new(FONT_FILE)?;

    let font = unsafe { LoadFontEx(font_path.as_ptr(), 64, std::ptr::null_mut(), 0) };

    // Create new CString for export path
    let export_path = std::ffi::CString::new(FONT_EXPORT)?;

    // Export font and check for errors
    let export_success = unsafe { ExportFontAsCode(font, export_path.as_ptr()) };

    if !export_success {
        unsafe { UnloadFont(font) };
        return Err("Failed to export font as code".into());
    }

    unsafe { UnloadFont(font) };
    Ok(())
}
