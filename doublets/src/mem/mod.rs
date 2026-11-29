//! Memory layout and store implementations for doublets.
//!
//! Two store backends are available:
//! - [`mod@unit`] — a single contiguous memory region per store.
//! - [`split`] — separate data and index memory regions.

pub use header::LinksHeader;
pub use mutation::UncheckedMutation;
pub use release::Release;
pub use traits::{
    LinksList, LinksTree, SplitList, SplitTree, SplitUpdateMem, UnitTree, UnitUpdateMem,
};
mod header;
mod mutation;
mod release;
pub mod split;
mod traits;
pub mod unit;

#[cfg(test)]
#[path = "../../tests/internal/mem.rs"]
mod tests;

#[cfg(feature = "mem")]
pub use ::mem::*;

pub mod parts {
    pub use super::{
        split::{DataPart, IndexPart},
        unit::LinkPart,
    };
}

/// A record stored in a doublets memory backend.
///
/// # Safety
/// For a native unsigned `Reference`, all-zero bytes must form a valid record
/// equal to `Self::default()`.
pub(crate) unsafe trait StorePart: Clone + Default {
    type Reference: data::LinkReference;
}

// SAFETY: Each part has a C layout, contains only fields of type T, and derives Default.
unsafe impl<T: data::LinkReference> StorePart for parts::LinkPart<T> {
    type Reference = T;
}

unsafe impl<T: data::LinkReference> StorePart for parts::DataPart<T> {
    type Reference = T;
}

unsafe impl<T: data::LinkReference> StorePart for parts::IndexPart<T> {
    type Reference = T;
}

fn zero_default<T: data::LinkReference>() -> bool {
    use std::any::TypeId;

    // These integer types accept every bit pattern and have an all-zero default.
    [
        TypeId::of::<u8>(),
        TypeId::of::<u16>(),
        TypeId::of::<u32>(),
        TypeId::of::<u64>(),
        TypeId::of::<u128>(),
        TypeId::of::<usize>(),
    ]
    .contains(&TypeId::of::<T>())
}

fn resize_parts<M: ::mem::RawMem>(m: &mut M, new_cap: usize) -> ::mem::Result<&mut [M::Item]>
where
    M::Item: StorePart,
{
    if zero_default::<<M::Item as StorePart>::Reference>() {
        // SAFETY: StorePart guarantees a valid default for native unsigned references.
        unsafe { m.resize_zeroed(new_cap) }
    } else {
        m.resize(new_cap, M::Item::default())
    }
}
