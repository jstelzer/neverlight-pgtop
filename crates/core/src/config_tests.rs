use super::*;
use std::os::unix::fs::PermissionsExt;

fn sample_remote(name: &str) -> RemoteConfig {
    RemoteConfig {
        name: name.to_string(),
        host: "db.example.com".to_string(),
        port: 5432,
        user: "postgres".to_string(),
        database: "postgres".to_string(),
        tls: TlsConfig::default(),
        limits: SessionLimits::default(),
        limits_via: LimitsVia::default(),
        auth: Auth::default(),
        timing: TimingConfig::default(),
        layout: None,
    }
}

fn sample_config() -> Config {
    Config {
        remotes: vec![sample_remote("prod")],
        layout_keys: [("split_below".to_string(), "x".to_string())].into(),
        mouse: true,
    }
}

/// The permission bits, in octal: "600".
fn mode(path: &Path) -> String {
    format!(
        "{:o}",
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    )
}

#[test]
fn saved_config_is_private_to_its_owner() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("pgtop").join("config.json");
    save_config_to(&path, &sample_config()).unwrap();
    assert_eq!(mode(path.parent().unwrap()), "700", "config directory");
    assert_eq!(mode(&path), "600", "config file");
}

#[test]
fn save_tightens_an_existing_open_file_and_directory() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("pgtop");
    let path = dir.join("config.json");
    fs::create_dir(&dir).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(&path, "{\"remotes\": []}").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();

    save_config_to(&path, &sample_config()).unwrap();
    assert_eq!(mode(&dir), "700", "config directory");
    assert_eq!(mode(&path), "600", "config file");
}

#[test]
fn save_leaves_no_temporary_file_behind() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("pgtop").join("config.json");
    save_config_to(&path, &sample_config()).unwrap();
    let names: Vec<_> = fs::read_dir(path.parent().unwrap())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["config.json"]);
}

#[test]
fn config_round_trips() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("pgtop").join("config.json");
    let mut config = sample_config();
    config.remotes[0].tls = TlsConfig {
        mode: SslMode::VerifyFull,
        root_cert: Some(PathBuf::from("/etc/ssl/rds.pem")),
    };
    save_config_to(&path, &config).unwrap();
    assert_eq!(load_config_from(&path).unwrap(), config);
}

#[test]
fn missing_config_is_empty() {
    let home = tempfile::tempdir().unwrap();
    let config = load_config_from(&home.path().join("pgtop").join("config.json")).unwrap();
    assert!(config.remotes.is_empty());
}

#[test]
fn legacy_plaintext_password_is_dropped_from_the_file() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("pgtop");
    let path = dir.join("config.json");
    fs::create_dir(&dir).unwrap();
    fs::write(
        &path,
        r#"{"remotes": [{"name": "old", "host": "localhost", "port": 5432,
            "user": "postgres", "database": "postgres",
            "password": {"backend": "plaintext", "value": "hunter2"}}]}"#,
    )
    .unwrap();

    let config = load_config_from(&path).unwrap();
    assert_eq!(config.remotes[0].name, "old");
    assert_eq!(
        config.remotes[0].tls.mode,
        SslMode::Prefer,
        "older remotes get the default"
    );
    let on_disk = fs::read_to_string(&path).unwrap();
    assert!(
        !on_disk.contains("hunter2"),
        "plaintext password still on disk:\n{on_disk}"
    );
    assert!(
        !on_disk.contains("password"),
        "password entry still on disk:\n{on_disk}"
    );
    assert_eq!(mode(&path), "600", "rewritten file is private");
}

#[test]
fn ssl_modes_use_libpq_names() {
    for (mode, name) in [
        (SslMode::Disable, "\"disable\""),
        (SslMode::Prefer, "\"prefer\""),
        (SslMode::Require, "\"require\""),
        (SslMode::VerifyFull, "\"verify-full\""),
    ] {
        assert_eq!(serde_json::to_string(&mode).unwrap(), name);
    }
}

#[test]
fn config_lives_under_dot_config_on_every_platform() {
    let home = PathBuf::from("/home/op");
    assert_eq!(
        config_dir(None, Some(home.clone())),
        Some(PathBuf::from("/home/op/.config"))
    );
}

#[test]
fn xdg_config_home_wins_when_absolute() {
    let home = PathBuf::from("/home/op");
    assert_eq!(
        config_dir(Some("/srv/cfg".into()), Some(home.clone())),
        Some(PathBuf::from("/srv/cfg"))
    );
    assert_eq!(
        config_dir(Some("".into()), Some(home.clone())),
        Some(PathBuf::from("/home/op/.config")),
        "empty XDG_CONFIG_HOME is unset"
    );
    assert_eq!(
        config_dir(Some("rel/cfg".into()), Some(home)),
        Some(PathBuf::from("/home/op/.config")),
        "relative XDG_CONFIG_HOME is ignored"
    );
}

#[test]
fn no_home_is_no_config_dir() {
    assert_eq!(config_dir(None, None), None);
}

#[test]
fn remote_names_are_read_without_rewriting_the_config() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    assert!(
        remote_names_in(&path).unwrap().is_empty(),
        "no config, no names"
    );
    let legacy = r#"{"remotes":[{"name":"prod","host":"h","port":5432,"user":"u","database":"d","password":"hunter2"},{"name":"stage","host":"h","port":5432,"user":"u","database":"d"}]}"#;
    std::fs::write(&path, legacy).unwrap();
    assert_eq!(remote_names_in(&path).unwrap(), ["prod", "stage"]);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), legacy, "untouched");
    std::fs::write(&path, "{not json").unwrap();
    assert!(remote_names_in(&path).is_err());
}

#[test]
fn every_sslmode_name_parses_to_itself() {
    let names: Vec<_> = SslMode::names().collect();
    assert_eq!(names, ["disable", "prefer", "require", "verify-full"]);
    for name in names {
        assert_eq!(name.parse::<SslMode>().unwrap().to_string(), name);
    }
}

#[test]
fn every_limits_via_name_parses_to_itself_and_auto_is_the_default() {
    let names: Vec<_> = LimitsVia::names().collect();
    assert_eq!(names, ["auto", "startup", "set"]);
    for name in names {
        assert_eq!(name.parse::<LimitsVia>().unwrap().to_string(), name);
    }
    let old: RemoteConfig =
        serde_json::from_str(r#"{"name":"r","host":"h","port":5432,"user":"u","database":"d"}"#)
            .unwrap();
    assert_eq!(old.limits_via, LimitsVia::Auto, "a config from before #64");
}

#[test]
fn auth_is_keyring_by_default_and_reads_back_as_written() {
    let old: RemoteConfig =
        serde_json::from_str(r#"{"name":"r","host":"h","port":5432,"user":"u","database":"d"}"#)
            .unwrap();
    assert_eq!(old.auth, Auth::Keyring, "a config from before #65");
    let command = Auth::Command {
        command: "vault read -field=password secret/db".into(),
    };
    let json = serde_json::to_string(&command).unwrap();
    assert_eq!(
        json,
        r#"{"source":"command","command":"vault read -field=password secret/db"}"#
    );
    assert_eq!(serde_json::from_str::<Auth>(&json).unwrap(), command);
    assert_eq!(
        serde_json::from_str::<Auth>(r#"{"source":"env"}"#).unwrap(),
        Auth::Env
    );
}

#[test]
fn auth_flags_need_a_command_exactly_when_the_source_is_one() {
    assert_eq!(Auth::from_flags("keyring", None), Ok(Auth::Keyring));
    assert_eq!(Auth::from_flags("env", None), Ok(Auth::Env));
    assert_eq!(
        Auth::from_flags("command", Some("pass db")),
        Ok(Auth::Command {
            command: "pass db".into()
        })
    );
    assert!(Auth::from_flags("command", None).is_err());
    assert!(Auth::from_flags("command", Some("  ")).is_err());
    assert!(Auth::from_flags("env", Some("pass db")).is_err());
    assert!(Auth::from_flags("vault", None).is_err());
    for kind in Auth::KINDS {
        let command = (kind == "command").then_some("x");
        assert_eq!(Auth::from_flags(kind, command).unwrap().kind(), kind);
    }
}
