//! Acceptance tests of `formsim_core::par` (FS-005, criteria 7 to 9; ADR-0005, "Determinism").
//!
//! Every comparison here is bit for bit (`f64::to_bits`): a sum in a different order, or from
//! −0.0, fails even where it would be within a tolerance.

use std::panic::{AssertUnwindSafe, catch_unwind};

use formsim_core::error::CoreError;
use formsim_core::id::NodeId;
use formsim_core::par::{Adjacency, REDUCTION_CHUNK, gather, ordered_sum, ordered_sum_n};
use formsim_core::testing::SplitMix64;

/// The thread counts of criterion 9.
const THREAD_COUNTS: [usize; 5] = [1, 2, 3, 7, 16];

/// ±10^u with u uniform in [−8, 8] and a random sign: values over 16 orders of magnitude, so
/// that adding them in another order changes the bits of the sum.
fn signed_power(rng: &mut SplitMix64) -> f64 {
    let u = rng.uniform(-8.0, 8.0);
    let sign = if rng.next_u64() & 1 == 0 { 1.0 } else { -1.0 };
    sign * 10_f64.powf(u)
}

fn signed_powers<const D: usize>(seed: u64, len: usize) -> Vec<[f64; D]> {
    let mut rng = SplitMix64::new(seed);
    (0..len)
        .map(|_| std::array::from_fn(|_| signed_power(&mut rng)))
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

/// The sequential reference of `gather`: each slot, in ascending order, adds its contribution
/// to its node's sum, and every sum starts from +0.0.
fn gather_reference<const D: usize>(
    n_nodes: usize,
    slot_nodes: &[NodeId],
    contributions: &[[f64; D]],
) -> Vec<[f64; D]> {
    let mut sums = vec![[0.0; D]; n_nodes];
    for (node, contribution) in slot_nodes.iter().zip(contributions) {
        for (sum, value) in sums[node.index()].iter_mut().zip(contribution) {
            *sum += value;
        }
    }
    sums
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

fn bits<const D: usize>(values: &[[f64; D]]) -> Vec<[u64; D]> {
    values.iter().map(|v| v.map(f64::to_bits)).collect()
}

fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a rayon pool for the test")
}

// ---------------------------------------------------------------------------------------------
// Adjacency

#[test]
fn adjacency_of_a_3_by_3_mesh() {
    let (n_nodes, slot_nodes) = quad_mesh(3, 3);
    let adjacency = Adjacency::from_slot_nodes(n_nodes, &slot_nodes).unwrap();
    assert_eq!(adjacency.n_nodes(), 16);
    assert_eq!(adjacency.n_slots(), 36);
    // Node 5 = (1, 1) is corner 2 of element 0, 3 of element 1, 1 of element 3 and 0 of
    // element 4.
    assert_eq!(adjacency.slots_of(NodeId(5)), &[2, 7, 13, 16]);
    assert_eq!(adjacency.slots_of(NodeId(0)), &[0]);
    assert_eq!(adjacency.slots_of(NodeId(15)), &[34]);

    // Every slot appears once, under its own node, and each node's slots ascend.
    let mut seen = vec![false; slot_nodes.len()];
    for n in 0..n_nodes {
        let node = NodeId::try_from_index(n).unwrap();
        let slots = adjacency.slots_of(node);
        assert!(slots.windows(2).all(|w| w[0] < w[1]), "node {n}: {slots:?}");
        for &s in slots {
            assert_eq!(slot_nodes[s as usize], node, "slot {s}");
            assert!(!seen[s as usize], "slot {s} appears twice");
            seen[s as usize] = true;
        }
    }
    assert!(seen.iter().all(|&s| s), "a slot is missing");
}

#[test]
fn a_slot_node_out_of_range_is_an_error_naming_the_first_such_slot() {
    let slot_nodes = [NodeId(0), NodeId(3), NodeId(4), NodeId(9), NodeId(1)];
    assert_eq!(
        Adjacency::from_slot_nodes(4, &slot_nodes).unwrap_err(),
        CoreError::NodeOutOfRange {
            slot: 2,
            node: 4,
            n_nodes: 4
        }
    );
    assert_eq!(
        Adjacency::from_slot_nodes(0, &[NodeId(0)]).unwrap_err(),
        CoreError::NodeOutOfRange {
            slot: 0,
            node: 0,
            n_nodes: 0
        }
    );
    let message = Adjacency::from_slot_nodes(4, &slot_nodes)
        .unwrap_err()
        .to_string();
    assert!(
        message.contains("slot 2") && message.contains("node 4"),
        "{message}"
    );
    // The message names a fix as well as the cause.
    assert!(message.contains("re-mesh the blank"), "{message}");
    assert!(message.contains("report this as a bug"), "{message}");
}

#[test]
fn an_adjacency_may_have_no_slots_or_no_nodes() {
    let empty = Adjacency::from_slot_nodes(0, &[]).unwrap();
    assert_eq!((empty.n_nodes(), empty.n_slots()), (0, 0));
    let mut out: [[f64; 3]; 0] = [];
    gather(&empty, &[], &mut out);

    let no_slots = Adjacency::from_slot_nodes(3, &[]).unwrap();
    assert_eq!((no_slots.n_nodes(), no_slots.n_slots()), (3, 0));
    assert!(no_slots.slots_of(NodeId(2)).is_empty());
    let mut out = [[f64::NAN; 2]; 3];
    gather(&no_slots, &[], &mut out);
    assert_eq!(bits(&out), vec![[0, 0]; 3]);
}

#[test]
#[should_panic(expected = "node 2 is out of range for 2 nodes")]
fn slots_of_a_node_out_of_range_panics() {
    let adjacency = Adjacency::from_slot_nodes(2, &[NodeId(0), NodeId(1)]).unwrap();
    let _ = adjacency.slots_of(NodeId(2));
}

// ---------------------------------------------------------------------------------------------
// gather (criterion 7)

fn check_gather_on_3_by_3_mesh<const D: usize>() {
    let (n_nodes, slot_nodes) = quad_mesh(3, 3);
    let adjacency = Adjacency::from_slot_nodes(n_nodes, &slot_nodes).unwrap();
    let contributions = signed_powers::<D>(1, slot_nodes.len());
    let expected = gather_reference(n_nodes, &slot_nodes, &contributions);

    // `out` holds values that must be overwritten, not added to.
    let mut out = vec![[1.0; D]; n_nodes];
    gather(&adjacency, &contributions, &mut out);
    assert_eq!(bits(&out), bits(&expected), "D = {D}");
}

#[test]
fn gather_equals_the_sequential_reference_bit_for_bit() {
    check_gather_on_3_by_3_mesh::<1>();
    check_gather_on_3_by_3_mesh::<3>();
    check_gather_on_3_by_3_mesh::<6>();
}

#[test]
fn the_3_by_3_data_tells_the_slot_order_apart() {
    // Summing each node's slots in descending order changes the bits of some node, so the
    // comparison above does test the order.
    let (n_nodes, slot_nodes) = quad_mesh(3, 3);
    let contributions = signed_powers::<3>(1, slot_nodes.len());
    let mut reversed = vec![[0.0; 3]; n_nodes];
    for (node, contribution) in slot_nodes.iter().zip(&contributions).rev() {
        for d in 0..3 {
            reversed[node.index()][d] += contribution[d];
        }
    }
    let expected = gather_reference(n_nodes, &slot_nodes, &contributions);
    assert_ne!(bits(&reversed), bits(&expected));
}

#[test]
fn a_node_without_slots_gets_plus_zero_even_over_nan() {
    // The 3 × 3 mesh plus node 16, which no slot names.
    let (n_nodes, slot_nodes) = quad_mesh(3, 3);
    let adjacency = Adjacency::from_slot_nodes(n_nodes + 1, &slot_nodes).unwrap();
    let contributions = signed_powers::<3>(1, slot_nodes.len());
    let mut out = vec![[f64::NAN; 3]; n_nodes + 1];
    gather(&adjacency, &contributions, &mut out);
    assert_eq!(out[n_nodes].map(f64::to_bits), [0; 3], "{:?}", out[n_nodes]);
    let expected = gather_reference(n_nodes + 1, &slot_nodes, &contributions);
    assert_eq!(bits(&out), bits(&expected));
}

#[test]
fn sums_start_from_plus_zero() {
    // +0.0 + (−0.0) + (−0.0) = +0.0; a sum that started from the first contribution would
    // keep −0.0.
    let adjacency = Adjacency::from_slot_nodes(1, &[NodeId(0), NodeId(0)]).unwrap();
    let mut out = [[f64::NAN]];
    gather(&adjacency, &[[-0.0], [-0.0]], &mut out);
    assert_eq!(out[0][0].to_bits(), 0.0_f64.to_bits());

    assert_eq!(ordered_sum(1, |_| -0.0).to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        ordered_sum_n(3000, |_| [-0.0, -0.0]).map(f64::to_bits),
        [0.0_f64.to_bits(); 2]
    );
}

#[test]
fn gather_checks_the_lengths_before_it_writes() {
    let (n_nodes, slot_nodes) = quad_mesh(3, 3);
    let adjacency = Adjacency::from_slot_nodes(n_nodes, &slot_nodes).unwrap();
    let contributions = signed_powers::<3>(1, slot_nodes.len());

    let mut out = vec![[7.0; 3]; n_nodes];
    let short_contributions = catch_unwind(AssertUnwindSafe(|| {
        gather(&adjacency, &contributions[1..], &mut out);
    }));
    assert!(
        short_contributions.is_err(),
        "too few contributions did not panic"
    );
    assert_eq!(out, vec![[7.0; 3]; n_nodes], "out changed before the panic");

    let mut long_out = vec![[7.0; 3]; n_nodes + 1];
    let long = catch_unwind(AssertUnwindSafe(|| {
        gather(&adjacency, &contributions, &mut long_out);
    }));
    assert!(long.is_err(), "an output of the wrong length did not panic");
    assert_eq!(
        long_out,
        vec![[7.0; 3]; n_nodes + 1],
        "out changed before the panic"
    );
}

// ---------------------------------------------------------------------------------------------
// Ordered sums (criterion 8)

/// Criterion 8's lengths: empty, one value, one chunk less one, one chunk, one chunk and one
/// value, and many chunks.
const LENGTHS: [usize; 6] = [0, 1, 1023, 1024, 1025, 100_000];

#[test]
fn the_chunk_is_1024() {
    assert_eq!(REDUCTION_CHUNK, 1024);
}

#[test]
fn ordered_sum_equals_the_chunked_reference_bit_for_bit() {
    let values = signed_powers::<1>(1, 100_000);
    for len in LENGTHS {
        let expected = chunked_reference(&values[..len])[0];
        let actual = ordered_sum(len, |i| values[i][0]);
        assert_eq!(
            actual.to_bits(),
            expected.to_bits(),
            "len {len}: {actual:e} against {expected:e}"
        );
    }
    assert_eq!(ordered_sum(0, |_| 1.0).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn ordered_sum_n_equals_the_chunked_reference_bit_for_bit() {
    let values = signed_powers::<3>(1, 100_000);
    for len in LENGTHS {
        let expected = chunked_reference(&values[..len]);
        let actual = ordered_sum_n(len, |i| values[i]);
        assert_eq!(
            actual.map(f64::to_bits),
            expected.map(f64::to_bits),
            "len {len}: {actual:?} against {expected:?}"
        );
    }
    assert_eq!(
        ordered_sum_n::<4>(0, |_| [1.0; 4]).map(f64::to_bits),
        [0; 4]
    );
}

#[test]
fn the_100_000_values_tell_the_chunked_sum_from_a_plain_sum() {
    // A plain sum from +0.0 in index order gives other bits, so the comparison above tests the
    // chunks.
    let values = signed_powers::<3>(1, 100_000);
    let mut plain = [0.0; 3];
    for value in &values {
        for d in 0..3 {
            plain[d] += value[d];
        }
    }
    assert_ne!(
        plain.map(f64::to_bits),
        chunked_reference(&values).map(f64::to_bits)
    );
}

// ---------------------------------------------------------------------------------------------
// Thread counts (criterion 9)

#[test]
fn results_are_bit_identical_for_1_to_16_threads() {
    let (n_nodes, slot_nodes) = quad_mesh(316, 316);
    let adjacency = Adjacency::from_slot_nodes(n_nodes, &slot_nodes).unwrap();
    let contributions = signed_powers::<3>(1, slot_nodes.len());
    let expected_nodes = bits(&gather_reference(n_nodes, &slot_nodes, &contributions));
    let expected_sum = chunked_reference(&contributions).map(f64::to_bits);
    let firsts: Vec<[f64; 1]> = contributions.iter().map(|c| [c[0]]).collect();
    let expected_first_sum = chunked_reference(&firsts)[0].to_bits();

    for threads in THREAD_COUNTS {
        let (nodes, sum, first_sum) = pool(threads).install(|| {
            let mut out = vec![[f64::NAN; 3]; n_nodes];
            gather(&adjacency, &contributions, &mut out);
            let sum = ordered_sum_n(contributions.len(), |i| contributions[i]);
            let first_sum = ordered_sum(contributions.len(), |i| contributions[i][0]);
            (out, sum, first_sum)
        });
        // Each pool agrees with the sequential reference, so the pools agree with each other.
        assert!(
            bits(&nodes) == expected_nodes,
            "gather with {threads} threads differs from the sequential reference"
        );
        assert_eq!(
            sum.map(f64::to_bits),
            expected_sum,
            "ordered_sum_n, {threads} threads"
        );
        assert_eq!(
            first_sum.to_bits(),
            expected_first_sum,
            "ordered_sum, {threads} threads"
        );
    }
}
