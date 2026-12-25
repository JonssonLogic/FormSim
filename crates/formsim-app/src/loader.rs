//! Opening a results file on a worker thread, so that the UI thread never waits for the disk
//! (ARCHITECTURE.md, "Threads and determinism": results load on a background thread).

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use crate::dialog::Dialog;
use crate::text;
use crate::viewer::Viewer;

/// The outcome of opening a results file: the viewer, or the dialog that says why the file did
/// not open.
pub type Loaded = Result<Viewer, Dialog>;

/// The name of the worker thread that opens a file, which a debugger and a panic message show.
pub const THREAD_NAME: &str = "formsim-load";

/// A results file that opens on a worker thread. The UI thread starts it, shows its
/// [`label`](Self::label) while it runs, and calls [`poll`](Self::poll) in each frame until
/// the outcome comes. Dropping a loader before then returns at once, without waiting for its
/// thread, whose outcome is then dropped: a new File → Open replaces the load in progress, and
/// closing the window drops it; in neither case does the UI thread wait for the worker, which
/// after a close ends at the latest with the process. The worker ignores a failed send of its
/// outcome, which only means that its loader was dropped: it must not panic for it, which would
/// print a panic message for a load the user replaced or left.
///
/// The private fields are the scaffold's plan; the implementation may change them.
pub struct Loader {
    /// The file that opens.
    path: PathBuf,
    /// Where the worker sends the outcome.
    receiver: mpsc::Receiver<Loaded>,
    /// The worker, until the outcome came or its panic was resumed.
    worker: Option<JoinHandle<()>>,
    /// Whether `poll` has returned the outcome.
    done: bool,
}

impl Loader {
    /// Starts opening the results file at `path` with [`Viewer::open`] on a new thread, and
    /// returns at once: the private `spawn` with that job.
    pub fn start(path: PathBuf) -> Loader {
        let file = path.clone();
        Loader::spawn(path, move || Viewer::open(&file))
    }

    /// Starts `job`, the opening of the file at `path`, on a new thread named
    /// [`THREAD_NAME`], which sends the job's outcome to the loader when it ends; the send
    /// fails only if the loader was dropped, and then the outcome is dropped. Returns at once.
    ///
    /// If the thread cannot start (the system is out of resources), the outcome is at once
    /// [`Dialog::thread_failed`] with `path` and the error, and [`poll`](Self::poll) returns
    /// it as it returns any outcome.
    fn spawn(path: PathBuf, job: impl FnOnce() -> Loaded + Send + 'static) -> Loader {
        let (sender, receiver) = mpsc::channel();
        let spawned = thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || {
                // A failed send only means that the loader was dropped.
                let _ = sender.send(job());
            });
        match spawned {
            Ok(worker) => Loader {
                path,
                receiver,
                worker: Some(worker),
                done: false,
            },
            Err(error) => {
                let (sender, receiver) = mpsc::channel();
                let _ = sender.send(Err(Dialog::thread_failed(&path, &error)));
                Loader {
                    path,
                    receiver,
                    worker: None,
                    done: false,
                }
            }
        }
    }

    /// The file that opens.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The note that the app shows while the file opens ([`text::opening`]).
    pub fn label(&self) -> String {
        text::opening(&self.path)
    }

    /// The outcome, once: `None` while the file still opens, then `Some` the first time it is
    /// there, then `None` for ever. Never waits for the worker.
    ///
    /// # Panics
    ///
    /// If the worker panicked (a bug: [`Viewer::open`] turns every problem of the file into a
    /// dialog), `poll` joins it and resumes its panic on the calling thread
    /// (`std::panic::resume_unwind`), so that the bug is not hidden as a load that never ends.
    pub fn poll(&mut self) -> Option<Loaded> {
        if self.done {
            return None;
        }
        match self.receiver.try_recv() {
            Ok(loaded) => {
                self.done = true;
                self.worker = None;
                Some(loaded)
            }
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                // The worker ends without an outcome only by a panic.
                self.done = true;
                let worker = self
                    .worker
                    .take()
                    .expect("a loader whose worker did not start has its outcome in the channel");
                match worker.join() {
                    Err(payload) => std::panic::resume_unwind(payload),
                    Ok(()) => unreachable!("a worker that did not panic sends its outcome"),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::thread;
    use std::time::{Duration, Instant};

    use formsim_api::Severity;

    use super::*;

    /// Polls `loader` until it gives its outcome, for at most 60 s.
    fn outcome(loader: &mut Loader) -> Loaded {
        let start = Instant::now();
        loop {
            if let Some(loaded) = loader.poll() {
                return loaded;
            }
            assert!(
                start.elapsed() < Duration::from_secs(60),
                "the loader gave no outcome in 60 s"
            );
            thread::sleep(Duration::from_millis(2));
        }
    }

    fn dialog(id: &'static str) -> Dialog {
        Dialog {
            id,
            severity: Severity::Error,
            message: "a cause. Fix: a fix".to_owned(),
        }
    }

    #[test]
    fn a_viewer_and_a_dialog_can_move_to_the_ui_thread() {
        // Checked when it compiles: the worker sends the outcome to the UI thread.
        fn send<T: Send>() {}
        send::<Viewer>();
        send::<Dialog>();
        send::<Loaded>();
    }

    #[test]
    fn the_outcome_comes_once_and_poll_does_not_wait_for_it() {
        let (gate, wait) = mpsc::channel::<()>();
        let mut loader = Loader::spawn(PathBuf::from("held.fsres"), move || {
            // Held until the test opens the gate, so the polls before cannot see an outcome.
            wait.recv().expect("the test opens the gate");
            Err(dialog("api.results.cut"))
        });
        assert!(loader.poll().is_none());
        assert!(loader.poll().is_none());
        gate.send(()).expect("the job waits at the gate");
        assert_eq!(outcome(&mut loader).err(), Some(dialog("api.results.cut")));
        assert!(loader.poll().is_none());
        assert!(loader.poll().is_none());
    }

    #[test]
    fn dropping_a_loader_does_not_wait_for_its_job() {
        let (gate, wait) = mpsc::channel::<()>();
        let loader = Loader::spawn(PathBuf::from("slow.fsres"), move || {
            // Held until the test opens the gate, after it has timed the drop.
            let _ = wait.recv();
            Err(dialog("api.results.cut"))
        });
        // The drop runs on a helper thread, so that a drop that waits for the job holds only
        // that thread, and the gate below still lets the job end.
        let (dropped, done) = mpsc::channel();
        let helper = thread::spawn(move || {
            drop(loader);
            let _ = dropped.send(());
        });
        let returned = done.recv_timeout(Duration::from_secs(5));
        let _ = gate.send(());
        helper.join().expect("the drop does not panic");
        assert!(
            returned.is_ok(),
            "dropping the loader waited for its job to end"
        );
    }

    #[test]
    fn the_job_runs_on_its_own_named_thread() {
        let (report, thread_of_job) = mpsc::channel();
        let mut loader = Loader::spawn(PathBuf::from("any.fsres"), move || {
            let current = thread::current();
            report
                .send((current.id(), current.name().map(str::to_owned)))
                .expect("the test waits for the report");
            Err(dialog("api.results.not_formsim"))
        });
        let _ = outcome(&mut loader);
        let (id, name) = thread_of_job.recv().expect("the job reports its thread");
        assert_ne!(id, thread::current().id());
        assert_eq!(name.as_deref(), Some(THREAD_NAME));
    }

    #[test]
    fn a_panic_of_the_job_reaches_the_thread_that_polls() {
        let mut loader = Loader::spawn(PathBuf::from("bug.fsres"), || {
            panic!("a bug in opening the file")
        });
        let polled = catch_unwind(AssertUnwindSafe(|| outcome(&mut loader)));
        let payload = polled.expect_err("poll resumes the job's panic");
        assert_eq!(
            payload.downcast_ref::<&str>().copied(),
            Some("a bug in opening the file")
        );
    }

    #[test]
    fn start_opens_the_file_with_the_viewer() {
        let missing = std::env::temp_dir()
            .join("formsim-app-unit")
            .join(format!("not-there-{}.fsres", std::process::id()));
        let mut loader = Loader::start(missing.clone());
        assert_eq!(loader.path(), missing);
        assert_eq!(loader.label(), format!("Opening {}", missing.display()));
        let error = outcome(&mut loader).expect_err("there is no such file");
        assert_eq!(error.id, "api.results.open_not_found");
        assert!(error.message.contains(&missing.display().to_string()));
    }

    #[test]
    fn start_runs_its_job_on_the_named_worker_thread() {
        // A `start` that opens the file on the calling thread has no worker.
        let missing = std::env::temp_dir()
            .join("formsim-app-unit")
            .join(format!("not-started-{}.fsres", std::process::id()));
        let mut loader = Loader::start(missing);
        let worker = loader.worker.as_ref().expect("start spawns a worker");
        assert_eq!(worker.thread().name(), Some(THREAD_NAME));
        assert_ne!(worker.thread().id(), thread::current().id());
        let _ = outcome(&mut loader);
    }

    #[test]
    fn the_worker_does_not_panic_when_its_loader_was_dropped() {
        let (gate, wait) = mpsc::channel::<()>();
        let mut loader = Loader::spawn(PathBuf::from("dropped.fsres"), move || {
            // Held until the loader is gone, so that the send of the outcome fails.
            let _ = wait.recv();
            Err(dialog("api.results.cut"))
        });
        let worker = loader.worker.take().expect("spawn starts a worker");
        drop(loader);
        gate.send(()).expect("the job waits at the gate");
        worker
            .join()
            .expect("a worker whose loader was dropped ends without a panic");
    }
}
