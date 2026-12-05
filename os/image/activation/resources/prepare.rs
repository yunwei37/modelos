// SPDX-License-Identifier: MIT
//! Actual backing and Mapping owner for fixed program preparation storage.
//! The model supplies only geometry; this owner retains every accepted
//! Object/VA/MMU capability through completion, refusal, or real retirement.
use super::plan::{PrepareRequirements, RegionRequirement, PREPARE_BACKINGS};
use crate::{
    gpu::{
        device::{slots::SlotStep, space::Space},
        program::{CoherentFlag, CopyOperands, CopySlot, ProgramTemplate, RelocationSlot, Sequence, Stream, TemplateStorage},
    },
    image::activation::retirement::Allocation,
    memory::{CoherentRam, Kind, MemoryRegion, Tier},
    model::{program::SlotStorage, PreparationHandoff, PreparationSlot},
    platform::objects,
    resources::SlotBatch,
    Error, Result,
};
use core::{cell::UnsafeCell, mem, ptr};
use alloc::{collections::{btree_map::Entry, BTreeMap}, rc::Rc, vec::Vec};

type Regions = Rc<UnsafeCell<Vec<Option<MemoryRegion<CoherentRam>>>>>;

/// The retained command image and its backend's binding ports.
pub enum ProgramImage<'a> {
    Native(alloc::boxed::Box<ProgramTemplate<'a>>),
    Vendor(u64, Vec<CopySlot>),
}

/// Image-local CPU template sources owned and charged by C7, independent of device slots.
/// Only the serialized preparation owner allocates; retirement follows drainage.
pub struct TemplateSources<'a> {
    free: core::cell::UnsafeCell<TemplateStorage<'a>>,
    pub cache: UnsafeCell<BTreeMap<crate::model::graph::TemplateKey, ProgramImage<'a>>>,
    ram: Regions,
}
impl<'a> TemplateSources<'a> {
    pub fn new(initial: TemplateStorage<'a>) -> Self {
        Self { free: core::cell::UnsafeCell::new(initial), cache: UnsafeCell::new(BTreeMap::new()),
            ram: Rc::new(UnsafeCell::new((0..PREPARE_BACKINGS).map(|_| None).collect())) }
    }
    /// Select the Image's installed native source or driver graph.
    /// # Safety
    /// The serialized owner excludes cache mutation through every borrowed reader.
    pub unsafe fn cached(&self, key: &crate::model::graph::TemplateKey,
        vendor: Option<&mut dyn Stream>, wait: Option<&CoherentFlag<'_>>, copies: &[CopyOperands],
    ) -> Result<(Option<&ProgramTemplate<'a>>, Option<(&mut Vec<CopySlot>, bool)>)> {
        let cache = &mut *self.cache.get();
        let id = cache.len() as u64 + 1;
        let image = match cache.entry(*key) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) if vendor.is_some() => entry.insert(ProgramImage::Vendor(id, Vec::new())),
            _ => return Ok((None, None)),
        };
        Ok(match image {
            ProgramImage::Native(program) => (Some(program), None),
            ProgramImage::Vendor(id, ports) if vendor.is_some() => {
                let ready = vendor.unwrap().select(*id, wait, ports, copies)?;
                (None, Some((ports, ready)))
            }
            _ => (None, None),
        })
    }

    /// Finish a recording into the selected backend's retained command source.
    /// # Safety
    /// The recording and COPY ports belong to this exclusively borrowed entry.
    pub unsafe fn finish_recording(
        &self, sequence: Sequence<'_>, ports: &[CopySlot],
        vendor: &mut Option<(&mut Vec<CopySlot>, bool)>, key: crate::model::graph::TemplateKey,
    ) -> Result<Option<&ProgramTemplate<'a>>> {
        if let Some((bindings, _)) = vendor {
            sequence.finish_stream()?;
            bindings.clear();
            bindings.extend_from_slice(ports);
            Ok(None)
        } else {
            self.install(&sequence.finish_template()?, key).map(Some)
        }
    }

    /// Retain this shape in C7-owned source storage, independently of its slot.
    /// # Safety
    /// The serialized source allocator retains C7 and the CPU source through template readers; current Mappings stay
    /// with each bound Step through its device fence; COPY ports belong to this recording.
    pub unsafe fn install(
        &self,
        recorded: &ProgramTemplate<'_>,
        key: crate::model::graph::TemplateKey,
    ) -> Result<&ProgramTemplate<'a>> {
        let cache = &mut *self.cache.get();
        let storage = self.allocate((recorded.descriptors.len(), recorded.push_words.len(), recorded.relocations.len()))?;
        let installed = ProgramTemplate::retain(recorded, storage);
        let ProgramImage::Native(program) = cache.entry(key).or_insert(ProgramImage::Native(alloc::boxed::Box::new(installed))) else { unreachable!() };
        Ok(program)
    }
    /// Retain a disjoint source range before its first binding. The existing
    /// activation grant owns the initial range; new Program Objects join its RAM floor.
    /// # Safety
    /// The C7 owner acts for its Instance and retains Objects and CPU aliases
    /// through every installed template and Step, excluding concurrent allocation.
    pub unsafe fn allocate(&self, (descriptors, p, r): (usize, usize, usize)) -> Result<TemplateStorage<'a>> {
        let d = descriptors.next_multiple_of(256);
        let memory = &mut *self.free.get();
        if d > memory.descriptors.len() || p > memory.push_words.len() || r > memory.relocations.len() {
            let at = (d + p * 4).next_multiple_of(mem::align_of::<RelocationSlot>());
            let bytes = at + r * mem::size_of::<RelocationSlot>();
            let ram = &mut *self.ram.get();
            let index = ram.len();
            allocate_region(ram, index, bytes as u64, 256)?;
            let cpu = ram[index].as_ref().unwrap().pointer();
            *memory = TemplateStorage {
                descriptors: core::slice::from_raw_parts_mut(cpu, d),
                push_words: core::slice::from_raw_parts_mut(cpu.add(d).cast(), p),
                relocations: core::slice::from_raw_parts_mut(cpu.add(at).cast(), r),
            };
        }
        let (descriptors, free_descriptors) = mem::take(&mut memory.descriptors).split_at_mut(d);
        let (push_words, free_push) = mem::take(&mut memory.push_words).split_at_mut(p);
        let (relocations, free_relocations) = mem::take(&mut memory.relocations).split_at_mut(r);
        *memory = TemplateStorage { descriptors: free_descriptors, push_words: free_push, relocations: free_relocations };
        Ok(TemplateStorage { descriptors, push_words, relocations })
    }
    /// # Safety
    /// All model views and accepted readers have drained before C7 retirement.
    pub unsafe fn retire(&self) -> Result<()> {
        (&mut *self.cache.get()).clear();
        retire_regions(&mut *self.ram.get(), PREPARE_BACKINGS)
    }
}

#[must_use = "Retain every preparation Object and Mapping through its last user"]
pub(crate) struct PrepareBackings {
    requirements: PrepareRequirements,
    ram: Regions,
    allocations: &'static mut [Allocation; PREPARE_BACKINGS],
    map: SlotStep,
    sources: Option<alloc::rc::Rc<TemplateSources<'static>>>,
}

impl PrepareBackings {
    /// Allocate every requested cold-start backing in the canonical object
    /// table and reserve its VA before returning a realized exact grant.
    /// A refusal returns this same partial owner for fenced retirement.
    ///
    /// # Safety
    /// The serialized Image owner and its live Space. No Mapping user exists.
    /// `allocations` is initialized in the same pinned metadata through retirement.
    pub(super) unsafe fn allocate(
        requirements: PrepareRequirements,
        space: &mut Space<'_>,
        allocations: &'static mut [Allocation; PREPARE_BACKINGS],
    ) -> core::result::Result<Self, (Error, Self)> {
        let mut this = Self {
            requirements,
            ram: Rc::new(UnsafeCell::new((0..PREPARE_BACKINGS).map(|_| None).collect())),
            allocations,
            map: SlotStep::default(),
            sources: None,
        };
        let mut allocate = || -> Result<()> {
            for (index, backing) in requirements.backings.into_iter().enumerate() {
                let Some(backing) = backing else { continue };
                let alignment = backing.ask.alignment;
                let id = match backing.tier {
                    Tier::Ram => {
                        let id = allocate_region(&mut *this.ram.get(), index, backing.ask.bytes, alignment).map_err(|_| Error::Capacity)?;
                        this.allocations[index].id = Some(id);
                        id
                    }
                    Tier::Vram => {
                        let id = space
                            .allocate(Kind::Program, Tier::Vram, backing.ask.bytes, alignment)
                            .map_err(|_| Error::Capacity)?;
                        this.allocations[index].adopt(id);
                        id
                    }
                    Tier::Disk => return Err(Error::State),
                };
                this.allocations[index].reservation = Some(
                    space.reserve_object(id, alignment).map_err(|_| Error::Capacity)?,
                );
            }
            Ok(())
        };
        if let Err(error) = allocate() {
            return Err((error, this));
        }
        Ok(this)
    }

    /// Progress at most the owners' existing MMU map Steps. Readiness still
    /// comes only after every map and the Resources initialization fence.
    pub(super) unsafe fn poll(&mut self, space: &mut Space<'_>) -> Result<bool> {
        let batch = SlotBatch::new(self.allocations.as_mut_ptr(), 0, PREPARE_BACKINGS);
        self.map.map(batch, space)
    }

    /// Borrow this grant's fenced regions after preceding model views and
    /// accepted readers drain. The serialized owner retains this backing and
    /// excludes other CPU writers through the returned Binding's full lifetime.
    pub(crate) unsafe fn handoff(&mut self) -> Result<PreparationHandoff<'static>> {
        let mappings = core::array::from_fn(|index| {
            self.allocations[index]
                .mapped
                .as_ref()
                .map_or(ptr::null(), |mapped| mapped.mapping() as *const _)
        });
        let requirements = self.requirements;
        let mut slot = |declared: super::plan::SlotRequirements| Ok::<_, Error>(PreparationSlot {
                storage: SlotStorage {
                    rows: mapped_range(declared.rows, &mappings),
                    descriptor_source: (declared.descriptor_source.bytes != 0).then(|| mapped_range(declared.descriptor_source, &mappings)),
                    descriptors: mapped_range(declared.descriptors, &mappings),
                    push: mapped_range(declared.push, &mappings),
                    readback: mapped_range(declared.readback, &mappings),
                    signal: mapped_range(declared.signal, &mappings),
                    extra: (declared.extra.bytes != 0).then(|| mapped_range(declared.extra, &mappings)),
                },
                rows: alias(declared.rows, &mut *self.ram.get())?,
                descriptor_source: alias(declared.descriptor_source, &mut *self.ram.get())?,
                push: alias(declared.push, &mut *self.ram.get())?,
                readback: alias(declared.readback, &mut *self.ram.get())?,
                signal: alias(declared.signal, &mut *self.ram.get())?,
                relocations: alias(declared.relocations, &mut *self.ram.get())?,
                extra: alias(declared.extra, &mut *self.ram.get())?,
            });
        let slots = (slot(requirements.slots.0)?, requirements.slots.1.map(&mut slot).transpose()?);
        if self.sources.is_none() {
            self.sources = Some(Rc::new(TemplateSources { cache: UnsafeCell::new(BTreeMap::new()), free: UnsafeCell::new(TemplateStorage {
                descriptors: alias(requirements.template_descriptors, &mut *self.ram.get())?,
                push_words: alias(requirements.template_push, &mut *self.ram.get())?,
                relocations: alias(requirements.template_relocations, &mut *self.ram.get())?,
            }), ram: self.ram.clone() }));
        }
        Ok(PreparationHandoff {
            template: self.sources.as_ref().unwrap().clone(),
            slots,
        })
    }

    /// One retained Mapping per charged backing, independent of how many
    /// logical preparation regions borrow it. These are the exact mappings a
    /// retained Program submission must keep alongside its other resources.
    pub(crate) fn mapping_count(&self) -> usize {
        self.requirements.backings.iter().flatten().count()
    }

    /// Borrow every actual fenced backing Mapping once, in backing order.
    /// Empty backing slots remain empty so the caller can preserve the grant's
    /// canonical indices without duplicating coallocated logical regions.
    pub(crate) unsafe fn mappings(
        &self,
    ) -> Result<[Option<&'static crate::gpu::page_tables::Mapping>; PREPARE_BACKINGS]> {
        let mut mappings = [None; PREPARE_BACKINGS];
        for (index, backing) in self.requirements.backings.iter().enumerate() {
            if backing.is_none() {
                continue;
            }
            let mapping = self.allocations[index]
                .mapped
                .as_ref()
                .ok_or(Error::State)?
                .mapping() as *const crate::gpu::page_tables::Mapping;
            mappings[index] = Some(&*mapping);
        }
        Ok(mappings)
    }

    /// Retire actual mappings before RAM pins or direct VRAM grants. Every
    /// refusal leaves the original owner in this same slot for retry.
    pub(super) unsafe fn retire(
        &mut self,
        space: &mut Space<'_>,
    ) -> Result<bool> {
        let batch = SlotBatch::new(self.allocations.as_mut_ptr(), 0, PREPARE_BACKINGS);
        if !self.map.unmap(batch, space)? {
            return Ok(false);
        }
        if let Some(sources) = &self.sources { sources.retire().map_err(|_| Error::Engine)?; }
        retire_regions(&mut *self.ram.get(), 0).map_err(|_| Error::Engine)?;
        self.sources = None;
        Ok(true)
    }
}

// C7 owns initial and additional execution RAM in this same region list.
// Program sources are charged Objects, rather than optional prefix/tier caches.
unsafe fn allocate_region(ram: &mut Vec<Option<MemoryRegion<CoherentRam>>>, index: usize, bytes: u64, alignment: u64) -> Result<crate::memory::ObjectId> {
    let buffer = MemoryRegion::allocate(Kind::Program, bytes, alignment)?;
    if index < PREPARE_BACKINGS {
        ptr::write_bytes(buffer.pointer(), 0, bytes as usize);
    }
    let id = buffer.object();
    ram.resize_with(ram.len().max(index + 1), || None);
    ram[index] = Some(buffer);
    Ok(id)
}

unsafe fn retire_regions(ram: &mut Vec<Option<MemoryRegion<CoherentRam>>>, from: usize) -> Result<()> {
    for region in &mut ram[from..] { MemoryRegion::retire_slot(region)?; }
    ram.truncate(PREPARE_BACKINGS);
    Ok(())
}

unsafe fn mapped_range<'a>(
    region: RegionRequirement,
    mappings: &[*const crate::gpu::page_tables::Mapping; PREPARE_BACKINGS],
) -> crate::memory::state::transfer::MappedRange<'a> {
    crate::memory::state::transfer::MappedRange::new(
        &*mappings[region.backing as usize], region.offset, region.bytes,
    )
}

unsafe fn alias<T>(
    region: RegionRequirement,
    ram: &mut [Option<MemoryRegion<CoherentRam>>],
) -> Result<&'static mut [T]> {
    if region.bytes == 0 {
        return Ok(core::slice::from_raw_parts_mut(ptr::NonNull::<T>::dangling().as_ptr(), 0));
    }
    let backing = ram[region.backing as usize].as_mut().ok_or(Error::State)?;
    let mut region = backing.slice_mut(region.offset, region.bytes);
    Ok(core::slice::from_raw_parts_mut(region.cpu_mut().cast(), region.bytes() as usize / mem::size_of::<T>()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Ask;

    fn region(backing: u8, offset: u64, bytes: u64) -> RegionRequirement {
        RegionRequirement { backing, offset, bytes }
    }

    fn requirements(backings: [Option<super::super::plan::BackingRequirement>; PREPARE_BACKINGS]) -> PrepareRequirements {
        PrepareRequirements {
            template_descriptors: RegionRequirement::default(),
            template_push: RegionRequirement::default(),
            template_relocations: RegionRequirement::default(),
            slots: (Default::default(), None),
            backings,
        }
    }

    fn owner(requirements: PrepareRequirements) -> PrepareBackings {
        PrepareBackings {
            requirements,
            ram: Rc::new(UnsafeCell::new((0..PREPARE_BACKINGS).map(|_| None).collect())),
            allocations: alloc::boxed::Box::leak(alloc::boxed::Box::new(core::array::from_fn(|_| Allocation::default()))),
            map: SlotStep::default(),
            sources: None,
        }
    }

    fn backing(tier: Tier) -> Option<super::super::plan::BackingRequirement> {
        Some(super::super::plan::BackingRequirement {
            tier,
            ask: Ask::from((4096, 4096)),
        })
    }

    #[test]
    fn moving_preparation_keeps_the_original_mapping_slots() {
        let original = owner(requirements([None, None]));
        let slots = original.allocations.as_ptr();
        let mut moved = alloc::boxed::Box::new(original);
        assert_eq!(moved.allocations.as_ptr(), slots);
        assert_eq!(moved.requirements.slots.0, Default::default());
        assert!(moved.requirements.slots.1.is_none());
    }

    #[test]
    fn mappings_refuse_a_backing_that_is_not_mapped_yet() {
        let empty = owner(requirements([None, None]));
        assert_eq!(empty.mapping_count(), 0);
        assert!(unsafe { empty.mappings() }.unwrap().iter().all(Option::is_none));
        let unmapped = owner(requirements([backing(Tier::Ram), backing(Tier::Vram)]));
        assert_eq!(unmapped.mapping_count(), 2);
        assert!(matches!(unsafe { unmapped.mappings() }, Err(Error::State)));
    }

    #[test]
    fn fenced_regions_keep_empty_tables_and_their_original_backing() {
        let mut memory = crate::model::program::test_support::Owner::new();
        let ram = memory.map_in(Tier::Ram, 0x400000000, 4096);
        let device = memory.map(0x500000000, 4096);
        let mappings = [&ram as *const _, &device as *const _];
        let empty = unsafe { mapped_range(RegionRequirement::default(), &mappings) };
        assert_eq!((empty.bytes(), empty.mapping().object()), (0, ram.object()));
        let descriptors = unsafe { mapped_range(region(1, 256, 512), &mappings) };
        assert_eq!(descriptors.address(), device.virtual_address() + 256);
        assert_eq!((descriptors.bytes(), descriptors.mapping().object()), (512, device.object()));
        memory.retire(device);
        memory.retire(ram);
    }

    #[test]
    fn alias_borrows_packed_typed_regions_and_keeps_empty_regions() {
        let mut ram = [const { None }; PREPARE_BACKINGS];
        assert!(unsafe { alias::<u32>(region(0, 0, 0), &mut ram) }.unwrap().is_empty());
        let (_pool, mut owner) = with_ram(4096);
        unsafe { objects::with_memory(|memory| memory.act_for(1)) };
        let empty = core::alloc::Layout::new::<()>();
        owner.requirements = PrepareRequirements::from_layout(crate::model::PreparationLayout {
            template_descriptors: core::alloc::Layout::array::<u8>(3).unwrap(),
            template_push: core::alloc::Layout::array::<u32>(3).unwrap(),
            template_relocations: core::alloc::Layout::array::<RelocationSlot>(0).unwrap(),
            slots: (crate::model::PreparationSlotLayout {
                rows: empty, descriptor_source: empty, descriptors: empty, push: empty,
                readback: empty, signal: empty, relocations: empty, extra: empty,
            }, None),
        }).unwrap();
        let base = unsafe { (&*owner.ram.get())[0].as_ref().unwrap().pointer() };
        unsafe { ptr::write_bytes(base, 0xAA, 4096) };
        let requirements = owner.requirements;
        let borrow_sources = || Rc::new(TemplateSources { cache: UnsafeCell::new(BTreeMap::new()), ram: owner.ram.clone(), free: UnsafeCell::new(unsafe { TemplateStorage {
            descriptors: alias(requirements.template_descriptors, &mut *owner.ram.get()).unwrap(),
            push_words: alias(requirements.template_push, &mut *owner.ram.get()).unwrap(),
            relocations: alias(requirements.template_relocations, &mut *owner.ram.get()).unwrap(),
        } }) });
        let sources = borrow_sources();
        let template = unsafe { &mut *sources.free.get() };
        assert_eq!(template.descriptors.as_ptr(), base.cast_const());
        template.descriptors.fill(0x11);
        template.push_words.fill(0x22334455);
        let bytes = unsafe { core::slice::from_raw_parts(base, 4096) };
        assert_eq!(&bytes[..4], &[0x11, 0x11, 0x11, 0xAA]);
        assert_eq!(&bytes[4..8], &0x22334455u32.to_ne_bytes());
        let first = unsafe { sources.allocate((512, 32, 1)) }.unwrap();
        first.descriptors.fill(0x6c);
        let second = unsafe { sources.allocate((256, 16, 1)) }.unwrap();
        unsafe { objects::with_memory(|m| m.replace_ram_shares(alloc::vec![(1, m.owned(1, Tier::Ram).1)])) };
        assert!(matches!(unsafe { sources.allocate((2 << 20, 16, 1)) }, Err(Error::Capacity)));
        let third = unsafe { sources.allocate((256, 16, 1)) }.unwrap();
        assert!(first.descriptors.iter().all(|&byte| byte == 0x6c));
        let objects: alloc::vec::Vec<_> = unsafe { &*sources.ram.get() }.iter().flatten().map(|r| r.object()).collect();
        assert!(unsafe { objects::with_memory(|m| objects[1..].iter().all(|&id| m.owner(id) == Ok(1) && m.get(id).unwrap().location.tier == Tier::Ram)) });
        drop((first, second, third));
        unsafe { sources.retire() }.unwrap();
        let fresh = borrow_sources();
        assert!(unsafe { &*fresh.cache.get() }.is_empty());
        assert_eq!(unsafe { &*fresh.free.get() }.descriptors.as_ptr(), base.cast_const());
        assert!(unsafe { objects::with_memory(|m| objects[1..].iter().all(|&id| m.get(id).is_err())) });
        unsafe { retire_regions(&mut *owner.ram.get(), 0) }.unwrap();
        assert!(unsafe { objects::with_memory(|m| objects.iter().all(|&id| m.get(id).is_err())) });
    }

    fn with_ram(bytes: u64) -> (objects::HostPool, PrepareBackings) {
        let pool = objects::HostPool::new(1 << 20);
        let mut owner = owner(requirements([backing(Tier::Ram), None]));
        let buffer = unsafe { MemoryRegion::allocate(Kind::Program, bytes, 4096) }.unwrap();
        unsafe { (&mut *owner.ram.get())[0] = Some(buffer); }
        (pool, owner)
    }
}
