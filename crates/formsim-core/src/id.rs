//! Typed `u32` indices: [`NodeId`], [`ElemId`], [`ToolId`], and
//! [`define_id!`](crate::define_id) for more.
//!
//! An ID wraps the position of an item in its array. Distinct types keep a node number from
//! being used as an element number, and `u32` halves the memory of index arrays compared with
//! `usize`. Converting a `usize` goes through `try_from_index`, which reports an index that
//! does not fit instead of truncating it.

/// Defines a typed u32 index, for example `define_id!(FaceId, "A face of a tool.")`.
/// Usable from crates that do not depend on serde themselves.
///
/// The second argument is the type's documentation. The type is `pub struct Name(pub u32)`,
/// `#[repr(transparent)]`, and derives `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`,
/// `PartialOrd`, `Ord`, `Hash` and `Default`, so IDs order by their number. It has:
///
/// - `pub const fn new(raw: u32) -> Self`;
/// - `pub const fn index(self) -> usize`;
/// - `pub fn try_from_index(index: usize) -> Result<Self, CoreError>`, which returns
///   [`CoreError::IdOverflow`](crate::error::CoreError::IdOverflow) for an index above
///   `u32::MAX`;
/// - `Serialize` and `Deserialize`, as a bare number: `Name(7)` is `7` in JSON.
///
/// ```
/// formsim_core::define_id!(FaceId, "A face of a tool.");
///
/// let face = FaceId::try_from_index(3)?;
/// assert_eq!(face, FaceId::new(3));
/// assert_eq!(face.index(), 3);
/// assert!(FaceId::try_from_index(u32::MAX as usize + 1).is_err());
/// # Ok::<(), formsim_core::error::CoreError>(())
/// ```
///
/// The expansion names everything by its full path (`::core::…`, `$crate::…`), so the names
/// in scope where it expands, such as another `Debug` derive or a `Result` alias, do not
/// change it.
#[macro_export]
macro_rules! define_id {
    ($name:ident, $doc:literal $(,)?) => {
        #[doc = $doc]
        #[derive(
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::fmt::Debug,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::core::cmp::PartialOrd,
            ::core::cmp::Ord,
            ::core::hash::Hash,
            ::core::default::Default,
        )]
        #[repr(transparent)]
        pub struct $name(pub ::core::primitive::u32);

        impl $name {
            /// The ID with the number `raw`.
            pub const fn new(raw: ::core::primitive::u32) -> Self {
                Self(raw)
            }

            /// The ID's number, as an index into a slice.
            pub const fn index(self) -> ::core::primitive::usize {
                self.0 as ::core::primitive::usize
            }

            /// The ID for `index`.
            ///
            /// # Errors
            ///
            /// `CoreError::IdOverflow` when `index` is larger than `u32::MAX`; `kind` names
            /// this ID type.
            pub fn try_from_index(
                index: ::core::primitive::usize,
            ) -> ::core::result::Result<Self, $crate::error::CoreError> {
                match <::core::primitive::u32 as ::core::convert::TryFrom<
                    ::core::primitive::usize,
                >>::try_from(index)
                {
                    ::core::result::Result::Ok(raw) => ::core::result::Result::Ok(Self(raw)),
                    ::core::result::Result::Err(_) => {
                        ::core::result::Result::Err($crate::error::CoreError::IdOverflow {
                            kind: ::core::stringify!($name),
                            index,
                        })
                    }
                }
            }
        }

        impl $crate::__private::serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> ::core::result::Result<S::Ok, S::Error>
            where
                S: $crate::__private::serde::Serializer,
            {
                serializer.serialize_u32(self.0)
            }
        }

        impl<'de> $crate::__private::serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: $crate::__private::serde::Deserializer<'de>,
            {
                <::core::primitive::u32 as $crate::__private::serde::Deserialize<'de>>::deserialize(
                    deserializer,
                )
                .map(Self)
            }
        }
    };
}

define_id!(NodeId, "A node of a mesh.");
define_id!(ElemId, "An element of a mesh.");
define_id!(ToolId, "A tool of a process.");
