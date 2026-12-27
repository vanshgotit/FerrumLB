use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::Arc;

use tokio_rustls::rustls::pki_types::PrivateKeyDer;
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::TlsAcceptor;

use crate::error::{ConfigError, Result};

/// Loads a PEM certificate chain and private key into a `TlsAcceptor`.
pub fn load_tls_acceptor(cert_path: &Path, key_path: &Path) -> Result<TlsAcceptor> {
    let cert_file = File::open(cert_path).map_err(|source| ConfigError::ReadFile {
        path: cert_path.to_path_buf(),
        source,
    })?;
    let mut cert_reader = BufReader::new(cert_file);
    let certs: Vec<_> = rustls_pemfile::certs(&mut cert_reader)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| ConfigError::Validation(format!("invalid TLS cert: {e}")))?;

    let key_file = File::open(key_path).map_err(|source| ConfigError::ReadFile {
        path: key_path.to_path_buf(),
        source,
    })?;
    let mut key_reader = BufReader::new(key_file);
    let key: PrivateKeyDer<'static> = rustls_pemfile::private_key(&mut key_reader)
        .map_err(|e| ConfigError::Validation(format!("invalid TLS key: {e}")))?
        .ok_or_else(|| ConfigError::Validation("no private key found in TLS key file".into()))?;

    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| ConfigError::Validation(format!("TLS config error: {e}")))?;

    Ok(TlsAcceptor::from(Arc::new(config)))
}
