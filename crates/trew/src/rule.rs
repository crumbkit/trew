//! [`Rule`], one requirement on the repository with the checks that judge
//! it, and [`Check`], one of those checks.

use jiff::civil::Date;

/// The maximum age in days of a review when the rule sets none.
pub const DEFAULT_MAX_AGE_DAYS: u32 = 90;

/// One requirement on the repository and the checks that judge it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Rule {
    /// The group the rule belongs to: the adopted standard, such as
    /// `rust-standards`, the import's name, or `local` for a rule written
    /// in standards.toml.
    pub group: String,
    /// The rule's id within its group, such as `BASE-50` or `readme`.
    pub id: String,
    /// What the rule requires, as prose.
    pub text: String,
    /// The checks that judge the rule. Its outcome is the worst of theirs.
    pub checks: Vec<Check>,
    /// The review that a `review` check reads.
    pub review: Review,
}

/// The review of a rule that a `review` check reads.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Review {
    /// The newest review, or `None` when nobody has reviewed the rule.
    pub reviewed: Option<Reviewed>,
    /// The most days a review stays in date.
    pub max_age_days: u32,
    /// Where standards.toml records the review, which decides the lines a
    /// stale row tells the reader to add.
    pub recorded: Recorded,
}

/// Where standards.toml records a rule's review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// In the rule's own `reviewed = { by, on }`, for a `[[rule]]`.
    Inline,
    /// In a `[[review]]` entry, for a rule that an adopted file declares.
    Entry,
}

/// One review: who reviewed the rule and on which day.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reviewed {
    /// Who reviewed it, as standards.toml names them.
    pub by: String,
    /// The day of the review.
    pub on: Date,
}

/// One check of a rule: the name of its kind, such as `command`, and the
/// parameters that kind reads.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Check {
    /// The name of the check kind that runs it.
    pub kind: String,
    /// The parameters the kind reads, such as `command` and `timeout_s`.
    pub params: toml::Table,
}

impl Rule {
    /// Returns the rule `id` of `group`, requiring `text`, with no checks
    /// and no review. A review records itself in a `[[review]]` entry.
    #[must_use]
    pub fn new(group: impl Into<String>, id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            group: group.into(),
            id: id.into(),
            text: text.into(),
            checks: Vec::new(),
            review: Review {
                reviewed: None,
                max_age_days: DEFAULT_MAX_AGE_DAYS,
                recorded: Recorded::Entry,
            },
        }
    }

    /// Adds `check` to the rule.
    #[must_use]
    pub fn check(mut self, check: Check) -> Self {
        self.checks.push(check);
        self
    }

    /// Returns the rule's full name, `<group>/<id>`, which `[[review]]`
    /// entries and `--rule` use.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }
}

impl Reviewed {
    /// Returns the review by `by` on `on`.
    #[must_use]
    pub fn new(by: impl Into<String>, on: Date) -> Self {
        Self { by: by.into(), on }
    }
}

impl Check {
    /// Returns a check of kind `kind` with no parameters.
    #[must_use]
    pub fn new(kind: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            params: toml::Table::new(),
        }
    }

    /// Returns a `command` check that runs `command` with `sh -c` from the
    /// repository's root.
    #[must_use]
    pub fn command(command: impl Into<String>) -> Self {
        Self::new("command").param("command", command.into())
    }

    /// Returns a `review` check, which passes while the rule's review is in
    /// date.
    #[must_use]
    pub fn review() -> Self {
        Self::new("review")
    }

    /// Sets the parameter `key` to `value`.
    #[must_use]
    pub fn param(mut self, key: impl Into<String>, value: impl Into<toml::Value>) -> Self {
        self.params.insert(key.into(), value.into());
        self
    }
}

/// Returns true when `text` can be a rule's id or a group's name: an ASCII
/// letter or digit, then ASCII letters, digits, `.`, `_` and `-`.
pub(crate) fn is_word(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}
