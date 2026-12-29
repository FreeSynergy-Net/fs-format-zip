//! The reading function: the guard first, then the entries one by one.
//!
//! Pattern: Guard - nothing is read from a container the guard refused.

use fs_lib_archive_guard::{Limits, Refusal};
use fs_lib_archive_guard::{Policy, check, entry_names, read_entry};

use crate::Entry;

/// What a zip entry that is a nested archive ends with: refused by the guard. The guard also finds a nested archive by the ZIP magic bytes only, not by the magic of tar, gzip, 7z or rar, so those are caught by their ending alone.
const ARCHIVE_ENDINGS: &[&str] = &[".zip", ".tar", ".gz", ".tgz", ".7z", ".rar", ".jar"];

/// The policy of this format: no XML rule, no marker, nested archives refused.
pub(crate) const POLICY: Policy = Policy {
    xml_endings: &[],
    archive_endings: ARCHIVE_ENDINGS,
    markers: &[],
};

/// The entries of the zip `data`, in the order of the central directory. A directory entry (a name that ends in `/`) is not a file and is
/// skipped; one that carries bytes is refused. Every entry is read within what is LEFT of the unpacked bound, so the memory held is the bound, not the
/// bound times the entries.
///
/// # Errors
/// The [`Refusal`] of the guard that names the first bound the container breaks (no zip, too many entries, too large unpacked, a bomb ratio,
/// a path outside, a nested archive, a lying size, a duplicate or mismatching name, zip64, an encrypted entry, another method than stored
/// or deflate).
pub fn read(data: &[u8], limits: &Limits) -> Result<Vec<Entry>, Refusal> {
    check(data, limits, &POLICY)?;
    let mut remaining = limits.unpacked();
    let mut entries = Vec::new();
    for name in entry_names(data)? {
        if name.ends_with('/') {
            // A directory holds no bytes: a name that ends in `/` and carries some lies about being a directory.
            read_entry(data, &name, 0).map_err(|_| Refusal::SizeLies)?;
            continue;
        }
        let bytes = read_entry(data, &name, remaining)?;
        remaining = remaining.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        entries.push(Entry { name, bytes });
    }
    Ok(entries)
}
