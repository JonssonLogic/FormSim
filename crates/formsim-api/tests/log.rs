//! FS-111's run: the caller's log subscriber, installed before the run starts, receives the
//! run's log, also the lines written on the pool's thread that drives the run.
//!
//! This test has a test binary of its own. tracing decides once, when a log call is first
//! reached, whether any subscriber wants it, and while only one subscriber exists it asks the
//! subscriber of the thread that reaches the call. A test running in parallel in the same
//! process, without a subscriber, would so turn the facade's log calls off for this test's
//! subscriber too.

mod common;

use std::sync::{Arc, Mutex};

use formsim_api::{Control, Outcome, Project, RunOptions};

use common::fixture;

/// A log subscriber that keeps the messages of the events it receives.
#[derive(Clone, Default)]
struct Messages(Arc<Mutex<Vec<String>>>);

impl tracing::Subscriber for Messages {
    fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        struct Message<'a>(&'a mut String);
        impl tracing::field::Visit for Message<'_> {
            fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                if field.name() == "message" {
                    *self.0 = format!("{value:?}");
                }
            }
        }
        let mut message = String::new();
        event.record(&mut Message(&mut message));
        self.0.lock().expect("the messages lock").push(message);
    }
    fn enter(&self, _: &tracing::span::Id) {}
    fn exit(&self, _: &tracing::span::Id) {}
}

#[test]
fn the_callers_log_subscriber_receives_the_run_log_also_from_the_pool() {
    let project = Project::open(fixture("run-log")).expect("the fixture opens");
    let prepared = project
        .prepare_run(&RunOptions::with_threads(2))
        .expect("the run is prepared");
    let folder = prepared.folder().to_path_buf();
    let messages = Messages::default();
    let run = tracing::subscriber::with_default(messages.clone(), || {
        prepared.run(|progress| {
            // The callback runs on a thread of the run's pool.
            tracing::info!("progress at step {}", progress.step);
            Control::Continue
        })
    });
    assert_eq!(run.outcome(), Outcome::Completed);
    let messages = messages.0.lock().expect("the messages lock").clone();
    let has = |text: &str| messages.iter().any(|m| m.contains(text));
    assert!(has("run started in"), "{messages:?}");
    assert!(has(&folder.display().to_string()), "{messages:?}");
    assert!(has("progress at step 0"), "{messages:?}");
    assert!(has("run completed"), "{messages:?}");
    assert!(folder.join("forming.fsres").is_file());
}
