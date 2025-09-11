use std::path::Path;

fn main() {
    const FONT_FILE: &str = "src/resource/Ubuntu-Regular.ttf";
    const FONT_EXPORT: &str = "src/gui/font_ubuntu.h";

    if !Path::new(FONT_EXPORT).exists() {
        let (_rl, _thread) = raylib::init().size(1, 1).title("Resource Exporter").build();
        let font_path = std::ffi::CString::new(FONT_FILE).unwrap();
        let font =
            unsafe { raylib::ffi::LoadFontEx(font_path.as_ptr(), 64, std::ptr::null_mut(), 0) };
        let export_path = std::ffi::CString::new(FONT_EXPORT).unwrap();
        let export_success = unsafe { raylib::ffi::ExportFontAsCode(font, export_path.as_ptr()) };

        if !export_success {
            panic!("Failed to export font as code");
        }

        unsafe { raylib::ffi::UnloadFont(font) };
    }

    // Add linking flags for raylib on Windows
    if cfg!(target_os = "windows") {
        println!("cargo:rustc-link-lib=dylib=opengl32");
        println!("cargo:rustc-link-lib=dylib=gdi32");
        println!("cargo:rustc-link-lib=dylib=winmm");
    }

    println!("cargo:rerun-if-changed=src/resource/Ubuntu-Regular.ttf");
}
