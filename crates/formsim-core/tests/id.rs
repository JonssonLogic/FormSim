//! Acceptance tests of `formsim_core::id` and `define_id!` (FS-005, criterion 5).

use formsim_core::error::CoreError;
use formsim_core::id::{ElemId, NodeId, ToolId};

/// The first index that does not fit in a u32.
const TOO_LARGE: usize = u32::MAX as usize + 1;

#[test]
fn try_from_index_past_u32_max_is_an_overflow_that_names_the_type() {
    assert_eq!(
        NodeId::try_from_index(TOO_LARGE),
        Err(CoreError::IdOverflow {
            kind: "NodeId",
            index: TOO_LARGE
        })
    );
    assert_eq!(
        ElemId::try_from_index(TOO_LARGE),
        Err(CoreError::IdOverflow {
            kind: "ElemId",
            index: TOO_LARGE
        })
    );
    assert_eq!(
        ToolId::try_from_index(TOO_LARGE),
        Err(CoreError::IdOverflow {
            kind: "ToolId",
            index: TOO_LARGE
        })
    );
    // `index as u32` would wrap usize::MAX to u32::MAX silently.
    assert_eq!(
        NodeId::try_from_index(usize::MAX),
        Err(CoreError::IdOverflow {
            kind: "NodeId",
            index: usize::MAX
        })
    );
}

#[test]
fn try_from_index_accepts_u32_max() {
    let largest = u32::MAX as usize;
    assert_eq!(NodeId::try_from_index(largest), Ok(NodeId(u32::MAX)));
    assert_eq!(ElemId::try_from_index(largest), Ok(ElemId(u32::MAX)));
    assert_eq!(ToolId::try_from_index(largest), Ok(ToolId(u32::MAX)));
    assert_eq!(NodeId(u32::MAX).index(), largest);
}

#[test]
fn try_from_index_7_gives_index_7() {
    let node = NodeId::try_from_index(7).expect("7 fits in a NodeId");
    assert_eq!(node.index(), 7);
    assert_eq!(node, NodeId::new(7));
    assert_eq!(node.0, 7);

    let elem = ElemId::try_from_index(7).expect("7 fits in an ElemId");
    assert_eq!(elem.index(), 7);
    assert_eq!(elem, ElemId::new(7));

    let tool = ToolId::try_from_index(7).expect("7 fits in a ToolId");
    assert_eq!(tool.index(), 7);
    assert_eq!(tool, ToolId::new(7));

    assert_eq!(NodeId::try_from_index(0).map(NodeId::index), Ok(0));
}

#[test]
fn ids_order_by_their_number() {
    // 10 > 2 as numbers, but "10" < "2" as text.
    let mut nodes = vec![
        NodeId(10),
        NodeId(2),
        NodeId(u32::MAX),
        NodeId(0),
        NodeId(7),
    ];
    nodes.sort();
    assert_eq!(
        nodes,
        [
            NodeId(0),
            NodeId(2),
            NodeId(7),
            NodeId(10),
            NodeId(u32::MAX)
        ]
    );
    assert!(ElemId(2) < ElemId(10));
    assert!(ToolId(9) > ToolId(1));
    assert_eq!(NodeId(3).max(NodeId(30)), NodeId(30));
}

#[test]
fn serde_json_writes_a_bare_number_and_reads_it_back() {
    assert_eq!(serde_json::to_string(&NodeId(7)).unwrap(), "7");
    assert_eq!(serde_json::from_str::<NodeId>("7").unwrap(), NodeId(7));
    assert_eq!(serde_json::to_string(&ElemId(7)).unwrap(), "7");
    assert_eq!(serde_json::from_str::<ElemId>("7").unwrap(), ElemId(7));
    assert_eq!(serde_json::to_string(&ToolId(7)).unwrap(), "7");
    assert_eq!(serde_json::from_str::<ToolId>("7").unwrap(), ToolId(7));

    let nodes = vec![NodeId(0), NodeId(u32::MAX)];
    let text = serde_json::to_string(&nodes).unwrap();
    assert_eq!(text, "[0,4294967295]");
    assert_eq!(serde_json::from_str::<Vec<NodeId>>(&text).unwrap(), nodes);
}

#[test]
fn serde_json_rejects_what_is_not_a_u32() {
    for text in [
        "-1",
        "4294967296",
        "7.5",
        "\"7\"",
        "null",
        "[7]",
        "{\"0\":7}",
    ] {
        assert!(
            serde_json::from_str::<NodeId>(text).is_err(),
            "{text} was read as a NodeId"
        );
    }
}

#[test]
fn default_is_zero_and_an_id_is_a_bare_u32() {
    assert_eq!(NodeId::default(), NodeId(0));
    assert_eq!(ElemId::default(), ElemId(0));
    assert_eq!(ToolId::default(), ToolId(0));
    assert_eq!(size_of::<NodeId>(), size_of::<u32>());
    assert_eq!(align_of::<NodeId>(), align_of::<u32>());
}

#[test]
fn overflow_message_names_the_type_the_index_and_a_fix() {
    let message = NodeId::try_from_index(TOO_LARGE).unwrap_err().to_string();
    assert!(message.contains("NodeId"), "{message}");
    assert!(message.contains("4294967296"), "{message}");
    assert!(message.contains("use a coarser mesh"), "{message}");
    assert!(message.contains("report this as a bug"), "{message}");
}

/// A module that defines its own ID the way a crate without a serde dependency would.
///
/// The absolute path `::serde::…` needs no test here: formsim-core takes serde under another
/// name (Cargo.toml), so `::serde` resolves neither in this test crate nor in formsim-core,
/// whose own NodeId, ElemId and ToolId would stop it from compiling.
mod elsewhere {
    // Shadow the names a careless expansion would use. If `define_id!` reached serde through
    // the relative path `serde::…`, or used the prelude's `Result` or the bare primitive names
    // `u32` and `usize`, the expansion below would resolve them to these items and fail to
    // compile. (The derive names cannot be shadowed here without a proc-macro crate.)
    mod serde {}
    #[expect(dead_code, reason = "only here to shadow the prelude's Result")]
    type Result<T> = core::result::Result<T, ()>;
    #[expect(
        dead_code,
        non_camel_case_types,
        reason = "only here to shadow the primitive u32"
    )]
    type u32 = i64;
    #[expect(
        dead_code,
        non_camel_case_types,
        reason = "only here to shadow the primitive usize"
    )]
    type usize = i8;

    formsim_core::define_id!(FaceId, "A face of a tool.");
}

#[test]
fn define_id_works_in_a_module_without_its_own_serde_import() {
    use elsewhere::FaceId;

    let face = FaceId::try_from_index(3).expect("3 fits in a FaceId");
    assert_eq!(face, FaceId::new(3));
    assert_eq!(face.index(), 3);
    assert!(FaceId(2) < FaceId(10));
    assert_eq!(FaceId::default(), FaceId(0));
    assert_eq!(serde_json::to_string(&face).unwrap(), "3");
    assert_eq!(serde_json::from_str::<FaceId>("3").unwrap(), face);
    assert_eq!(
        FaceId::try_from_index(TOO_LARGE),
        Err(CoreError::IdOverflow {
            kind: "FaceId",
            index: TOO_LARGE
        })
    );
}
