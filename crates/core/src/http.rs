//! The HTTPS client every lookup starts from (Deezer, LRCLIB, GitHub).

use reqwest::blocking::{Client, ClientBuilder};

/// A client builder whose TLS is aws-lc-rs'.
///
/// aws-lc-rs rather than *ring* for its key exchange: it offers the hybrid
/// post-quantum X25519MLKEM768 first, which *ring* does not have.
///
/// `reqwest` is built without a provider of its own, so that *ring* is not
/// compiled in, and panics when a client is built before one is installed:
/// build every client from here, never from `Client::builder()`.
pub(crate) fn client_builder() -> ClientBuilder {
    // Refused once a default exists: the second call changes nothing.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    Client::builder()
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::time::Duration;

    use rustls::NamedGroup;
    use rustls::server::Acceptor;

    use super::client_builder;

    /// What a client really sends: the first message of its handshake, read
    /// by a server that then hangs up (so no certificate is needed).
    #[test]
    fn offers_the_post_quantum_key_exchange_first() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut tcp, _) = listener.accept().unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let mut acceptor = Acceptor::default();
            loop {
                assert_ne!(acceptor.read_tls(&mut tcp).unwrap(), 0, "no hello");
                if let Some(accepted) = acceptor.accept().map_err(|(e, _)| e).unwrap() {
                    let hello = accepted.client_hello();
                    return hello.named_groups().unwrap_or_default().to_vec();
                }
            }
        });
        let client = client_builder()
            .no_proxy()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();
        assert!(client.get(format!("https://{address}/")).send().is_err());
        let offered = server.join().unwrap();
        assert_eq!(offered.first(), Some(&NamedGroup::X25519MLKEM768));
        // For the servers that do not have it yet.
        assert!(offered.contains(&NamedGroup::X25519));
    }
}
