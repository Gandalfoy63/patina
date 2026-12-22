//! What a `patina://depot/link` URL carries, and the TLS that trusts the
//! Depot it names: exactly its pinned self-signed certificate, or public
//! roots for a Depot with a public certificate. Shared by the launcher and
//! the phone app so both check a link the same way.

use std::sync::Arc;

use rustls::DigitallySignedStruct;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use sha2::{Digest, Sha256};

const LINK_PREFIX: &str = "patina://depot/link?";
const FINGERPRINT_HEX_LENGTH: usize = 64;

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    #[error("not a Depot link: {0}")]
    Invalid(&'static str),
    #[error("could not set up TLS: {0}")]
    Tls(String),
}

/// What a `patina://depot/link` URL carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepotLink {
    pub url: String,
    pub key: String,
    pub fingerprint: Option<String>,
}

pub fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let hex = value.get(index + 1..index + 3)?;
                decoded.push(u8::from_str_radix(hex, 16).ok()?);
                index += 3;
            }
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

/// Percent-encodes everything but RFC 3986 unreserved characters.
pub fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A lowercase hyphenated UUIDv4, as Depot keys and ids are.
pub fn is_canonical_key(key: &str) -> bool {
    uuid::Uuid::try_parse(key)
        .is_ok_and(|parsed| parsed.hyphenated().to_string() == key && parsed.get_version_num() == 4)
}

/// An `https://host[:port]` origin, without path, query or credentials.
pub fn is_depot_origin(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    !rest.is_empty()
        && !rest.contains(['/', '?', '#', '@', ' ', '\\'])
        && rest.chars().all(|character| !character.is_control())
}

pub fn is_valid_fingerprint(fingerprint: &str) -> bool {
    fingerprint.len() == FINGERPRINT_HEX_LENGTH
        && fingerprint.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn parse_link(text: &str) -> Result<DepotLink, LinkError> {
    let query = text
        .trim()
        .strip_prefix(LINK_PREFIX)
        .ok_or(LinkError::Invalid("it must start with patina://depot/link"))?;
    let (mut url, mut key, mut fingerprint) = (None, None, None);
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let value = percent_decode(value).ok_or(LinkError::Invalid("bad encoding"))?;
        match name {
            "url" => url = Some(value.trim_end_matches('/').to_owned()),
            "key" => key = Some(value.to_ascii_lowercase()),
            "fingerprint" => fingerprint = Some(value.to_ascii_lowercase()),
            _ => {}
        }
    }
    let url = url
        .filter(|url| is_depot_origin(url))
        .ok_or(LinkError::Invalid("the address must be https://host:port"))?;
    let key = key
        .filter(|key| is_canonical_key(key))
        .ok_or(LinkError::Invalid("the key is not valid"))?;
    let fingerprint = match fingerprint {
        None => None,
        Some(fingerprint) if is_valid_fingerprint(&fingerprint) => Some(fingerprint),
        Some(_) => {
            return Err(LinkError::Invalid(
                "the certificate fingerprint is not valid",
            ));
        }
    };
    Ok(DepotLink {
        url,
        key,
        fingerprint,
    })
}

/// Trusts exactly one certificate: the Depot's self-signed one, by the
/// fingerprint from its link. Signatures are still checked, so the server
/// must hold the matching private key.
#[derive(Debug)]
struct PinnedCertificate {
    fingerprint: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for PinnedCertificate {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if sha256_hex(end_entity.as_ref()) == self.fingerprint {
            Ok(ServerCertVerified::assertion())
        } else {
            tracing::warn!("the Depot certificate does not match its link");
            Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            signature,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

fn tls_error(error: rustls::Error) -> LinkError {
    LinkError::Tls(error.to_string())
}

/// TLS that trusts only the certificate the link pinned.
pub fn pinned_tls(fingerprint: &str) -> Result<rustls::ClientConfig, LinkError> {
    let provider = provider();
    Ok(
        rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(tls_error)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(PinnedCertificate {
                fingerprint: fingerprint.to_owned(),
                provider,
            }))
            .with_no_client_auth(),
    )
}

/// TLS for a Depot with a public certificate, checked against the Mozilla
/// roots built in. For systems whose own trust store Patina cannot reach,
/// such as the phone app.
pub fn public_roots_tls() -> Result<rustls::ClientConfig, LinkError> {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    Ok(rustls::ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(tls_error)?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "0b5f7b8e-9a4c-4b1e-8f3d-2c6a1e9d7f20";
    const FINGERPRINT: &str = "e4cabd3208d91b64d8e31593337f77fccbca3240bbe3adb31838615c3defa9ca";

    #[test]
    fn parses_a_depot_link() {
        let link = parse_link(&format!(
            "patina://depot/link?url=https%3A%2F%2F192.168.1.20%3A8787&key={KEY}&fingerprint={}",
            FINGERPRINT.to_uppercase()
        ))
        .unwrap();
        assert_eq!(link.url, "https://192.168.1.20:8787");
        assert_eq!(link.key, KEY);
        assert_eq!(link.fingerprint.as_deref(), Some(FINGERPRINT));

        let without = parse_link(&format!(
            "patina://depot/link?url=https%3A%2F%2Fdepot.example.org&key={KEY}"
        ))
        .unwrap();
        assert_eq!(without.fingerprint, None);
    }

    #[test]
    fn refuses_unsafe_links() {
        for link in [
            format!("https://depot.example.org/?key={KEY}"),
            format!("patina://depot/link?url=http%3A%2F%2Fdepot.example.org&key={KEY}"),
            format!("patina://depot/link?url=https%3A%2F%2Fuser%40evil.example&key={KEY}"),
            format!("patina://depot/link?url=https%3A%2F%2Fdepot.example.org%2Fpath&key={KEY}"),
            "patina://depot/link?url=https%3A%2F%2Fdepot.example.org&key=not-a-key".to_owned(),
            format!(
                "patina://depot/link?url=https%3A%2F%2Fdepot.example.org&key={KEY}&fingerprint=abc"
            ),
            format!("patina://depot/link?url=https%3A%2F%2Fdepot.example.org&key={KEY}%"),
        ] {
            assert!(parse_link(&link).is_err(), "{link}");
        }
    }

    #[test]
    fn encodes_file_paths_for_the_query() {
        assert_eq!(percent_encode("data/level 1.pak"), "data%2Flevel%201.pak");
        assert_eq!(percent_decode(&percent_encode("é & ?")).unwrap(), "é & ?");
    }

    #[test]
    fn pins_only_the_linked_certificate() {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let certificate = CertificateDer::from(b"a certificate".to_vec());
        let verifier = PinnedCertificate {
            fingerprint: sha256_hex(certificate.as_ref()),
            provider,
        };
        let name = ServerName::try_from("depot.local").unwrap();
        assert!(
            verifier
                .verify_server_cert(&certificate, &[], &name, &[], UnixTime::now())
                .is_ok()
        );
        let other = CertificateDer::from(b"another certificate".to_vec());
        assert!(
            verifier
                .verify_server_cert(&other, &[], &name, &[], UnixTime::now())
                .is_err()
        );
    }

    #[test]
    fn both_tls_setups_build() {
        assert!(pinned_tls(FINGERPRINT).is_ok());
        assert!(public_roots_tls().is_ok());
    }
}
