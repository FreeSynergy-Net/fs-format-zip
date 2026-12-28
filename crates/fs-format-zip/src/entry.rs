//! One entry of a zip, read whole.
//!
//! Pattern: Value Object - the name and the bytes of one entry, plain data.

/// One file entry of the archive, whole, in memory. A link entry is not told apart from a file: its bytes are what the archive stores for it, so a caller never follows or creates a link from them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The path inside the archive, as the central directory names it (the guard has refused a path that leaves the archive).
    pub name: String,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}
