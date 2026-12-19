#![windows_subsystem = "windows"]

slint::include_modules!();

fn main() {
    if let Err(error) = run() {
        report_error(&error.to_string());
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let renderer = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--renderer=").map(str::to_owned))
        .unwrap_or_else(|| "software".to_owned());

    let renderer = match renderer.as_str() {
        "software" => "software",
        "femtovg" | "gpu" => "femtovg",
        other => {
            return Err(format!(
                "Renderer desconhecido: {other}. Use --renderer=software ou --renderer=femtovg."
            )
            .into());
        }
    };

    let mode = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--mode="))
        .unwrap_or("practice");

    let mode = match mode {
        "practice" => 0,
        "race" => 1,
        "hotlap" => 2,
        other => {
            return Err(format!(
                "Modo desconhecido: {other}. Use --mode=practice, --mode=race ou --mode=hotlap."
            )
            .into());
        }
    };

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(renderer.into())
        .select()?;

    let app = MainWindow::new()?;
    app.set_active_mode(mode);
    app.set_renderer_label(renderer.into());
    app.run()?;
    Ok(())
}

#[cfg(windows)]
fn report_error(message: &str) {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            window: *mut std::ffi::c_void,
            text: *const u16,
            caption: *const u16,
            kind: u32,
        ) -> i32;
    }

    let text: Vec<u16> = std::ffi::OsStr::new(message)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let caption: Vec<u16> = std::ffi::OsStr::new("GC Launcher - erro")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10);
    }
}

#[cfg(not(windows))]
fn report_error(message: &str) {
    eprintln!("GC Launcher: {message}");
}
