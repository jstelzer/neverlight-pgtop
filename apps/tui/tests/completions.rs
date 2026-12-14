//! Shell completion, through the real binary and each shell's protocol
//! (clap_complete's CompleteEnv), against a config directory made for the
//! test. Completion runs on every Tab, so it must only read.

use std::path::Path;
use std::process::Command;

const SHELLS: [&str; 3] = ["bash", "zsh", "fish"];

fn pgtop(config: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_pgtop"));
    cmd.env("XDG_CONFIG_HOME", config)
        .env("AWS_CONFIG_FILE", config.join("aws-config"))
        .env(
            "AWS_SHARED_CREDENTIALS_FILE",
            config.join("aws-credentials"),
        )
        .env_remove("COMPLETE");
    cmd
}

/// The candidates `shell` gets for `words`, the last being the word at the
/// cursor, as that shell's registration script asks for them.
fn complete(config: &Path, shell: &str, words: &[&str]) -> Vec<String> {
    let mut cmd = pgtop(config);
    cmd.env("COMPLETE", shell).arg("--").args(words);
    let index = (words.len() - 1).to_string();
    match shell {
        "bash" => cmd
            .env("_CLAP_IFS", "\n")
            .env("_CLAP_COMPLETE_INDEX", &index)
            .env("_CLAP_COMPLETE_COMP_TYPE", "9")
            .env("_CLAP_COMPLETE_SPACE", "true"),
        "zsh" => cmd
            .env("_CLAP_IFS", "\n")
            .env("_CLAP_COMPLETE_INDEX", &index),
        _ => &mut cmd,
    };
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "{shell} {words:?}: {out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    // fish puts a tab and the help after each candidate; zsh a colon.
    let mut names: Vec<String> = text
        .lines()
        .map(|line| line.split(['\t', ':']).next().unwrap_or("").to_string())
        .filter(|name| !name.is_empty())
        .collect();
    names.sort();
    names
}

fn config_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let pgtop = dir.path().join("pgtop");
    std::fs::create_dir_all(pgtop.join("layouts")).unwrap();
    // A legacy password entry: loading the config to run pgtop scrubs it,
    // so completion rewriting the file would show.
    std::fs::write(
        pgtop.join("config.json"),
        r#"{"remotes":[{"name":"prod","host":"h","port":5432,"user":"u","database":"d","password":"x"},{"name":"stage","host":"h","port":5432,"user":"u","database":"d"}]}"#,
    )
    .unwrap();
    std::fs::write(pgtop.join("layouts/triage.json"), "{}").unwrap();
    std::fs::write(pgtop.join("layouts/minimal.json"), "{}").unwrap();
    std::fs::write(
        dir.path().join("aws-config"),
        "[default]\nregion = us-east-1\n[profile work]\nsso_session = s\n[sso-session s]\n",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("aws-credentials"),
        "[ci]\naws_access_key_id = x\n",
    )
    .unwrap();
    dir
}

/// Every file under `dir` with its contents, to compare before and after.
fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(snapshot(&path));
        } else {
            files.push((path.display().to_string(), std::fs::read(&path).unwrap()));
        }
    }
    files.sort();
    files
}

#[test]
fn each_shell_gets_a_registration_script_that_calls_this_binary() {
    let dir = config_dir();
    for shell in SHELLS {
        let out = pgtop(dir.path()).env("COMPLETE", shell).output().unwrap();
        assert!(out.status.success(), "{shell}");
        let script = String::from_utf8(out.stdout).unwrap();
        assert!(
            script.contains(env!("CARGO_BIN_EXE_pgtop")) && script.contains(shell),
            "{shell}:\n{script}"
        );
    }
}

#[test]
fn each_shell_completes_commands_remotes_layouts_and_sslmodes() {
    let dir = config_dir();
    let before = snapshot(dir.path());
    let cases: [(&[&str], &[&str]); 9] = [
        (
            &["pgtop", ""],
            &["--help", "--version", "help", "hunt", "monitor", "remote"],
        ),
        (
            &["pgtop", "hunt", ""],
            &[
                "--aws-profile",
                "--fail-on",
                "--fail-on-advice",
                "--help",
                "--json",
                "prod",
                "stage",
            ],
        ),
        (
            &["pgtop", "remote", ""],
            &["--help", "add", "help", "list", "remove"],
        ),
        (
            &["pgtop", "monitor", ""],
            &[
                "--aws-profile",
                "--help",
                "--layout",
                "--tick-rate",
                "prod",
                "stage",
            ],
        ),
        (
            &["pgtop", "monitor", "prod", "--layout", ""],
            &["default", "minimal", "triage"],
        ),
        (&["pgtop", "remote", "remove", "st"], &["stage"]),
        (
            &["pgtop", "remote", "add", "x", "--sslmode", ""],
            &["disable", "prefer", "require", "verify-full"],
        ),
        (
            &["pgtop", "remote", "add", "x", "--auth", ""],
            &["command", "env", "keyring", "rds-iam"],
        ),
        (
            &["pgtop", "monitor", "prod", "--aws-profile", ""],
            &["ci", "default", "work"],
        ),
    ];
    for shell in SHELLS {
        for (words, want) in cases {
            assert_eq!(
                complete(dir.path(), shell, words),
                want,
                "{shell} {words:?}"
            );
        }
    }
    assert_eq!(
        snapshot(dir.path()),
        before,
        "completion wrote to the config directory"
    );
}

#[test]
fn no_config_completes_built_in_layouts_and_no_remotes() {
    let dir = tempfile::tempdir().unwrap();
    for shell in SHELLS {
        assert_eq!(
            complete(dir.path(), shell, &["pgtop", "remote", "remove", ""]),
            ["--help"]
        );
        assert_eq!(
            complete(
                dir.path(),
                shell,
                &["pgtop", "monitor", "x", "--layout", ""]
            ),
            ["default", "minimal"]
        );
    }
    assert!(snapshot(dir.path()).is_empty(), "completion created files");
}
