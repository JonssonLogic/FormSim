//! The view model: the open results file, the current state, the animation, the fringe's
//! range, the colour bar and the camera. The tests drive it without a window; the app draws
//! what it says ([`app`](crate::app)).

use std::path::Path;

use formsim_api::Results;
use formsim_render::Camera;

use crate::dialog::Dialog;
use crate::scene::{Scene, StateSummary, summarise};
use crate::text;

/// The animation's speed, in states per second.
pub const PLAY_RATE: f64 = 10.0;

/// The direction from the eye toward the scene after [`Viewer::fit`]: from above, at an angle,
/// so that the blank's thinning and the tools both show; the user orbits from there.
pub const FIT_DIRECTION: [f32; 3] = [1.0, 1.0, -1.0];

/// How far the zoom goes from the fitted view: the camera's distance stays within the fitted
/// distance divided by this factor and multiplied by it. Without a limit, about a thousand
/// wheel steps drive the distance to 0 or to infinity, and the view stays blank (FS-109's
/// review).
pub const ZOOM_LIMIT: f32 = 1000.0;

/// The orbit's rate, in radians per pixel that the mouse is dragged.
pub const ORBIT_RATE: f32 = 0.01;

/// What the animation does when it reaches the last state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AtEnd {
    /// It pauses at the last state.
    #[default]
    Stop,
    /// It goes on from the first state ([`app::WRAP`](formsim_api::strings::app::WRAP)).
    Wrap,
}

/// Which range the fringe and the colour bar show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RangeMode {
    /// The current state's own range, which changes from state to state.
    PerState,
    /// The range over every state that can be drawn, the same at every state, so that the
    /// colours of two states compare.
    #[default]
    Global,
}

/// The colour bar beside the 3-D view: its title, and the labels of the fringe range's two
/// ends, with the unit (R-UX-03).
#[derive(Clone, Debug, PartialEq)]
pub struct ColourBar {
    /// [`app::COLOUR_BAR_TITLE`](formsim_api::strings::app::COLOUR_BAR_TITLE).
    pub title: String,
    /// The minimum's label: [`percent_label`] of `range.0`.
    pub min: String,
    /// The maximum's label: [`percent_label`] of `range.1`.
    pub max: String,
    /// The range (min, max) of the thinning in %, which the fringe shows.
    pub range: (f32, f32),
}

impl ColourBar {
    /// The colour bar of the range `range`, (min, max) in %, with its title and labels from
    /// the string table.
    pub fn new(range: (f32, f32)) -> ColourBar {
        ColourBar {
            title: text::text(formsim_api::strings::app::COLOUR_BAR_TITLE, &[]),
            min: percent_label(range.0),
            max: percent_label(range.1),
            range,
        }
    }
}

/// A thinning value's label: [`app::COLOUR_BAR_VALUE`](formsim_api::strings::app::COLOUR_BAR_VALUE)
/// with the value rounded to 2 decimals as Rust's `{:.2}` rounds it, `12.50 %`. A value that
/// rounds to zero is written `0.00`, never `-0.00`.
pub fn percent_label(value: f32) -> String {
    let number = format!("{value:.2}");
    // A value that rounds to zero is written without a sign.
    let number = if number == "-0.00" {
        "0.00".to_owned()
    } else {
        number
    };
    text::text(
        formsim_api::strings::app::COLOUR_BAR_VALUE,
        &[("value", &number)],
    )
}

/// The view model of an open results file.
///
/// It holds the file ([`Results`]) and, computed once when the file opens, a
/// [`StateSummary`] of each state, and it keeps:
///
/// - the current state, within 0 to n − 1, which stepping and the animation move;
/// - whether the animation plays, and what it does at the last state ([`AtEnd`]);
/// - which range the fringe shows ([`RangeMode`]);
/// - the camera, once [`fit`](Self::fit) has framed the scene.
///
/// The private fields are the scaffold's plan; the implementation may change them.
#[derive(Debug)]
pub struct Viewer {
    /// The open file.
    results: Results,
    /// The summary of each state, in the file's order.
    states: Vec<StateSummary>,
    /// The range over the states that can be drawn, computed once.
    global_range: Option<(f32, f32)>,
    /// The box around the states that can be drawn, computed once.
    bounds: Option<([f32; 3], [f32; 3])>,
    /// What the user should know about the file, in the order the app shows it.
    dialogs: Vec<Dialog>,
    /// The current state's index.
    current: usize,
    /// Whether the animation plays.
    playing: bool,
    /// What the animation does at the last state.
    at_end: AtEnd,
    /// Which range the fringe shows.
    range_mode: RangeMode,
    /// The part of a state that the animation has advanced past the current one, in states,
    /// within [0, 1).
    pending: f64,
    /// The camera, once a fit framed the scene.
    camera: Option<Camera>,
    /// The camera's distance at the last fit, which the zoom's limits follow.
    fit_distance: f32,
}

impl Viewer {
    /// Opens the results file at `path` ([`Results::open`]) and summarises each of its states
    /// ([`scene::summarise`](crate::scene::summarise)). It reads the whole file, so the app
    /// calls it on the loader's thread ([`Loader`](crate::loader::Loader)), never on the UI
    /// thread.
    ///
    /// The new viewer is at state 0, paused, with [`AtEnd::Stop`], [`RangeMode::Global`] and
    /// no camera. Its [`dialogs`](Self::dialogs) are, in this order:
    ///
    /// 1. the file's note ([`Results::note`]), if it has one: a warning that the run did not
    ///    finish, that the file is damaged, or that another program changed it
    ///    ([`Dialog::from_diagnostic`]);
    /// 2. if a state cannot be drawn ([`StateSummary`]), [`Dialog::not_finite`] with the
    ///    number of such states, the number of states, and the first such state's index and
    ///    time.
    ///
    /// # Errors
    ///
    /// The dialog of the facade's diagnostic ([`Dialog::from_diagnostic`]) if the file cannot
    /// be opened, such as a missing file, a file that is not a FormSim results file, or a file
    /// of a format version that this FormSim does not read; [`Dialog::no_states`] if the file
    /// holds no states, and [`Dialog::no_nodes`] if the blank of a state has no nodes, since
    /// there is then nothing to show (the file's note, if any, is then not shown).
    pub fn open(path: &Path) -> Result<Viewer, Dialog> {
        let results =
            Results::open(path).map_err(|diagnostic| Dialog::from_diagnostic(&diagnostic))?;
        let mut states = Vec::with_capacity(results.n_states());
        for index in 0..results.n_states() {
            let state = results
                .state(index)
                .expect("Results::state gives every index below Results::n_states");
            if state.nodes.is_empty() {
                return Err(Dialog::no_nodes(path));
            }
            states.push(summarise(&state));
        }
        if states.is_empty() {
            return Err(Dialog::no_states(path));
        }
        let mut dialogs = Vec::new();
        if let Some(note) = results.note() {
            dialogs.push(Dialog::from_diagnostic(&note));
        }
        let bad = states.iter().filter(|state| state.range.is_none()).count();
        if let Some(first) = states.iter().position(|state| state.range.is_none()) {
            dialogs.push(Dialog::not_finite(
                bad,
                states.len(),
                first,
                states[first].time,
            ));
        }
        let global_range = states
            .iter()
            .filter_map(|state| state.range)
            .reduce(|(min, max), (lo, hi)| (min.min(lo), max.max(hi)));
        let bounds =
            states
                .iter()
                .filter_map(|state| state.bounds)
                .reduce(|(min, max), (lo, hi)| {
                    (
                        std::array::from_fn(|k| min[k].min(lo[k])),
                        std::array::from_fn(|k| max[k].max(hi[k])),
                    )
                });
        Ok(Viewer {
            results,
            states,
            dialogs,
            global_range,
            bounds,
            current: 0,
            playing: false,
            at_end: AtEnd::Stop,
            range_mode: RangeMode::Global,
            pending: 0.0,
            camera: None,
            fit_distance: 1.0,
        })
    }

    /// The file's path, as [`open`](Self::open) got it.
    pub fn path(&self) -> &Path {
        self.results.path()
    }

    /// The number of states, n, at least 1.
    pub fn n_states(&self) -> usize {
        self.states.len()
    }

    /// The summary of each state, in the file's order: its time, its range, and its bounds.
    pub fn states(&self) -> &[StateSummary] {
        &self.states
    }

    /// The range (min, max) of the thinning in % over every state that can be drawn: the
    /// smallest min and the largest max of their ranges; `None` if no state can be drawn.
    pub fn global_range(&self) -> Option<(f32, f32)> {
        self.global_range
    }

    /// The box (min, max) around every state that can be drawn, with the tools at their
    /// positions, in mm: the union of their [`bounds`](StateSummary::bounds), so that the
    /// scene stays in view through the animation; `None` if no state can be drawn.
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        self.bounds
    }

    /// What the user should know about the file, as [`open`](Self::open) lists it: the app
    /// shows these dialogs once the file has opened.
    pub fn dialogs(&self) -> &[Dialog] {
        &self.dialogs
    }

    /// The meshes of the state at `index` for the renderer ([`scene::scene`](crate::scene::scene));
    /// `None` if there is no such state or it cannot be drawn.
    pub fn scene(&self, index: usize) -> Option<Scene> {
        self.states.get(index)?.range?;
        Some(crate::scene::scene(&self.results.state(index)?))
    }

    /// The current state's index, within 0 to n − 1.
    pub fn current(&self) -> usize {
        self.current
    }

    /// Makes the state at `index` current, or the last state if `index` is larger than n − 1,
    /// and pauses the animation: the state slider.
    pub fn set_current(&mut self, index: usize) {
        self.current = index.min(self.states.len() - 1);
        self.pause();
    }

    /// Moves the current state by `delta` states, stopping at the first and the last state
    /// (it does not wrap), and pauses the animation: the buttons [`app::PREVIOUS`] (−1) and
    /// [`app::NEXT`] (+1).
    ///
    /// [`app::PREVIOUS`]: formsim_api::strings::app::PREVIOUS
    /// [`app::NEXT`]: formsim_api::strings::app::NEXT
    pub fn step(&mut self, delta: isize) {
        let last = self.states.len() - 1;
        let magnitude = delta.unsigned_abs();
        self.current = if delta < 0 {
            self.current.saturating_sub(magnitude)
        } else {
            self.current.saturating_add(magnitude).min(last)
        };
        self.pause();
    }

    /// Whether the animation plays.
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    /// Starts the animation from the current state; at the last state, it starts again from
    /// state 0. The part of a state that the animation had advanced is reset, so the first
    /// step comes 1/[`PLAY_RATE`] s after this call.
    pub fn play(&mut self) {
        if self.current == self.states.len() - 1 {
            self.current = 0;
        }
        self.pending = 0.0;
        self.playing = true;
    }

    /// Pauses the animation at the current state.
    pub fn pause(&mut self) {
        self.playing = false;
        self.pending = 0.0;
    }

    /// What the animation does at the last state.
    pub fn at_end(&self) -> AtEnd {
        self.at_end
    }

    /// Sets what the animation does at the last state.
    pub fn set_at_end(&mut self, at_end: AtEnd) {
        self.at_end = at_end;
    }

    /// Advances the animation by `dt` seconds, the time since the last frame: nothing if it
    /// does not play, or if `dt` is not a finite number > 0. Otherwise it adds
    /// `dt ·` [`PLAY_RATE`] states to the part it had advanced, and moves the current state by
    /// the whole states of that sum, keeping the rest for the next call:
    ///
    /// - with [`AtEnd::Stop`], the current state becomes the smaller of current + steps and
    ///   n − 1, and the animation pauses if that is the last state;
    /// - with [`AtEnd::Wrap`], it goes on from state 0 after the last state, so the current
    ///   state becomes (current + steps) mod n, however many steps.
    pub fn advance(&mut self, dt: f64) {
        if !self.playing || !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let n = self.states.len();
        // At most f64::MAX, so that the part kept stays within [0, 1) for any finite dt.
        let advanced = (self.pending + dt * PLAY_RATE).min(f64::MAX);
        let whole = advanced.floor();
        self.pending = advanced - whole;
        match self.at_end {
            AtEnd::Stop => {
                // The cast saturates, far above any number of states.
                let target = (self.current as u128).saturating_add(whole as u128);
                self.current = target.min((n - 1) as u128) as usize;
                if self.current == n - 1 {
                    self.pause();
                }
            }
            AtEnd::Wrap => {
                // f64's `%` is exact, so this is `whole` mod n whatever its size.
                let offset = (whole % n as f64) as usize;
                self.current = (self.current + offset) % n;
            }
        }
    }

    /// Which range the fringe and the colour bar show.
    pub fn range_mode(&self) -> RangeMode {
        self.range_mode
    }

    /// Sets which range the fringe and the colour bar show.
    pub fn set_range_mode(&mut self, mode: RangeMode) {
        self.range_mode = mode;
    }

    /// The range (min, max) of the thinning in % that the fringe shows at the current state:
    /// with [`RangeMode::PerState`], the current state's range, `None` if it cannot be drawn;
    /// with [`RangeMode::Global`], [`global_range`](Self::global_range), at every state.
    pub fn range(&self) -> Option<(f32, f32)> {
        match self.range_mode {
            RangeMode::PerState => self.states[self.current].range,
            RangeMode::Global => self.global_range,
        }
    }

    /// The colour bar of [`range`](Self::range) ([`ColourBar::new`]); `None` without a range.
    pub fn colour_bar(&self) -> Option<ColourBar> {
        self.range().map(ColourBar::new)
    }

    /// The current state's label ([`text::state_label`]): `State 2 of 3`.
    pub fn state_label(&self) -> String {
        text::state_label(self.current, self.states.len())
    }

    /// The current state's time ([`text::time_label`]): `t = 0.001 s`.
    pub fn time_label(&self) -> String {
        text::time_label(self.states[self.current].time)
    }

    /// The camera, once [`fit`](Self::fit) has framed the scene; `None` before.
    pub fn camera(&self) -> Option<Camera> {
        self.camera
    }

    /// Frames the scene in a view of `size` (width, height) pixels: the camera becomes
    /// [`Camera::fit`] of [`bounds`](Self::bounds) along [`FIT_DIRECTION`] with the aspect
    /// width/height, and its distance becomes the zoom's reference. Nothing changes if a side
    /// of `size` is 0, as in a minimised window, or if no state can be drawn: then
    /// `Camera::fit` would panic, on an aspect that is not a number > 0 or on the infinite
    /// bounds of an empty scene (FS-109's review).
    pub fn fit(&mut self, size: (u32, u32)) {
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        let Some((min, max)) = self.bounds else {
            return;
        };
        let camera = Camera::fit(min, max, FIT_DIRECTION, size.0 as f32 / size.1 as f32);
        self.fit_distance = camera.distance;
        self.camera = Some(camera);
    }

    /// Orbits the camera by a mouse drag of (`dx`, `dy`) pixels, x to the right and y down:
    /// [`Camera::orbit`] with `d_yaw = −dx ·` [`ORBIT_RATE`] and `d_pitch = dy ·`
    /// [`ORBIT_RATE`], so that the scene turns with the mouse. Nothing without a camera.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        if let Some(camera) = &mut self.camera {
            camera.orbit(-dx * ORBIT_RATE, dy * ORBIT_RATE);
        }
    }

    /// Pans the camera by a mouse drag of (`dx`, `dy`) pixels in a view of `size` pixels, so
    /// that the scene at the camera's target moves with the mouse: [`Camera::pan`] with
    /// `−dx / height` and `dy / height`. Nothing without a camera, or if a side of `size` is 0.
    pub fn pan(&mut self, dx: f32, dy: f32, size: (u32, u32)) {
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        if let Some(camera) = &mut self.camera {
            let height = size.1 as f32;
            camera.pan(-dx / height, dy / height);
        }
    }

    /// Zooms the camera by `factor` ([`Camera::zoom`]: 2 halves the distance), then keeps the
    /// distance within the last fit's distance divided and multiplied by [`ZOOM_LIMIT`].
    /// Nothing without a camera, or if `factor` is not a finite number > 0.
    pub fn zoom(&mut self, factor: f32) {
        if !(factor.is_finite() && factor > 0.0) {
            return;
        }
        if let Some(camera) = &mut self.camera {
            camera.zoom(factor);
            camera.distance = camera.distance.clamp(
                self.fit_distance / ZOOM_LIMIT,
                self.fit_distance * ZOOM_LIMIT,
            );
        }
    }
}
