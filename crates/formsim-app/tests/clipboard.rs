//! FS-286, criterion 3: eframe is built with its `clipboard` feature. Without it, the dialog's
//! Copy button reaches no system clipboard, and no other test sees the difference. `Cargo.lock`
//! cannot tell: it holds `arboard` already, as an optional dependency of egui-winit.

#[test]
#[ignore = "FS-286"]
fn eframe_is_built_with_the_clipboard_feature() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
    let manifest = std::fs::read_to_string(path).expect("the workspace manifest reads");
    // The workspace gives eframe on one line, with its features.
    let eframe = manifest
        .lines()
        .find(|line| line.starts_with("eframe = "))
        .expect("the workspace manifest names eframe");
    assert!(eframe.contains("\"clipboard\""), "{eframe}");
}
