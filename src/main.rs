slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let renderer = std::env::args()
        .skip(1)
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

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(renderer.into())
        .select()?;

    let app = MainWindow::new()?;
    app.run()?;
    Ok(())
}
