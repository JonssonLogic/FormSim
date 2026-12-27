//! Every character of the texts that the app shows in its window is in egui's default fonts,
//! the only fonts this build has (eframe's `default_fonts`): egui shows a character that is
//! not there as an empty box (FS-113, R-UX-04). The texts are the app section of the string
//! table, and the API section's results entries, the diagnostics of `Results::open` and
//! `Results::note`. The values filled into the placeholders are not checked, nor are the
//! system's own windows (the file dialog, the message box and the window's title), which use
//! the system's fonts, nor line breaks, which egui does not draw.

use eframe::egui::{self, FontFamily, FontId};
use formsim_api::strings::{Entry, api, app};

/// The entries of the app section, and those of the API section whose ID starts with
/// `api.results.`.
fn shown_entries() -> Vec<&'static Entry> {
    let results = api::ENTRIES
        .iter()
        .filter(|entry| entry.id.starts_with("api.results."));
    app::ENTRIES.iter().chain(results).copied().collect()
}

#[test]
fn every_character_of_the_shown_texts_is_in_eguis_default_fonts() {
    let entries = shown_entries();
    assert!(
        entries.iter().any(|e| e.id == "api.results.cut") && entries.len() > app::ENTRIES.len(),
        "the check must see the API section's results entries"
    );
    // egui loads its fonts in the first frame; a context runs frames without a window. A
    // frame's texture updates are for a renderer, which a test has not, so it drops them
    // (egui asks for `clear` first).
    let ctx = egui::Context::default();
    let mut frame = ctx.run_ui(egui::RawInput::default(), |_| {});
    frame.textures_delta.clear();
    let mut missing = Vec::new();
    for entry in entries {
        for text in std::iter::once(entry.text).chain(entry.fix) {
            for c in text.chars() {
                // A line break needs no glyph: egui starts a new row at it (the text that a
                // dialog's Copy button copies has two, FS-286).
                if c == '\n' {
                    continue;
                }
                for family in [FontFamily::Proportional, FontFamily::Monospace] {
                    let font = FontId::new(14.0, family.clone());
                    if !ctx.fonts_mut(|fonts| fonts.has_glyph(&font, c)) {
                        missing.push(format!(
                            "{}: {c:?} (U+{:04X}) is not in egui's {family:?} font",
                            entry.id, c as u32
                        ));
                    }
                }
            }
        }
    }
    // The lookups may have queued texture updates of their own, which a last frame takes.
    let mut frame = ctx.run_ui(egui::RawInput::default(), |_| {});
    frame.textures_delta.clear();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
