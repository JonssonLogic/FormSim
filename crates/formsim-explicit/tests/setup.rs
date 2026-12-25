//! Tests of the setup's validation: each rule of `SetupError`, found before the first step
//! and before anything is written.

mod common;

use common::{elastic_material, go_on, plate, rectangle, results_path, run_to_file, setup};
use formsim_core::id::{ElemId, NodeId};
use formsim_core::math::Vec3;
use formsim_explicit::{
    Clamp, ExplicitError, Fixed, FormingSetup, Motion, SetupError, Solver, Stroke, Tool,
};
use formsim_material::{Elastic, Hardening, HardeningTable, VonMises};
use formsim_mesh::QuadMesh;

/// A valid setup: a 10 × 10 mm plate of 2 × 2 elements.
fn valid() -> FormingSetup {
    setup(
        rectangle(0.0, 0.0, 10.0, 10.0, 5.0),
        elastic_material(),
        3,
        1e-3,
    )
}

/// The setup error of `setup`.
fn error_of(setup: &FormingSetup) -> SetupError {
    match Solver::new(setup) {
        Err(ExplicitError::Setup(error)) => error,
        Err(other) => panic!("not a setup error: {other}"),
        Ok(_) => panic!("the setup is valid"),
    }
}

/// One square element 0–1–2–3 with the given corners.
fn one_element(corners: [Vec3; 4], order: [u32; 4]) -> QuadMesh {
    QuadMesh {
        nodes: corners.to_vec(),
        elements: vec![order.map(NodeId::new)],
    }
}

fn unit_square() -> [Vec3; 4] {
    [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ]
}

#[test]
fn a_valid_setup_starts() {
    assert!(Solver::new(&valid()).is_ok());
    let mut s = valid();
    s.time_step_factor = 1.0;
    s.output_times = vec![0.0, 1e-3];
    assert!(
        Solver::new(&s).is_ok(),
        "the factor 1 and output times at 0 and tend"
    );
}

#[test]
fn the_scalars_must_be_finite_and_positive() {
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut s = valid();
        s.thickness = value;
        assert!(
            matches!(error_of(&s), SetupError::Thickness { .. }),
            "t0 = {value}"
        );
        let mut s = valid();
        s.density = value;
        assert!(
            matches!(error_of(&s), SetupError::Density { .. }),
            "ρ = {value}"
        );
        let mut s = valid();
        s.end_time = value;
        assert!(
            matches!(error_of(&s), SetupError::EndTime { .. }),
            "tend = {value}"
        );
    }
    for value in [0.0, -0.5, 1.5, f64::NAN] {
        let mut s = valid();
        s.time_step_factor = value;
        let error = error_of(&s);
        assert!(
            matches!(error, SetupError::TimeStepFactor { value: v } if v.to_bits() == value.to_bits()),
            "{error}"
        );
    }
    // The first rule broken is reported.
    let mut s = valid();
    s.thickness = 0.0;
    s.density = 0.0;
    assert_eq!(error_of(&s), SetupError::Thickness { value: 0.0 });
}

#[test]
fn the_mesh_must_hold_together() {
    let mut s = valid();
    s.mesh.elements.clear();
    assert_eq!(error_of(&s), SetupError::NoElements);

    let mut s = valid();
    s.mesh.nodes[4].y = f64::NAN;
    assert_eq!(
        error_of(&s),
        SetupError::NodeNotFinite {
            node: NodeId::new(4)
        }
    );

    let mut s = valid();
    s.mesh.elements[1][2] = NodeId::new(99);
    assert_eq!(
        error_of(&s),
        SetupError::ElementNodeOutOfRange {
            element: ElemId::new(1),
            node: NodeId::new(99),
            nodes: 9,
        }
    );

    let mut s = valid();
    s.mesh.nodes.push(Vec3::new(20.0, 0.0, 0.0));
    assert_eq!(
        error_of(&s),
        SetupError::NodeWithoutElement {
            node: NodeId::new(9)
        }
    );
}

#[test]
fn every_element_must_be_valid_at_the_start() {
    let line = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(3.0, 0.0, 0.0),
    ];
    let mut s = valid();
    s.mesh = one_element(line, [0, 1, 2, 3]);
    assert_eq!(
        error_of(&s),
        SetupError::ElementDegenerate {
            element: ElemId::new(0)
        }
    );

    // A dart: corner 2 lies inside the triangle of the other three, and its Jacobian is
    // ((x3 − x2) × (x1 − x2))·ê3 = (−0.5, 1.5) × (1.5, −0.5) = 0.25 − 2.25 = −2 mm².
    let dart = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.5, 0.5, 0.0),
        Vec3::new(0.0, 2.0, 0.0),
    ];
    let mut s = valid();
    s.mesh = one_element(dart, [0, 1, 2, 3]);
    assert_eq!(
        error_of(&s),
        SetupError::ElementInverted {
            element: ElemId::new(0),
            corner: 2,
            jacobian: -2.0,
        }
    );

    // Numbered clockwise, an element is valid by itself: its frame's normal, from its own
    // diagonals, points to −Z.
    let mut s = valid();
    s.mesh = one_element(unit_square(), [0, 3, 2, 1]);
    assert!(Solver::new(&s).is_ok());
}

#[test]
fn every_element_needs_a_finite_time_step() {
    // E/ρ overflows: c = √(E/(ρ(1 − ν²))) is infinite and Δte = Ls/c = 0.
    let mut s = valid();
    s.density = 1e-310;
    s.material = VonMises {
        elastic: Elastic::new(1e300, 0.28).expect("valid constants"),
        hardening: Hardening::Table(
            HardeningTable::new(vec![(0.0, 1e6), (1.0, 1e6)]).expect("a valid table"),
        ),
    };
    assert_eq!(
        error_of(&s),
        SetupError::ElementTimeStep {
            element: ElemId::new(0),
            time_step: 0.0,
        }
    );
}

#[test]
fn output_times_lie_from_0_to_the_end_time() {
    for value in [-1e-6, 2e-3, f64::NAN] {
        let mut s = valid();
        s.output_times = vec![5e-4, value];
        let error = error_of(&s);
        assert!(
            matches!(error, SetupError::OutputTime { index: 1, end_time, .. } if end_time == 1e-3),
            "{error}"
        );
    }
    let mut s = valid();
    s.output_times = vec![2e-3];
    assert_eq!(
        error_of(&s).to_string(),
        "output time 0 (counted from 0), 0.002 s, is not valid: it must be a finite number from \
         0 to the end time, 0.001 s"
    );
}

#[test]
fn clamps_tools_and_initial_velocities_are_checked() {
    let mut s = valid();
    s.clamps = vec![
        Clamp {
            node: NodeId::new(0),
            fixed: Fixed::All,
        },
        Clamp {
            node: NodeId::new(9),
            fixed: Fixed::Translations,
        },
    ];
    assert_eq!(
        error_of(&s),
        SetupError::ClampOutOfRange {
            index: 1,
            node: NodeId::new(9),
            nodes: 9,
        }
    );

    // A motion built without Motion::prescribed, with an axis that is not finite.
    let mut s = valid();
    s.tools = vec![Tool {
        name: "punch".into(),
        mesh: plate(-5.0, -5.0, 20.0, 2, -2.0, true),
        motion: Motion::Prescribed {
            axis: Vec3::new(f64::NAN, 0.0, 1.0),
            stroke: Stroke::new(1.0, 1000.0, 0.0).expect("a valid stroke"),
        },
    }];
    let error = error_of(&s);
    assert!(
        matches!(error, SetupError::ToolAxis { tool: 0, .. }),
        "{error}"
    );

    let mut s = valid();
    s.initial_velocities = Some(vec![Vec3::zeros(); 8]);
    assert_eq!(
        error_of(&s),
        SetupError::InitialVelocityCount { found: 8, nodes: 9 }
    );
    let mut s = valid();
    let mut velocities = vec![Vec3::zeros(); 9];
    velocities[6].z = f64::INFINITY;
    s.initial_velocities = Some(velocities);
    assert_eq!(
        error_of(&s),
        SetupError::InitialVelocity {
            node: NodeId::new(6)
        }
    );
}

#[test]
fn a_setup_error_writes_nothing() {
    let mut s = valid();
    s.density = -1.0;
    let path = results_path("setup-error");
    let (result, written) = run_to_file(&s, &path, go_on);
    let error = result.expect_err("the run does not start");
    assert!(matches!(
        error,
        ExplicitError::Setup(SetupError::Density { .. })
    ));
    assert_eq!(written.records, 0);
    assert_eq!(
        error.to_string(),
        "the density -1 t/mm³ is not valid: it must be a finite number above 0 (steel: 7.85e-9 \
         t/mm³)"
    );
}
