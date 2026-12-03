//! Running the checks of every rule and collecting every import into
//! [`Results`].

use std::path::Path;
use std::time::Duration;

use jiff::civil::Date;

use crate::{
    CheckContext, Declarations, Outcome, Refusal, Registry, Results, RuleResult, SourceContext,
};

#[cfg(test)]
mod tests;

/// What a run reads besides the declarations.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct RunOptions<'a> {
    /// The repository's root, where commands run.
    pub root: &'a Path,
    /// Today's date, which review ages count from.
    pub today: Date,
    /// Only the rule with this full name runs, such as `local/readme`, when
    /// set. Imports still run, and only that rule of theirs is kept.
    pub only: Option<&'a str>,
    /// The timeout of a command or import that sets no `timeout_s`.
    pub default_timeout: Duration,
}

impl<'a> RunOptions<'a> {
    /// Returns the options of a run of every rule in `root` on `today`.
    #[must_use]
    pub const fn new(root: &'a Path, today: Date) -> Self {
        Self {
            root,
            today,
            only: None,
            default_timeout: crate::check::DEFAULT_TIMEOUT,
        }
    }
}

/// Runs every rule of `declarations` and every import with the extensions
/// of `registry`. A check whose kind returns an error makes its rule
/// `unreadable` with the error's code, and an import whose source returns
/// one is refused; the rest still run. The rules come in the order of
/// their groups, then their ids.
#[must_use]
pub fn run(declarations: &Declarations, registry: &Registry, options: &RunOptions<'_>) -> Results {
    let mut check_context = CheckContext::new(options.root, options.today);
    check_context.default_timeout = options.default_timeout;
    let mut results = Results {
        groups: declarations.groups.clone(),
        ..Results::default()
    };
    for rule in &declarations.rules {
        if options.only.is_some_and(|only| only != rule.name()) {
            continue;
        }
        let mut outcome = Outcome::Pass;
        let mut checks = Vec::new();
        let mut reviewed = false;
        for check in &rule.checks {
            let Some(kind) = registry.find_check(&check.kind) else {
                continue;
            };
            reviewed |= check.kind == "review";
            checks.push(kind.describe(check));
            let found = kind
                .run(check, rule, &check_context)
                .unwrap_or_else(|error| Outcome::NotRun {
                    code: error.code,
                    message: error.message,
                });
            outcome = outcome.worse(found);
        }
        results.rules.push(RuleResult {
            group: rule.group.clone(),
            id: rule.id.clone(),
            text: rule.text.clone(),
            outcome,
            checks,
            review: reviewed.then(|| rule.review.clone()),
        });
    }
    let mut source_context = SourceContext::new(options.root);
    source_context.default_timeout = options.default_timeout;
    for import in &declarations.imports {
        let Some(source) = registry.find_source(&import.kind) else {
            continue;
        };
        match source.collect(import, &source_context) {
            Ok(rules) => results.rules.extend(
                rules
                    .into_iter()
                    .map(|rule| RuleResult {
                        group: import.name.clone(),
                        id: rule.id,
                        text: rule.text,
                        outcome: rule.outcome,
                        checks: vec![format!("import {}", import.name)],
                        review: None,
                    })
                    .filter(|rule| options.only.is_none_or(|only| only == rule.name())),
            ),
            Err(error) => results.refused.push(Refusal {
                import: import.name.clone(),
                code: error.code,
                message: error.message,
            }),
        }
    }
    let order: Vec<&str> = results
        .groups
        .iter()
        .map(|group| group.name.as_str())
        .collect();
    results.rules.sort_by(|a, b| {
        let place = |group: &str| order.iter().position(|name| *name == group);
        place(&a.group)
            .cmp(&place(&b.group))
            .then_with(|| a.id.cmp(&b.id))
    });
    results
}
