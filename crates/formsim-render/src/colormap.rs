//! The fringe's colormap, on the CPU: the colour bar of the app (FS-113) draws with it, and the
//! shader computes the same colours per pixel.

/// The colour of the normalised value `t` in sRGB, each component from 0 to 1.
///
/// Five stops, at t = 0, 0.25, 0.5, 0.75 and 1: blue (0, 0, 1), cyan (0, 1, 1), green
/// (0, 1, 0), yellow (1, 1, 0) and red (1, 0, 0), with the sRGB components interpolated
/// linearly between neighbouring stops; so t = 0.125 gives (0, 0.5, 1). A `t` below 0 gives
/// blue, above 1 red, and NaN blue.
pub fn colormap(t: f32) -> [f32; 3] {
    // NaN is not in [0, 1] either way: it is blue.
    let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
    let ramp = |x: f32| (4.0 * t - x).clamp(0.0, 1.0);
    [ramp(2.0), ramp(0.0) - ramp(3.0), 1.0 - ramp(1.0)]
}

/// The fringe colour of `value` for the range (min, max), as the shader computes it per pixel:
/// [`colormap`] of t = (value − min)/(max − min). With min = max, such as state 0's thinning
/// range (0, 0), t is 0 for a value at or below min and 1 above it, with no division by zero.
/// `range.0 <= range.1`.
pub fn fringe_colour(value: f32, range: (f32, f32)) -> [f32; 3] {
    let (min, max) = range;
    let t = if max > min {
        (value - min) / (max - min)
    } else if value > min {
        1.0
    } else {
        0.0
    };
    colormap(t)
}
