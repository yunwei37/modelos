// SPDX-License-Identifier: MIT
//! Model ownership adapter for the activation owner's charged preparation.
//!
//! Each leased slot holds its device ranges and CPU aliases into C7-owned RAM.
extern crate alloc;
use alloc::vec::Vec;
use core::{alloc::Layout, cell::UnsafeCell};
use modelos_core::{
    gpu::program::{RelocationSlot, StagingLayout, Timing},
    model::{
        program::BindingSlots,
        PreparationHandoff, PreparationLayout, PreparationSlotLayout,
    },
    Error, Result,
};

fn region(bytes: u64, alignment: usize) -> Result<Layout> {
    let bytes = usize::try_from(bytes).map_err(|_| Error::Capacity)?;
    Layout::from_size_align(bytes, alignment).map_err(|_| Error::Capacity)
}

/// Fixed Program geometry for one architecture-declared recording. The caller
/// supplies the exact row-table capacity; physical coallocation, tiers and
/// retained Objects remain properties of the activation owner.
pub(crate) fn preparation_layout(
    staging: StagingLayout,
    row_bytes: u64,
    output_rows: u32,
    extra_bytes: u64,
    arguments_per_kernel: usize,
) -> Result<PreparationLayout> {
    let extra_bytes = extra_bytes.max(StepStorage::new::<()>().bytes as u64);
    let descriptors = region(staging.descriptors as u64, 256)?;
    let push = region(staging.push_words as u64 * 4, 4)?;
    let relocation_count = staging.relocation_slots() + 1 + staging.kernels * arguments_per_kernel;
    let relocations =
        Layout::array::<RelocationSlot>(relocation_count).map_err(|_| Error::Capacity)?;
    let slot = PreparationSlotLayout {
        rows: region(row_bytes, 16)?,
        descriptor_source: descriptors,
        descriptors,
        push,
        readback: region(u64::from(output_rows) * 8, 8)?,
        signal: region(4, 4)?,
        relocations: relocations,
        extra: region(extra_bytes, 16)?,
    };
    Ok(PreparationLayout {
        template_descriptors: descriptors,
        template_push: push,
        template_relocations: relocations,
        slots: [Some(slot), Some(slot)],
    })
}

/// Stable owner frame for one charged fixed-Program preparation.
///
/// The activation Context owns this value outside the movable compiler.
/// A bound Program borrows the installed entry and the leased slot here
/// through its device fence.
pub struct Preparation<'a> {
    pub(crate) template: alloc::rc::Rc<modelos_core::image::activation::resources::TemplateSources<'a>>,
    pub slots: BindingSlots<'a>,
    // One layout per shape for this model, retained with its command source.
    pub(crate) hybrid_layouts: UnsafeCell<Vec<crate::qwen3_5::workspace::Layout>>,
}

/// Regions owned by a prepared Program.
pub(crate) struct StepStorage {
    pub frame: usize,
    pub bytes: usize,
}
impl StepStorage {
    pub(crate) fn new<T>() -> Self {
        let frame = (Timing::BYTES as usize).next_multiple_of(core::mem::align_of::<T>());
        Self {
            frame,
            bytes: (frame + core::mem::size_of::<T>()).next_multiple_of(8),
        }
    }
}
impl<'a> Preparation<'a> {
    pub fn new(preparation: PreparationHandoff<'a>) -> Result<Self> {
        let PreparationHandoff { template, slots } = preparation;
        let [first, second] = slots;
        Ok(Self {
            template,
            slots: BindingSlots::new(first.ok_or(Error::Invalid)?, second),
            hybrid_layouts: UnsafeCell::new(Vec::new()),
        })
    }
}
