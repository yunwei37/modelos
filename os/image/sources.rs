// SPDX-License-Identifier: MIT
//! Borrowed MOSCAT02 source catalogue: logical bytes are NOT disk offsets.
//! No filesystem, allocation, Move/queue loop or independent object cache.
use super::{record, records};
use super::{Error, Result};
pub use crate::resources::SourceExtent;
#[derive(Clone, Copy)]
#[repr(C)]
struct Header {
    magic: [u8; 8],
    version: u32,
    header: u32,
    bytes: u64,
    capacity: u64,
    logical: u64,
    extents: u32,
    objects: u32,
    extent_at: u64,
    object_at: u64,
    reserved: [u8; 64],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct SourceObject {
    pub key: [u8; 16],
    pub logical: u64,
    pub bytes: u64,
    pub shape: [u64; 4],
    pub dtype: u32,
    pub kind: u32,
    pub source: u32,
    reserved: u32,
}
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    extents: &'a [[u8; core::mem::size_of::<SourceExtent>()]],
    objects: &'a [[u8; core::mem::size_of::<SourceObject>()]],
    capacity: u64,
}
impl<'a> Sources<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        let h: Header = unsafe { record(data, 0) }?;
        if &h.magic != b"MOSCAT02"
            || h.version != 2
            || h.header != 128
            || h.bytes != data.len() as u64
        {
            return Err(Error::Invalid);
        }
        Ok(Self {
            extents: records(data, h.extent_at, h.extents)?,
            objects: records(data, h.object_at, h.objects)?,
            capacity: h.capacity,
        })
    }
    pub fn capacity(&self) -> u64 {
        self.capacity
    }
    pub fn extent_count(&self) -> u32 {
        self.extents.len() as u32
    }
    pub fn object_count(&self) -> u32 {
        self.objects.len() as u32
    }
    pub fn extent(&self, index: u32) -> Option<SourceExtent> {
        self.extents.get(index as usize).map(|row| unsafe { row.as_ptr().cast::<SourceExtent>().read_unaligned() })
    }
    pub fn object(&self, index: u32) -> Option<SourceObject> {
        self.objects.get(index as usize).map(|row| unsafe { row.as_ptr().cast::<SourceObject>().read_unaligned() })
    }
    pub fn find(&self, key: &[u8; 16]) -> Option<SourceObject> {
        self.objects.binary_search_by(|row| row[..16].cmp(key)).ok()
            .and_then(|index| self.object(index as u32))
    }

}
#[cfg(test)]
mod tests {
    use super::*;
    const EXTENT: usize = 24;
    const OBJECT: usize = 80;
    fn put(raw: &mut [u8], at: usize, bytes: &[u8]) {
        raw[at..at + bytes.len()].copy_from_slice(bytes);
    }
    /// One extent covering 4096 logical bytes at physical 512, and the given
    /// (key byte, logical, bytes, kind, shape0) objects, in key order.
    fn catalogue(objects: &[(u8, u64, u64, u32, u64)]) -> std::vec::Vec<u8> {
        let object_at = 128 + EXTENT;
        let total = object_at + objects.len() * OBJECT;
        let mut raw = std::vec![0u8; total];
        put(&mut raw, 0, b"MOSCAT02");
        put(&mut raw, 8, &2u32.to_le_bytes());
        put(&mut raw, 12, &128u32.to_le_bytes());
        put(&mut raw, 16, &(total as u64).to_le_bytes());
        put(&mut raw, 24, &8192u64.to_le_bytes());
        put(&mut raw, 32, &4096u64.to_le_bytes());
        put(&mut raw, 40, &1u32.to_le_bytes());
        put(&mut raw, 44, &(objects.len() as u32).to_le_bytes());
        put(&mut raw, 48, &128u64.to_le_bytes());
        put(&mut raw, 56, &(object_at as u64).to_le_bytes());
        put(&mut raw, 128 + 8, &512u64.to_le_bytes());
        put(&mut raw, 128 + 16, &4096u64.to_le_bytes());
        for (i, &(key, logical, bytes, kind, shape0)) in objects.iter().enumerate() {
            let at = object_at + i * OBJECT;
            raw[at] = key;
            put(&mut raw, at + 16, &logical.to_le_bytes());
            put(&mut raw, at + 24, &bytes.to_le_bytes());
            put(&mut raw, at + 32, &shape0.to_le_bytes());
            let dtype = if kind == 2 { u32::MAX } else { 0 };
            put(&mut raw, at + 64, &dtype.to_le_bytes());
            put(&mut raw, at + 68, &kind.to_le_bytes());
            put(&mut raw, at + 72, &1u32.to_le_bytes());
        }
        raw
    }
    fn good() -> std::vec::Vec<u8> {
        catalogue(&[(1, 0, 1024, 1, 256), (2, 1024, 512, 2, 512)])
    }
    #[test]
    fn a_catalogue_is_found_by_key_and_copies_its_extents() {
        let raw = good();
        let sources = Sources::parse(&raw).unwrap();
        assert_eq!(sources.capacity(), 8192);
        assert_eq!((sources.extent_count(), sources.object_count()), (1, 2));
        let mut key = [0u8; 16];
        key[0] = 2;
        let found = sources.find(&key).unwrap();
        assert_eq!((found.logical, found.bytes, found.kind), (1024, 512, 2));
        key[0] = 3;
        assert!(sources.find(&key).is_none());
        let out = [sources.extent(0).unwrap()];
        assert_eq!(
            (out[0].logical, out[0].physical, out[0].bytes),
            (0, 512, 4096)
        );
    }
    #[test]
    fn a_catalogue_with_a_bad_header_is_rejected() {
        assert!(Sources::parse(&good()[..100]).is_err());
        let mut truncated = good();
        truncated.pop();
        assert!(Sources::parse(&truncated).is_err());
        for (at, value) in [(0usize, b'X'), (8, 3), (12, 64)] {
            let mut raw = good();
            raw[at] = value;
            assert!(Sources::parse(&raw).is_err(), "byte {at}");
        }
    }
    #[test]
    fn catalogue_records_are_bounds_checked_when_read() {
        let raw = good();
        let sources = Sources::parse(&raw).unwrap();
        assert!(sources.object(2).is_none());
        assert!(sources.extent(100).is_none());
        assert!((0..40).map(|i| sources.extent(i)).collect::<Option<alloc::vec::Vec<_>>>().is_none());
    }
}
