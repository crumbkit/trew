//! The `[layout]` table: where a repository keeps its plans, ADRs and
//! docs, and the size at which a Markdown file there becomes a folder with
//! an `index.md`.

use std::io;
use std::path::{Path, PathBuf};

use super::file::{LayoutEntry, line_of};
use super::{Inside, STANDARDS_FILE, StandardsError, inside};

/// The share of `max_words`, in percent, past which `trew validate` warns
/// about a file.
pub const LAYOUT_WARN_PERCENT: u32 = 80;

/// Where a repository keeps its plans, ADRs and docs, as `[layout]`
/// declares it. Each folder exists inside the repository.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Layout {
    /// The folder of plans, from the repository's root.
    pub plans: Option<PathBuf>,
    /// The folder of architecture decision records.
    pub adrs: Option<PathBuf>,
    /// The folder of docs.
    pub docs: Option<PathBuf>,
    /// The words a Markdown file in these folders holds before it becomes
    /// a folder of the same name with an `index.md`.
    pub max_words: Option<u32>,
}

/// A Markdown file in a layout folder that has passed
/// [`LAYOUT_WARN_PERCENT`] of `max_words`. Size never fails a run; the
/// next step is a folder with an `index.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SizeWarning {
    /// The file, from the repository's root.
    pub file: PathBuf,
    /// The words it holds, separated by whitespace.
    pub words: usize,
    /// The layout's `max_words`.
    pub max_words: u32,
}

impl Layout {
    /// Returns the declared folders, each once, in the order plans, ADRs,
    /// docs.
    #[must_use]
    pub fn folders(&self) -> Vec<&Path> {
        let mut folders: Vec<&Path> = Vec::new();
        for folder in [&self.plans, &self.adrs, &self.docs].into_iter().flatten() {
            if !folders.contains(&folder.as_path()) {
                folders.push(folder);
            }
        }
        folders
    }
}

/// Reads the `[layout]` table at the byte `offset` of `text`, refusing a
/// folder that is outside the repository at `root` or does not exist.
pub(super) fn read(
    root: &Path,
    entry: &LayoutEntry,
    text: &str,
    offset: usize,
) -> Result<Layout, StandardsError> {
    let at = |reason: &str, message: String| {
        StandardsError::new(
            reason,
            Path::new(STANDARDS_FILE),
            Some(line_of(text, offset)),
            message,
        )
    };
    if entry.max_words == Some(0) {
        return Err(at(
            "invalid",
            "`max_words` is a whole number of words above 0".to_owned(),
        ));
    }
    let mut layout = Layout {
        max_words: entry.max_words,
        ..Layout::default()
    };
    for (key, folder, slot) in [
        ("plans", &entry.plans, &mut layout.plans),
        ("adrs", &entry.adrs, &mut layout.adrs),
        ("docs", &entry.docs, &mut layout.docs),
    ] {
        let Some(folder) = folder else {
            continue;
        };
        let path = Path::new(folder);
        match inside(root, path) {
            Inside::Yes(resolved) if crate::files::is_dir(&resolved) => {}
            Inside::Yes(_) => {
                return Err(at(
                    "layout_missing",
                    format!("the layout's `{key}` folder {folder} is a file, not a folder"),
                ));
            }
            Inside::Outside => {
                return Err(at(
                    "invalid",
                    format!(
                        "the layout's `{key}` folder {folder} is outside the repository; name a folder under the repository's root, without `..`"
                    ),
                ));
            }
            Inside::Io(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(at(
                    "layout_missing",
                    format!(
                        "the layout's `{key}` folder {folder} does not exist; create it or remove `{key}`"
                    ),
                ));
            }
            Inside::Io(error) => {
                return Err(at(
                    "unreadable",
                    format!("the layout's `{key}` folder {folder} cannot be read: {error}"),
                ));
            }
        }
        *slot = Some(path.to_path_buf());
    }
    Ok(layout)
}

/// Returns each Markdown file under the folders of `layout`, in the
/// repository at `root`, that has passed [`LAYOUT_WARN_PERCENT`] of its
/// `max_words`, in path order. A layout without `max_words` has none.
///
/// # Errors
///
/// Returns a [`StandardsError`] with the code
/// `trew::standards::unreadable` when a folder or a file cannot be read.
pub fn size_warnings(root: &Path, layout: &Layout) -> Result<Vec<SizeWarning>, StandardsError> {
    let Some(max_words) = layout.max_words else {
        return Ok(Vec::new());
    };
    let unreadable = |path: &Path, error: io::Error| {
        StandardsError::new(
            "unreadable",
            path,
            None,
            format!("{} cannot be read: {error}", path.display()),
        )
    };
    let mut files = Vec::new();
    for folder in layout.folders() {
        let found = crate::files::markdown_files(&root.join(folder))
            .map_err(|error| unreadable(folder, error))?;
        files.extend(
            found
                .into_iter()
                .filter_map(|file| file.strip_prefix(root).ok().map(Path::to_path_buf)),
        );
    }
    files.sort();
    files.dedup();
    let mut warnings = Vec::new();
    for file in files {
        let text =
            crate::files::read_text(&root.join(&file)).map_err(|error| unreadable(&file, error))?;
        let words = text.split_whitespace().count();
        let words_u64 = u64::try_from(words).unwrap_or(u64::MAX);
        if words_u64.saturating_mul(100) > u64::from(max_words) * u64::from(LAYOUT_WARN_PERCENT) {
            warnings.push(SizeWarning {
                file,
                words,
                max_words,
            });
        }
    }
    Ok(warnings)
}
