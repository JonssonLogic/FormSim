//! The errors of `formsim-mesh`.

use std::fmt;

/// Why a blank cannot be meshed. Each message names the cause and the fix.
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum MeshError {
    /// A size that is zero, negative or not finite.
    #[error(
        "the {size} is {value} mm, but it must be a finite number greater than 0; correct the \
         {size}"
    )]
    InvalidSize {
        /// Which size.
        size: Size,
        /// The size as given, in mm.
        value: f64,
    },

    /// The mesh would have more nodes than u32 IDs can number: more than 2³².
    #[error(
        "the mesh would have {nodes} nodes, more than the 4294967296 that FormSim can number; \
         use a larger element size"
    )]
    TooManyNodes {
        /// The node count, computed in f64 and converted with `as u64`, which saturates: exact
        /// below 2⁵³, and u64::MAX for a count that is infinite or larger.
        nodes: u64,
    },

    /// The mesh's node and element arrays need more memory than the system can give: the
    /// reservation of one of them was refused (FS-264). Reported, not prevented by a fixed
    /// limit or estimated in advance (the owner's decision of 2026-12-24).
    #[error(
        "the mesh would have {nodes} nodes and need {} GB for them and their elements, more \
         memory than this computer can give; use a larger element size",
        gigabytes(*bytes)
    )]
    OutOfMemory {
        /// The mesh's node count.
        nodes: u64,
        /// The bytes that the node and element arrays need together, computed in u64 with
        /// saturating arithmetic: u64::MAX for a count that would overflow it.
        bytes: u64,
    },
}

/// `bytes` in GB (10⁹ bytes) to 3 significant figures, rounded by the formatter, as the
/// messages give memory: "100", "2.50", "0.0120", and "18400000000" for u64::MAX bytes.
pub fn gigabytes(bytes: u64) -> String {
    // `as f64` rounds above 2⁵³ bytes, far below the third significant figure.
    let scientific = format!("{:.2e}", bytes as f64 / 1e9);
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("the formatter writes an exponent");
    let exponent: i32 = exponent.parse().expect("the exponent is an integer");
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    match usize::try_from(exponent) {
        // Three digits or more before the point: the digits, then zeros.
        Ok(point) if point >= 2 => format!("{digits}{}", "0".repeat(point - 2)),
        // One or two digits before the point.
        Ok(point) => format!("{}.{}", &digits[..=point], &digits[point + 1..]),
        // Below 1: zeros after the point, then the digits.
        Err(_) => format!(
            "0.{}{digits}",
            "0".repeat(exponent.unsigned_abs() as usize - 1)
        ),
    }
}

/// The size that [`MeshError::InvalidSize`] names. An enum, not a string, so that the
/// facade's mapping to message IDs does not depend on spelling (FS-111).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The rectangle's width W.
    Width,
    /// The rectangle's height H.
    Height,
    /// The circle's radius R.
    Radius,
    /// The target element size h.
    ElementSize,
}

impl fmt::Display for Size {
    /// The size's name in a message: "width", "height", "radius" or "element size".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Size::Width => "width",
            Size::Height => "height",
            Size::Radius => "radius",
            Size::ElementSize => "element size",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_size_names_the_size_its_value_and_the_fix() {
        let error = MeshError::InvalidSize {
            size: Size::ElementSize,
            value: -2.5,
        };
        assert_eq!(
            error.to_string(),
            "the element size is -2.5 mm, but it must be a finite number greater than 0; \
             correct the element size"
        );
        let nan = MeshError::InvalidSize {
            size: Size::Radius,
            value: f64::NAN,
        };
        assert_eq!(
            nan.to_string(),
            "the radius is NaN mm, but it must be a finite number greater than 0; correct the \
             radius"
        );
    }

    #[test]
    fn sizes_have_their_names() {
        let names = [Size::Width, Size::Height, Size::Radius, Size::ElementSize]
            .map(|size| size.to_string());
        assert_eq!(names, ["width", "height", "radius", "element size"]);
    }

    #[test]
    fn too_many_nodes_gives_the_count_and_the_fix() {
        let error = MeshError::TooManyNodes {
            nodes: 4_223_046_589_201,
        };
        assert_eq!(
            error.to_string(),
            "the mesh would have 4223046589201 nodes, more than the 4294967296 that FormSim can \
             number; use a larger element size"
        );
    }

    #[test]
    fn out_of_memory_gives_the_count_the_memory_and_the_fix() {
        // h = 0.01 mm on a 500 mm square: 50001² nodes of 24 bytes and 50000² elements of
        // 16 bytes, about 100 GB (FS-264).
        let error = MeshError::OutOfMemory {
            nodes: 2_500_100_001,
            bytes: 100_002_400_024,
        };
        assert_eq!(
            error.to_string(),
            "the mesh would have 2500100001 nodes and need 100 GB for them and their elements, \
             more memory than this computer can give; use a larger element size"
        );
    }

    #[test]
    fn gigabytes_have_three_significant_figures() {
        let cases = [
            (100_000_000_000, "100"),
            (100_499_999_999, "100"),
            (2_500_000_000, "2.50"),
            (12_340_000_000, "12.3"),
            (12_000_000, "0.0120"),
            (1_234_567_890_123, "1230"),
            (u64::MAX, "18400000000"),
            (0, "0.00"),
        ];
        for (bytes, text) in cases {
            assert_eq!(gigabytes(bytes), text, "{bytes} bytes");
        }
    }
}
