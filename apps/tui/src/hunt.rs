//! `neverlight-pgtop hunt <remote>` (#80): every check once, a report as text or JSON,
//! and an exit code a CI job or a scheduled audit can act on. The checks
//! and rules are core's (`neverlight_pgtop_core::hunt`); this prints them.

use neverlight_pgtop_core::hunt::{Finding, Host, Kind, Report, Severity, Status, Thresholds};
use std::fmt::Write;

/// The least severity that fails the hunt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum FailOn {
    Low,
    Medium,
    High,
    Critical,
}

impl FailOn {
    fn severity(self) -> Severity {
        match self {
            FailOn::Low => Severity::Low,
            FailOn::Medium => Severity::Medium,
            FailOn::High => Severity::High,
            FailOn::Critical => Severity::Critical,
        }
    }
}

pub struct Options {
    pub json: bool,
    pub fail_on: FailOn,
    pub fail_on_advice: bool,
}

/// Nothing at --fail-on or worse, every check ran.
pub const CLEAN: i32 = 0;
/// A finding at --fail-on or worse.
pub const FOUND: i32 = 1;
/// The hunt couldn't run, or a check's query failed.
pub const INCOMPLETE: i32 = 2;

/// Hunt `remote`, print the report, return the exit code.
pub async fn run(remote: &str, options: &Options, aws_profile: Option<&str>) -> i32 {
    match hunt(remote, aws_profile).await {
        Ok(report) => {
            if options.json {
                match report.to_json() {
                    Ok(json) => println!("{json}"),
                    Err(e) => {
                        eprintln!("neverlight-pgtop hunt: {e}");
                        return INCOMPLETE;
                    }
                }
            } else {
                print!("{}", text(&report));
            }
            exit_code(&report, options)
        }
        Err(e) => {
            eprintln!("neverlight-pgtop hunt: {}", clean(&e.to_string()));
            INCOMPLETE
        }
    }
}

async fn hunt(
    remote: &str,
    aws_profile: Option<&str>,
) -> Result<Report, Box<dyn std::error::Error>> {
    let config = neverlight_pgtop_core::config::load_config()
        .map_err(|e| format!("failed to load config: {e}"))?;
    let Some(rcfg) = config.remotes.iter().find(|r| r.name == remote) else {
        return Err(format!("remote '{remote}' not found in config").into());
    };
    let (db, _) = crate::connect(rcfg, aws_profile).await?;
    let host = Host {
        memory_bytes: rcfg
            .memory
            .as_ref()
            .map(|m| i64::try_from(m.bytes()).unwrap_or(i64::MAX)),
    };
    db.hunt(&Thresholds::default(), &host).await.map_err(|e| {
        format!(
            "{remote}: {}",
            neverlight_pgtop_core::db::describe(e.as_ref())
        )
        .into()
    })
}

pub fn exit_code(report: &Report, options: &Options) -> i32 {
    if report.incomplete() {
        INCOMPLETE
    } else if report.fails(options.fail_on.severity(), options.fail_on_advice) {
        FOUND
    } else {
        CLEAN
    }
}

/// `text` from the server, safe to print: object names, evidence and
/// errors can hold anything a role could put in a name or a query, terminal
/// escape sequences and newlines included. Control characters are printed
/// escaped (`\u{1b}`, `\n`), never sent to the terminal.
pub fn clean(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() {
                c.escape_default().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// The report for a terminal: findings worst first, then every check.
pub fn text(report: &Report) -> String {
    let mut out = String::new();
    let role = if report.in_recovery {
        "standby"
    } else {
        "primary"
    };
    let aurora = if report.aurora { ", Aurora" } else { "" };
    let _ = writeln!(
        out,
        "neverlight-pgtop hunt: database {} on PostgreSQL {} ({role}{aurora})\n",
        clean(&report.database),
        clean(&report.server_version)
    );
    for finding in &report.findings {
        out.push_str(&finding_text(finding));
        out.push('\n');
    }
    let _ = writeln!(out, "Checks:");
    for check in &report.checks {
        let (mark, word) = match check.status {
            Status::Checked => ("✓", ""),
            Status::Partial => ("~", "partly: "),
            Status::NotChecked => ("-", "not checked: "),
            Status::NotApplicable => ("-", "not applicable: "),
            Status::Error => ("!", "error: "),
        };
        let notes = clean(&check.notes.join("; "));
        if notes.is_empty() {
            let _ = writeln!(out, "  {mark} {}", check.title);
        } else {
            let _ = writeln!(out, "  {mark} {}: {word}{notes}", check.title);
        }
    }
    let _ = writeln!(out, "\n{}", summary(report));
    out
}

fn finding_text(f: &Finding) -> String {
    let advice = if f.kind == Kind::Advice {
        " advice"
    } else {
        ""
    };
    let evidence: Vec<String> = f
        .evidence
        .iter()
        .map(|e| format!("{}={}", clean(&e.name), clean(&e.value)))
        .collect();
    format!(
        "[{}{advice}] {}  ({})\n  Object:   {}\n  Evidence: {}\n  Risk:     {}\n  Fix:      {}\n",
        f.severity.label(),
        f.title,
        f.rule,
        clean(&f.object),
        evidence.join(", "),
        f.risk,
        f.remediation
    )
}

fn summary(report: &Report) -> String {
    let count = |s: Severity| report.findings.iter().filter(|f| f.severity == s).count();
    let by_severity: Vec<String> = [
        Severity::Critical,
        Severity::High,
        Severity::Medium,
        Severity::Low,
    ]
    .into_iter()
    .filter(|&s| count(s) > 0)
    .map(|s| format!("{} {}", count(s), s.label().to_lowercase()))
    .collect();
    let findings = match report.findings.len() {
        0 => "No findings".to_string(),
        n => format!("{n} finding{} ({})", plural(n), by_severity.join(", ")),
    };
    let not_full = report
        .checks
        .iter()
        .filter(|c| c.status != Status::Checked)
        .count();
    format!(
        "{findings}; {} checks, {not_full} not fully checked.",
        report.checks.len()
    )
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

#[cfg(test)]
#[path = "hunt_tests.rs"]
mod tests;
