//! Acceptance tests of `check_thread_counts` in `formsim_core::testing` (FS-017, criteria 6 and
//! 7; ADR-0005, "Determinism").
//!
//! The helper compares bits (`f64::to_bits`), not values: `==` takes −0.0 and +0.0 as equal and
//! NaN as unequal to itself.

use std::sync::Mutex;

use formsim_core::id::NodeId;
use formsim_core::par::{Adjacency, gather, ordered_sum, ordered_sum_n};
use formsim_core::testing::{SplitMix64, THREAD_COUNTS, ThreadMismatch, check_thread_counts};

/// The number of threads of the rayon pool that runs the caller.
fn pool_size() -> usize {
    rayon::current_num_threads()
}

fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|value| value.to_bits()).collect()
}

/// The Value mismatch of `result`, as (threads, index, expected, found).
fn value_mismatch(result: Result<Vec<f64>, ThreadMismatch>) -> (usize, usize, f64, f64) {
    match result {
        Err(ThreadMismatch::Value {
            threads,
            index,
            expected,
            found,
        }) => (threads, index, expected, found),
        other => panic!("expected a Value mismatch, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// The pools

#[test]
fn the_thread_counts_are_1_2_3_7_and_16() {
    assert_eq!(THREAD_COUNTS, [1, 2, 3, 7, 16]);
}

#[test]
fn f_runs_once_in_a_pool_of_each_size_in_order() {
    // rayon::current_num_threads() gives the size of the pool that runs f; outside a pool it
    // would give the size of the global pool every time.
    let sizes = Mutex::new(Vec::new());
    let result = check_thread_counts(|| {
        sizes
            .lock()
            .expect("no other call panicked")
            .push(pool_size());
        vec![1.5, -2.0]
    });
    assert_eq!(result, Ok(vec![1.5, -2.0]));
    assert_eq!(
        *sizes.lock().expect("no other call panicked"),
        vec![1, 2, 3, 7, 16]
    );
}

#[test]
fn an_empty_result_is_no_mismatch() {
    assert_eq!(check_thread_counts(Vec::new), Ok(vec![]));
}

// ---------------------------------------------------------------------------------------------
// The parallel helpers of formsim-core (criterion 6)

/// ±10^u with u uniform in [−8, 8] and a random sign: values over 16 orders of magnitude, so
/// that adding them in another order changes the bits of the sum (as in FS-005's tests).
fn signed_power(rng: &mut SplitMix64) -> f64 {
    let u = rng.uniform(-8.0, 8.0);
    let sign = if rng.next_u64() & 1 == 0 { 1.0 } else { -1.0 };
    sign * 10_f64.powf(u)
}

fn signed_powers(rng: &mut SplitMix64, len: usize) -> Vec<[f64; 3]> {
    (0..len)
        .map(|_| std::array::from_fn(|_| signed_power(rng)))
        .collect()
}

/// The slot nodes of an nx × ny mesh of quads, and its node count. Node (i, j) is number
/// j·(nx + 1) + i; element (i, j) is number j·nx + i, and its slots 4e to 4e + 3 name its nodes
/// counterclockwise from the lower left.
fn quad_mesh(nx: usize, ny: usize) -> (usize, Vec<NodeId>) {
    let row = nx + 1;
    let mut slot_nodes = Vec::with_capacity(4 * nx * ny);
    for j in 0..ny {
        for i in 0..nx {
            let n0 = j * row + i;
            for n in [n0, n0 + 1, n0 + row + 1, n0 + row] {
                slot_nodes.push(NodeId::try_from_index(n).expect("the node fits in a NodeId"));
            }
        }
    }
    (row * (ny + 1), slot_nodes)
}

/// The sequential reference of `ordered_sum_n`: chunks of 1024 consecutive values, each summed
/// in order from +0.0, then the chunk sums in order from +0.0.
fn chunked_reference<const D: usize>(values: &[[f64; D]]) -> [f64; D] {
    let mut total = [0.0; D];
    for chunk in values.chunks(1024) {
        let mut chunk_sum = [0.0; D];
        for value in chunk {
            for d in 0..D {
                chunk_sum[d] += value[d];
            }
        }
        for d in 0..D {
            total[d] += chunk_sum[d];
        }
    }
    total
}

/// The sequential reference of `gather`: each slot, in ascending order, adds its contribution
/// to its node's sum, and every sum starts from +0.0.
fn gather_reference(
    n_nodes: usize,
    slot_nodes: &[NodeId],
    contributions: &[[f64; 3]],
) -> Vec<[f64; 3]> {
    let mut sums = vec![[0.0; 3]; n_nodes];
    for (node, contribution) in slot_nodes.iter().zip(contributions) {
        for (sum, value) in sums[node.index()].iter_mut().zip(contribution) {
            *sum += value;
        }
    }
    sums
}

#[test]
fn the_result_is_the_sequential_reference_bit_for_bit() {
    // Criterion 6: 100 000 triples ±10^u (seed 1), whose first components ordered_sum adds and
    // whose triples ordered_sum_n adds, then one triple per slot of a 100 × 100 quad mesh, drawn
    // on from the same stream, for gather.
    let mut rng = SplitMix64::new(1);
    let values = signed_powers(&mut rng, 100_000);
    let (n_nodes, slot_nodes) = quad_mesh(100, 100);
    let contributions = signed_powers(&mut rng, slot_nodes.len());
    let adjacency =
        Adjacency::from_slot_nodes(n_nodes, &slot_nodes).expect("the slots name the mesh's nodes");

    let result = check_thread_counts(|| {
        let mut out = vec![ordered_sum(values.len(), |i| values[i][0])];
        out.extend(ordered_sum_n(values.len(), |i| values[i]));
        let mut nodes = vec![[f64::NAN; 3]; n_nodes];
        gather(&adjacency, &contributions, &mut nodes);
        out.extend(nodes.into_iter().flatten());
        out
    })
    .expect("the ordered sums and gather do not depend on the number of threads");

    let firsts: Vec<[f64; 1]> = values.iter().map(|value| [value[0]]).collect();
    let mut expected = vec![chunked_reference(&firsts)[0]];
    expected.extend(chunked_reference(&values));
    expected.extend(
        gather_reference(n_nodes, &slot_nodes, &contributions)
            .into_iter()
            .flatten(),
    );
    assert_eq!(result.len(), 1 + 3 + 3 * 101 * 101);
    assert_eq!(result.len(), expected.len());
    let first_difference = result
        .iter()
        .zip(&expected)
        .position(|(r, e)| r.to_bits() != e.to_bits());
    assert_eq!(
        first_difference, None,
        "the result differs from the sequential reference"
    );
}

// ---------------------------------------------------------------------------------------------
// Mismatches (criterion 7)

#[test]
fn a_value_that_follows_the_pool_size_differs_at_2_threads() {
    assert_eq!(
        check_thread_counts(|| vec![pool_size() as f64]),
        Err(ThreadMismatch::Value {
            threads: 2,
            index: 0,
            expected: 1.0,
            found: 2.0
        })
    );
}

#[test]
fn a_length_that_follows_the_pool_size_differs_at_2_threads() {
    assert_eq!(
        check_thread_counts(|| vec![0.0; pool_size()]),
        Err(ThreadMismatch::Length {
            threads: 2,
            expected: 1,
            found: 2
        })
    );
}

#[test]
fn minus_zero_differs_from_plus_zero() {
    // +0.0 == −0.0, so a comparison of values would let this pass.
    let result = check_thread_counts(|| vec![if pool_size() == 1 { 0.0 } else { -0.0 }]);
    let (threads, index, expected, found) = value_mismatch(result);
    assert_eq!((threads, index), (2, 0));
    assert_eq!(expected.to_bits(), 0.0_f64.to_bits());
    assert_eq!(found.to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn a_nan_equals_the_nan_with_the_same_bits() {
    // NaN != NaN, so a comparison of values would report a mismatch here.
    let result = check_thread_counts(|| vec![1.0, f64::NAN, -0.0])
        .expect("the same bits in every pool are no mismatch");
    assert_eq!(bits(&result), bits(&[1.0, f64::NAN, -0.0]));
}

#[test]
fn nans_with_other_bits_differ() {
    // A comparison that took any two NaNs as equal would let this pass.
    let other_nan = f64::from_bits(f64::NAN.to_bits() ^ 1);
    assert!(other_nan.is_nan());
    let result = check_thread_counts(|| vec![if pool_size() < 7 { f64::NAN } else { other_nan }]);
    let (threads, index, expected, found) = value_mismatch(result);
    assert_eq!((threads, index), (7, 0));
    assert_eq!(expected.to_bits(), f64::NAN.to_bits());
    assert_eq!(found.to_bits(), other_nan.to_bits());
}

#[test]
fn the_first_difference_is_reported() {
    // The same for 1 and 2 threads; from 3 threads on, values 2 and 3 differ.
    let result = check_thread_counts(|| {
        let late = if pool_size() >= 3 { 1.0 } else { 0.0 };
        vec![5.0, 6.0, late, late]
    });
    assert_eq!(
        result,
        Err(ThreadMismatch::Value {
            threads: 3,
            index: 2,
            expected: 0.0,
            found: 1.0
        })
    );

    // A length that differs with 16 threads only, and is shorter there.
    let result = check_thread_counts(|| vec![0.0; if pool_size() == 16 { 0 } else { 3 }]);
    assert_eq!(
        result,
        Err(ThreadMismatch::Length {
            threads: 16,
            expected: 3,
            found: 0
        })
    );
}

#[test]
fn a_length_that_differs_is_reported_before_the_values() {
    // With 2 threads both the length and value 0 differ, [2.0, 2.0] against [1.0]: the length is
    // reported. A check that compared the values first would report value 0.
    assert_eq!(
        check_thread_counts(|| vec![pool_size() as f64; pool_size()]),
        Err(ThreadMismatch::Length {
            threads: 2,
            expected: 1,
            found: 2
        })
    );
}

#[test]
fn the_pools_after_the_first_difference_are_not_run() {
    let sizes = Mutex::new(Vec::new());
    let result = check_thread_counts(|| {
        sizes
            .lock()
            .expect("no other call panicked")
            .push(pool_size());
        vec![if pool_size() == 1 { 0.0 } else { 1.0 }]
    });
    assert_eq!(
        result,
        Err(ThreadMismatch::Value {
            threads: 2,
            index: 0,
            expected: 0.0,
            found: 1.0
        })
    );
    assert_eq!(*sizes.lock().expect("no other call panicked"), vec![1, 2]);
}

#[test]
fn mismatch_messages_name_the_pool_size_and_the_bits() {
    let message = ThreadMismatch::Value {
        threads: 7,
        index: 4,
        expected: 0.0,
        found: -0.0,
    }
    .to_string();
    assert!(message.contains("7 threads give value 4"), "{message}");
    // The bits tell −0.0 from +0.0, and one NaN from another.
    assert!(message.contains("0x8000000000000000"), "{message}");
    assert!(message.contains("0x0000000000000000"), "{message}");
    assert!(message.contains("ADR-0005"), "{message}");

    let message = ThreadMismatch::Length {
        threads: 16,
        expected: 3,
        found: 5,
    }
    .to_string();
    assert!(message.contains("16 threads give 5 values"), "{message}");
    assert!(message.contains("1 thread gives 3"), "{message}");
}
