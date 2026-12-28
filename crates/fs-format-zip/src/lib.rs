//! The reading side of the ZIP format.
//!
//! Pattern: Adapter (the guard of `fs-lib-archive-guard` in front of one function, [`read`]: the bytes of a zip in, its entries out) with Guard
//! (every bound is data, the one [`Limits`] value of the archive guard; nothing is read from a container the guard refused). The archive is
//! HOSTILE input: it is read in memory, nothing is written to disk, a name that leaves the archive, a nested archive, a duplicate name, a lying
//! size, zip64 and an encrypted entry are refused by the guard before this crate sees a byte. Bytes in, entries out: no file, process or clock.

use fs_lib_archive_guard::{Policy, check, entry_names, read_entry};
pub use fs_lib_archive_guard::{Limits, Refusal};

/// What a zip entry that is a nested archive ends with: refused by the guard (a nested archive is also found by its magic bytes).
const ARCHIVE_ENDINGS: &[&str] = &[".zip", ".tar", ".gz", ".tgz", ".7z", ".rar", ".jar"];

/// The policy of this format: no XML rule, no marker, nested archives refused.
const POLICY: Policy = Policy {
    xml_endings: &[],
    archive_endings: ARCHIVE_ENDINGS,
    markers: &[],
};

/// One regular file of the archive, whole, in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The path inside the archive, as the central directory names it (the guard has refused a path that leaves the archive).
    pub name: String,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}

/// The entries of the zip `data`, in the order of the central directory. A directory entry (a name that ends in `/`) is not a file and is
/// skipped.
///
/// # Errors
/// The [`Refusal`] of the guard that names the first bound the container breaks (no zip, too many entries, too large unpacked, a bomb ratio,
/// a path outside, a nested archive, a lying size, a duplicate or mismatching name, zip64, an encrypted entry, another method than stored
/// or deflate).
pub fn read(data: &[u8], limits: &Limits) -> Result<Vec<Entry>, Refusal> {
    check(data, limits, &POLICY)?;
    let mut entries = Vec::new();
    for name in entry_names(data)? {
        if name.ends_with('/') {
            continue;
        }
        let bytes = read_entry(data, &name, limits.unpacked())?;
        entries.push(Entry { name, bytes });
    }
    Ok(entries)
}
