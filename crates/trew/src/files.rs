//! The file system owner (BASE-5): every file trew reads or writes goes
//! through here.

use std::io;
use std::path::Path;

/// Reads the text of the file at `path`.
pub(crate) fn read_text(path: &Path) -> io::Result<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: files.rs is the file system owner"
    )]
    std::fs::read_to_string(path)
}

/// Replaces the file at `path` with `bytes` through a temporary file, a
/// sync and a rename, so a run killed before the rename leaves the
/// previous file.
pub(crate) fn write_atomically(
    path: &Path,
    bytes: &[u8],
) -> Result<(), crumbkit_durable::WriteError> {
    crumbkit_durable::write_atomically(path, bytes, crumbkit_durable::Mode::Umask)
}
