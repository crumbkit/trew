//! [`Rule`], one requirement that standards.toml declares, [`Reviewed`],
//! a person's review of it, and [`Group`], the rules that share a prefix.

use jiff::civil::Date;

/// The maximum age in days of a review when the rule sets none.
pub const DEFAULT_MAX_AGE_DAYS: u32 = 90;

/// One requirement that standards.toml or a file it adopts declares.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rule {
    /// The rule's group: the adopted standard, such as `rust-standards`,
    /// or `local` for a rule standards.toml writes itself.
    pub group: String,
    /// The rule's id within its group, such as `BASE-50` or `readme`.
    pub id: String,
    /// What the rule requires, as prose.
    pub text: String,
    /// How the rule is checked, as prose. trew never runs it.
    pub check: String,
    /// The most days a review stays in date.
    pub max_age_days: u32,
    /// The newest review, or `None` when nobody has reviewed the rule.
    pub reviewed: Option<Reviewed>,
}

/// One review: who reviewed a rule and on which day.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reviewed {
    /// Who reviewed it, as standards.toml names them.
    pub by: String,
    /// The day of the review.
    pub on: Date,
}

/// One group of rules, which the report shows as one row of counts.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Group {
    /// The group's name, which its rules' names start with.
    pub name: String,
    /// The group's title.
    pub title: String,
    /// Whether a results file supplies the group's rules with their own
    /// text, as a `[[group]]` entry declares.
    pub supplied: bool,
}

impl Rule {
    /// Returns the rule `id` of `group`, requiring `text` and checked as
    /// `check` says, with the default maximum age and no review.
    #[must_use]
    pub fn new(
        group: impl Into<String>,
        id: impl Into<String>,
        text: impl Into<String>,
        check: impl Into<String>,
    ) -> Self {
        Self {
            group: group.into(),
            id: id.into(),
            text: text.into(),
            check: check.into(),
            max_age_days: DEFAULT_MAX_AGE_DAYS,
            reviewed: None,
        }
    }

    /// Returns the rule's full name, `<group>/<id>`, which `[[review]]`
    /// entries and results files use.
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

impl Group {
    /// Returns the group `name` with `title`. `supplied` is true for a
    /// group whose rules a results file supplies.
    #[must_use]
    pub fn new(name: impl Into<String>, title: impl Into<String>, supplied: bool) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            supplied,
        }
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
