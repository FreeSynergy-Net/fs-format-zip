//! One entry of a zip, read whole.
//!
//! Pattern: Value Object - the name and the bytes of one regular file, plain data.

/// One regular file of the archive, whole, in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The path inside the archive, as the central directory names it (the guard has refused a path that leaves the archive).
    pub name: String,
    /// The bytes of the file.
    pub bytes: Vec<u8>,
}
