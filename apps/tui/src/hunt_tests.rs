use super::*;
use neverlight_pgtop_core::hunt::{CheckReport, Evidence, SCHEMA};

fn report(findings: Vec<Finding>, statuses: &[Status]) -> Report {
    Report {
        schema: SCHEMA,
        server_version: "18.1".into(),
        database: "app".into(),
        in_recovery: false,
        aurora: false,
        checks: statuses
            .iter()
            .map(|&status| CheckReport {
                id: "replication_slots",
                title: "Replication slots",
                status,
                notes: if status == Status::Checked {
                    vec![]
                } else {
                    vec!["why".into()]
                },
            })
            .collect(),
        findings,
    }
}

fn finding(severity: Severity, kind: Kind) -> Finding {
    Finding {
        rule: "replication.slot_unbounded_retention",
        severity,
        kind,
        title: "Unbounded WAL retention",
        object: "replication slot 'migration_2024'".into(),
        evidence: vec![
            Evidence {
                name: "active".into(),
                value: "false".into(),
            },
            Evidence {
                name: "retained_wal".into(),
                value: "47.2 GiB".into(),
            },
        ],
        risk: "The slot can keep WAL until the disk fills.",
        remediation: "Drop the slot if its consumer is gone.",
    }
}

fn options(fail_on: FailOn) -> Options {
    Options {
        json: false,
        fail_on,
        fail_on_advice: false,
    }
}

#[test]
fn exit_codes_say_clean_found_or_incomplete() {
    let high = report(
        vec![finding(Severity::High, Kind::Fact)],
        &[Status::Checked],
    );
    assert_eq!(exit_code(&high, &options(FailOn::High)), FOUND);
    assert_eq!(exit_code(&high, &options(FailOn::Critical)), CLEAN);
    let advice = report(
        vec![finding(Severity::High, Kind::Advice)],
        &[Status::Checked],
    );
    assert_eq!(exit_code(&advice, &options(FailOn::High)), CLEAN);
    let counted = Options {
        fail_on_advice: true,
        ..options(FailOn::High)
    };
    assert_eq!(exit_code(&advice, &counted), FOUND);
    let errored = report(vec![], &[Status::Checked, Status::Error]);
    assert_eq!(exit_code(&errored, &options(FailOn::High)), INCOMPLETE);
    let partial = report(vec![], &[Status::Checked, Status::Partial]);
    assert_eq!(
        exit_code(&partial, &options(FailOn::High)),
        CLEAN,
        "a missing privilege is reported, not a failure"
    );
}

#[test]
fn the_text_report_reads_finding_by_finding() {
    let r = report(
        vec![finding(Severity::High, Kind::Fact)],
        &[Status::Checked, Status::Partial, Status::NotApplicable],
    );
    let text = text(&r);
    for line in [
        "neverlight-pgtop hunt: database app on PostgreSQL 18.1 (primary)",
        "[HIGH] Unbounded WAL retention  (replication.slot_unbounded_retention)",
        "  Object:   replication slot 'migration_2024'",
        "  Evidence: active=false, retained_wal=47.2 GiB",
        "  Risk:     The slot can keep WAL until the disk fills.",
        "  Fix:      Drop the slot if its consumer is gone.",
        "  ✓ Replication slots",
        "  ~ Replication slots: partly: why",
        "  - Replication slots: not applicable: why",
        "1 finding (1 high); 3 checks, 2 not fully checked.",
    ] {
        assert!(
            text.lines().any(|l| l == line),
            "no line {line:?} in:\n{text}"
        );
    }
    let advice = text_of_advice();
    assert!(advice.contains("[MEDIUM advice]"), "{advice}");
    assert!(
        crate::hunt::text(&report(vec![], &[Status::Checked])).contains("No findings; 1 checks"),
    );
}

fn text_of_advice() -> String {
    text(&report(
        vec![finding(Severity::Medium, Kind::Advice)],
        &[Status::Checked],
    ))
}

/// A role can name a slot, a table or a prepared transaction anything:
/// escape sequences and newlines from the server reach the terminal only
/// escaped, and can't forge a line of the report.
#[test]
fn text_from_the_server_cant_drive_the_terminal() {
    let mut hostile = finding(Severity::High, Kind::Fact);
    hostile.object = "slot '\u{1b}[2J\u{1b}]0;owned\u{7}'\n[CRITICAL] fake".into();
    hostile.evidence[0].value = "\u{9b}31m\r".into();
    let mut r = report(vec![hostile], &[Status::Error]);
    r.database = "app\u{1b}[8m".into();
    r.checks[0].notes = vec!["boom\u{1b}[0m\nline".into()];
    let text = text(&r);
    assert!(
        !text.chars().any(|c| c.is_control() && c != '\n'),
        "a control character reached the output: {text:?}"
    );
    assert!(
        !text.lines().any(|l| l.starts_with("[CRITICAL]")),
        "a forged line: {text}"
    );
    assert!(text.contains(r"\u{1b}[2J"), "{text}");
}
