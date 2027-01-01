//! Read-only repository access from either a working tree or a git ref.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use crate::Error;

/// A read-only view of a repository's files.
#[derive(Debug)]
pub struct RepoSource {
    name: String,
    kind: SourceKind,
}

#[derive(Debug)]
enum SourceKind {
    Fs {
        root: PathBuf,
    },
    GitRef {
        root: PathBuf,
        git_ref: String,
        files: BTreeSet<String>,
    },
}

impl RepoSource {
    /// Opens a repository directory directly from the filesystem.
    pub fn from_fs(root: impl Into<PathBuf>) -> Result<Self, Error> {
        let root = root.into();
        if !root.is_dir() {
            return Err(Error::new(format!(
                "repository path is not a directory: {}",
                root.display()
            )));
        }
        let name = repo_name(&root);
        let root = fs::canonicalize(&root).map_err(|err| {
            Error::new(format!("failed to canonicalize {}: {err}", root.display()))
        })?;
        Ok(Self {
            name,
            kind: SourceKind::Fs { root },
        })
    }

    /// Opens a repository at a git ref (for example `origin/main` or `HEAD`).
    pub fn from_git_ref(
        root: impl Into<PathBuf>,
        git_ref: impl Into<String>,
    ) -> Result<Self, Error> {
        let root = root.into();
        let git_ref = git_ref.into();
        if !root.is_dir() {
            return Err(Error::new(format!(
                "repository path is not a directory: {}",
                root.display()
            )));
        }
        let output = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(["ls-tree", "-r", "--name-only", &git_ref])
            .output()
            .map_err(|err| Error::new(format!("failed to run git ls-tree: {err}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::new(format!(
                "git ls-tree failed for {} at {git_ref}: {}",
                root.display(),
                stderr.trim()
            )));
        }
        let files: BTreeSet<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect();
        let name = repo_name(&root);
        Ok(Self {
            name,
            kind: SourceKind::GitRef {
                root,
                git_ref,
                files,
            },
        })
    }

    /// Returns the display name of the repository (usually its directory name).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Overrides the repository's display name.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Returns the filesystem root if this source is a working tree.
    pub(crate) fn fs_root(&self) -> Option<&Path> {
        match &self.kind {
            SourceKind::Fs { root } => Some(root),
            SourceKind::GitRef { .. } => None,
        }
    }

    /// Returns true if `rel` exists in the repository.
    pub(crate) fn exists(&self, rel: &str) -> bool {
        match &self.kind {
            SourceKind::Fs { root } => matches!(resolve_fs(root, rel), Ok(Some(_))),
            SourceKind::GitRef { files, .. } => files.contains(rel),
        }
    }

    /// Reads `rel` as UTF-8 text, or returns `Ok(None)` when the file is absent.
    pub(crate) fn read_to_string(&self, rel: &str) -> Result<Option<String>, Error> {
        match &self.kind {
            SourceKind::Fs { root } => {
                let Some(path) = resolve_fs(root, rel)? else {
                    return Ok(None);
                };
                let text = fs::read_to_string(&path).map_err(|err| {
                    Error::new(format!("failed to read {}: {err}", path.display()))
                })?;
                Ok(Some(text))
            }
            SourceKind::GitRef {
                root,
                git_ref,
                files,
            } => {
                if !files.contains(rel) {
                    return Ok(None);
                }
                let spec = format!("{git_ref}:{rel}");
                let output = Command::new("git")
                    .arg("-C")
                    .arg(root)
                    .args(["show", &spec])
                    .output()
                    .map_err(|err| Error::new(format!("failed to run git show {spec}: {err}")))?;
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    return Err(Error::new(format!(
                        "git show {spec} failed in {}: {}",
                        root.display(),
                        stderr.trim()
                    )));
                }
                Ok(Some(String::from_utf8_lossy(&output.stdout).into_owned()))
            }
        }
    }

    /// Lists all relative file paths in the repository using `/` separators.
    pub(crate) fn list_files(&self) -> Result<Vec<String>, Error> {
        match &self.kind {
            SourceKind::Fs { root } => {
                let mut out = Vec::new();
                walk_fs(root, root, &mut out)?;
                out.sort();
                Ok(out)
            }
            SourceKind::GitRef { files, .. } => Ok(files.iter().cloned().collect()),
        }
    }
}

fn resolve_fs(root: &Path, rel: &str) -> Result<Option<PathBuf>, Error> {
    let rel_path = Path::new(rel);
    if rel.is_empty() || rel_path.is_absolute() {
        return Err(Error::new(format!(
            "path must be relative to the repository root: {rel}"
        )));
    }
    for component in rel_path.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::new(format!("path escapes repository root: {rel}")));
            }
        }
    }
    let joined = root.join(rel_path);
    match fs::symlink_metadata(&joined) {
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(Error::new(format!(
                "failed to stat {}: {err}",
                joined.display()
            )));
        }
    }
    let canon = match fs::canonicalize(&joined) {
        Ok(canon) => canon,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            // Broken symlink or vanished entry; reject symlink escapes conservatively.
            return Err(Error::new(format!(
                "path cannot be resolved within repository root: {rel}"
            )));
        }
        Err(err) => {
            return Err(Error::new(format!(
                "failed to resolve {}: {err}",
                joined.display()
            )));
        }
    };
    if !canon.starts_with(root) {
        return Err(Error::new(format!(
            "symlink escapes repository root: {rel}"
        )));
    }
    if !canon.is_file() {
        return Ok(None);
    }
    Ok(Some(canon))
}

fn repo_name(root: &Path) -> String {
    root.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| root.display().to_string())
}

fn walk_fs(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), Error> {
    let entries = fs::read_dir(dir)
        .map_err(|err| Error::new(format!("failed to read directory {}: {err}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|err| Error::new(format!("failed to read entry: {err}")))?;
        let path = entry.path();
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if matches!(
            name.as_ref(),
            ".git" | "target" | "node_modules" | ".claude" | ".worktrees"
        ) {
            continue;
        }
        let file_type = entry
            .file_type()
            .map_err(|err| Error::new(format!("failed to stat {}: {err}", path.display())))?;
        if file_type.is_dir() {
            walk_fs(root, &path, out)?;
        } else if file_type.is_file()
            && let Ok(rel) = path.strip_prefix(root)
        {
            let normalized = rel.to_string_lossy().replace('\\', "/");
            out.push(normalized);
        }
    }
    Ok(())
}
