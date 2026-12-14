//! The JSON report's shape is an interface (CI, audits): this pins it, so a
//! field can't change unnoticed. Changing it means bumping `SCHEMA`.

use super::*;

fn report() -> Report {
    Report {
        schema: SCHEMA,
        server_version: "18.1".into(),
        database: "app".into(),
        in_recovery: false,
        aurora: false,
        checks: vec![
            CheckReport {
                id: "replication_slots",
                title: "Replication slots",
                status: Status::Checked,
                notes: vec![],
            },
            CheckReport {
                id: "sequences",
                title: "Sequences near their limit (this database)",
                status: Status::Partial,
                notes: vec!["2 sequences not checked: needs SELECT or USAGE on them".into()],
            },
        ],
        findings: vec![Finding {
            rule: "replication.slot_unbounded_retention",
            severity: Severity::High,
            kind: Kind::Fact,
            title: "Unbounded WAL retention",
            object: "replication slot 'migration_2024'".into(),
            evidence: vec![Evidence {
                name: "retained_wal".into(),
                value: "47.2 GiB".into(),
            }],
            risk: "r",
            remediation: "m",
        }],
    }
}

#[test]
fn the_json_report_keeps_its_shape() {
    let json = serde_json::to_value(report()).expect("serializes");
    let expected = serde_json::json!({
        "schema": 1,
        "server_version": "18.1",
        "database": "app",
        "in_recovery": false,
        "aurora": false,
        "checks": [
            {"id": "replication_slots", "title": "Replication slots",
             "status": "checked", "notes": []},
            {"id": "sequences", "title": "Sequences near their limit (this database)",
             "status": "partial",
             "notes": ["2 sequences not checked: needs SELECT or USAGE on them"]}
        ],
        "findings": [{
            "rule": "replication.slot_unbounded_retention",
            "severity": "high",
            "kind": "fact",
            "title": "Unbounded WAL retention",
            "object": "replication slot 'migration_2024'",
            "evidence": [{"name": "retained_wal", "value": "47.2 GiB"}],
            "risk": "r",
            "remediation": "m"
        }]
    });
    assert_eq!(json, expected);
}

#[test]
fn what_fails_the_hunt() {
    let mut r = report();
    assert!(r.fails(Severity::High, false));
    assert!(!r.fails(Severity::Critical, false));
    r.findings[0].kind = Kind::Advice;
    assert!(
        !r.fails(Severity::High, false),
        "advice counts only if asked"
    );
    assert!(r.fails(Severity::High, true));

    assert!(!r.incomplete());
    r.checks[1].status = Status::Error;
    assert!(r.incomplete(), "a check that errored");
    r.checks = vec![CheckReport {
        id: "x",
        title: "x",
        status: Status::NotChecked,
        notes: vec![],
    }];
    assert!(r.incomplete(), "nothing could run");
}

#[test]
fn every_check_has_its_own_id() {
    let mut ids: Vec<_> = Check::ALL.iter().map(|c| c.id()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), Check::ALL.len());
}
