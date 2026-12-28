#![no_std]
#![forbid(unsafe_code)]

//! Allocation-free structural parser for the proposed BFOS Binary Artifact v0.
//!
//! This crate validates the container envelope only. It does not authenticate
//! signatures, decode manifests, validate Wasm modules, or load executable code.

use core::convert::TryFrom;

pub const HEADER_SIZE: usize = 68;
pub const DIRECTORY_ENTRY_SIZE: usize = 48;
pub const MAX_CHUNK_ALIGNMENT: u32 = 1 << 20;
pub const MAX_DIRECTORY_ENTRIES: u32 = 65_536;
const MAGIC: &[u8; 8] = b"BFOSBBA\0";
const NO_DIGEST: u32 = u32::MAX;
const CRITICAL_FLAG: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InputTooShort,
    BadMagic,
    UnsupportedVersion,
    InvalidHeaderSize,
    UnsupportedHeaderFlags,
    NonZeroHeaderReserved,
    HeaderCrcMismatch,
    FileSizeMismatch,
    InvalidDirectoryPresence,
    InvalidDirectoryAlignment,
    InvalidDirectoryEntrySize,
    TooManyChunks,
    IntegerOverflow,
    OffsetOutOfRange,
    RangeOutOfBounds,
    NonZeroPadding,
    InvalidChunkFlags,
    UnsupportedCodec,
    NonZeroEntryReserved,
    EmptyChunk,
    InvalidChunkAlignment,
    MisalignedChunkOffset,
    DirectoryOverlapsChunk,
    UnsortedChunks,
    OverlappingChunks,
    UnknownCriticalChunk,
    DuplicateSingletonChunk,
    InvalidManifestRange,
    ManifestRangeMismatch,
    MissingHashChunk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Artifact<'a> {
    bytes: &'a [u8],
    directory_offset: usize,
    directory_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunk<'a> {
    pub kind: [u8; 4],
    pub flags: u32,
    pub offset: u64,
    pub stored_size: u64,
    pub unpacked_size: u64,
    pub alignment: u32,
    pub codec: u16,
    pub digest_index: u32,
    pub payload: &'a [u8],
}

pub struct Chunks<'a> {
    artifact: Artifact<'a>,
    index: usize,
}

impl<'a> Artifact<'a> {
    pub fn chunk_count(&self) -> usize {
        self.directory_count
    }

    pub fn chunks(&self) -> Chunks<'a> {
        Chunks {
            artifact: *self,
            index: 0,
        }
    }

    pub fn manifest(&self) -> Option<&'a [u8]> {
        self.chunks()
            .find(|chunk| chunk.kind == *b"MANF")
            .map(|chunk| chunk.payload)
    }

    pub fn file_size(&self) -> usize {
        self.bytes.len()
    }
}

impl<'a> Iterator for Chunks<'a> {
    type Item = Chunk<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.artifact.directory_count {
            return None;
        }

        let entry_offset = self
            .index
            .checked_mul(DIRECTORY_ENTRY_SIZE)?
            .checked_add(self.artifact.directory_offset)?;
        let entry_end = entry_offset.checked_add(DIRECTORY_ENTRY_SIZE)?;
        let entry = self.artifact.bytes.get(entry_offset..entry_end)?;
        self.index += 1;

        let kind = [entry[0], entry[1], entry[2], entry[3]];
        let flags = read_u32(entry, 4);
        let offset = read_u64(entry, 8);
        let stored_size = read_u64(entry, 16);
        let unpacked_size = read_u64(entry, 24);
        let alignment = read_u32(entry, 32);
        let codec = read_u16(entry, 36);
        let digest_index = read_u32(entry, 40);
        let start = usize::try_from(offset).ok()?;
        let size = usize::try_from(stored_size).ok()?;
        let end = start.checked_add(size)?;
        let payload = self.artifact.bytes.get(start..end)?;

        Some(Chunk {
            kind,
            flags,
            offset,
            stored_size,
            unpacked_size,
            alignment,
            codec,
            digest_index,
            payload,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.artifact.directory_count - self.index;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for Chunks<'_> {}

/// Validate a complete BBA v0 container without allocating or executing payloads.
pub fn parse(bytes: &[u8]) -> Result<Artifact<'_>, Error> {
    if bytes.len() < HEADER_SIZE {
        return Err(Error::InputTooShort);
    }
    if &bytes[0..8] != MAGIC {
        return Err(Error::BadMagic);
    }
    if read_u16(bytes, 8) != 0 || read_u16(bytes, 10) != 0 {
        return Err(Error::UnsupportedVersion);
    }
    if read_u32(bytes, 12) != HEADER_SIZE as u32 {
        return Err(Error::InvalidHeaderSize);
    }
    if read_u32(bytes, 16) != 0 {
        return Err(Error::UnsupportedHeaderFlags);
    }
    if read_u32(bytes, 64) != 0 {
        return Err(Error::NonZeroHeaderReserved);
    }
    if crc32c_header(&bytes[..HEADER_SIZE]) != read_u32(bytes, 60) {
        return Err(Error::HeaderCrcMismatch);
    }

    let declared_file_size = read_u64(bytes, 20);
    if u64::try_from(bytes.len()).map_err(|_| Error::OffsetOutOfRange)? != declared_file_size {
        return Err(Error::FileSizeMismatch);
    }

    let directory_offset = read_u64(bytes, 28);
    let directory_count = read_u32(bytes, 36);
    if read_u32(bytes, 40) != DIRECTORY_ENTRY_SIZE as u32 {
        return Err(Error::InvalidDirectoryEntrySize);
    }

    if directory_count > MAX_DIRECTORY_ENTRIES {
        return Err(Error::TooManyChunks);
    }

    let manifest_offset = read_u64(bytes, 44);
    let manifest_size = read_u64(bytes, 52);
    if (manifest_offset == 0) != (manifest_size == 0) {
        return Err(Error::InvalidManifestRange);
    }

    if directory_count == 0 {
        if directory_offset != 0 {
            return Err(Error::InvalidDirectoryPresence);
        }
        if manifest_offset != 0 {
            return Err(Error::ManifestRangeMismatch);
        }
        if !all_zero(&bytes[HEADER_SIZE..]) {
            return Err(Error::NonZeroPadding);
        }
        return Ok(Artifact {
            bytes,
            directory_offset: 0,
            directory_count: 0,
        });
    }

    if directory_offset == 0 {
        return Err(Error::InvalidDirectoryPresence);
    }
    if directory_offset < HEADER_SIZE as u64 || directory_offset & 7 != 0 {
        return Err(Error::InvalidDirectoryAlignment);
    }

    let directory_bytes = u64::from(directory_count)
        .checked_mul(DIRECTORY_ENTRY_SIZE as u64)
        .ok_or(Error::IntegerOverflow)?;
    let (directory_start, directory_end) =
        checked_range(directory_offset, directory_bytes, bytes.len())?;
    if !all_zero(&bytes[HEADER_SIZE..directory_start]) {
        return Err(Error::NonZeroPadding);
    }

    let count = usize::try_from(directory_count).map_err(|_| Error::OffsetOutOfRange)?;
    let mut previous_offset = 0u64;
    let mut previous_end = directory_end;
    let mut manifest_seen = false;
    let mut hash_seen = false;
    let mut sign_seen = false;
    let mut digest_reference_seen = false;

    for index in 0..count {
        let entry_offset = index
            .checked_mul(DIRECTORY_ENTRY_SIZE)
            .and_then(|value| value.checked_add(directory_start))
            .ok_or(Error::IntegerOverflow)?;
        let entry_end = entry_offset
            .checked_add(DIRECTORY_ENTRY_SIZE)
            .ok_or(Error::IntegerOverflow)?;
        let entry = bytes
            .get(entry_offset..entry_end)
            .ok_or(Error::RangeOutOfBounds)?;

        let kind = [entry[0], entry[1], entry[2], entry[3]];
        let flags = read_u32(entry, 4);
        let chunk_offset = read_u64(entry, 8);
        let stored_size = read_u64(entry, 16);
        let unpacked_size = read_u64(entry, 24);
        let alignment = read_u32(entry, 32);
        let codec = read_u16(entry, 36);
        let reserved = read_u16(entry, 38);
        let digest_index = read_u32(entry, 40);
        let reserved2 = read_u32(entry, 44);

        if flags & !CRITICAL_FLAG != 0 {
            return Err(Error::InvalidChunkFlags);
        }
        if reserved != 0 || reserved2 != 0 {
            return Err(Error::NonZeroEntryReserved);
        }
        if codec != 0 || unpacked_size != stored_size {
            return Err(Error::UnsupportedCodec);
        }
        if stored_size == 0 {
            return Err(Error::EmptyChunk);
        }
        if alignment == 0 || alignment > MAX_CHUNK_ALIGNMENT || !alignment.is_power_of_two() {
            return Err(Error::InvalidChunkAlignment);
        }
        if chunk_offset & (u64::from(alignment) - 1) != 0 {
            return Err(Error::MisalignedChunkOffset);
        }
        if chunk_offset < u64::try_from(directory_end).map_err(|_| Error::OffsetOutOfRange)? {
            return Err(Error::DirectoryOverlapsChunk);
        }
        if index != 0 && chunk_offset < previous_offset {
            return Err(Error::UnsortedChunks);
        }

        let (chunk_start, chunk_end) = checked_range(chunk_offset, stored_size, bytes.len())?;
        if chunk_start < previous_end {
            return Err(Error::OverlappingChunks);
        }
        if !all_zero(&bytes[previous_end..chunk_start]) {
            return Err(Error::NonZeroPadding);
        }

        if !is_known_chunk(&kind) && flags & CRITICAL_FLAG != 0 {
            return Err(Error::UnknownCriticalChunk);
        }

        if kind == *b"MANF" {
            if manifest_seen {
                return Err(Error::DuplicateSingletonChunk);
            }
            manifest_seen = true;
            if manifest_offset != chunk_offset || manifest_size != stored_size {
                return Err(Error::ManifestRangeMismatch);
            }
        } else if kind == *b"HASH" {
            if hash_seen {
                return Err(Error::DuplicateSingletonChunk);
            }
            hash_seen = true;
        } else if kind == *b"SIGN" {
            if sign_seen {
                return Err(Error::DuplicateSingletonChunk);
            }
            sign_seen = true;
        }

        if digest_index != NO_DIGEST {
            digest_reference_seen = true;
        }

        previous_offset = chunk_offset;
        previous_end = chunk_end;
    }

    if !all_zero(&bytes[previous_end..]) {
        return Err(Error::NonZeroPadding);
    }
    if manifest_offset != 0 && !manifest_seen {
        return Err(Error::ManifestRangeMismatch);
    }
    if manifest_offset == 0 && manifest_seen {
        return Err(Error::ManifestRangeMismatch);
    }
    if digest_reference_seen && !hash_seen {
        return Err(Error::MissingHashChunk);
    }

    Ok(Artifact {
        bytes,
        directory_offset: directory_start,
        directory_count: count,
    })
}

fn checked_range(offset: u64, size: u64, file_len: usize) -> Result<(usize, usize), Error> {
    let end = offset.checked_add(size).ok_or(Error::IntegerOverflow)?;
    let start = usize::try_from(offset).map_err(|_| Error::OffsetOutOfRange)?;
    let end = usize::try_from(end).map_err(|_| Error::OffsetOutOfRange)?;
    if end > file_len || start > end {
        return Err(Error::RangeOutOfBounds);
    }
    Ok((start, end))
}

fn all_zero(bytes: &[u8]) -> bool {
    bytes.iter().all(|byte| *byte == 0)
}

fn is_known_chunk(kind: &[u8; 4]) -> bool {
    kind == b"MANF"
        || kind == b"NATV"
        || kind == b"RELO"
        || kind == b"PORT"
        || kind == b"DEPS"
        || kind == b"CAPR"
        || kind == b"SIGN"
        || kind == b"HASH"
        || kind == b"DBUG"
        || kind == b"SRCM"
        || kind == b"DATA"
        || kind == b"SBOM"
}

fn crc32c_header(header: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for (index, byte) in header.iter().enumerate() {
        let value = if (60..64).contains(&index) { 0 } else { *byte };
        crc ^= u32::from(value);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0x82F6_3B78 } else { 0 };
        }
    }
    !crc
}

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
        bytes[offset + 4],
        bytes[offset + 5],
        bytes[offset + 6],
        bytes[offset + 7],
    ])
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec;

    const GOLDEN: [u8; 124] = [
        0x42, 0x46, 0x4F, 0x53, 0x42, 0x42, 0x41, 0x00, 0x00, 0x00, 0x00, 0x00, 0x44, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x7C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x48, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x30, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x21, 0xBB, 0x68, 0x0D, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x44, 0x41, 0x54,
        0x41, 0x00, 0x00, 0x00, 0x00, 0x78, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00,
        0x54, 0x45, 0x53, 0x54,
    ];

    fn write_u16(bytes: &mut [u8], offset: usize, value: u16) {
        bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn write_u32(bytes: &mut [u8], offset: usize, value: u32) {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn write_u64(bytes: &mut [u8], offset: usize, value: u64) {
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn refresh_crc(bytes: &mut [u8]) {
        bytes[60..64].fill(0);
        let crc = crc32c_header(&bytes[..HEADER_SIZE]);
        write_u32(bytes, 60, crc);
    }

    fn crc32c(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for byte in bytes {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ if crc & 1 != 0 { 0x82F6_3B78 } else { 0 };
            }
        }
        !crc
    }

    #[test]
    fn parses_golden_vector() {
        let artifact = parse(&GOLDEN).expect("golden vector must parse");
        assert_eq!(artifact.file_size(), 124);
        assert_eq!(artifact.chunk_count(), 1);
        let chunk = artifact.chunks().next().expect("one DATA chunk");
        assert_eq!(chunk.kind, *b"DATA");
        assert_eq!(chunk.payload, b"TEST");
        assert_eq!(chunk.offset, 120);
        assert!(artifact.manifest().is_none());
    }

    #[test]
    fn crc32c_check_value_matches_standard_vector() {
        assert_eq!(crc32c(b"123456789"), 0xE306_9283);
    }


    #[test]
    fn rejects_bad_magic() {
        let mut bytes = GOLDEN;
        bytes[0] ^= 1;
        assert_eq!(parse(&bytes), Err(Error::BadMagic));
    }

    #[test]
    fn rejects_unsupported_version() {
        let mut bytes = GOLDEN;
        write_u16(&mut bytes, 8, 1);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::UnsupportedVersion));
    }

    #[test]
    fn rejects_invalid_header_size() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 12, 72);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::InvalidHeaderSize));
    }

    #[test]
    fn rejects_file_size_mismatch() {
        let mut bytes = GOLDEN;
        write_u64(&mut bytes, 20, 123);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::FileSizeMismatch));
    }

    #[test]
    fn rejects_misaligned_directory() {
        let mut bytes = GOLDEN;
        write_u64(&mut bytes, 28, 70);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::InvalidDirectoryAlignment));
    }

    #[test]
    fn rejects_nonzero_header_reserved_field() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 64, 1);
        assert_eq!(parse(&bytes), Err(Error::NonZeroHeaderReserved));
    }

    #[test]
    fn rejects_excessive_directory_count() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 36, MAX_DIRECTORY_ENTRIES + 1);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::TooManyChunks));
    }

    #[test]
    fn rejects_truncated_header() {
        assert_eq!(parse(&GOLDEN[..67]), Err(Error::InputTooShort));
    }

    #[test]
    fn rejects_corrupt_header_crc() {
        let mut bytes = GOLDEN;
        bytes[60] ^= 1;
        assert_eq!(parse(&bytes), Err(Error::HeaderCrcMismatch));
    }

    #[test]
    fn rejects_nonzero_padding() {
        let mut bytes = GOLDEN;
        bytes[68] = 1;
        assert_eq!(parse(&bytes), Err(Error::NonZeroPadding));
    }

    #[test]
    fn rejects_wrong_directory_entry_size() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 40, 44);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::InvalidDirectoryEntrySize));
    }

    #[test]
    fn rejects_unknown_header_flags() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 16, 1);
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::UnsupportedHeaderFlags));
    }

    #[test]
    fn rejects_unknown_entry_flag_bits() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 76, 2);
        assert_eq!(parse(&bytes), Err(Error::InvalidChunkFlags));
    }

    #[test]
    fn rejects_unknown_critical_chunk() {
        let mut bytes = GOLDEN;
        bytes[72..76].copy_from_slice(b"UNKN");
        write_u32(&mut bytes, 76, CRITICAL_FLAG);
        assert_eq!(parse(&bytes), Err(Error::UnknownCriticalChunk));
    }

    #[test]
    fn accepts_unknown_noncritical_chunk() {
        let mut bytes = GOLDEN;
        bytes[72..76].copy_from_slice(b"UNKN");
        let artifact = parse(&bytes).expect("unknown noncritical chunks are skippable");
        assert_eq!(artifact.chunk_count(), 1);
    }

    #[test]
    fn rejects_unsupported_codec() {
        let mut bytes = GOLDEN;
        write_u16(&mut bytes, 108, 1);
        assert_eq!(parse(&bytes), Err(Error::UnsupportedCodec));
    }

    #[test]
    fn rejects_misaligned_payload() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 104, 16);
        assert_eq!(parse(&bytes), Err(Error::MisalignedChunkOffset));
    }

    #[test]
    fn rejects_out_of_bounds_payload() {
        let mut bytes = GOLDEN;
        write_u64(&mut bytes, 80, 124);
        assert_eq!(parse(&bytes), Err(Error::RangeOutOfBounds));
    }

    #[test]
    fn rejects_missing_hash_table_for_digest_reference() {
        let mut bytes = GOLDEN;
        write_u32(&mut bytes, 112, 0);
        assert_eq!(parse(&bytes), Err(Error::MissingHashChunk));
    }

    #[test]
    fn rejects_overlapping_chunks() {
        let mut bytes = vec![0u8; 174];
        bytes[0..8].copy_from_slice(MAGIC);
        write_u32(&mut bytes, 12, HEADER_SIZE as u32);
        write_u64(&mut bytes, 20, 174);
        write_u64(&mut bytes, 28, 72);
        write_u32(&mut bytes, 36, 2);
        write_u32(&mut bytes, 40, DIRECTORY_ENTRY_SIZE as u32);

        let first = 72;
        bytes[first..first + 4].copy_from_slice(b"DATA");
        write_u64(&mut bytes, first + 8, 168);
        write_u64(&mut bytes, first + 16, 4);
        write_u64(&mut bytes, first + 24, 4);
        write_u32(&mut bytes, first + 32, 1);
        write_u32(&mut bytes, first + 40, NO_DIGEST);

        let second = first + DIRECTORY_ENTRY_SIZE;
        bytes[second..second + 4].copy_from_slice(b"DEPS");
        write_u64(&mut bytes, second + 8, 170);
        write_u64(&mut bytes, second + 16, 4);
        write_u64(&mut bytes, second + 24, 4);
        write_u32(&mut bytes, second + 32, 1);
        write_u32(&mut bytes, second + 40, NO_DIGEST);

        bytes[168..174].copy_from_slice(b"abcdef");
        refresh_crc(&mut bytes);
        assert_eq!(parse(&bytes), Err(Error::OverlappingChunks));
    }
}
