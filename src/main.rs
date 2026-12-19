#![windows_subsystem = "windows"]

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let renderer = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--renderer=").map(str::to_owned))
        .unwrap_or_else(|| "software".to_owned());

    let renderer = match renderer.as_str() {
        "software" => "software",
        "femtovg" | "gpu" => "femtovg",
        other => {
            eprintln!(
                "Renderer desconhecido: {other}. Use --renderer=software ou --renderer=femtovg."
            );
            return Err("invalid renderer".into());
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
            eprintln!(
                "Modo desconhecido: {other}. Use --mode=practice, --mode=race ou --mode=hotlap."
            );
            return Err("invalid mode".into());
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
