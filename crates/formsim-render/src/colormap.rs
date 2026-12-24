//! The fringe's colormap, on the CPU: the colour bar of the app (FS-113) draws with it, and the
//! shader computes the same colours per pixel.

/// The colour of the normalised value `t` in sRGB, each component from 0 to 1.
///
/// Five stops, at t = 0, 0.25, 0.5, 0.75 and 1: blue (0, 0, 1), cyan (0, 1, 1), green
/// (0, 1, 0), yellow (1, 1, 0) and red (1, 0, 0), with the sRGB components interpolated
/// linearly between neighbouring stops; so t = 0.125 gives (0, 0.5, 1). A `t` below 0 gives
/// blue, above 1 red, and NaN blue.
pub fn colormap(t: f32) -> [f32; 3] {
    todo!("FS-109: the colormap at {t}")
}

/// The fringe colour of `value` for the range (min, max), as the shader computes it per pixel:
/// [`colormap`] of t = (value − min)/(max − min). With min = max, such as state 0's thinning
/// range (0, 0), t is 0 for a value at or below min and 1 above it, with no division by zero.
/// `range.0 <= range.1`.
pub fn fringe_colour(value: f32, range: (f32, f32)) -> [f32; 3] {
    todo!("FS-109: the fringe colour of {value} in {range:?}")
}
