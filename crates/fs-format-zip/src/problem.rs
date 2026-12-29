//! Why a zip cannot be written.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each; the guard's own refusals are carried, not renamed.

use std::fmt;

use fs_lib_archive_guard::Refusal;

/// The stage of the container writer that refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Stage {
    /// Starting an entry (its name).
    Start,
    /// Writing the bytes of an entry.
    Bytes,
    /// Closing the container.
    Finish,
}

/// Why [`crate::write`] refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteProblem {
    /// The guard's refusal, before or after the container was made (the same words the reader gives).
    Refused(Refusal),
    /// A name ending in `/` that carries bytes: a directory holds none, and the reader refuses it.
    DirectoryWithBytes,
    /// The foreign container writer refused at this stage.
    Container(Stage),
}

impl WriteProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Refused(refusal) => refusal.word(),
            Self::DirectoryWithBytes => "zip-directory-with-bytes",
            Self::Container(Stage::Start) => "zip-container-start",
            Self::Container(Stage::Bytes) => "zip-container-bytes",
            Self::Container(Stage::Finish) => "zip-container-finish",
        }
    }
}

impl fmt::Display for WriteProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for WriteProblem {}
