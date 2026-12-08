//! TLS of `mqtts://` servers (zigbee2mqtt `mqtt.ca` / `key` / `cert` / `reject_unauthorized` /
//! `server_name`). Without `ca` the server is checked against the Mozilla roots, which Node
//! bundles as well (the Docker image has no system certificates).

use std::fmt;
use std::sync::Arc;

use anyhow::{Context, Result};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};

use crate::config::MqttSettings;

#[expect(
    deprecated,
    reason = "ring keeps aws-lc-rs (cmake, a C toolchain) out of the musl build; no post-quantum key exchange"
)]
pub(super) fn client_config(s: &MqttSettings) -> Result<ClientConfig> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier: Arc<dyn ServerCertVerifier> = if s.reject_unauthorized {
        let webpki = WebPkiServerVerifier::builder_with_provider(
            Arc::new(roots(s.ca.as_deref())?),
            provider.clone(),
        )
        .build()?;
        match &s.server_name {
            Some(name) => Arc::new(Named {
                name: ServerName::try_from(name.clone())
                    .with_context(|| format!("mqtt.server_name: invalid name '{name}'"))?,
                inner: webpki,
            }),
            None => webpki,
        }
    } else {
        Arc::new(AcceptAny(provider.clone()))
    };
    let builder = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(verifier);
    // zigbee2mqtt uses the client certificate only when both files are set
    Ok(match (&s.key, &s.cert) {
        (Some(key), Some(cert)) => {
            let certs = certificates(cert, "mqtt.cert")?;
            let key = PrivateKeyDer::from_pem_file(key)
                .with_context(|| format!("mqtt.key: reading {key}"))?;
            builder.with_client_auth_cert(certs, key)?
        }
        _ => builder.with_no_client_auth(),
    })
}

fn certificates(path: &str, setting: &str) -> Result<Vec<CertificateDer<'static>>> {
    CertificateDer::pem_file_iter(path)
        .and_then(Iterator::collect)
        .with_context(|| format!("{setting}: reading {path}"))
}

fn roots(ca: Option<&str>) -> Result<RootCertStore> {
    let Some(ca) = ca else {
        return Ok(RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        });
    };
    let mut roots = RootCertStore::empty();
    for cert in certificates(ca, "mqtt.ca")? {
        roots.add(cert).with_context(|| format!("mqtt.ca: {ca}"))?;
    }
    Ok(roots)
}

/// `server_name`: the certificate is checked against this name instead of the host. rumqttc
/// still sends the host as SNI (zigbee2mqtt sends `server_name`).
#[derive(Debug)]
struct Named {
    name: ServerName<'static>,
    inner: Arc<WebPkiServerVerifier>,
}

impl ServerCertVerifier for Named {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        self.inner
            .verify_server_cert(end_entity, intermediates, &self.name, ocsp_response, now)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

/// `reject_unauthorized: false`: any server certificate is accepted (its handshake signatures
/// are still checked).
struct AcceptAny(Arc<CryptoProvider>);

impl fmt::Debug for AcceptAny {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AcceptAny")
    }
}

impl ServerCertVerifier for AcceptAny {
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
        verify_tls12_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.0.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_files_name_the_setting() {
        let s = MqttSettings {
            ca: Some("/nonexistent/ca.pem".into()),
            ..Default::default()
        };
        let err = format!("{:#}", client_config(&s).unwrap_err());
        assert!(
            err.starts_with("mqtt.ca: reading /nonexistent/ca.pem"),
            "{err}"
        );
        let s = MqttSettings {
            reject_unauthorized: false,
            ..Default::default()
        };
        assert!(client_config(&s).is_ok(), "no CA needed");
        assert!(
            client_config(&MqttSettings::default()).is_ok(),
            "Mozilla roots"
        );
    }
}
