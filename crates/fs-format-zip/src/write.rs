//! The writing function: entries in, the bytes of a zip out.
//!
//! Pattern: Guard - what is written must pass the same guard the reader uses, with the same `Limits`; Builder for the container (the `zip` crate
//! behind one function, used unchanged). The bytes are deterministic: fixed times, the order given, a fixed level, no extra fields.

use std::collections::HashSet;
use std::io::{Cursor, Write};

use fs_lib_archive_guard::{Limits, Refusal, check};
use zip::write::{SimpleFileOptions, ZipWriter};
use zip::{CompressionMethod, DateTime};

use crate::Entry;
use crate::read::POLICY;

/// The deflate level (the best the format has); the level as a setting comes with the setting.
const LEVEL: i64 = 9;

/// What already holds compressed data is stored, not deflated again.
const STORED_ENDINGS: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".jxl", ".avif", ".opus", ".flac", ".mp3", ".ogg",
    ".mp4", ".webm",
];

/// The bytes of a zip that holds `entries` in the order given.
///
/// The zip is deterministic: the same entries give the same bytes. It is checked by the guard with the same `limits` before it is returned, so
/// a zip written here always passes the reading side: a name that leaves the archive, a duplicate name, a nested archive and a size over the
/// bound are refused with the guard's words. No encryption and no zip64.
///
/// # Errors
/// [`Refusal::TooManyEntries`], [`Refusal::TooLargeUnpacked`] or [`Refusal::DuplicateName`] before anything is written, and any
/// [`Refusal`] of the guard on the finished zip.
pub fn write(entries: &[Entry], limits: &Limits) -> Result<Vec<u8>, Refusal> {
    if entries.len() > limits.entries() {
        return Err(Refusal::TooManyEntries);
    }
    let total: u64 = entries
        .iter()
        .map(|entry| u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX))
        .fold(0, u64::saturating_add);
    if total > limits.unpacked() {
        return Err(Refusal::TooLargeUnpacked);
    }
    let mut seen = HashSet::new();
    if entries
        .iter()
        .any(|entry| !seen.insert(entry.name.as_str()))
    {
        return Err(Refusal::DuplicateName);
    }
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for entry in entries {
        let method = if is_stored(&entry.name) {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        let options = SimpleFileOptions::default()
            .compression_method(method)
            .compression_level(Some(LEVEL))
            .last_modified_time(DateTime::default());
        writer
            .start_file(entry.name.as_str(), options)
            .map_err(|_| Refusal::PathOutside)?;
        writer
            .write_all(&entry.bytes)
            .map_err(|_| Refusal::SizeLies)?;
    }
    let bytes = writer.finish().map_err(|_| Refusal::NotZip)?.into_inner();
    check(&bytes, limits, &POLICY)?;
    Ok(bytes)
}

fn is_stored(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    STORED_ENDINGS.iter().any(|ending| lower.ends_with(ending))
}
