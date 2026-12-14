use super::*;
use aws_credential_types::provider::error::CredentialsError;
use aws_credential_types::provider::future;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::UNIX_EPOCH;

const AT: u64 = 1_765_000_000;

fn at(secs: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(secs)
}

fn keys(session: Option<&str>, expiry: Option<SystemTime>) -> Credentials {
    Credentials::new(
        "AKIDEXAMPLE",
        "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY",
        session.map(str::to_string),
        expiry,
        "test",
    )
}

fn target(host: &str, user: &str) -> Target {
    Target {
        host: host.to_string(),
        port: 5432,
        user: user.to_string(),
        region: "us-east-1".to_string(),
    }
}

/// Made once with aws-sdk-rds 1.169.0's AuthTokenGenerator, same keys,
/// target and time: the signer must match it exactly.
#[test]
fn tokens_match_aws_sdk_rds() {
    let proxy = target(
        "my-proxy.proxy-abc123.us-east-1.rds.amazonaws.com",
        "pgtop_monitor",
    );
    assert_eq!(
        sign(&keys(None, None), &proxy, at(AT)).unwrap(),
        "my-proxy.proxy-abc123.us-east-1.rds.amazonaws.com:5432/?Action=connect&DBUser=pgtop_monitor&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIDEXAMPLE%2F20251206%2Fus-east-1%2Frds-db%2Faws4_request&X-Amz-Date=20251206T054640Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=d7ffd48b32339829471c4686307f486f49e69811f1a7b53e04e8c46f4c6a3dc3"
    );
    // A host with capitals, a user that needs encoding, a session token.
    let odd = target("DB.Example.COM", "user name+x/y@z");
    assert_eq!(
        sign(&keys(Some("SESSIONTOKEN/+="), None), &odd, at(AT)).unwrap(),
        "db.example.com:5432/?Action=connect&DBUser=user%20name%2Bx%2Fy%40z&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIDEXAMPLE%2F20251206%2Fus-east-1%2Frds-db%2Faws4_request&X-Amz-Date=20251206T054640Z&X-Amz-Expires=900&X-Amz-SignedHeaders=host&X-Amz-Signature=b6dc1e96801cc30862ef0490bee896402411cc2ba2365be59b05c3369f9b8f5b&X-Amz-Security-Token=SESSIONTOKEN%2F%2B%3D"
    );
}

#[test]
fn the_region_comes_from_an_rds_endpoint() {
    for (host, region) in [
        ("db.abc123.us-east-1.rds.amazonaws.com", Some("us-east-1")),
        (
            "my-proxy.proxy-abc123.eu-west-2.rds.amazonaws.com",
            Some("eu-west-2"),
        ),
        (
            "c.cluster-ro-abc.ap-south-1.rds.amazonaws.com",
            Some("ap-south-1"),
        ),
        ("db.abc.cn-north-1.rds.amazonaws.com.cn", Some("cn-north-1")),
        ("rds.amazonaws.com", None),
        ("db.example.com", None),
        ("localhost", None),
    ] {
        assert_eq!(region_of_host(host).as_deref(), region, "{host}");
    }
}

struct FakeClock(Mutex<SystemTime>);

impl Clock for FakeClock {
    fn now(&self) -> SystemTime {
        *self.0.lock().unwrap()
    }
}

impl FakeClock {
    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

/// A credential chain that counts its calls and can be made to fail.
struct Chain {
    calls: AtomicU32,
    expiry: Option<SystemTime>,
    failing: Mutex<bool>,
}

impl ProvideCredentials for Chain {
    fn provide_credentials<'a>(&'a self) -> future::ProvideCredentials<'a>
    where
        Self: 'a,
    {
        self.calls.fetch_add(1, Ordering::SeqCst);
        future::ProvideCredentials::ready(if *self.failing.lock().unwrap() {
            Err(CredentialsError::provider_error(
                "the SSO session has expired",
            ))
        } else {
            Ok(keys(Some("session"), self.expiry))
        })
    }
}

fn tokens(expiry: Option<SystemTime>) -> (IamTokens, Arc<Chain>, Arc<FakeClock>) {
    let chain = Arc::new(Chain {
        calls: AtomicU32::new(0),
        expiry,
        failing: Mutex::new(false),
    });
    let clock = Arc::new(FakeClock(Mutex::new(at(AT))));
    let tokens = IamTokens::new(
        target("db.abc.us-east-1.rds.amazonaws.com", "u"),
        Some("work"),
        SharedCredentialsProvider::new(SharedChain(chain.clone())),
        clock.clone(),
    );
    (tokens, chain, clock)
}

#[derive(Debug)]
struct SharedChain(Arc<Chain>);

impl std::fmt::Debug for Chain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Chain")
    }
}

impl ProvideCredentials for SharedChain {
    fn provide_credentials<'a>(&'a self) -> future::ProvideCredentials<'a>
    where
        Self: 'a,
    {
        self.0.provide_credentials()
    }
}

#[tokio::test]
async fn a_token_is_reused_for_ten_minutes_then_signed_again() {
    let (tokens, chain, clock) = tokens(None);
    let first = tokens.token().await.unwrap();
    clock.advance(Duration::from_secs(9 * 60 + 59));
    assert_eq!(tokens.token().await.unwrap(), first);
    assert_eq!(chain.calls.load(Ordering::SeqCst), 1);
    clock.advance(Duration::from_secs(1));
    let second = tokens.token().await.unwrap();
    assert_ne!(second, first, "signed at a later time");
    assert_eq!(chain.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_token_isnt_reused_near_its_credentials_expiry() {
    // The credentials run out 5 minutes in: reuse stops 2 minutes before.
    let (tokens, chain, clock) = tokens(Some(at(AT + 5 * 60)));
    tokens.token().await.unwrap();
    clock.advance(Duration::from_secs(2 * 60 + 59));
    tokens.token().await.unwrap();
    assert_eq!(chain.calls.load(Ordering::SeqCst), 1);
    clock.advance(Duration::from_secs(1));
    tokens.token().await.unwrap();
    assert_eq!(chain.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn expired_credentials_say_how_to_log_in_and_recover_once_logged_in() {
    let (tokens, chain, clock) = tokens(None);
    tokens.token().await.unwrap();
    *chain.failing.lock().unwrap() = true;
    clock.advance(REUSE);
    let e = tokens.token().await.unwrap_err().to_string();
    assert!(
        e.starts_with("AWS credentials expired or missing: aws sso login --profile work"),
        "{e}"
    );
    assert!(e.contains("the SSO session has expired"), "{e}");
    // Asked again on the next connection, not cached as failed.
    let e = tokens.token().await.unwrap_err().to_string();
    assert!(e.contains("aws sso login"), "{e}");
    assert_eq!(chain.calls.load(Ordering::SeqCst), 3);
    *chain.failing.lock().unwrap() = false;
    tokens.token().await.expect("a token once logged in");
}

#[test]
fn the_token_never_shows_in_debug() {
    let (tokens, _, _) = tokens(None);
    let text = format!(
        "{:?}",
        crate::credentials::Password::RdsIam(Arc::new(tokens))
    );
    assert!(text.contains("db.abc.us-east-1"), "{text}");
    assert!(!text.contains("X-Amz"), "{text}");
}

#[test]
fn profiles_are_the_files_sections() {
    let config = "[default]\nregion = us-east-1\n[profile work]\nsso_session = s\n[sso-session s]\n\
                  [ profile  spaced ]\n[services x]\n[profilenospace]\n";
    assert_eq!(
        profiles_in(config, Some("profile")),
        ["default", "work", "spaced"]
    );
    assert_eq!(
        profiles_in("[default]\n[ci]\nkey = v\n", None),
        ["default", "ci"]
    );
}
