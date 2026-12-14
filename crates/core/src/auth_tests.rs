use super::*;
use crate::config::RemoteConfig;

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

fn flags<'a>(kind: &'a str, extra: &[(&str, &'a str)]) -> AuthFlags<'a> {
    let mut flags = AuthFlags {
        kind,
        ..AuthFlags::default()
    };
    for (flag, value) in extra {
        match *flag {
            "command" => flags.password_command = Some(value),
            "profile" => flags.aws_profile = Some(value),
            "region" => flags.region = Some(value),
            _ => unreachable!(),
        }
    }
    flags
}

#[test]
fn each_flag_goes_only_with_its_source() {
    assert_eq!(Auth::from_flags(&flags("keyring", &[])), Ok(Auth::Keyring));
    assert_eq!(Auth::from_flags(&flags("env", &[])), Ok(Auth::Env));
    assert_eq!(
        Auth::from_flags(&flags("command", &[("command", "pass db")])),
        Ok(Auth::Command {
            command: "pass db".into()
        })
    );
    assert_eq!(
        Auth::from_flags(&flags(
            "rds-iam",
            &[("profile", "work"), ("region", "us-east-1")]
        )),
        Ok(Auth::RdsIam {
            profile: Some("work".into()),
            region: Some("us-east-1".into())
        })
    );
    assert_eq!(
        Auth::from_flags(&flags("rds-iam", &[])),
        Ok(Auth::RdsIam {
            profile: None,
            region: None
        })
    );
    for refused in [
        flags("command", &[]),
        flags("command", &[("command", "  ")]),
        flags("env", &[("command", "pass db")]),
        flags("keyring", &[("profile", "work")]),
        flags("command", &[("command", "x"), ("region", "us-east-1")]),
        flags("rds-iam", &[("command", "x")]),
        flags("vault", &[]),
    ] {
        assert!(Auth::from_flags(&refused).is_err(), "{refused:?}");
    }
    for kind in Auth::KINDS {
        let extra: &[(&str, &str)] = if kind == "command" {
            &[("command", "x")]
        } else {
            &[]
        };
        assert_eq!(Auth::from_flags(&flags(kind, extra)).unwrap().kind(), kind);
    }
}

#[test]
fn rds_iam_reads_back_and_needs_tls() {
    let iam = Auth::RdsIam {
        profile: Some("work".into()),
        region: None,
    };
    let json = serde_json::to_string(&iam).unwrap();
    assert_eq!(json, r#"{"source":"rds-iam","profile":"work"}"#);
    assert_eq!(serde_json::from_str::<Auth>(&json).unwrap(), iam);
    for mode in [SslMode::Disable, SslMode::Prefer] {
        let e = iam.check(mode).unwrap_err();
        assert!(e.contains("require or verify-full"), "{e}");
    }
    for mode in [SslMode::Require, SslMode::VerifyFull] {
        assert_eq!(iam.check(mode), Ok(()));
    }
    assert_eq!(Auth::Keyring.check(SslMode::Disable), Ok(()));
}
