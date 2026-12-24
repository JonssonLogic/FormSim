//! The orbit camera: where it looks from, and where a point appears in an image.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

/// The vertical field of view that [`Camera::fit`] sets: 45°, in radians.
pub const FIT_FOV_Y: f32 = FRAC_PI_4;

/// An orbit camera about a target point, with Z up.
///
/// The eye is at `target + distance · b`, where b = (cos pitch cos yaw, cos pitch sin yaw,
/// sin pitch) points from the target toward the eye: `yaw` is the azimuth about +Z measured
/// from +X, and `pitch` the elevation above the XY plane. The camera looks along −b. Its axes
/// on the screen are
///
/// - right: r = (−sin yaw, cos yaw, 0);
/// - up: u = b × r = (−sin pitch cos yaw, −sin pitch sin yaw, cos pitch).
///
/// They are defined at every pitch, also at ±90° (looking straight down or up), where a
/// camera built from a fixed up vector would fail. At yaw = −90° and pitch = 90°, the camera
/// looks down −Z with +X to the right and +Y up.
///
/// The projection is a perspective with the vertical field of view `fov_y`, the near plane at
/// `distance / 100` and the far plane at `distance · 100`, onto wgpu's clip space (depth 0
/// at the near plane and 1 at the far plane).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The point the camera looks at and orbits about, in mm.
    pub target: [f32; 3],
    /// The distance from the target to the eye, in mm; > 0.
    pub distance: f32,
    /// The azimuth of the eye about +Z, from +X, in radians.
    pub yaw: f32,
    /// The elevation of the eye above the XY plane, in radians, within [−π/2, π/2].
    pub pitch: f32,
    /// The vertical field of view, in radians, within (0, π).
    pub fov_y: f32,
}

impl Camera {
    /// Frames the axis-aligned box from `min` to `max`, seen along `direction` (from the eye
    /// toward the box), in a viewport whose aspect ratio is `aspect` (width/height):
    ///
    /// - `target` is the box's centre, (min + max)/2, so the centre appears at the image's
    ///   centre;
    /// - `fov_y` is [`FIT_FOV_Y`];
    /// - `yaw` and `pitch` make b = −direction/|direction|: pitch = asin(b_z) and
    ///   yaw = atan2(b_y, b_x), except that a direction along ±Z (b_x = b_y = 0) gives
    ///   yaw = −π/2, so that +X points right on the screen;
    /// - `distance` = ρ / sin(α), so that the box's bounding sphere, of radius
    ///   ρ = |max − min|/2, touches the narrower side of the view: α is the smaller of the half
    ///   angles fov_y/2 and atan(aspect · tan(fov_y/2)). A box of size 0 (a point) is framed
    ///   as a sphere of radius 1 mm.
    ///
    /// The whole box then lies inside the image, for any direction and aspect ratio.
    ///
    /// # Panics
    ///
    /// If a component of `min`, `max` or `direction` is not finite, if `direction` is zero,
    /// or if `aspect` is not a finite number > 0. The message says which: "finite",
    /// "direction" or "aspect".
    pub fn fit(min: [f32; 3], max: [f32; 3], direction: [f32; 3], aspect: f32) -> Camera {
        assert!(
            min.iter()
                .chain(&max)
                .chain(&direction)
                .all(|c| c.is_finite()),
            "Camera::fit: every component of min {min:?}, max {max:?} and direction \
             {direction:?} must be finite"
        );
        assert!(
            aspect.is_finite() && aspect > 0.0,
            "Camera::fit: the aspect ratio must be a finite number > 0, not {aspect}"
        );
        // The geometry is computed in f64 and rounded once: the doc comment's formulas.
        let d = direction.map(f64::from);
        let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        assert!(
            length > 0.0,
            "Camera::fit: the direction {direction:?} must not be zero"
        );
        let b = d.map(|c| -c / length);
        let pitch = b[2].clamp(-1.0, 1.0).asin();
        let yaw = if b[0] == 0.0 && b[1] == 0.0 {
            -std::f64::consts::FRAC_PI_2
        } else {
            b[1].atan2(b[0])
        };
        let side = |k: usize| f64::from(max[k]) - f64::from(min[k]);
        let radius = (side(0).powi(2) + side(1).powi(2) + side(2).powi(2)).sqrt() / 2.0;
        let radius = if radius > 0.0 { radius } else { 1.0 };
        let half_y = f64::from(FIT_FOV_Y) / 2.0;
        let half_x = (f64::from(aspect) * half_y.tan()).atan();
        let distance = radius / half_y.min(half_x).sin();
        Camera {
            target: std::array::from_fn(|k| ((f64::from(min[k]) + f64::from(max[k])) / 2.0) as f32),
            distance: distance as f32,
            yaw: yaw as f32,
            pitch: pitch as f32,
            fov_y: FIT_FOV_Y,
        }
    }

    /// The camera's axes: b (from the target toward the eye), r (right) and u (up).
    pub(crate) fn axes(&self) -> ([f32; 3], [f32; 3], [f32; 3]) {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        let b = [cos_pitch * cos_yaw, cos_pitch * sin_yaw, sin_pitch];
        let r = [-sin_yaw, cos_yaw, 0.0];
        let u = [-sin_pitch * cos_yaw, -sin_pitch * sin_yaw, cos_pitch];
        (b, r, u)
    }

    /// Orbits the eye about the target: `yaw += d_yaw` (not wrapped) and
    /// `pitch = clamp(pitch + d_pitch, −π/2, π/2)`. Angles in radians. A delta that is not
    /// finite leaves the camera unchanged.
    pub fn orbit(&mut self, d_yaw: f32, d_pitch: f32) {
        if !(d_yaw.is_finite() && d_pitch.is_finite()) {
            return;
        }
        self.yaw += d_yaw;
        self.pitch = (self.pitch + d_pitch).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    /// Moves the target, and with it the eye, in the view plane: by dx·H along the camera's
    /// right and dy·H along its up, where H = 2·distance·tan(fov_y/2) is the height of the
    /// view at the target. So pan(0.25, 0.0) moves the scene a quarter of the image's height
    /// to the left on the screen. A delta that is not finite leaves the camera unchanged.
    pub fn pan(&mut self, dx: f32, dy: f32) {
        if !(dx.is_finite() && dy.is_finite()) {
            return;
        }
        let (_, r, u) = self.axes();
        let height = 2.0 * self.distance * (self.fov_y / 2.0).tan();
        for k in 0..3 {
            self.target[k] += (dx * r[k] + dy * u[k]) * height;
        }
    }

    /// Divides the distance by `factor`: a factor of 2 halves it, so the scene appears about
    /// twice as large. A factor that is not a finite number > 0 leaves the camera unchanged.
    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.distance /= factor;
        }
    }

    /// Where `point` appears in an image of `size` (width, height) pixels: x to the right and
    /// y down from the image's top-left corner, in pixels, so that the centre of pixel (i, j)
    /// is at (i + 0.5, j + 0.5). The same transformation as the renderer's, computed in f32.
    /// `None` for a point that is not between the near and the far plane, such as a point
    /// behind the eye.
    pub fn project(&self, point: [f32; 3], size: (u32, u32)) -> Option<[f32; 2]> {
        let m = self.view_projection(size.0 as f32 / size.1 as f32);
        let clip: [f32; 4] = std::array::from_fn(|row| {
            (0..3).map(|c| m[c][row] * point[c]).sum::<f32>() + m[3][row]
        });
        let w = clip[3];
        if w.is_nan() || w <= 0.0 {
            return None;
        }
        let z = clip[2] / w;
        if !(0.0..=1.0).contains(&z) {
            return None;
        }
        let (x, y) = (clip[0] / w, clip[1] / w);
        Some([
            (x * 0.5 + 0.5) * size.0 as f32,
            (0.5 - y * 0.5) * size.1 as f32,
        ])
    }

    /// The scaffold's suggestion for the one transformation that [`project`](Self::project)
    /// and the renderer's uniforms share: the view-projection matrix for a viewport of the
    /// given aspect ratio (width/height), column-major as WGSL's `mat4x4<f32>`:
    /// `m[column][row]`. It is P·V, where
    ///
    /// - V has the rows (r, −r·eye), (u, −u·eye), (b, −b·eye) and (0, 0, 0, 1), with the
    ///   camera's axes and the eye of [`Camera`];
    /// - P has the rows (f/aspect, 0, 0, 0), (0, f, 0, 0), (0, 0, far/(near − far),
    ///   near·far/(near − far)) and (0, 0, −1, 0), with f = 1/tan(fov_y/2), near =
    ///   distance/100 and far = distance·100: right-handed, depth 0 at the near plane and 1 at
    ///   the far plane.
    pub(crate) fn view_projection(&self, aspect: f32) -> [[f32; 4]; 4] {
        let (b, r, u) = self.axes();
        let eye: [f32; 3] = std::array::from_fn(|k| self.target[k] + self.distance * b[k]);
        let dot = |a: [f32; 3], c: [f32; 3]| a[0] * c[0] + a[1] * c[1] + a[2] * c[2];
        // V's rows, then P's.
        let view = [
            [r[0], r[1], r[2], -dot(r, eye)],
            [u[0], u[1], u[2], -dot(u, eye)],
            [b[0], b[1], b[2], -dot(b, eye)],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let f = 1.0 / (self.fov_y / 2.0).tan();
        let (near, far) = (self.distance / 100.0, self.distance * 100.0);
        let projection = [
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, far / (near - far), near * far / (near - far)],
            [0.0, 0.0, -1.0, 0.0],
        ];
        // Column-major: m[column][row] of P·V.
        std::array::from_fn(|column| {
            std::array::from_fn(|row| (0..4).map(|k| projection[row][k] * view[k][column]).sum())
        })
    }
}
