//! The rustls connector for a remote's `sslmode`. prefer and require encrypt
//! without checking who's on the other end (libpq's meaning of them);
//! verify-full checks the chain against the OS trust store, or the remote's
//! own CA bundle, and the name against the host.

use crate::config::{SslMode, TlsConfig};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::WebPkiSupportedAlgorithms;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use rustls_platform_verifier::BuilderVerifierExt;
use std::io;
use std::sync::Arc;
use tokio_postgres_rustls::MakeRustlsConnect;

/// The pool's mode for `mode`: verify-full is require, with the
/// verification done by the connector.
pub(crate) fn pg_ssl_mode(mode: SslMode) -> pgtop_queries::deadpool_postgres::SslMode {
    use pgtop_queries::deadpool_postgres::SslMode as Pg;
    match mode {
        SslMode::Disable => Pg::Disable,
        SslMode::Prefer => Pg::Prefer,
        SslMode::Require | SslMode::VerifyFull => Pg::Require,
    }
}

pub(crate) fn connector(tls: &TlsConfig) -> io::Result<MakeRustlsConnect> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(tls_error)?;
    let config = match (tls.mode, &tls.root_cert) {
        (SslMode::VerifyFull, Some(bundle)) => {
            let mut roots = RootCertStore::empty();
            for cert in CertificateDer::pem_file_iter(bundle).map_err(|e| pem_error(bundle, e))? {
                roots
                    .add(cert.map_err(|e| pem_error(bundle, e))?)
                    .map_err(tls_error)?;
            }
            if roots.is_empty() {
                return Err(io::Error::other(format!(
                    "{}: no certificates in the CA bundle",
                    bundle.display()
                )));
            }
            let verifier = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider)
                .build()
                .map_err(|e| io::Error::other(format!("CA bundle: {e}")))?;
            builder.with_webpki_verifier(verifier).with_no_client_auth()
        }
        (SslMode::VerifyFull, None) => builder
            .with_platform_verifier()
            .map_err(tls_error)?
            .with_no_client_auth(),
        (SslMode::Disable | SslMode::Prefer | SslMode::Require, _) => builder
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(EncryptOnly(
                provider.signature_verification_algorithms,
            )))
            .with_no_client_auth(),
    };
    Ok(MakeRustlsConnect::new(config))
}

fn tls_error(e: rustls::Error) -> io::Error {
    io::Error::other(format!("TLS setup: {e}"))
}

fn pem_error(path: &std::path::Path, e: rustls::pki_types::pem::Error) -> io::Error {
    io::Error::other(format!("{}: {e}", path.display()))
}

/// libpq's prefer/require: any certificate is accepted, but the handshake's
/// signatures are still checked, so the session is encrypted to whoever
/// holds the presented certificate's key.
#[derive(Debug)]
struct EncryptOnly(WebPkiSupportedAlgorithms);

impl ServerCertVerifier for EncryptOnly {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.0)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.0)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.supported_schemes()
    }
}
