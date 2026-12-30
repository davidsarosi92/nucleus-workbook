// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A device's way to its hub: over TLS 1.3, to the one certificate the
//! invitation named, with a certificate of the device's own (`PLAN.md` §10).

use std::io;
use std::sync::Arc;
use std::time::Duration;

use nucleus_client::{Client, Config, Error};
use nucleus_tls_client::ClientTls;

/// Where a hub is, and how a device proves itself there.
#[derive(Clone)]
pub struct Way {
    /// A name or an address.
    pub host: String,
    /// Its port.
    pub port: u16,
    /// The SHA-256 of the hub's certificate: no other is spoken to.
    pub fingerprint: [u8; 32],
    /// The device's name at the hub, which its certificate says too.
    pub device: String,
    /// The device's certificate and its private key, PEM.
    pub certificate: String,
    /// See `certificate`.
    pub key: String,
}

impl Way {
    /// A session at the hub. Nothing heard for `silence` is taken for a lost
    /// connection, so a round's wait has to be shorter.
    pub fn connect(&self, silence: Duration) -> Result<Client, Error> {
        let tls = || -> io::Result<ClientTls> {
            ClientTls::pinned(self.fingerprint)
                .with_client_certificate(self.certificate.as_bytes(), self.key.as_bytes())?
                .latest_only()
        };
        Client::connect(Config {
            host: self.host.clone(),
            port: self.port,
            user: self.device.clone(),
            tls: Some(Arc::new(tls()?)),
            connect_timeout: silence.min(Duration::from_secs(10)),
            read_timeout: Some(silence),
            ..Config::default()
        })
    }
}
