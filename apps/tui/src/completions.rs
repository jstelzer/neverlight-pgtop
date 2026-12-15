//! Shell completion: `COMPLETE=<shell> neverlight-pgtop` prints the registration script
//! for bash, zsh or fish, and the shell then calls neverlight-pgtop on each Tab for the
//! candidates (clap_complete's `CompleteEnv`). Remote and layout names come
//! from the config directory at that moment.
//!
//! A completer only reads: no keyring, no database, no write to the config
//! (`remote_names_in` doesn't scrub a legacy password). A config it can't
//! read completes to nothing rather than printing into the shell's prompt;
//! `neverlight-pgtop remote list` and `neverlight-pgtop monitor` report the error.

use clap_complete::engine::CompletionCandidate;
use neverlight_pgtop_core::config::{Auth, LimitsVia, SslMode, config_path, remote_names_in};
use neverlight_pgtop_core::layout as saved;

/// The remotes in the config, for `monitor <REMOTE>` and `remote remove`.
pub fn remotes() -> Vec<CompletionCandidate> {
    let names = config_path().and_then(|path| remote_names_in(&path));
    names
        .unwrap_or_default()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// The layouts `--layout` takes: built in, then saved, each name once.
pub fn layouts() -> Vec<CompletionCandidate> {
    let mut names: Vec<String> = crate::layout::BUILT_IN
        .iter()
        .map(|(name, _)| name.to_string())
        .collect();
    let saved = saved::dir().and_then(|dir| saved::list_in(&dir));
    for name in saved.unwrap_or_default() {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.into_iter().map(CompletionCandidate::new).collect()
}

/// `--sslmode`'s values.
pub fn sslmodes() -> Vec<CompletionCandidate> {
    SslMode::names().map(CompletionCandidate::new).collect()
}

/// `--limits-via`'s values.
pub fn limits_vias() -> Vec<CompletionCandidate> {
    LimitsVia::names().map(CompletionCandidate::new).collect()
}

/// `--auth`'s values.
pub fn auths() -> Vec<CompletionCandidate> {
    Auth::KINDS
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// AWS profile names from `~/.aws/config` and `~/.aws/credentials`.
pub fn aws_profiles() -> Vec<CompletionCandidate> {
    neverlight_pgtop_core::rds_iam::profile_names()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}
