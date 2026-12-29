//! The reading side of the ZIP format.
//!
//! Pattern: Adapter (the guard of `fs-lib-archive-guard` in front of one function, [`read`]: the bytes of a zip in, its entries out) with Guard
//! (every bound is data, the one [`Limits`] value of the archive guard; nothing is read from a container the guard refused). The archive is
//! HOSTILE input: it is read in memory, nothing is written to disk, a name that leaves the archive, a nested archive, a duplicate name, a lying
//! size, zip64 and an encrypted entry are refused by the guard before this crate sees a byte. Bytes in, entries out: no file, process or clock.

mod entry;
mod problem;
mod read;
mod write;

pub use entry::Entry;
pub use fs_lib_archive_guard::{Limits, Refusal};
pub use problem::{Stage, WriteProblem};
pub use read::read;
pub use write::write;
