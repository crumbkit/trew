mod html;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use trew::{MatrixReport, RepoReport, RepoSource, Spec, Verdict, evaluate_matrix, evaluate_repo};

/// Declarative, pull-based standards scanner across repositories.
#[derive(Debug, Parser)]
#[command(name = "trew", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Scan multiple repositories and print a repos x facts matrix.
    Matrix {
        /// Path to the central standards.toml file.
        #[arg(long, short = 's')]
        standards: PathBuf,
        /// Read each repository at this git ref (for example `origin/main`)
        /// instead of its working tree.
        #[arg(long)]
        git_ref: Option<String>,
        /// Print machine-readable JSON instead of the text matrix.
        #[arg(long, conflicts_with = "html")]
        json: bool,
        /// Print a single self-contained HTML matrix page.
        #[arg(long, conflicts_with = "json")]
        html: bool,
        /// Show only failing/waived facts in the details section.
        #[arg(long)]
        only_failing: bool,
        /// Repository directories to scan.
        #[arg(required = true)]
        repos: Vec<PathBuf>,
    },
    /// Check one repository against the central standards.toml (exit 1 on failure).
    Check {
        /// Path to the central standards.toml file.
        #[arg(long, short = 's')]
        standards: PathBuf,
        /// Read the repository at this git ref instead of its working tree.
        #[arg(long)]
        git_ref: Option<String>,
        /// Print machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Repository directory (defaults to `.`).
        #[arg(default_value = ".")]
        repo: PathBuf,
    },
    /// Print every observed fact value for one repository.
    Facts {
        /// Path to the central standards.toml file.
        #[arg(long, short = 's')]
        standards: PathBuf,
        /// Read the repository at this git ref instead of its working tree.
        #[arg(long)]
        git_ref: Option<String>,
        /// Print machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Repository directory (defaults to `.`).
        #[arg(default_value = ".")]
        repo: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("trew: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Command::Matrix {
            standards,
            git_ref,
            json,
            html,
            only_failing,
            repos,
        } => {
            let spec = Spec::from_file(&standards).map_err(|e| e.to_string())?;
            let mut sources = Vec::with_capacity(repos.len());
            for path in repos {
                let source = open_source(path, git_ref.as_deref())?;
                sources.push(source);
            }
            let report = evaluate_matrix(&spec, &sources).map_err(|e| e.to_string())?;
            if json {
                let out = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
                println!("{out}");
            } else if html {
                println!("{}", html::render_matrix_html(&report));
            } else {
                print_matrix(&report, only_failing);
            }
            let any_failed = report.repos.iter().any(|r| r.failed > 0);
            Ok(if any_failed {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Check {
            standards,
            git_ref,
            json,
            repo,
        } => {
            let spec = Spec::from_file(&standards).map_err(|e| e.to_string())?;
            let source = open_source(repo, git_ref.as_deref())?;
            let report = evaluate_repo(&spec, &source).map_err(|e| e.to_string())?;
            if json {
                let out = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
                println!("{out}");
            } else {
                print_repo(&report, true);
            }
            Ok(if report.failed > 0 {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Facts {
            standards,
            git_ref,
            json,
            repo,
        } => {
            let spec = Spec::from_file(&standards).map_err(|e| e.to_string())?;
            let source = open_source(repo, git_ref.as_deref())?;
            let report = evaluate_repo(&spec, &source).map_err(|e| e.to_string())?;
            if json {
                let out = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
                println!("{out}");
            } else {
                print_repo(&report, false);
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn open_source(path: PathBuf, git_ref: Option<&str>) -> Result<RepoSource, String> {
    match git_ref {
        Some(r) => RepoSource::from_git_ref(path, r).map_err(|e| e.to_string()),
        None => RepoSource::from_fs(path).map_err(|e| e.to_string()),
    }
}

fn print_matrix(report: &MatrixReport, only_failing: bool) {
    if let Some(name) = &report.standards {
        println!("Standards: {name}");
    }

    let repo_w = report
        .repos
        .iter()
        .map(|r| r.repo.len())
        .max()
        .unwrap_or(4)
        .max(4);

    let col_widths: Vec<usize> = report.fact_labels.iter().map(|l| l.len().max(3)).collect();

    // Header row
    print!("{:<repo_w$}", "REPO");
    for (label, w) in report.fact_labels.iter().zip(&col_widths) {
        print!("  {:^w$}", label);
    }
    println!("  SCORE");

    // Separator
    print!("{}", "-".repeat(repo_w));
    for w in &col_widths {
        print!("  {}", "-".repeat(*w));
    }
    println!("  -----");

    let mut total_pass = 0usize;
    let mut total_fail = 0usize;
    let mut total_waived = 0usize;

    for r in &report.repos {
        total_pass += r.passed;
        total_fail += r.failed;
        total_waived += r.waived;
        print!("{:<repo_w$}", r.repo);
        for (fact, w) in r.facts.iter().zip(&col_widths) {
            let sym = match fact.verdict {
                Verdict::Pass => "ok",
                Verdict::Fail => "NO",
                Verdict::Waived => "~",
                Verdict::NotApplicable => ".",
            };
            print!("  {:^w$}", sym);
        }
        let applicable = r.passed + r.failed + r.waived;
        println!("  {}/{}", r.passed + r.waived, applicable);
    }

    println!(
        "\nSummary: {} repos | {} pass, {} fail, {} waived",
        report.repos.len(),
        total_pass,
        total_fail,
        total_waived
    );

    // Drift details
    let mut printed_header = false;
    for r in &report.repos {
        for f in &r.facts {
            let show = match f.verdict {
                Verdict::Fail | Verdict::Waived => true,
                Verdict::Pass => !only_failing && false,
                Verdict::NotApplicable => false,
            };
            if show {
                if !printed_header {
                    println!("\nDrift & Waivers:");
                    printed_header = true;
                }
                let tag = if f.verdict == Verdict::Fail {
                    "FAIL"
                } else {
                    "WAIV"
                };
                let detail = f.detail.as_deref().unwrap_or(&f.observed);
                println!("  [{tag}] {:<repo_w$}  {:<24}  {detail}", r.repo, f.id);
            }
        }
    }
}

fn print_repo(report: &RepoReport, only_issues: bool) {
    let applicable = report.passed + report.failed + report.waived;
    println!(
        "{}: {}/{} passing ({} failed, {} waived, {} n/a)",
        report.repo,
        report.passed + report.waived,
        applicable,
        report.failed,
        report.waived,
        report.not_applicable
    );
    let id_w = report.facts.iter().map(|f| f.id.len()).max().unwrap_or(4);
    for f in &report.facts {
        if only_issues && !matches!(f.verdict, Verdict::Fail | Verdict::Waived) {
            continue;
        }
        let tag = match f.verdict {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Waived => "WAIV",
            Verdict::NotApplicable => " N/A",
        };
        let extra = f
            .detail
            .as_deref()
            .map(|d| format!(" ({d})"))
            .unwrap_or_default();
        println!("  [{tag}] {:<id_w$}  {}{extra}", f.id, f.observed);
    }
}
