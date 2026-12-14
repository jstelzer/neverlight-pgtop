use super::*;

const WAIT: Duration = Duration::from_secs(5);

fn command(sh: &str) -> Password {
    Password::Command(sh.to_string())
}

#[tokio::test]
async fn a_fixed_password_is_itself() {
    let fixed = Password::Fixed("s3cret".into());
    assert_eq!(fixed.get(WAIT).await.unwrap(), "s3cret");
}

#[tokio::test]
async fn a_command_prints_the_password_less_one_trailing_newline() {
    assert_eq!(command("echo hunter2").get(WAIT).await.unwrap(), "hunter2");
    assert_eq!(
        command("printf 'a b\\r\\n'").get(WAIT).await.unwrap(),
        "a b"
    );
    // Only one newline: anything else is the password's.
    assert_eq!(
        command("printf ' x \\n\\n'").get(WAIT).await.unwrap(),
        " x \n"
    );
    assert_eq!(command("printf nonl").get(WAIT).await.unwrap(), "nonl");
}

#[tokio::test]
async fn a_failed_command_shows_its_stderr_and_never_its_stdout() {
    let e = command("echo leaked-secret; echo 'vault: permission denied' >&2; exit 3")
        .get(WAIT)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("vault: permission denied"), "{e}");
    assert!(e.contains('3'), "the exit status: {e}");
    assert!(!e.contains("leaked-secret"), "{e}");
}

#[tokio::test]
async fn a_long_stderr_is_cut_short() {
    let e = command("head -c 5000 /dev/zero | tr '\\0' e >&2; exit 1")
        .get(WAIT)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.len() < 700, "{} bytes", e.len());
    assert!(e.ends_with(" ..."), "{e}");
}

#[tokio::test]
async fn an_empty_or_non_utf8_password_is_an_error() {
    let e = command("true").get(WAIT).await.unwrap_err().to_string();
    assert!(e.contains("no password"), "{e}");
    let e = command("echo").get(WAIT).await.unwrap_err().to_string();
    assert!(e.contains("no password"), "{e}");
    let e = command("printf '\\377\\376'")
        .get(WAIT)
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("UTF-8"), "{e}");
}

#[tokio::test]
async fn a_command_over_its_time_is_killed() {
    let dir = tempfile::tempdir().unwrap();
    let finished = dir.path().join("finished");
    let sh = format!("sleep 1; touch '{}'; echo late", finished.display());
    let e = command(&sh)
        .get(Duration::from_millis(100))
        .await
        .unwrap_err()
        .to_string();
    assert!(e.contains("didn't finish within 100 ms"), "{e}");
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert!(!finished.exists(), "the command ran on after its timeout");
}

#[test]
fn debug_never_shows_a_fixed_password() {
    let text = format!("{:?}", Password::Fixed("s3cret".into()));
    assert!(!text.contains("s3cret"), "{text}");
}

#[test]
fn a_credential_failure_is_found_under_the_pools_wrapping() {
    use crate::connect::ConnectError;
    let pool: deadpool::managed::PoolError<ConnectError> = deadpool::managed::PoolError::Backend(
        ConnectError::Credentials(CredentialError::new("aws sso login --profile work")),
    );
    let session = crate::cancel::SessionError::Pool(pool);
    assert_eq!(
        credential_problem(&session).as_deref(),
        Some("aws sso login --profile work")
    );
    assert_eq!(credential_problem(&std::io::Error::other("x")), None);
}
