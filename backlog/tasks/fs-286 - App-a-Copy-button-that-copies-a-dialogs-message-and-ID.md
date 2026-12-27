---
id: FS-286
title: 'App: a Copy button that copies a dialog''s message and ID'
status: Ready
assignee: []
created_date: '2026-12-25T19:53:43Z'
updated_date: '2026-12-27T07:59:16Z'
labels:
  - lane-results
  - tier-c
milestone: m-5
dependencies:
  - FS-113
ordinal: 286000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold review (#39, round 1). A dialog's last line gives its message ID so that a user can report it, but formsim-app's build leaves out eframe's `clipboard` feature, so the ID cannot be copied out of the window; it must be typed.

**Decided by the owner on 2026-12-26:** add eframe's `clipboard` feature, and give each dialog a Copy button that copies the whole message: its title, cause, fix and ID. The ID line may also be selectable text. The licences need no ADR: ADR-0003's check of 2026-12-12 ran with eframe's clipboard support, and `BSL-1.0` is on its list for `clipboard-win` and `error-code`; `arboard` and its other platform crates are MIT or Apache-2.0. `cargo deny` confirms it in the pull request (the scaffold's reference implementation passed `cargo deny check licenses` with the feature). The button's label and the copied text's layout are UI strings in the app section of the string table.

The scaffold (#47, merged as a7f75ad) holds the two entries, the label, `Dialog::copy_text` with a `todo!()` body and two ignored tests: the copied text, and eframe's `clipboard` feature. It also turned the app's scaffold check into a list of open scaffolds, with the CLI's rules (#46), and let the font check pass line breaks, which egui does not draw.

**Requirements:** R-UX-01 (cause and fix, and the message ID to report), R-UX-04 (strings in the table).

**Owned paths:** `crates/formsim-app/src/dialog.rs` (`copy_text`); `crates/formsim-app/src/app.rs` (`App::show_dialogs` and the doc of step 7); `crates/formsim-app/src/lib.rs` (only the scaffold's stand-in and the two loops in `every_entry_of_the_app_section_is_used`); `crates/formsim-app/tests/sources.rs` (only `OPEN_SCAFFOLDS`); `crates/formsim-app/tests/clipboard.rs` (only its `#[ignore]`); the root `Cargo.toml` (only eframe's features and their comment); `CHANGELOG.md`. The two entries are done in the scaffold; change them only with the owner.

**Contracts:** none changed; the new string-table entries are compatible (ADR-0011).

**Interface:** the scaffold:

```rust
// crates/formsim-api/src/strings/app.rs, done:
DIALOG_COPY = "app.dialog.copy", "Copy";
DIALOG_COPY_TEXT = "app.dialog.copy_text", "{title}\n{message}\n{id_line}";

// crates/formsim-app/src/text.rs, done: a field of Labels.
pub dialog_copy: String,

// crates/formsim-app/src/dialog.rs, todo!():
pub fn copy_text(&self) -> String;

// #[ignore = "FS-286"]; remove the attributes and change nothing else in them:
// dialog.rs: copy_gives_the_title_the_message_and_the_id_line_one_per_line
// tests/clipboard.rs: eframe_is_built_with_the_clipboard_feature
```

**The work, in order:**

1. `Dialog::copy_text`, as its doc comment says.
2. `every_entry_of_the_app_section_is_used` in `lib.rs`: replace the scaffold's stand-in, the direct rendering of `app.dialog.copy_text` with its comment (both marked `scaffold for FS-286`), with `copy_text()` of each dialog in the two loops, next to `title()` and `id_line()`.
3. The workspace's eframe entry in the root `Cargo.toml`: add the feature `clipboard`, in alphabetical order, with the entry kept on one line (`tests/clipboard.rs` reads that line). In its comment, take `clipboard` out of the list of features left out ("no clipboard, links, system fonts or web screen reader"), and say that the dialogs' Copy button needs it (FS-286).
4. `App::show_dialogs` (step 7): a Copy button with `labels.dialog_copy`, before OK in one row (`ui.horizontal`), which calls `ui.ctx().copy_text(dialog.copy_text())` and leaves the dialog open; OK still closes it. The ID line stays a label, which egui makes selectable by default.
5. The doc of step 7 in `App`'s `ui` names the Copy button and what it copies.
6. `CHANGELOG.md`, under "Unreleased", "### Added": each dialog of formsim-app has a Copy button that copies its title, message and message ID (FS-286).
7. Remove "FS-286" from `OPEN_SCAFFOLDS` in `tests/sources.rs`, and the two `#[ignore = "FS-286"]`.

**Pitfalls:**
- Without the `clipboard` feature, `copy_text` still sends egui's copy command, but nothing reaches the system clipboard; `tests/clipboard.rs` checks the feature in the root `Cargo.toml`. `Cargo.lock` cannot tell, since it holds `arboard` already as an optional dependency of egui-winit.
- No test reaches the eframe glue (`App`), so the button is read in review. The owner checks it by hand before the merge, since an agent cannot press the button: write in the pull request how to make a dialog appear (`cargo run -p formsim-app -- no-such-file.fsres` shows the dialog of a missing file), and the orchestrator asks the owner to press Copy and paste the text into an editor.

**Out of scope:** the system's message box (`show_native`), whose text the system lets the user copy; panics (FS-284).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 copy_text gives the dialog's title, message and ID line, one per line, as app.dialog.copy_text lays them out (copy_gives_the_title_the_message_and_the_id_line_one_per_line)
- [ ] #2 Each dialog in the window has a Copy button labelled from app.dialog.copy, before OK, which puts copy_text on the system clipboard and leaves the dialog open; the owner checks it by hand before the merge, by pressing Copy in a dialog and pasting the text
- [ ] #3 eframe's clipboard feature is on (eframe_is_built_with_the_clipboard_feature), its comment no longer lists clipboard as left out, and cargo deny passes with it
- [ ] #4 every_entry_of_the_app_section_is_used renders the copy layout through copy_text, and the scaffold's stand-in is gone; FS-286 is gone from OPEN_SCAFFOLDS; CHANGELOG.md has the description's line under Added
- [ ] #5 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 · Opus 5.5 (orchestrator) · For the owner: may eframe's clipboard feature be added? It brings arboard and its platform crates, whose licences need checking under ADR-0003.

2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (a), eframe's clipboard feature and a Copy button per dialog that copies the whole message (title, cause, fix, ID). The licences are covered by ADR-0003 (BSL-1.0 for clipboard-win and error-code). The task still needs its criteria before Ready.

2026-12-27 · Opus 5.5 (orchestrator) · Description, criteria and the scaffold's pull request, #47; tier C.

2026-12-27 · Opus 5.5 (orchestrator) · Round 1 of #47 requested changes: the stand-in's comment held no mark the check could see, so a copy_text outside the string table could pass. Round 2 (722ea77) marks the stand-in, adds an ignored test of eframe's clipboard feature, and gives the app's check the CLI's rules. Criterion 2's evidence is now the owner's hand check before the merge, since no agent can press the button.

2026-12-27 · Opus 5.5 (orchestrator) · The scaffold merged as a7f75ad (#47) after two review rounds; round 1's Must fix (the stand-in's mark) and its Should fix points went in before the merge, and round 2 approved them. Ready. The verdicts' follow-ups are FS-293 (a headless test of the dialogs' buttons) and FS-294 (the system message box's layout in the string table).
<!-- SECTION:NOTES:END -->
