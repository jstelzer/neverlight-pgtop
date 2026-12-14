use super::*;
use std::fmt;

/// An error with fixed text and an optional cause.
#[derive(Debug)]
struct Layer(&'static str, Option<Box<Layer>>);

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl Error for Layer {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.1.as_deref().map(|e| e as &(dyn Error + 'static))
    }
}

#[test]
fn describe_follows_causes_and_skips_text_already_shown() {
    // deadpool's shape: its message repeats its source's ("db error"),
    // whose own message is only that; the server's words are below.
    let e = Layer(
        "Error occurred while creating a new object: db error",
        Some(Box::new(Layer(
            "db error",
            Some(Box::new(Layer(
                "FATAL: unsupported startup parameter",
                None,
            ))),
        ))),
    );
    assert_eq!(
        describe(&e),
        "Error occurred while creating a new object: db error: FATAL: unsupported startup parameter"
    );
    assert_eq!(describe(&Layer("alone", None)), "alone");
}

#[test]
fn a_pool_for_rds_iam_without_tls_is_refused() {
    use crate::config::{Auth, SslMode};
    let mut remote: RemoteConfig = serde_json::from_str(
        r#"{"name":"r","host":"db.abc.us-east-1.rds.amazonaws.com","port":5432,"user":"u","database":"d"}"#,
    )
    .unwrap();
    remote.auth = Auth::RdsIam {
        profile: None,
        region: None,
    };
    let password = || crate::credentials::Password::Fixed("unused".into());
    let Err(e) = DbClient::new(&remote, password()) else {
        panic!("a pool for rds-iam over sslmode=prefer");
    };
    assert!(e.to_string().contains("verify-full"), "{e}");
    remote.tls.mode = SslMode::Require;
    assert!(
        DbClient::new(&remote, password()).is_err(),
        "require: no certificate check"
    );
    remote.tls.mode = SslMode::VerifyFull;
    DbClient::new(&remote, password()).expect("with verify-full");
}
