//! [`Rule`], one requirement that standards.toml declares, [`Reviewed`],
//! a person's review of it, and [`Group`], the rules that share a prefix.

use jiff::civil::Date;

/// The maximum age in days of a review when the rule sets none.
pub const DEFAULT_MAX_AGE_DAYS: u32 = 90;

/// The largest `max_age_days` standards.toml accepts, ten years. A larger
/// value is refused with `trew::standards::invalid`, so a typing mistake
/// cannot keep a review in date for ever.
pub const MAX_AGE_DAYS_CAP: u32 = 3650;

/// One requirement that standards.toml or a file it adopts declares.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Rule {
    /// The rule's group: the adopted standard, such as `acme-standards`,
    /// a `[[group]]` that declares a pin or a limit of the rule, or `local` for a
    /// rule standards.toml writes itself.
    pub group: String,
    /// The rule's id within its group, such as `BASE-50` or `readme`.
    pub id: String,
    /// The concern group that the rule's standard names for it, such as
    /// `language-version` for `acme-standards/BASE-58`, from the index of
    /// the standard the repository commits. `None` for a rule
    /// standards.toml writes itself, and for an adopted rule whose map
    /// names no index or whose index lacks it.
    pub concern: Option<String>,
    /// What the rule requires, as prose.
    pub text: String,
    /// How the rule is checked, as prose. trew never runs it.
    pub check: String,
    /// The rule's own maximum age of a review in days, 90 unless the rule
    /// sets it. A review that sets its own replaces it while that review is
    /// the newest; [`Rule::review_max_age_days`] gives the age that applies.
    pub max_age_days: u32,
    /// Every review of the rule, in the order standards.toml lists them:
    /// the rule's own `reviewed`, then each `[[review]]` that names it.
    pub reviews: Vec<Reviewed>,
    /// The version pins that judge the rule, from its standard's index or
    /// its `[[group]]`. `trew report` judges a rule with pins itself, and
    /// it passes only when every pin holds.
    pub pins: Vec<crate::Pin>,
    /// The word limit that judges the rule, from its standard's index or
    /// its `[[group]]`. `trew report` judges a rule with a limit itself,
    /// and a rule has a limit or pins, never both.
    pub limit: Option<crate::Limit>,
    /// The Dependabot check that judges the rule, from its standard's
    /// index. `trew report` judges a rule with a check itself, and a rule
    /// with a check has no pin and no limit.
    pub dependabot: Option<crate::Dependabot>,
    /// The secrets check that judges the rule, from its standard's index.
    /// `trew report` judges a rule with a check itself, and a rule with a
    /// check has no pin, no limit and no Dependabot check.
    pub secrets: Option<crate::Secrets>,
}

/// One review: who reviewed a rule, on which day, and for how long it
/// stays in date if the review says.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reviewed {
    /// Who reviewed it, as standards.toml names them.
    pub by: String,
    /// The day of the review.
    pub on: Date,
    /// The most days the review stays in date, when the `[[review]]`
    /// entry sets it. It replaces the rule's own while this is the newest
    /// review.
    pub max_age_days: Option<u32>,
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
    /// `check` says, with no concern group, the default maximum age and no
    /// review.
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
            concern: None,
            text: text.into(),
            check: check.into(),
            max_age_days: DEFAULT_MAX_AGE_DAYS,
            reviews: Vec::new(),
            pins: Vec::new(),
            limit: None,
            dependabot: None,
            secrets: None,
        }
    }

    /// Returns the newest review: the latest `on`, of two reviews on the
    /// same day the one with the shorter maximum age, and of two with the
    /// same age the one whose `by` sorts first, so the order of the
    /// entries never changes the answer. `None` when nobody has reviewed
    /// the rule.
    #[must_use]
    pub fn newest_review(&self) -> Option<&Reviewed> {
        self.reviews.iter().max_by_key(|review| {
            (
                review.on,
                std::cmp::Reverse(self.age_of(review)),
                std::cmp::Reverse(review.by.as_str()),
            )
        })
    }

    /// Returns the most days the newest review stays in date: that
    /// review's own `max_age_days`, or else the rule's.
    #[must_use]
    pub fn review_max_age_days(&self) -> u32 {
        self.newest_review()
            .map_or(self.max_age_days, |review| self.age_of(review))
    }

    /// Returns the most days `review` stays in date.
    fn age_of(&self, review: &Reviewed) -> u32 {
        review.max_age_days.unwrap_or(self.max_age_days)
    }

    /// Returns the rule's full name, `<group>/<id>`, which `[[review]]`
    /// entries and results files use.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }
}

impl Reviewed {
    /// Returns the review by `by` on `on`, which takes the rule's maximum
    /// age.
    #[must_use]
    pub fn new(by: impl Into<String>, on: Date) -> Self {
        Self {
            by: by.into(),
            on,
            max_age_days: None,
        }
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

/// A rule of an adopted standard that no binding measures: one that
/// standards.toml declares opted out or not applicable, one of a profile
/// that the map does not adopt, or one of an adopted profile that nothing
/// accounts for. Only a standard whose index is `trew/index/v3`, `v4` or `v5` gives the
/// last two, because only that index names each rule's profile.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Unbound {
    /// The rule's standard, such as `acme-standards`.
    pub group: String,
    /// The rule's id within its standard, such as `BASE-50`.
    pub id: String,
    /// The concern group that the standard's index names for it, if any.
    pub concern: Option<String>,
    /// What accounts for the rule, if anything.
    pub stance: Stance,
}

/// What accounts for a rule that no binding measures.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stance {
    /// standards.toml's `[[opt_out]]`: the repository decided not to meet
    /// the rule.
    OptedOut(Declaration),
    /// standards.toml's `[[not_applicable]]`, or a profile that the map
    /// does not adopt: the rule does not apply to the repository.
    NotApplicable(Declaration),
    /// Nothing: the rule is in a profile the map adopts, and no binding,
    /// opt-out or not-applicable entry names it.
    NotReported,
}

/// Why a rule is opted out or not applicable, and who said so.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Declaration {
    /// Why, as one or more sentences.
    pub reason: String,
    /// A decision or an issue that records it, as an https address.
    pub link: Option<String>,
    /// Who declared it.
    pub by: DeclaredBy,
}

/// Who declared a rule opted out or not applicable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DeclaredBy {
    /// An entry of standards.toml.
    StandardsToml,
    /// trew, because the map adopts no profile that holds the rule.
    Profile,
}

impl Unbound {
    /// Returns the rule's full name, `<group>/<id>`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }
}

impl DeclaredBy {
    /// Returns the `declared_by` that a `trew/compliance-report/v1` rule holds:
    /// `standards.toml` or `profile`.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::StandardsToml => "standards.toml",
            Self::Profile => "profile",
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
