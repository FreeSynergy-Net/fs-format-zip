//! The writing function: entries in, the bytes of a zip out.
//!
//! Pattern: Guard - what is written must pass the same guard the reader uses, with the same `Limits`; Builder for the container (the `zip` crate
//! behind one function, used unchanged). The bytes are deterministic: fixed times, the order given, a fixed level, no extra fields.

use std::collections::HashSet;
use std::io::{Cursor, Write};

use fs_lib_archive_guard::{Limits, Refusal, check};
use zip::write::{SimpleFileOptions, ZipWriter};
use zip::{CompressionMethod, DateTime};

use crate::problem::Stage;
use crate::read::POLICY;
use crate::{Entry, WriteProblem};

/// The deflate level (the best the format has); the level as a setting comes with the setting.
const LEVEL: i64 = 9;

/// What already holds compressed data is stored, not deflated again: the endings are DATA (`data/stored-endings.txt`), not a list in code.
const STORED_ENDINGS: &str = include_str!("../data/stored-endings.txt");

/// The bytes of a zip that holds `entries` in the order given.
///
/// The zip is deterministic: the same entries give the same bytes. It is checked by the guard with the same `limits` before it is returned, so
/// a zip written here always passes the reading side: a name that leaves the archive, a duplicate name, a nested archive and a size over the
/// bound are refused with the guard's words. No encryption and no zip64.
///
/// A very compressible entry can trip the guard's ratio bound on the writer's own zip ([`Refusal::BombRatio`] inside
/// [`WriteProblem::Refused`]): the writer fails closed, it never returns a zip its own reader would refuse. A caller that needs such an
/// entry names it with a stored ending (see `data/stored-endings.txt`).
///
/// # Errors
/// [`WriteProblem::Refused`] with [`Refusal::TooManyEntries`], [`Refusal::TooLargeUnpacked`] or [`Refusal::DuplicateName`] before anything
/// is written, and with any [`Refusal`] of the guard on the finished zip; [`WriteProblem::DirectoryWithBytes`] for a name ending in `/` that
/// carries bytes (the reader refuses it); [`WriteProblem::Container`] when the container writer itself refuses, with the stage in the word.
pub fn write(entries: &[Entry], limits: &Limits) -> Result<Vec<u8>, WriteProblem> {
    if entries.len() > limits.entries() {
        return Err(WriteProblem::Refused(Refusal::TooManyEntries));
    }
    let total: u64 = entries
        .iter()
        .map(|entry| u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX))
        .fold(0, u64::saturating_add);
    if total > limits.unpacked() {
        return Err(WriteProblem::Refused(Refusal::TooLargeUnpacked));
    }
    let mut seen = HashSet::new();
    if entries
        .iter()
        .any(|entry| !seen.insert(entry.name.as_str()))
    {
        return Err(WriteProblem::Refused(Refusal::DuplicateName));
    }
    if entries
        .iter()
        .any(|entry| entry.name.ends_with('/') && !entry.bytes.is_empty())
    {
        return Err(WriteProblem::DirectoryWithBytes);
    }
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for entry in entries {
        let base = SimpleFileOptions::default().last_modified_time(DateTime::default());
        let options = if is_stored(&entry.name) {
            base.compression_method(CompressionMethod::Stored)
        } else {
            base.compression_method(CompressionMethod::Deflated)
                .compression_level(Some(LEVEL))
        };
        writer
            .start_file(entry.name.as_str(), options)
            .map_err(|_| WriteProblem::Container(Stage::Start))?;
        writer
            .write_all(&entry.bytes)
            .map_err(|_| WriteProblem::Container(Stage::Bytes))?;
    }
    let bytes = writer
        .finish()
        .map_err(|_| WriteProblem::Container(Stage::Finish))?
        .into_inner();
    check(&bytes, limits, &POLICY).map_err(WriteProblem::Refused)?;
    Ok(bytes)
}

fn is_stored(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    STORED_ENDINGS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .any(|ending| lower.ends_with(ending))
}
