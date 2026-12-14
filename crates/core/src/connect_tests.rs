use super::*;
use std::collections::BTreeMap;

/// `name -> value` from either form, so the two can be compared.
fn settings(text: &str, pair: &str, sep: &str) -> BTreeMap<String, String> {
    text.split(sep)
        .filter_map(|part| {
            let part = part.trim().trim_start_matches(pair).trim();
            let (name, value) = part.split_once(['=', ' '])?;
            let value = value.trim().trim_start_matches('=').trim();
            Some((name.trim().to_string(), value.to_string()))
        })
        .collect()
}

#[test]
fn set_applies_the_same_limits_as_the_startup_options() {
    let limits = SessionLimits {
        statement_timeout_ms: 1234,
        lock_timeout_ms: 56,
        idle_in_transaction_ms: 7890,
        ..SessionLimits::default()
    };
    let startup = settings(&session_options(&limits), "c", "-");
    let set = settings(&session_sets(&limits), "SET", ";");
    assert_eq!(startup.len(), 4, "{startup:?}");
    assert_eq!(startup, set);
    assert_eq!(set["statement_timeout"], "1234");
}

#[test]
fn an_explicit_choice_is_resolved_from_the_start() {
    assert_eq!(Resolution::new(LimitsVia::Auto).applied_via(), None);
    assert_eq!(
        Resolution::new(LimitsVia::Startup).applied_via(),
        Some(LimitsVia::Startup)
    );
    assert_eq!(
        Resolution::new(LimitsVia::Set).applied_via(),
        Some(LimitsVia::Set)
    );
}
