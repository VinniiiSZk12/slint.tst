use base64::Engine;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is not set"));
    let encoded_font = manifest_dir.join("assets/fonts/Roboto-Regular.ttf.b64");
    let encoded_condensed_font = manifest_dir.join("assets/fonts/RobotoCondensed-Variable.ttf.b64");
    let ui_font_dir = manifest_dir.join("ui/assets");
    let ui_font = ui_font_dir.join("Roboto-Regular.ttf");
    let ui_condensed_font = ui_font_dir.join("RobotoCondensed.ttf");

    println!("cargo:rerun-if-changed={}", encoded_font.display());
    println!(
        "cargo:rerun-if-changed={}",
        encoded_condensed_font.display()
    );
    for source in [
        "ui/main.slint",
        "ui/theme.slint",
        "ui/components.slint",
        "ui/screens/drive-quick.slint",
        "assets/ui/background.jpg",
    ] {
        println!("cargo:rerun-if-changed={source}");
    }

    let encoded_source =
        fs::read_to_string(&encoded_font).expect("Could not read embedded Roboto font source");
    let encoded: String = encoded_source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let font_bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("Embedded Roboto font is not valid base64");

    let encoded_condensed_source = fs::read_to_string(&encoded_condensed_font)
        .expect("Could not read embedded Roboto Condensed font source");
    let encoded_condensed: String = encoded_condensed_source
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    let condensed_font_bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded_condensed)
        .expect("Embedded Roboto Condensed font is not valid base64");

    fs::create_dir_all(&ui_font_dir).expect("Could not create generated UI asset directory");
    fs::write(&ui_font, font_bytes).expect("Could not materialize embedded Roboto font");
    fs::write(&ui_condensed_font, condensed_font_bytes)
        .expect("Could not materialize embedded Roboto Condensed font");

    let config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);

    slint_build::compile_with_config("ui/main.slint", config).expect("Slint UI compilation failed");
}
