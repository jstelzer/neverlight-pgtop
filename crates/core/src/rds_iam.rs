//! RDS IAM auth tokens (#65): a SigV4-presigned `connect` URL that RDS and
//! RDS Proxy take as the password. A token is good for 15 minutes and only
//! checked when a connection opens, so one is reused for new connections
//! until shortly before it (or the credentials that signed it) runs out,
//! then a fresh one is signed. The AWS credentials come from aws-config's
//! chain for the remote's profile: SSO, `credential_process`, static keys,
//! the environment, an instance role. neverlight-pgtop never runs `aws sso login`;
//! when the credentials are gone it says to, and picks up new ones on the
//! next connection once they're there.

use crate::credentials::CredentialError;
use aws_credential_types::Credentials;
use aws_credential_types::provider::{ProvideCredentials, SharedCredentialsProvider};
use aws_sigv4::http_request::{SignableBody, SignableRequest, SignatureLocation, SigningSettings};
use aws_sigv4::sign::v4;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// How long RDS takes a token for after it's signed.
const LIFETIME: Duration = Duration::from_secs(15 * 60);
/// A token is reused for new connections this long, then re-signed.
const REUSE: Duration = Duration::from_secs(10 * 60);
/// A token isn't reused within this of its credentials' expiry.
const CREDENTIALS_MARGIN: Duration = Duration::from_secs(2 * 60);

/// The time, from the system or (in tests) a fake.
pub trait Clock: Send + Sync {
    fn now(&self) -> SystemTime;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// Where a token is good: what it's signed for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub region: String,
}

struct Minted {
    token: String,
    reuse_until: SystemTime,
}

/// What to tell the user when the credentials run out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refresh {
    /// The profile's credentials come from IAM Identity Center (its own
    /// settings or its `source_profile` chain's): `aws sso login`.
    Sso(String),
    /// Some other profile (`credential_process`, an assumed role, keys).
    Profile(String),
    /// No profile in the files: the environment or an instance role.
    Chain,
}

/// The tokens for one remote, shared by every connection its pool opens.
pub struct IamTokens {
    target: Target,
    refresh: Refresh,
    credentials: SharedCredentialsProvider,
    clock: Arc<dyn Clock>,
    minted: tokio::sync::Mutex<Option<Minted>>,
}

impl IamTokens {
    /// The credential chain for `profile` (the default chain without one),
    /// signing for `host`'s region unless `region` names one. Reads the AWS
    /// config files; asks no service until the first token.
    pub async fn load(
        host: &str,
        port: u16,
        user: &str,
        profile: Option<&str>,
        region: Option<&str>,
    ) -> Result<IamTokens, CredentialError> {
        let mut loader = aws_config::defaults(aws_config::BehaviorVersion::latest());
        if let Some(profile) = profile {
            if !profile_names().iter().any(|name| name == profile) {
                return Err(CredentialError::new(format!(
                    "no AWS profile '{profile}' in the AWS config or credentials file"
                )));
            }
            loader = loader.profile_name(profile);
        }
        let refresh = refresh_for(profile, &aws_files());
        let sdk = loader.load().await;
        let Some(credentials) = sdk.credentials_provider() else {
            return Err(CredentialError::new(
                "no AWS credential provider configured",
            ));
        };
        let region = region
            .map(str::to_string)
            .or_else(|| region_of_host(host))
            .or_else(|| sdk.region().map(|r| r.to_string()));
        let Some(region) = region else {
            return Err(CredentialError::new(format!(
                "no AWS region for {host}: pass --region, or set one in the profile"
            )));
        };
        let target = Target {
            host: host.to_string(),
            port,
            user: user.to_string(),
            region,
        };
        Ok(IamTokens::new(
            target,
            refresh,
            credentials,
            Arc::new(SystemClock),
        ))
    }

    pub fn new(
        target: Target,
        refresh: Refresh,
        credentials: SharedCredentialsProvider,
        clock: Arc<dyn Clock>,
    ) -> IamTokens {
        IamTokens {
            target,
            refresh,
            credentials,
            clock,
            minted: tokio::sync::Mutex::new(None),
        }
    }

    /// What the token is signed for.
    pub fn target(&self) -> &Target {
        &self.target
    }

    /// A token for one new connection: the last one while it's fresh,
    /// else a new one signed with the chain's current credentials.
    pub async fn token(&self) -> Result<String, CredentialError> {
        let mut minted = self.minted.lock().await;
        let now = self.clock.now();
        if let Some(last) = &*minted
            && now < last.reuse_until
        {
            return Ok(last.token.clone());
        }
        let credentials = match self.credentials.provide_credentials().await {
            Ok(credentials) => credentials,
            Err(e) => {
                *minted = None;
                return Err(self.no_credentials(&e));
            }
        };
        let token = sign(&credentials, &self.target, now)?;
        let mut reuse_until = now + REUSE;
        if let Some(expiry) = credentials.expiry() {
            let usable = expiry.checked_sub(CREDENTIALS_MARGIN).unwrap_or(expiry);
            reuse_until = reuse_until.min(usable);
        }
        *minted = Some(Minted {
            token: token.clone(),
            reuse_until,
        });
        Ok(token)
    }

    fn no_credentials(&self, e: &(dyn std::error::Error + 'static)) -> CredentialError {
        let what = match &self.refresh {
            Refresh::Sso(profile) => {
                format!("AWS credentials expired or missing: aws sso login --profile {profile}")
            }
            Refresh::Profile(profile) => {
                format!("AWS credentials for profile {profile} expired or missing: refresh them")
            }
            Refresh::Chain => "no AWS credentials from the environment or instance role".into(),
        };
        CredentialError::new(format!(
            "{what}; neverlight-pgtop picks new ones up by itself ({})",
            crate::db::describe(e)
        ))
    }
}

/// The AWS config and credentials files' text (`AWS_CONFIG_FILE`,
/// `AWS_SHARED_CREDENTIALS_FILE`, else `~/.aws/config` and
/// `~/.aws/credentials`); a missing one is empty.
pub struct AwsFiles {
    pub config: String,
    pub credentials: String,
}

fn aws_files() -> AwsFiles {
    let home = dirs::home_dir().unwrap_or_default();
    let read = |var: &str, default: &str| {
        let path = std::env::var_os(var)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| home.join(".aws").join(default));
        std::fs::read_to_string(path).unwrap_or_default()
    };
    AwsFiles {
        config: read("AWS_CONFIG_FILE", "config"),
        credentials: read("AWS_SHARED_CREDENTIALS_FILE", "credentials"),
    }
}

/// The profiles in the AWS files, for completion and to check a name.
pub fn profile_names() -> Vec<String> {
    let files = aws_files();
    let mut names: Vec<String> = profiles_in(&files.config, Some("profile"))
        .into_iter()
        .chain(profiles_in(&files.credentials, None))
        .map(|(name, _)| name)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// How `profile`'s credentials are renewed (`AWS_PROFILE`, else `default`,
/// when none is given): SSO if it or a profile in its `source_profile`
/// chain uses IAM Identity Center.
pub fn refresh_for(profile: Option<&str>, files: &AwsFiles) -> Refresh {
    let env_profile = std::env::var("AWS_PROFILE").ok();
    let named = profile.or(env_profile.as_deref());
    let config = profiles_in(&files.config, Some("profile"));
    let in_files = |name: &str| {
        config.iter().any(|(n, _)| n == name)
            || profiles_in(&files.credentials, None)
                .iter()
                .any(|(n, _)| n == name)
    };
    let start = named.unwrap_or("default");
    if !in_files(start) {
        return match named {
            Some(name) => Refresh::Profile(name.to_string()),
            None => Refresh::Chain,
        };
    }
    let mut current = start.to_string();
    for _ in 0..8 {
        let Some((_, keys)) = config.iter().find(|(n, _)| *n == current) else {
            break;
        };
        if keys
            .iter()
            .any(|(k, _)| k == "sso_session" || k == "sso_start_url")
        {
            return Refresh::Sso(start.to_string());
        }
        let Some((_, source)) = keys.iter().find(|(k, _)| k == "source_profile") else {
            break;
        };
        current = source.clone();
    }
    Refresh::Profile(start.to_string())
}

type Section = (String, Vec<(String, String)>);

/// The profile sections and their `key = value`s: `[default]` and
/// `[<prefix> name]` in the config file, `[name]` in the credentials file.
fn profiles_in(text: &str, prefix: Option<&str>) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut in_profile = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let header = header.trim();
            let name = match prefix {
                Some(_) if header == "default" => Some(header),
                Some(prefix) => header
                    .strip_prefix(prefix)
                    .and_then(|h| h.strip_prefix(char::is_whitespace))
                    .map(str::trim),
                None => Some(header),
            };
            in_profile = name.is_some_and(|n| !n.is_empty());
            if let Some(name) = name.filter(|n| !n.is_empty()) {
                sections.push((name.to_string(), Vec::new()));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if in_profile && let Some((_, keys)) = sections.last_mut() {
            keys.push((key.trim().to_string(), value.trim().to_string()));
        }
    }
    sections
}

/// The region in an RDS endpoint (`<name>.<id>.<region>.rds.amazonaws.com`,
/// a proxy's `<name>.proxy-<id>.<region>.rds.amazonaws.com`, China's
/// `.amazonaws.com.cn`), if `host` is one.
pub fn region_of_host(host: &str) -> Option<String> {
    let labels: Vec<&str> = host.split('.').collect();
    let rds = labels
        .windows(2)
        .position(|w| w[0] == "rds" && w[1] == "amazonaws")?;
    let region = labels.get(rds.checked_sub(1)?)?;
    (!region.is_empty() && rds >= 2).then(|| region.to_string())
}

/// The token: `host:port/?Action=connect&DBUser=...` presigned for
/// `rds-db` at `time`, as aws-sdk-rds's `auth_token` makes it (the user
/// percent-encoded as one value; the URL signed as `url` writes it).
pub fn sign(
    credentials: &Credentials,
    target: &Target,
    time: SystemTime,
) -> Result<String, CredentialError> {
    let failed =
        |e: &dyn std::fmt::Display| CredentialError::new(format!("signing the RDS token: {e}"));
    let mut settings = SigningSettings::default();
    settings.expires_in = Some(LIFETIME);
    settings.signature_location = SignatureLocation::QueryParams;
    let identity = credentials.clone().into();
    let params = v4::SigningParams::builder()
        .identity(&identity)
        .region(&target.region)
        .name("rds-db")
        .time(time)
        .settings(settings)
        .build()
        .map_err(|e| failed(&e))?;
    let mut url = url::Url::parse(&format!(
        "https://{}:{}/?Action=connect&DBUser={}",
        target.host,
        target.port,
        encode_query_value(&target.user)
    ))
    .map_err(|e| failed(&e))?;
    let request = SignableRequest::new(
        "GET",
        url.as_str(),
        std::iter::empty(),
        SignableBody::empty(),
    )
    .map_err(|e| failed(&e))?;
    let (instructions, _signature) = aws_sigv4::http_request::sign(request, &params.into())
        .map_err(|e| failed(&e))?
        .into_parts();
    for (name, value) in instructions.params() {
        url.query_pairs_mut().append_pair(name, value);
    }
    Ok(url.to_string().split_off("https://".len()))
}

/// RFC 3986 unreserved characters as they are, every other byte `%XX`.
fn encode_query_value(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
#[path = "rds_iam_tests.rs"]
mod tests;
