//! trew's own standards.toml: its layout folders exist and no Markdown file
//! in them is near `max_words`, so `trew validate` passes on trew's tree
//! with no warning.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::support::{assert_exit, json_of, repository, trew};

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn trews_own_standards_toml_validates_with_no_warning() {
    let output = trew(&root(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let data = &json_of(&output)["data"];
    assert_eq!(data["layout"], json!(["docs/plans", "docs/adr", "docs"]));
    assert_eq!(
        data["warnings"],
        json!([]),
        "a doc is near max_words; make it a folder of the same name with an index.md"
    );
}

/// The crumbkit rules that trew binds in crumbkit-standards.toml: the rules
/// of the crumbkit, crumbkit-durable, crumbkit-process and crumbkit-usage
/// profiles, one for each crumbkit crate with a profile that trew's
/// packages name as a dependency.
const CRUMBKIT_RULES: [&str; 13] = [
    "crumbkit/KIT-1",
    "crumbkit/KIT-2",
    "crumbkit/KIT-3",
    "crumbkit/KIT-4",
    "crumbkit/KIT-5",
    "crumbkit/KIT-6",
    "crumbkit/KIT-7",
    "crumbkit/KIT-8",
    "crumbkit/KIT-DUR-1",
    "crumbkit/KIT-DUR-2",
    "crumbkit/KIT-PROC-1",
    "crumbkit/KIT-USE-1",
    "crumbkit/KIT-USE-2",
];

#[test]
fn trews_own_rules_include_the_crumbkit_rules_of_each_crumbkit_crate_it_uses() {
    let output = trew(&root(), &["list", "--json", "--all"]);
    assert_exit(&output, 0);
    let document = json_of(&output);
    let listed: Vec<&str> = document["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| row["rule"].as_str())
        .collect();
    for rule in CRUMBKIT_RULES {
        assert!(
            listed.contains(&rule),
            "trew list names no {rule}; crumbkit-standards.toml binds it: {listed:?}"
        );
    }
}

/// The parts of crumbkit-standards.toml these tests read.
#[derive(serde::Deserialize)]
struct AdoptionMap {
    standards: Standards,
    profiles: Vec<String>,
}

/// The crumbkit release that crumbkit-standards.toml's `standards` names.
#[derive(serde::Deserialize)]
struct Standards {
    version: String,
    commit: String,
}

/// Returns trew's crumbkit-standards.toml.
fn adoption_map() -> AdoptionMap {
    let text = std::fs::read_to_string(root().join("crumbkit-standards.toml")).unwrap();
    toml::from_str(&text).unwrap()
}

/// Returns the `profiles` that crumbkit-standards.toml adopts, sorted.
fn adopted_profiles() -> Vec<String> {
    let mut profiles = adoption_map().profiles;
    profiles.sort();
    profiles
}

/// Returns `cargo metadata --format-version 1 --no-deps` for the workspace.
fn workspace_metadata() -> serde_json::Value {
    cargo_metadata(&["--no-deps"])
}

/// Returns `cargo metadata` for the workspace with its dependencies, limited
/// to the host's platform. A build fetches only the packages of the
/// platform it builds for, so an offline read of every platform's packages
/// fails where another platform's package was never fetched.
fn resolved_metadata() -> serde_json::Value {
    let output = std::process::Command::new(cargo())
        .arg("-vV")
        .output()
        .unwrap();
    assert_exit(&output, 0);
    let version = String::from_utf8(output.stdout).unwrap();
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .expect("`cargo -vV` names the host");
    cargo_metadata(&["--filter-platform", host])
}

/// Returns the cargo that runs the tests.
fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned())
}

/// Returns `cargo metadata --format-version 1 --offline` for the workspace,
/// with the `extra` arguments.
fn cargo_metadata(extra: &[&str]) -> serde_json::Value {
    let output = std::process::Command::new(cargo())
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(extra)
        .current_dir(root())
        .output()
        .unwrap();
    assert_exit(&output, 0);
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The crumbkit crates that have a profile at crumbkit 0.6.16. A crumbkit
/// crate outside this list has no rules for trew to adopt.
const PROFILED_CRATES: [&str; 5] = [
    "crumbkit",
    "crumbkit-durable",
    "crumbkit-process",
    "crumbkit-skills",
    "crumbkit-usage",
];

/// Returns each crumbkit crate with a profile that a package of `metadata`
/// names as a normal or build dependency, sorted: the crates whose profiles
/// KIT-7 asks trew to adopt. A dev-dependency such as crumbkit-test needs
/// none.
fn crumbkit_dependencies(metadata: &serde_json::Value) -> Vec<String> {
    let mut crates: Vec<String> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|package| package["dependencies"].as_array().unwrap())
        .filter(|dependency| dependency["kind"].is_null() || dependency["kind"] == "build")
        .filter_map(|dependency| dependency["name"].as_str())
        .filter(|name| PROFILED_CRATES.contains(name))
        .map(str::to_owned)
        .collect();
    crates.sort();
    crates.dedup();
    crates
}

#[test]
fn crumbkit_standards_toml_adopts_the_profile_of_each_crumbkit_crate_trews_packages_use() {
    assert_eq!(
        adopted_profiles(),
        crumbkit_dependencies(&workspace_metadata()),
        "KIT-7: crumbkit-standards.toml's `profiles` names each crumbkit crate \
         with a profile that crates/*/Cargo.toml names as a normal or build dependency"
    );
}

/// A crumbkit package that Cargo.lock resolves: its name, its version and
/// the commit its packaged `.cargo_vcs_info.json` names.
struct Resolved {
    name: String,
    version: String,
    commit: String,
}

/// Returns the name, the version and the source directory of each package
/// with a profile that a workspace package of `metadata` resolves as a
/// normal or build dependency. `metadata` is `cargo metadata` with
/// dependencies, so it carries the `resolve` graph.
fn resolved_crumbkit_packages(metadata: &serde_json::Value) -> Vec<(String, String, PathBuf)> {
    let members = metadata["workspace_members"].as_array().unwrap();
    let mut ids: Vec<&str> = metadata["resolve"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| members.contains(&node["id"]))
        .flat_map(|node| node["deps"].as_array().unwrap())
        .filter(|dep| {
            dep["dep_kinds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|kind| kind["kind"].is_null() || kind["kind"] == "build")
        })
        .filter_map(|dep| dep["pkg"].as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|package| ids.contains(&package["id"].as_str().unwrap()))
        .filter(|package| PROFILED_CRATES.contains(&package["name"].as_str().unwrap()))
        .map(|package| {
            let manifest = Path::new(package["manifest_path"].as_str().unwrap());
            (
                package["name"].as_str().unwrap().to_owned(),
                package["version"].as_str().unwrap().to_owned(),
                manifest.parent().unwrap().to_owned(),
            )
        })
        .collect()
}

/// Returns the `git.sha1` of the `.cargo_vcs_info.json` in the package
/// source `dir`, which crates.io packages carry.
fn packaged_commit(dir: &Path) -> String {
    let path = dir.join(".cargo_vcs_info.json");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read {}: {error}; run `cargo fetch` so the package source is unpacked",
            path.display()
        )
    });
    let info: serde_json::Value = serde_json::from_str(&text).unwrap();
    info["git"]["sha1"]
        .as_str()
        .unwrap_or_else(|| panic!("{} names no git.sha1", path.display()))
        .to_owned()
}

/// Returns one message for each way a `resolved` package differs from the
/// release that `standards` names: its version, or the commit it was
/// packaged from.
fn standards_drift(standards: &Standards, resolved: &[Resolved]) -> Vec<String> {
    let mut drift = Vec::new();
    for package in resolved {
        let Resolved {
            name,
            version,
            commit,
        } = package;
        if *version != standards.version {
            drift.push(format!(
                "crumbkit-standards.toml names version {} but Cargo.lock resolves {name} {version}",
                standards.version
            ));
        }
        if *commit != standards.commit {
            drift.push(format!(
                "crumbkit-standards.toml names commit {} but {name} {version} was packaged from commit {commit}",
                standards.commit
            ));
        }
    }
    drift
}

/// Returns a message when the names of the `resolved` packages differ from
/// the `adopted` profiles, so the drift check reads exactly the packages
/// whose profiles crumbkit-standards.toml adopts.
fn profile_mismatch(adopted: &[String], resolved: &[Resolved]) -> Option<String> {
    let mut adopted = adopted.to_vec();
    adopted.sort();
    let mut names: Vec<String> = resolved
        .iter()
        .map(|package| package.name.clone())
        .collect();
    names.sort();
    (adopted != names).then(|| {
        format!(
            "crumbkit-standards.toml adopts the profiles {adopted:?} but trew's packages \
             resolve the profiled crumbkit packages {names:?}"
        )
    })
}

#[test]
fn crumbkit_standards_toml_names_the_version_and_commit_of_the_crumbkit_packages_cargo_lock_resolves()
 {
    let resolved: Vec<Resolved> = resolved_crumbkit_packages(&resolved_metadata())
        .into_iter()
        .map(|(name, version, dir)| Resolved {
            name,
            version,
            commit: packaged_commit(&dir),
        })
        .collect();
    if let Some(mismatch) = profile_mismatch(&adopted_profiles(), &resolved) {
        panic!("{mismatch}");
    }
    let drift = standards_drift(&adoption_map().standards, &resolved);
    assert!(
        drift.is_empty(),
        "a crumbkit bump moves crumbkit-standards.toml's `standards` and the \
         committed index with it: {drift:?}"
    );
}

/// The release that the drift twins' maps name.
fn standards(version: &str, commit: &str) -> Standards {
    Standards {
        version: version.to_owned(),
        commit: commit.to_owned(),
    }
}

/// A crumbkit 0.6.5 package that the drift twins resolve.
fn crumbkit_0_6_5(commit: &str) -> Resolved {
    Resolved {
        name: "crumbkit".to_owned(),
        version: "0.6.5".to_owned(),
        commit: commit.to_owned(),
    }
}

/// A resolved 0.6.5 package named `name`, for the profile twins.
fn package(name: &str) -> Resolved {
    Resolved {
        name: name.to_owned(),
        ..crumbkit_0_6_5("aaaa")
    }
}

#[test]
fn resolved_packages_whose_names_differ_from_the_adopted_profiles_are_refused_even_when_the_counts_match()
 {
    let adopted = ["crumbkit".to_owned(), "crumbkit-durable".to_owned()];
    let resolved = [package("crumbkit-process"), package("crumbkit")];
    assert_eq!(
        profile_mismatch(&adopted, &resolved).as_deref(),
        Some(
            "crumbkit-standards.toml adopts the profiles [\"crumbkit\", \"crumbkit-durable\"] \
             but trew's packages resolve the profiled crumbkit packages [\"crumbkit\", \"crumbkit-process\"]"
        )
    );
}

#[test]
fn resolved_packages_named_like_the_adopted_profiles_in_any_order_are_admitted() {
    let adopted = ["crumbkit".to_owned(), "crumbkit-durable".to_owned()];
    let resolved = [package("crumbkit-durable"), package("crumbkit")];
    assert_eq!(profile_mismatch(&adopted, &resolved), None);
}

#[test]
fn a_map_naming_an_older_crumbkit_version_than_cargo_lock_resolves_is_refused() {
    let drift = standards_drift(&standards("0.6.4", "aaaa"), &[crumbkit_0_6_5("aaaa")]);
    assert_eq!(
        drift,
        ["crumbkit-standards.toml names version 0.6.4 but Cargo.lock resolves crumbkit 0.6.5"]
    );
}

#[test]
fn a_map_naming_the_crumbkit_version_cargo_lock_resolves_is_admitted() {
    let drift = standards_drift(&standards("0.6.5", "aaaa"), &[crumbkit_0_6_5("aaaa")]);
    assert_eq!(drift, Vec::<String>::new());
}

#[test]
fn a_map_naming_another_commit_than_the_crumbkit_package_was_packaged_from_is_refused() {
    let drift = standards_drift(&standards("0.6.5", "aaaa"), &[crumbkit_0_6_5("bbbb")]);
    assert_eq!(
        drift,
        [
            "crumbkit-standards.toml names commit aaaa but crumbkit 0.6.5 was packaged from commit bbbb"
        ]
    );
}

#[test]
fn a_map_naming_the_commit_the_crumbkit_package_was_packaged_from_is_admitted() {
    let drift = standards_drift(&standards("0.6.5", "bbbb"), &[crumbkit_0_6_5("bbbb")]);
    assert_eq!(drift, Vec::<String>::new());
}

#[test]
fn the_drift_check_reads_the_crumbkit_packages_with_a_profile_that_workspace_packages_resolve() {
    let metadata = json!({
        "workspace_members": ["trew"],
        "packages": [
            {"id": "trew", "name": "trew", "version": "0.1.0", "manifest_path": "/w/Cargo.toml"},
            {"id": "ck", "name": "crumbkit", "version": "0.6.5", "manifest_path": "/r/crumbkit-0.6.5/Cargo.toml"},
            {"id": "ckd", "name": "crumbkit-durable", "version": "0.6.5", "manifest_path": "/r/crumbkit-durable-0.6.5/Cargo.toml"},
            {"id": "ckt", "name": "crumbkit-test", "version": "0.6.5", "manifest_path": "/r/crumbkit-test-0.6.5/Cargo.toml"},
            {"id": "ckm", "name": "crumbkit-markdown", "version": "0.6.5", "manifest_path": "/r/crumbkit-markdown-0.6.5/Cargo.toml"},
        ],
        "resolve": {"nodes": [
            {"id": "trew", "deps": [
                {"pkg": "ck", "dep_kinds": [{"kind": null}]},
                {"pkg": "ckd", "dep_kinds": [{"kind": "build"}]},
                {"pkg": "ckt", "dep_kinds": [{"kind": "dev"}]},
                {"pkg": "ckm", "dep_kinds": [{"kind": null}]},
            ]},
            {"id": "ck", "deps": [{"pkg": "ckt", "dep_kinds": [{"kind": null}]}]},
        ]},
    });
    assert_eq!(
        resolved_crumbkit_packages(&metadata),
        [
            (
                "crumbkit".to_owned(),
                "0.6.5".to_owned(),
                PathBuf::from("/r/crumbkit-0.6.5")
            ),
            (
                "crumbkit-durable".to_owned(),
                "0.6.5".to_owned(),
                PathBuf::from("/r/crumbkit-durable-0.6.5")
            ),
        ]
    );
}

#[test]
fn the_kit_7_check_counts_only_crumbkit_crates_with_a_profile_and_admits_each_kind_it_needs() {
    let metadata = json!({"packages": [
        {"dependencies": [
            {"name": "crumbkit", "kind": null},
            {"name": "crumbkit-child", "kind": null},
            {"name": "crumbkit-test", "kind": "dev"},
        ]},
        {"dependencies": [
            {"name": "crumbkit-durable", "kind": "build"},
            {"name": "crumbkit-skills", "kind": null},
            {"name": "serde", "kind": null},
        ]},
    ]});
    assert_eq!(
        crumbkit_dependencies(&metadata),
        ["crumbkit", "crumbkit-durable", "crumbkit-skills"]
    );
}

#[test]
fn a_doc_near_trews_max_words_warns() {
    let standards = std::fs::read_to_string(root().join("standards.toml")).unwrap();
    let long = vec!["word"; 961].join(" ");
    let mut files = vec![
        ("standards.toml".to_owned(), standards.clone()),
        ("docs/plans/a-plan.md".to_owned(), long),
        ("docs/adr/README.md".to_owned(), "decisions\n".to_owned()),
    ];
    for path in adopted_paths(&standards) {
        let text = std::fs::read_to_string(root().join(&path)).unwrap();
        files.push((path, text));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let dir = repository(&files);
    let output = trew(dir.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let warnings = json_of(&output)["data"]["warnings"].to_string();
    assert!(warnings.contains("docs/plans/a-plan.md"), "{warnings}");
}

/// Returns the file and the index of each `[[adopt]]` entry of the
/// standards.toml `text`, read from its `file = "..."` and
/// `index = "..."` lines, which only `[[adopt]]` entries hold.
fn adopted_paths(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            ["file", "index"]
                .contains(&key.trim())
                .then(|| value.trim().trim_matches('"').to_owned())
        })
        .collect()
}
