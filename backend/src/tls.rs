//! TLS setup. rustls needs one process-wide crypto provider; without it the first
//! wss:// connection panics ("Could not automatically determine the process-level CryptoProvider").

/// Install the ring provider. Safe to call more than once.
#[allow(deprecated)] // ring has no post-quantum key exchange; fine for a LAN/HA connection
pub fn init() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_config_builds_after_init() {
        init();
        init(); // second call is a no-op
        let mut roots = rustls::RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let cfg = rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        assert!(cfg.alpn_protocols.is_empty());
    }
}
