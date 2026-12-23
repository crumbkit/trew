//! Reading the files that standards.toml adopts. Each is the adoption map
//! of a standard, `<standard>/adoption/v1`, and its `[[adopt]]` entry
//! names the index the repository commits for that standard (ADR 6,
//! ADR 7). A map with no index is read under its standard only, with a
//! warning.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::adoption::{self, Adoption, Invalid, MapPin};
use super::file::{Adopt, File, line_of};
use super::index::{self, Index, Indexed, Lookup};
use super::pinned::{PinnedStandard, pinned};
use super::{Inside, LOCAL_GROUP, RESERVED_GROUP, StandardsError, StandardsWarning, inside};
use crate::Rule;

/// The rules of every adopted file and their groups, in `[[adopt]]` order.
pub(super) struct Adopted {
    /// Every adopted rule.
    pub(super) rules: Vec<Rule>,
    /// Each standard, once, in the order its first map came.
    pub(super) groups: Vec<String>,
    /// The title of each concern group the indexes name, the first index
    /// in `[[adopt]]` order winning.
    pub(super) titles: BTreeMap<String, String>,
    /// Every adopted standard, with or without a rule.
    pub(super) standards: BTreeSet<String>,
    /// The index of each standard that has one, in `[[adopt]]` order.
    pub(super) indexes: Vec<AdoptedIndex>,
    /// The version and commit of each adopted standard, in the order of the
    /// maps that name them, each different pin of a standard once.
    pub(super) pinned: Vec<PinnedStandard>,
    /// What each adopted standard holds and which of its profiles the maps
    /// adopt, in the order its first map came.
    pub(super) catalogues: Vec<Catalogue>,
    /// Each map with no index, each adopted rule that its standard's index
    /// lacks, each index of version 2, and each concern group that two
    /// indexes title differently.
    pub(super) warnings: Vec<StandardsWarning>,
}

/// One adopted standard: the rules its index holds and the profiles that
/// its maps adopt.
pub(super) struct Catalogue {
    /// The standard.
    pub(super) standard: String,
    /// Each rule of the standard's index with its concern group and
    /// profile, or `None` when no map names an index.
    pub(super) rules: Option<BTreeMap<String, Indexed>>,
    /// True when the index is `trew/index/v2`, whose rules name no
    /// profile.
    pub(super) v2: bool,
    /// The profiles the maps adopt, or `None` when a map names no
    /// `profiles` and so adopts every rule of the index.
    pub(super) profiles: Option<BTreeSet<String>>,
}

impl Catalogue {
    /// Returns true when a map adopts the profile `profile`.
    pub(super) fn adopts(&self, profile: &str) -> bool {
        self.profiles
            .as_ref()
            .is_none_or(|profiles| profiles.contains(profile))
    }

    /// Adds the profiles of one more map, of which `None` adopts every
    /// rule.
    fn add_profiles(&mut self, profiles: Option<Vec<String>>) {
        match (&mut self.profiles, profiles) {
            (Some(adopted), Some(more)) => adopted.extend(more),
            (adopted, _) => *adopted = None,
        }
    }
}

/// The index of one adopted standard.
pub(super) struct AdoptedIndex {
    /// The standard.
    standard: String,
    /// The index, from the repository's root.
    pub(super) path: PathBuf,
    /// The repository the standard was read from.
    source: String,
    /// The standard's commit that the index was written from.
    commit: String,
    /// The commit of crumbkit/standards it was written from.
    pub(super) groups_commit: String,
    /// The line of the first `[[adopt]]` entry that names it.
    pub(super) line: usize,
}

/// One adopted map, read.
struct Map {
    /// The map's standard, from its `schema`.
    standard: String,
    /// What the map's `standards` key names.
    pin: Option<MapPin>,
    /// One rule per bound rule id, with the pins and the word limit that the
    /// index gives it.
    rules: Vec<Rule>,
    /// The index the `[[adopt]]` entry names, with its path from the
    /// repository's root.
    index: Option<(Index, PathBuf)>,
    /// The profiles the map adopts, or `None` when it names none.
    profiles: Option<Vec<String>>,
}

/// Reads each file that `file`, the standards.toml whose text is `text`,
/// adopts.
pub(super) fn read_all(root: &Path, file: &File, text: &str) -> Result<Adopted, StandardsError> {
    let standards = Path::new(super::STANDARDS_FILE);
    let mut adopted = Adopted {
        rules: Vec::new(),
        groups: Vec::new(),
        titles: BTreeMap::new(),
        standards: BTreeSet::new(),
        indexes: Vec::new(),
        pinned: Vec::new(),
        catalogues: Vec::new(),
        warnings: Vec::new(),
    };
    let mut names = BTreeSet::new();
    let mut pins = Vec::new();
    let mut lines: BTreeMap<String, usize> = BTreeMap::new();
    for entry in &file.adopt {
        let line = line_of(text, entry.span().start);
        let path = Path::new(&entry.get_ref().file);
        let at = |reason: &str, message: String| {
            StandardsError::new(reason, standards, Some(line), message)
        };
        let Map {
            standard,
            pin,
            rules,
            index,
            profiles,
        } = read_one(root, entry.get_ref(), &at)?;
        lines.entry(standard.clone()).or_insert(line);
        pins.push((standard.clone(), pin));
        add_catalogue(&mut adopted.catalogues, &standard, index.as_ref(), profiles);
        match &index {
            Some((index, index_path)) => {
                if add_index(&mut adopted.indexes, index, index_path, line, &at)? && index.v2 {
                    adopted.warnings.push(StandardsWarning::new(
                        "index_v2",
                        line,
                        format!(
                            "the index {} is trew/index/v2, which names no rule's profile, so the report lists only the rules of {standard} that a map binds or standards.toml declares, and none as not_reported; write it again with crumbkit/trew's scripts/write-index",
                            index_path.display()
                        ),
                    ));
                }
                add_titles(&mut adopted, index, index_path, line);
            }
            None => adopted.warnings.push(StandardsWarning::new(
                "index_absent",
                line,
                format!(
                    "the adopted file {} names no `index`, so the report shows its rules only under {standard}, with no concern group and no version pin; write the index with crumbkit/trew's scripts/write-index at a commit of {standard} that has concern groups and profiles/pins.toml, such as its newest, because the commit the map names may predate both; moving the map's commit to it takes a new version of {standard}, so take that version's baseline changes and move the lane commit in the same change, as the standard's adoption.md says; then commit the index and name it in `index`",
                    path.display()
                ),
            )),
        }
        for mut rule in rules {
            if !names.insert(rule.name()) {
                return Err(at(
                    "duplicate_id",
                    format!(
                        "the rule {} is declared twice; the second is in {}",
                        rule.name(),
                        path.display()
                    ),
                ));
            }
            if !adopted.groups.contains(&rule.group) {
                adopted.groups.push(rule.group.clone());
            }
            if let Some((index, index_path)) = &index
                && let Some(warning) = join_concern(&mut rule, index, index_path, line)
            {
                adopted.warnings.push(warning);
            }
            adopted.rules.push(rule);
        }
    }
    for (standard, line) in &lines {
        if adopted.titles.contains_key(standard) {
            return Err(StandardsError::new(
                "adopted_invalid",
                standards,
                Some(*line),
                format!(
                    "the standard {standard} has the name of a concern group that an index names, and the report names both /rules/groups/{standard}"
                ),
            ));
        }
    }
    adopted.standards = lines.into_keys().collect();
    adopted.pinned = pinned_standards(pins, &adopted.indexes);
    Ok(adopted)
}

/// Returns the pin of each map of `pins`, a standard and what its map
/// names, joined to the index of the standard in `indexes`, which any of
/// its maps may name. Two maps with equal pins give one.
fn pinned_standards(
    pins: Vec<(String, Option<MapPin>)>,
    indexes: &[AdoptedIndex],
) -> Vec<PinnedStandard> {
    let mut all = Vec::new();
    for (standard, pin) in pins {
        let index = indexes
            .iter()
            .find(|index| index.standard == standard)
            .map(|index| (index.source.as_str(), index.commit.as_str()));
        let one = pinned(standard, pin, index);
        if !all.contains(&one) {
            all.push(one);
        }
    }
    all
}

/// Reads the file that `entry` adopts into its standard and rules, with
/// its index when the entry names one. `at` builds a refusal at the
/// entry's line.
fn read_one(
    root: &Path,
    entry: &Adopt,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<Map, StandardsError> {
    let path = Path::new(&entry.file);
    let text = read_map(root, path, at)?;
    let schema = schema_of(&text).ok_or_else(|| {
        at(
            "adopted_invalid",
            format!(
                "the adopted file {} is not TOML with a top-level `schema` string",
                path.display()
            ),
        )
    })?;
    let standard = adoption::standard_of(&schema).ok_or_else(|| {
        at(
            "unknown_format",
            format!(
                "the adopted file {} has the schema {schema:?}, and trew reads an adoption map whose schema is <standard>/adoption/v1",
                path.display()
            ),
        )
    })?;
    if standard == LOCAL_GROUP || standard == RESERVED_GROUP {
        return Err(at(
            "adopted_invalid",
            format!(
                "the adopted file {} is a map of the standard {standard}, a name trew keeps for its own groups",
                path.display()
            ),
        ));
    }
    let index = match &entry.index {
        Some(index_path) => {
            let index_path = PathBuf::from(index_path);
            let index = index::read(root, &index_path, at)?;
            check_index(&index, &index_path, standard, at)?;
            Some((index, index_path))
        }
        None => None,
    };
    let invalid = |invalid: Invalid| {
        at(
            "adopted_invalid",
            format!("the adopted file {}: {}", path.display(), invalid.0),
        )
    };
    let Adoption {
        pin,
        profiles,
        mut rules,
        raises,
        leaves,
    } = adoption::read(standard, &text).map_err(invalid)?;
    if let Some((index, _)) = &index {
        let folder = path.parent().unwrap_or_else(|| Path::new(""));
        for rule in &mut rules {
            rule.pins = index.pins_of(&rule.id, folder);
            rule.limit = index.limit_of(&rule.id, folder);
            rule.dependabot = index.dependabot_of(&rule.id, folder);
            rule.secrets = index.secrets_of(&rule.id);
        }
    }
    adoption::apply(&raises, &mut rules).map_err(invalid)?;
    adoption::leave_out(&leaves, &mut rules).map_err(invalid)?;
    Ok(Map {
        standard: standard.to_owned(),
        pin,
        rules,
        index,
        profiles,
    })
}

/// Resolves and reads the adopted map at `path` under `root`.
fn read_map(
    root: &Path,
    path: &Path,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<String, StandardsError> {
    let resolved = match inside(root, path) {
        Inside::Yes(resolved) => resolved,
        Inside::Outside => {
            return Err(at(
                "adopted_outside",
                format!(
                    "the adopted file {} is outside the repository; name a file under the repository's root, without `..`",
                    path.display()
                ),
            ));
        }
        Inside::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(at(
                "adopted_missing",
                format!("the adopted file {} does not exist", path.display()),
            ));
        }
        Inside::Io(error) => {
            return Err(at(
                "unreadable",
                format!(
                    "the adopted file {} cannot be read: {error}",
                    path.display()
                ),
            ));
        }
    };
    crate::files::read_text(&resolved).map_err(|error| {
        at(
            "unreadable",
            format!(
                "the adopted file {} cannot be read: {error}",
                path.display()
            ),
        )
    })
}

/// Refuses `index`, read from `path`, unless it is the index of
/// `standard`.
fn check_index(
    index: &Index,
    path: &Path,
    standard: &str,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<(), StandardsError> {
    if index.standard != standard {
        return Err(at(
            "index_mismatch",
            format!(
                "the index {} is of {}, and the adopted map is of {standard}; name the index of {standard}",
                path.display(),
                index.standard
            ),
        ));
    }
    Ok(())
}

/// Adds the map of `standard`, with its `index` and `profiles`, to the
/// standard's catalogue, starting one for its first map.
fn add_catalogue(
    catalogues: &mut Vec<Catalogue>,
    standard: &str,
    index: Option<&(Index, PathBuf)>,
    profiles: Option<Vec<String>>,
) {
    let position = catalogues
        .iter()
        .position(|catalogue| catalogue.standard == standard)
        .unwrap_or_else(|| {
            catalogues.push(Catalogue {
                standard: standard.to_owned(),
                rules: None,
                v2: false,
                profiles: Some(BTreeSet::new()),
            });
            catalogues.len() - 1
        });
    let Some(catalogue) = catalogues.get_mut(position) else {
        return;
    };
    if catalogue.rules.is_none()
        && let Some((index, _)) = index
    {
        catalogue.rules = Some(index.rules.clone());
        catalogue.v2 = index.v2;
    }
    catalogue.add_profiles(profiles);
}

/// Refuses `index`, read from `path`, when an earlier `[[adopt]]` entry
/// named another index of the same standard, so that one standard's rules
/// are never joined from two indexes or two commits; otherwise adds it to
/// `indexes`, once, at standards.toml's `line`, and returns true when it
/// was not there before.
fn add_index(
    indexes: &mut Vec<AdoptedIndex>,
    index: &Index,
    path: &Path,
    line: usize,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<bool, StandardsError> {
    match indexes
        .iter()
        .find(|first| first.standard == index.standard)
    {
        Some(first) if first.path != path => Err(at(
            "index_mismatch",
            format!(
                "the index {} is a second index of {}, which {} already indexes; name one index for every map of a standard",
                path.display(),
                index.standard,
                first.path.display()
            ),
        )),
        Some(_) => Ok(false),
        None => {
            indexes.push(AdoptedIndex {
                standard: index.standard.clone(),
                path: path.to_path_buf(),
                source: index.source.clone(),
                commit: index.commit.clone(),
                groups_commit: index.groups_commit.clone(),
                line,
            });
            Ok(true)
        }
    }
}

/// Adds the title of each concern group that `index`, read from `path`,
/// names, keeping an earlier index's title and warning at standards.toml's
/// `line` when this one differs.
fn add_titles(adopted: &mut Adopted, index: &Index, path: &Path, line: usize) {
    for (group, title) in &index.groups {
        match adopted.titles.get(group) {
            Some(first) if first != title => adopted.warnings.push(StandardsWarning::new(
                "group_title",
                line,
                format!(
                    "the index {} titles the concern group {group} {title:?}, and an earlier index titles it {first:?}, which trew uses; write the indexes again from one commit of crumbkit/standards",
                    path.display()
                ),
            )),
            Some(_) => {}
            None => {
                adopted.titles.insert(group.clone(), title.clone());
            }
        }
    }
}

/// Gives `rule` the concern group that `index`, read from `path`, names,
/// or returns the warning at standards.toml's `line` that leaves it under
/// its standard only.
fn join_concern(
    rule: &mut Rule,
    index: &Index,
    path: &Path,
    line: usize,
) -> Option<StandardsWarning> {
    match index.lookup(&rule.id) {
        Lookup::Group(group) => {
            rule.concern = Some(group);
            None
        }
        Lookup::Missing { commit } => Some(StandardsWarning::new(
            "not_indexed",
            line,
            format!(
                "{} is not in the index {} of {} at commit {commit}, so the report shows it only under {}; write the index again from a newer commit of the standard to put it in its concern group",
                rule.name(),
                path.display(),
                rule.group,
                rule.group
            ),
        )),
    }
}

/// Returns the top-level `schema` string of the TOML `text`.
fn schema_of(text: &str) -> Option<String> {
    let table: toml::Table = text.parse().ok()?;
    table.get("schema")?.as_str().map(str::to_owned)
}
