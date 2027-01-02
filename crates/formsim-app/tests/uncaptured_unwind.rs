//! An uncaptured GPU error during an unwind (FS-284), in a test binary of its own: a handler
//! that panicked again there would abort the process, and with it every test in the binary.
//! On the scaffold, the handler's unfinished body does exactly that, which counts as this
//! test's failure.

use std::sync::atomic::AtomicBool;

use eframe::egui;
use eframe::egui_wgpu::wgpu;
use formsim_app::app::uncaptured_error;

/// Calls the handler with a validation error from its `Drop`, as egui-wgpu's queue guard
/// submits in its `Drop`, also while a panic unwinds.
struct Submit<'a> {
    flag: &'a AtomicBool,
    ctx: &'a egui::Context,
}

impl Drop for Submit<'_> {
    fn drop(&mut self) {
        uncaptured_error(
            wgpu::Error::Validation {
                source: Box::new(std::io::Error::other("a source")),
                description: "Texture with '' label is invalid\n".to_owned(),
            },
            self.flag,
            self.ctx,
        );
    }
}

#[test]
#[ignore = "FS-284"]
fn an_uncaptured_error_during_an_unwind_does_not_panic_again() {
    let ctx = egui::Context::default();
    let flag = AtomicBool::new(false);
    let cause = String::from("the first");
    let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _submit = Submit {
            flag: &flag,
            ctx: &ctx,
        };
        panic!("{cause} panic");
    }))
    .expect_err("the first panic unwinds");
    assert_eq!(
        payload.downcast_ref::<String>().map(String::as_str),
        Some("the first panic"),
        "the first panic's payload reaches its catcher"
    );
    // Without an unwind, the same error panics.
    let again = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        drop(Submit {
            flag: &flag,
            ctx: &ctx,
        });
    }));
    assert!(
        again.is_err(),
        "a validation error outside an unwind panics"
    );
}
