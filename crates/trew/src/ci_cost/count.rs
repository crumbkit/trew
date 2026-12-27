//! How [`super::ci_cost`] counts what each check cost and caught from the
//! jobs it gathered.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;

use super::{Attempt, CheckCost, CiCost, CommitKey, Gathered, Verdict};

impl Gathered {
    /// Counts what each check cost and caught.
    pub(super) fn count(self) -> CiCost {
        let mut costs: BTreeMap<String, CheckCost> = BTreeMap::new();
        for (check, totals) in &self.checks {
            let (Some(first_seen), Some(last_seen)) = (totals.first_seen, totals.last_seen) else {
                continue;
            };
            costs.insert(
                check.clone(),
                CheckCost {
                    check: check.clone(),
                    commits: 0,
                    failed: 0,
                    sole_catches: 0,
                    flaky: 0,
                    runner_seconds: totals.runner_seconds,
                    main_runs: totals.main_commits.len(),
                    first_seen,
                    last_seen,
                },
            );
        }
        // Per commit, the checks that failed and that no run of it passed.
        let mut failing: BTreeMap<&CommitKey, Vec<&str>> = BTreeMap::new();
        let mut passed: BTreeSet<(&CommitKey, &str)> = BTreeSet::new();
        for ((key, check), runs) in &self.verdicts {
            let Some(cost) = costs.get_mut(check) else {
                continue;
            };
            cost.commits += 1;
            let failed_in = |(run, attempt): &Attempt| {
                runs.iter().any(|((r, a), verdict)| {
                    *r == *run && *a < *attempt && *verdict == Verdict::Fail
                })
            };
            if !runs.values().any(|verdict| *verdict == Verdict::Fail) {
                passed.insert((key, check.as_str()));
                continue;
            }
            cost.failed += 1;
            // A failure is flaky when a later attempt of its run passed. A
            // commit that also passed in another run or an earlier attempt
            // counts as failed, but is neither flaky nor failing.
            let rerun_passed = runs
                .iter()
                .any(|(attempt, verdict)| *verdict == Verdict::Pass && failed_in(attempt));
            let any_pass = runs.values().any(|verdict| *verdict == Verdict::Pass);
            if any_pass {
                passed.insert((key, check.as_str()));
            }
            if rerun_passed {
                cost.flaky += 1;
            } else if !any_pass {
                failing.entry(key).or_default().push(check.as_str());
            }
        }
        let mut branches: BTreeMap<&str, Vec<(Option<Timestamp>, &CommitKey)>> = BTreeMap::new();
        for (key, first) in &self.first_start {
            branches
                .entry(key.0.as_str())
                .or_default()
                .push((*first, key));
        }
        for commits in branches.values_mut() {
            commits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.1.cmp(&b.1.1)));
            for (index, (_, key)) in commits.iter().enumerate() {
                let Some([check]) = failing.get(key).map(Vec::as_slice) else {
                    continue;
                };
                let passed_later = commits
                    .iter()
                    .skip(index + 1)
                    .any(|(_, later)| passed.contains(&(*later, *check)));
                if let (true, Some(cost)) = (passed_later, costs.get_mut(*check)) {
                    cost.sole_catches += 1;
                }
            }
        }
        let mut checks: Vec<CheckCost> = costs.into_values().collect();
        checks.sort_by(|a, b| {
            let rate = match (a.per_100_hours(), b.per_100_hours()) {
                (Some(a), Some(b)) => a.total_cmp(&b),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            };
            rate.then_with(|| b.runner_seconds.cmp(&a.runner_seconds))
                .then_with(|| a.check.cmp(&b.check))
        });
        CiCost {
            checks,
            running: self.running,
        }
    }
}
