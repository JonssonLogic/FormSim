//! STL import: the format, the cube, units, welding, errors and the report (FS-107,
//! criteria 1 to 6; geometry.md, "STL import" and "Welding").

mod common;

use common::{
    Facet, ascii_stl, binary_stl, bits, cube_facets, facet, fan, first_appearance, to_vec3, tri,
};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{
    Feature, GeomError, LengthUnit, StlImport, TriId, TriMesh, VertexId, WeldReport, read_stl,
};

const MM: LengthUnit = LengthUnit::Millimetre;

fn read(bytes: &[u8]) -> StlImport {
    read_stl(bytes, MM).unwrap_or_else(|error| panic!("a valid file: {error}"))
}

/// The line and the message of the parse error that reading `bytes` must give.
fn parse_error(bytes: &[u8]) -> (usize, String) {
    match read_stl(bytes, MM) {
        Err(GeomError::Parse { line, message }) => (line, message),
        other => panic!("expected a parse error, got {other:?}"),
    }
}

/// The line of the parse error that reading `bytes` must give.
fn parse_error_line(bytes: &[u8]) -> usize {
    parse_error(bytes).0
}

/// `text` with every `from` replaced by the bytes `to`, which need not be UTF-8.
fn with_bytes(text: &str, from: &str, to: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (i, part) in text.split(from).enumerate() {
        if i > 0 {
            bytes.extend_from_slice(to);
        }
        bytes.extend_from_slice(part.as_bytes());
    }
    bytes
}

/// The f32 corners of a triangle.
type Corners = [[f32; 3]; 3];

// Criterion 1: the format by size.

/// The size decides, not the word `solid`: a binary file whose header starts with it reads as
/// binary.
#[test]
#[ignore = "FS-107"]
fn a_binary_file_whose_header_starts_with_solid_reads_as_binary() {
    let import = read(&binary_stl(
        b"solid cube, written as binary",
        &cube_facets(),
    ));
    assert!(import.report.binary, "{:?}", import.report);
    assert_eq!(import.report.triangles_read, 12);
}

/// ASCII files read as ASCII: with any whitespace, CRLF line ends, several solids, names in
/// any encoding or none, a byte-order mark and keywords in any case, they give the mesh of
/// the binary file of the same values.
#[test]
#[ignore = "FS-107"]
fn ascii_files_read_as_ascii() {
    let facets = cube_facets();
    let plain = ascii_stl(&[("cube", &facets)]);
    let crlf_tabs_two_solids = ascii_stl(&[("top part", &facets[..5]), ("", &facets[5..])])
        .replace('\n', "\r\n")
        .replace("  ", "\t");
    // "Stämpel" in Windows-1252, which is not UTF-8.
    let windows_1252_name = with_bytes(&ascii_stl(&[("NAME", &facets)]), "NAME", b"St\xe4mpel");
    let bom_utf8_name = format!("\u{feff}{}", ascii_stl(&[("Stämpel ø20", &facets)]));
    let capitals = plain.to_uppercase().replace("VERTEX", "Vertex");
    let binary = read(&binary_stl(b"cube", &facets));
    for (what, bytes) in [
        ("plain", plain.into_bytes()),
        (
            "CRLF, tabs and two solids",
            crlf_tabs_two_solids.into_bytes(),
        ),
        ("a name in Windows-1252", windows_1252_name),
        (
            "a byte-order mark and a name in UTF-8",
            bom_utf8_name.into_bytes(),
        ),
        ("keywords in capitals", capitals.into_bytes()),
    ] {
        let import = read_stl(&bytes, MM).unwrap_or_else(|error| panic!("{what}: {error}"));
        assert!(!import.report.binary, "{what}");
        assert_eq!(import.report.triangles_read, 12, "{what}");
        assert_eq!(import.mesh, binary.mesh, "{what}");
    }
}

/// A file whose size is not 84 + 50n, for the count n stored in bytes 80 to 83, is parsed as
/// ASCII, and fails as text that is not STL. From 84 bytes on, a file that holds a zero byte,
/// as binary files do, gets a message with the file's size and the size that its count calls
/// for, since it may be a binary file cut short or padded. A text file gets neither, since its
/// bytes 80 to 83 are text.
#[test]
#[ignore = "FS-107"]
fn a_file_whose_size_does_not_match_its_count_is_parsed_as_ascii() {
    let mut one_byte_more = binary_stl(b"solid", &cube_facets());
    one_byte_more.push(b'\n');
    // The count says 13 triangles; the data holds 12.
    let mut miscounted = binary_stl(b"solid", &cube_facets());
    miscounted[80..84].copy_from_slice(&13_u32.to_le_bytes());
    let mut cut_short = binary_stl(b"solid cube\n", &cube_facets());
    cut_short.truncate(677);
    for (bytes, size, expected) in [
        (one_byte_more, 685, 684),
        (miscounted, 684, 734),
        (cut_short, 677, 684),
    ] {
        let (_, message) = parse_error(&bytes);
        for number in [size, expected] {
            assert!(
                message.contains(&number.to_string()),
                "{number} in: {message}"
            );
        }
    }
    // A text file with a typo: its bytes 80 to 83, as a count, would call for some 10¹⁰ bytes.
    let typo = ascii_stl(&[("cube", &cube_facets())]).replacen("vertex", "vertx", 1);
    let bytes = typo.as_bytes();
    let n = u32::from_le_bytes(bytes[80..84].try_into().expect("4 bytes"));
    let (_, message) = parse_error(bytes);
    for number in [bytes.len() as u64, 84 + 50 * u64::from(n)] {
        assert!(
            !message.contains(&number.to_string()),
            "{number} in: {message}"
        );
    }
    parse_error_line(b"solid");
}

/// A token in a parse error's message is cut to its first 40 bytes and escaped, so the
/// message stays short and printable whatever the file holds.
#[test]
#[ignore = "FS-107"]
fn a_parse_error_shows_the_token_cut_and_escaped() {
    // A binary file cut short, whose header holds "solid", a line feed and 69 zero bytes: the
    // zeros are the token where `facet` or `endsolid` belongs, on line 2.
    let mut cut_short = binary_stl(b"solid cube\n", &cube_facets());
    cut_short.truncate(677);
    let (line, zeros) = parse_error(&cut_short);
    assert_eq!(line, 2);
    assert!(
        zeros.contains(&"\\x00".repeat(40)) && !zeros.contains(&"\\x00".repeat(41)),
        "{zeros}"
    );
    // Where a number belongs, a token of 49 bytes that holds a byte of Windows-1252 and a
    // control character.
    let token = [b"St\xe4mpel\x07".as_slice(), &[b'9'; 40]].concat();
    let mut text = b"solid t\n  facet normal 0 0 1\n    outer loop\n      vertex 0 0 ".to_vec();
    text.extend_from_slice(&token);
    let (line, message) = parse_error(&text);
    assert_eq!(line, 4);
    assert!(
        message.contains(&token[..40].escape_ascii().to_string()),
        "{message}"
    );
    assert!(
        !message.contains(&token[..41].escape_ascii().to_string()),
        "{message}"
    );
    for message in [zeros, message] {
        assert!(!message.chars().any(char::is_control), "{message:?}");
    }
}

/// No file makes the reader panic, and a parse error's line lies between 1 and the number of
/// line feeds plus 1: every prefix of a binary cube and of an ASCII cube with LF and with CRLF
/// line ends, and 2 000 copies of these files with one to three bytes changed at random
/// (SplitMix64 seed 1).
#[test]
#[ignore = "FS-107"]
fn no_file_makes_the_reader_panic() {
    let facets = cube_facets();
    let ascii = ascii_stl(&[("cube", &facets)]);
    let files = [
        binary_stl(b"solid cube\n", &facets),
        ascii.clone().into_bytes(),
        ascii.replace('\n', "\r\n").into_bytes(),
    ];
    let check = |bytes: &[u8], what: &str| {
        if let Err(GeomError::Parse { line, .. }) = read_stl(bytes, MM) {
            let line_feeds = bytes.iter().filter(|&&b| b == b'\n').count();
            assert!(
                (1..=line_feeds + 1).contains(&line),
                "{what}: line {line} of {line_feeds} line feeds"
            );
        }
    };
    for (f, file) in files.iter().enumerate() {
        for end in 0..=file.len() {
            check(&file[..end], &format!("file {f}, the first {end} bytes"));
        }
    }
    let mut rng = SplitMix64::new(1);
    let mut below = |n: usize| usize::try_from(rng.next_u64() % n as u64).expect("below n");
    for copy in 0..2_000 {
        let mut bytes = files[below(files.len())].clone();
        for _ in 0..1 + below(3) {
            let at = below(bytes.len());
            bytes[at] = u8::try_from(below(256)).expect("a byte");
        }
        check(&bytes, &format!("copy {copy}"));
    }
}

/// Text that is not STL gives a parse error on its line, counted from 1 by the line feeds; a
/// file that ends too early fails on the line after its last line feed.
#[test]
#[ignore = "FS-107"]
fn text_that_is_not_stl_gives_a_parse_error_with_its_line() {
    let start = "solid t\n  facet normal 0 0 1\n    outer loop\n      vertex 0 0 0\n";
    assert_eq!(parse_error_line(start.as_bytes()), 5, "the end of the file");
    let misspelt = format!(
        "{start}      vertex 1 0 0\n      vertx 0 1 0\n    endloop\n  endfacet\nendsolid t\n"
    );
    assert_eq!(parse_error_line(misspelt.as_bytes()), 6);
    assert_eq!(
        parse_error_line(misspelt.replace('\n', "\r\n").as_bytes()),
        6,
        "CRLF line ends count once"
    );
    let not_a_number = "solid t\n  facet normal 0 0 1\n    outer loop\n      vertex 0 0 zero\n";
    assert_eq!(parse_error_line(not_a_number.as_bytes()), 4);
    let four_corners =
        format!("{start}      vertex 1 0 0\n      vertex 0 1 0\n      vertex 1 1 0\n    endloop\n");
    assert_eq!(parse_error_line(four_corners.as_bytes()), 7);
    let after_the_last_solid = "solid t\nendsolid t\n\nfacet normal 0 0 1\n";
    assert_eq!(parse_error_line(after_the_last_solid.as_bytes()), 4);
    assert_eq!(parse_error_line(b"hello\n"), 1);
    assert_eq!(parse_error_line(b""), 1);
}

// Criterion 2: a cube.

/// A cube as binary and as ASCII: the same mesh of 8 vertices numbered by first appearance
/// and 12 triangles, closed, with vertex normals along the diagonals.
#[test]
#[ignore = "FS-107"]
fn a_cube_reads_the_same_from_binary_and_ascii() {
    let facets = cube_facets();
    let binary = read(&binary_stl(b"cube", &facets));
    let ascii = read(ascii_stl(&[("cube", &facets)]).as_bytes());
    assert_eq!(binary.mesh, ascii.mesh, "the same mesh from both formats");
    assert_eq!(
        ImportCounts::of(&binary),
        ImportCounts::of(&ascii),
        "the same report from both formats"
    );
    let expected: Vec<Vec3> = first_appearance(&facets).into_iter().map(to_vec3).collect();
    assert_eq!(expected.len(), 8);
    for import in [&binary, &ascii] {
        let mesh = &import.mesh;
        assert_eq!(
            ImportCounts::of(import),
            ImportCounts {
                triangles_read: 12,
                degenerate_removed: 0,
                triangles: 12,
                vertices: 8,
                boundary_edges: 0,
                flipped_facet_normals: 0,
                sharp_edges: 0,
            }
        );
        assert_eq!(mesh.boundary_edges(), 0);
        assert_eq!(
            mesh.vertices(),
            expected.as_slice(),
            "vertices in order of first appearance"
        );
        assert_eq!(mesh.triangles().len(), 12);
        for (t, facet) in facets.iter().enumerate() {
            let id = TriId::new(u32::try_from(t).expect("a small mesh"));
            for (k, &corner) in facet.corners.iter().enumerate() {
                let vertex = mesh.vertices()[mesh.triangles()[t][k].index()];
                assert_eq!(vertex, to_vec3(corner), "triangle {t}, corner {k}");
                let normal = mesh.feature_normal(id, Feature::Vertex(k as u8));
                for i in 0..3 {
                    common::assert_close(
                        normal[i],
                        vertex[i] / 3.0_f64.sqrt(),
                        1e-15,
                        0.0,
                        &format!("normal of vertex {vertex:?}, component {i}"),
                    );
                }
            }
        }
    }
}

/// The counts of a report: all of it apart from the format.
#[derive(Debug, PartialEq, Eq)]
struct ImportCounts {
    triangles_read: usize,
    degenerate_removed: usize,
    triangles: usize,
    vertices: usize,
    boundary_edges: usize,
    flipped_facet_normals: usize,
    sharp_edges: usize,
}

impl ImportCounts {
    fn of(import: &StlImport) -> ImportCounts {
        let r = &import.report;
        ImportCounts {
            triangles_read: r.triangles_read,
            degenerate_removed: r.degenerate_removed,
            triangles: r.triangles,
            vertices: r.vertices,
            boundary_edges: r.boundary_edges,
            flipped_facet_normals: r.flipped_facet_normals,
            sharp_edges: r.sharp_edges,
        }
    }
}

// Criterion 3: units.

/// The unit scales the welded f32 coordinates: (x as f64)·1, ·1000 and ·25.4, bit for bit.
/// The unit has no default: `LengthUnit`'s doc test fails to compile `LengthUnit::default()`.
#[test]
#[ignore = "FS-107"]
fn units_scale_the_f32_coordinates_bit_for_bit() {
    // Values that are not exact in binary, so that scaling in f32, or through text, rounds
    // differently.
    let (a, b, c, d) = (
        [0.1_f32, 0.2, 0.3],
        [1.7_f32, 0.2, 0.3],
        [0.1_f32, 2.9, 0.3],
        [1.7_f32, 2.9, 0.3],
    );
    let facets = [facet([a, b, c]), facet([b, d, c])];
    let bytes = binary_stl(b"units", &facets);
    for (unit, factor) in [
        (LengthUnit::Millimetre, 1.0),
        (LengthUnit::Metre, 1000.0),
        (LengthUnit::Inch, 25.4),
    ] {
        assert_eq!(unit.to_mm(), factor, "{unit:?}");
        let import = read_stl(&bytes, unit).expect("a valid file");
        let expected: Vec<[u64; 3]> = first_appearance(&facets)
            .into_iter()
            .map(|corner| corner.map(|x| (f64::from(x) * factor).to_bits()))
            .collect();
        let actual: Vec<[u64; 3]> = import.mesh.vertices().iter().map(|&v| bits(v)).collect();
        assert_eq!(actual, expected, "{unit:?}");
    }
}

/// A scale that is not positive and finite panics: 0 would remove every triangle, and a
/// negative scale would mirror the tool.
#[test]
fn a_scale_that_is_not_positive_and_finite_panics() {
    let corners = [[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]];
    for scale in [0.0, -0.0, -25.4, f64::INFINITY, f64::NAN] {
        let panic = std::panic::catch_unwind(|| TriMesh::from_f32_corners(&corners, scale))
            .expect_err("a scale that is not positive and finite");
        let message = panic.downcast_ref::<String>().map_or("", String::as_str);
        assert!(
            message.starts_with("the scale to mm must be positive and finite"),
            "{scale}: {message}"
        );
    }
}

// Criterion 4: welding.

/// −0.0 and +0.0 weld; corners one f32 bit apart do not; degenerate triangles are removed and
/// counted, and the rest keep their file order; their vertices are numbered by first
/// appearance.
#[test]
#[ignore = "FS-107"]
fn welding_is_exact_on_the_f32_values_and_removes_degenerate_triangles() {
    let next_after_10 = f32::from_bits(10.0_f32.to_bits() + 1);
    let corners: [Corners; 6] = [
        // −0.0 first, so that keeping the first bits read would keep it.
        [[-0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [[0.0, -0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]],
        // Two corners weld into one vertex.
        [[5.0, 5.0, 0.0], [6.0, 5.0, 0.0], [5.0, 5.0, 0.0]],
        // Three distinct corners on a line: zero area.
        [[5.0, 6.0, 0.0], [6.0, 6.0, 0.0], [7.0, 6.0, 0.0]],
        [[10.0, 0.0, 0.0], [11.0, 0.0, 0.0], [10.0, 1.0, 0.0]],
        // Its first corner is one bit above the previous triangle's first corner.
        [[next_after_10, 0.0, 0.0], [10.0, 1.0, 0.0], [9.0, 0.0, 0.0]],
    ];
    let facets: Vec<Facet> = corners.iter().map(|&c| facet(c)).collect();
    let import = read(&binary_stl(b"", &facets));
    assert_eq!(
        (
            import.report.triangles_read,
            import.report.degenerate_removed,
            import.report.triangles,
            import.report.vertices
        ),
        (6, 2, 4, 9),
        "{:?}",
        import.report
    );
    let expected = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [-1.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [11.0, 0.0, 0.0],
        [10.0, 1.0, 0.0],
        [f64::from(next_after_10), 0.0, 0.0],
        [9.0, 0.0, 0.0],
    ]
    .map(|[x, y, z]| bits(Vec3::new(x, y, z)));
    let actual: Vec<[u64; 3]> = import.mesh.vertices().iter().map(|&v| bits(v)).collect();
    assert_eq!(actual, expected, "the welded vertices, +0.0 bit for bit");
    assert_eq!(
        import.mesh.triangles(),
        [tri(0, 1, 2), tri(0, 2, 3), tri(4, 5, 6), tri(7, 6, 8)],
        "the remaining triangles in file order"
    );
    let (welded, report) = TriMesh::from_f32_corners(&corners, 1.0).expect("valid corners");
    assert_eq!(
        report,
        WeldReport {
            triangles_read: 6,
            degenerate_removed: 2,
        }
    );
    assert_eq!(welded, import.mesh);
}

/// Zero area is decided on the f32 values before the unit is applied, so the unit does not
/// decide which triangles remain: the corners (1, 2, 0), (2, 3, 0) and (3, 4, 0) lie on a
/// line, although their cross product after scaling to mm from inch is not zero.
#[test]
#[ignore = "FS-107"]
fn the_unit_does_not_decide_which_triangles_are_removed() {
    let on_a_line = [[1.0, 2.0, 0.0], [2.0, 3.0, 0.0], [3.0, 4.0, 0.0]];
    let in_mm = on_a_line.map(|corner| to_vec3(corner) * 25.4);
    assert_ne!(
        (in_mm[1] - in_mm[0]).cross(&(in_mm[2] - in_mm[0])),
        Vec3::zeros(),
        "the test needs a cross product that scaling makes non-zero"
    );
    let facets = [
        facet([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]),
        facet(on_a_line),
    ];
    let bytes = binary_stl(b"", &facets);
    for unit in [LengthUnit::Millimetre, LengthUnit::Metre, LengthUnit::Inch] {
        let report = read_stl(&bytes, unit).expect("a valid file").report;
        assert_eq!(
            (report.degenerate_removed, report.triangles),
            (1, 1),
            "{unit:?}"
        );
    }
}

// Criterion 5: errors.

/// A NaN or infinite coordinate names its triangle in file order, counting the degenerate
/// triangles before it, in binary and in ASCII files.
#[test]
#[ignore = "FS-107"]
fn a_coordinate_that_is_not_finite_names_its_triangle_in_file_order() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let facets = [
            facet([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]),
            facet([[2.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]]),
            facet([[5.0, 0.0, 0.0], [6.0, bad, 0.0], [5.0, 1.0, 0.0]]),
            facet([[bad, 0.0, 0.0], [8.0, 0.0, 0.0], [7.0, 1.0, 0.0]]),
        ];
        for bytes in [
            binary_stl(b"", &facets),
            ascii_stl(&[("t", &facets)]).into_bytes(),
        ] {
            assert_eq!(
                read_stl(&bytes, MM),
                Err(GeomError::NotFinite { triangle: 2 }),
                "{bad}"
            );
        }
    }
}

/// An edge of three triangles is non-manifold. Two of them also run along it the same way, and
/// the mesh has a second, separate pair of triangles that run along their shared edge (5, 6)
/// the same way: that edge is inconsistent, but the non-manifold error comes first and lists
/// only the edge (0, 1).
#[test]
#[ignore = "FS-107"]
fn an_edge_of_three_triangles_is_non_manifold() {
    let (o, x) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (b0, b1) = ([5.0, 0.0, 0.0], [6.0, 0.0, 0.0]);
    let facets = [
        facet([o, x, [0.0, 1.0, 0.0]]),
        facet([x, o, [0.0, -1.0, 0.0]]),
        facet([o, x, [0.0, 0.0, 1.0]]),
        facet([b0, b1, [5.0, 1.0, 0.0]]),
        facet([b0, b1, [5.0, -1.0, 0.0]]),
    ];
    assert_eq!(
        read_stl(&binary_stl(b"", &facets), MM),
        Err(GeomError::NonManifoldEdges {
            edges: vec![(VertexId::new(0), VertexId::new(1))],
        })
    );
}

/// Two triangles that run along an edge the same way are inconsistent. Every such edge is
/// listed, as (lower, higher) in ascending order: here the edge found first, from triangles 1
/// and 2, is (3, 4), and the one found second is (0, 1).
#[test]
#[ignore = "FS-107"]
fn triangles_running_the_same_way_along_an_edge_are_inconsistent() {
    let (a0, a1) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (b0, b1) = ([5.0, 0.0, 0.0], [6.0, 0.0, 0.0]);
    let facets = [
        facet([a0, a1, [0.0, 1.0, 0.0]]),
        facet([b0, b1, [5.0, 1.0, 0.0]]),
        facet([b0, b1, [5.0, -1.0, 0.0]]),
        facet([a0, a1, [0.0, -1.0, 0.0]]),
    ];
    let edge = |a, b| (VertexId::new(a), VertexId::new(b));
    assert_eq!(
        read_stl(&binary_stl(b"", &facets), MM),
        Err(GeomError::InconsistentEdges {
            edges: vec![edge(0, 1), edge(3, 4)],
        })
    );
}

/// No triangle left: none in the file, or only degenerate ones.
#[test]
#[ignore = "FS-107"]
fn a_file_with_no_triangles_left_is_empty() {
    let degenerate = [
        facet([[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]),
        facet([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]),
    ];
    for bytes in [
        binary_stl(b"", &[]),
        binary_stl(b"", &degenerate),
        b"solid empty\nendsolid empty\n".to_vec(),
        ascii_stl(&[("degenerate", &degenerate)]).into_bytes(),
    ] {
        assert_eq!(read_stl(&bytes, MM), Err(GeomError::Empty));
    }
}

/// `TriMesh::new` names the first triangle that fails, with the first check it fails: the
/// index, then the coordinates, then the area.
#[test]
#[ignore = "FS-107"]
fn tri_mesh_new_names_the_triangle_that_fails() {
    let vertices = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(f64::NAN, 0.0, 0.0),
    ];
    let new = |triangles: Vec<[VertexId; 3]>| TriMesh::new(vertices.clone(), triangles);
    assert_eq!(new(vec![]), Err(GeomError::Empty));
    assert_eq!(
        new(vec![tri(0, 1, 2), tri(0, 2, 5)]),
        Err(GeomError::IndexOutOfRange { triangle: 1 })
    );
    assert_eq!(
        new(vec![tri(0, 1, 2), tri(1, 4, 2)]),
        Err(GeomError::NotFinite { triangle: 1 })
    );
    assert_eq!(
        new(vec![tri(0, 1, 2), tri(0, 1, 3)]),
        Err(GeomError::ZeroArea { triangle: 1 }),
        "three vertices on a line"
    );
    assert_eq!(
        new(vec![tri(0, 1, 2), tri(2, 2, 1)]),
        Err(GeomError::ZeroArea { triangle: 1 }),
        "a repeated vertex"
    );
    assert_eq!(
        new(vec![tri(0, 1, 3), tri(0, 2, 9)]),
        Err(GeomError::ZeroArea { triangle: 0 }),
        "the first triangle that fails"
    );
    assert_eq!(
        new(vec![tri(0, 4, 9)]),
        Err(GeomError::IndexOutOfRange { triangle: 0 }),
        "the index before the coordinates"
    );
}

/// Vertices that no triangle uses are kept, but they are not checked and do not count in L;
/// a finite one leaves the mesh equal to itself, since its normal is not NaN.
#[test]
#[ignore = "FS-107"]
fn unused_vertices_are_kept_and_ignored() {
    let mut vertices = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(3.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(f64::NAN, 1e9, 0.0),
    ];
    let mesh =
        TriMesh::new(vertices.clone(), vec![tri(0, 1, 2)]).expect("the unused vertex is ignored");
    assert_eq!(mesh.vertices().len(), 4);
    assert_eq!(mesh.vertices()[3].y, 1e9);
    assert_eq!(mesh.bbox_diagonal(), 5.0);
    vertices[3] = Vec3::new(7.0, 7.0, 7.0);
    let finite = TriMesh::new(vertices, vec![tri(0, 1, 2)]).expect("a valid mesh");
    assert_eq!(finite, finite.clone(), "the mesh equals itself");
}

/// L is the diagonal of the bounding box of the vertices: for the fan moved by (10, 20, 30),
/// whose box runs from (9, 19, 30) to (12, 21, 31), √14; not the fan's diameter √11, nor the
/// diagonal of a box that includes the origin.
#[test]
#[ignore = "FS-107"]
fn l_is_the_diagonal_of_the_bounding_box() {
    let (vertices, triangles) = fan();
    let moved = vertices
        .iter()
        .map(|v| v + Vec3::new(10.0, 20.0, 30.0))
        .collect();
    let mesh = TriMesh::new(moved, triangles).expect("a valid mesh");
    common::assert_close(mesh.bbox_diagonal(), 14.0_f64.sqrt(), 1e-15, 0.0, "L");
}

// Criterion 6: the report.

/// An open square of two triangles has 4 boundary edges.
#[test]
#[ignore = "FS-107"]
fn an_open_square_has_four_boundary_edges() {
    let square = [
        facet([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]]),
        facet([[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]),
    ];
    let import = read(&binary_stl(b"", &square));
    assert_eq!(import.report.boundary_edges, 4);
    assert_eq!(import.mesh.boundary_edges(), 4);
    assert_eq!((import.report.triangles, import.report.vertices), (2, 4));
}

/// Facets whose stored normal points against the right-hand-rule normal count as flipped; a
/// stored normal of zero, NaN or infinity does not count, nor does one of another length that
/// agrees.
#[test]
#[ignore = "FS-107"]
fn facets_whose_stored_normal_points_the_other_way_count_as_flipped() {
    let up = |dx: f32| [[dx, 0.0, 0.0], [dx + 1.0, 0.0, 0.0], [dx, 1.0, 0.0]];
    let down = |dx: f32| [[dx, 0.0, 0.0], [dx, 1.0, 0.0], [dx + 1.0, 0.0, 0.0]];
    let facets = [
        Facet {
            normal: [0.0, 0.0, 1.0],
            corners: up(0.0),
        },
        Facet {
            normal: [0.0, 0.0, 1.0],
            corners: down(2.0),
        },
        Facet {
            normal: [0.0, 0.0, -1.0],
            corners: up(4.0),
        },
        Facet {
            normal: [0.0, 0.0, 0.0],
            corners: up(6.0),
        },
        Facet {
            normal: [f32::NAN, 0.0, 0.0],
            corners: down(8.0),
        },
        Facet {
            normal: [0.0, 0.0, -0.25],
            corners: down(10.0),
        },
        // Its dot product with the right-hand-rule normal is −∞, but the normal is not finite.
        Facet {
            normal: [0.0, 0.0, f32::NEG_INFINITY],
            corners: up(12.0),
        },
    ];
    for bytes in [
        binary_stl(b"", &facets),
        ascii_stl(&[("normals", &facets)]).into_bytes(),
    ] {
        assert_eq!(read(&bytes).report.flipped_facet_normals, 2);
    }
}

/// An edge whose two face normals are 121° apart is sharp; one at 119° is not.
#[test]
#[ignore = "FS-107"]
fn an_edge_whose_face_normals_are_more_than_120_degrees_apart_is_sharp() {
    for (degrees, sharp) in [(121.0_f64, 1), (119.0, 0)] {
        let phi = degrees.to_radians();
        // The second triangle turns about the x axis: its normal is (0, sin φ, cos φ), the
        // first one's (0, 0, 1).
        let w = [0.0, -phi.cos() as f32, phi.sin() as f32];
        let facets = [
            facet([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]),
            facet([[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], w]),
        ];
        let import = read(&binary_stl(b"", &facets));
        assert_eq!(import.report.sharp_edges, sharp, "{degrees}°");
        assert_eq!(import.mesh.sharp_edges(), sharp, "{degrees}°");
        assert_eq!(import.mesh.boundary_edges(), 4, "{degrees}°");
    }
}
