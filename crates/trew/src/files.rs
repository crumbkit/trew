//! The file system owner (BASE-5): every file trew reads or writes goes
//! through here.

use std::io;
use std::path::{Path, PathBuf};

/// Reads the text of the file at `path`.
pub(crate) fn read_text(path: &Path) -> io::Result<String> {
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: files.rs is the file system owner"
    )]
    std::fs::read_to_string(path)
}

/// Reads the bytes of the file at `path`.
pub(crate) fn read_bytes(path: &Path) -> io::Result<Vec<u8>> {
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: files.rs is the file system owner"
    )]
    std::fs::read(path)
}

/// Opens the file at `path` for reading.
pub(crate) fn open(path: &Path) -> io::Result<std::fs::File> {
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: files.rs is the file system owner"
    )]
    std::fs::File::open(path)
}

/// Returns the size in bytes of the file at `path`.
pub(crate) fn size(path: &Path) -> io::Result<u64> {
    std::fs::metadata(path).map(|metadata| metadata.len())
}

/// Returns true when `path` is a regular file, following links.
pub(crate) fn is_file(path: &Path) -> bool {
    path.is_file()
}

/// Returns true when nothing is at `path`. A link whose target is missing is
/// still there.
pub(crate) fn is_gone(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_err_and(|error| {
        matches!(
            error.kind(),
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
        )
    })
}

/// Returns true when `path` is a directory, following links.
pub(crate) fn is_dir(path: &Path) -> bool {
    path.is_dir()
}

/// Returns the absolute path of `path` with every link resolved.
pub(crate) fn canonical(path: &Path) -> io::Result<PathBuf> {
    std::fs::canonicalize(path)
}

/// Returns every file under `dir` whose name ends in `.md`, at any depth.
/// It does not follow a link to a directory, so a link cannot make it
/// loop or leave the repository.
pub(crate) fn markdown_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        #[expect(
            clippy::disallowed_methods,
            reason = "BASE-5: files.rs is the file system owner"
        )]
        let entries = std::fs::read_dir(&next)?;
        for entry in entries {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() && path.extension().is_some_and(|extension| extension == "md")
            {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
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
