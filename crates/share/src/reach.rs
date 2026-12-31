// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A device's way to its hub: over TLS 1.3, to the one certificate the
//! invitation named, with a certificate of the device's own (`PLAN.md` §10);
//! and how it gets that, [`join`].

use std::fmt;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use nucleus_client::{Client, Config, Error, Secured, Tls};
use nucleus_tls_client::ClientTls;
use rcgen::{KeyPair, PKCS_ECDSA_P384_SHA384};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use workbook_book::Fault;

use crate::link::{Link, hex};

/// The first words of a connection, before its TLS: which workbook it is
/// about, as one hub has several behind one port. A line of at most 64 bytes.
pub const HELLO: &str = "NCWB1 ";
/// Said in the place of a workbook by one that has an invitation only.
pub const JOIN: &str = "join";
/// The longest answer to one that joins.
const LONGEST: u64 = 64 << 10;

/// Says what it comes for, then goes on as `tls`.
struct Named {
    tls: ClientTls,
    to: String,
}

impl fmt::Debug for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tls.fmt(f)
    }
}

impl Tls for Named {
    fn connect(&self, mut tcp: TcpStream, host: &str) -> io::Result<Secured> {
        tcp.write_all(format!("{HELLO}{}\n", self.to).as_bytes())?;
        self.tls.connect(tcp, host)
    }

    fn checks_server(&self) -> bool {
        self.tls.checks_server()
    }
}

/// `tls`, for a connection to the workbook the hub calls `book`.
pub fn to_book(tls: ClientTls, book: &str) -> Arc<dyn Tls> {
    Arc::new(Named { tls, to: book.into() })
}

/// Where a workbook's hub is, and how a device proves itself there. It holds
/// the device's private key: a secret.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Way {
    /// Names or addresses, with their ports; the one that answered last is first.
    pub at: Vec<(String, u16)>,
    /// The SHA-256 of the hub's certificate: no other is spoken to.
    pub fingerprint: [u8; 32],
    /// The workbook, as the hub calls it.
    pub book: String,
    /// The device's name at the hub, which its certificate says too.
    pub device: String,
    /// The device's certificate and its private key, PEM.
    pub certificate: String,
    /// See `certificate`.
    pub key: String,
}

impl fmt::Debug for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Way").field("at", &self.at).field("device", &self.device).finish_non_exhaustive()
    }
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
        let tls = to_book(tls()?, &self.book);
        let mut last = Error::Io(io::ErrorKind::NotFound.into());
        for (host, port) in &self.at {
            let there = Client::connect(Config {
                host: host.clone(),
                port: *port,
                user: self.device.clone(),
                tls: Some(Arc::clone(&tls)),
                connect_timeout: silence.min(Duration::from_secs(10)),
                read_timeout: Some(silence),
                ..Config::default()
            });
            match there {
                Ok(c) => return Ok(c),
                // The hub itself said no: it is not elsewhere.
                Err(e @ Error::Server(_)) => return Err(e),
                Err(e) => last = e,
            }
        }
        Err(last)
    }
}

/// A key of this device's own, on the curve the hub expects (P-384), and what the hub is told of it. Made before
/// joining and kept, so that joining broken off can be tried again.
pub struct Device {
    key: KeyPair,
}

impl Device {
    /// A new one.
    pub fn new() -> Result<Self, Fault> {
        Ok(Self { key: KeyPair::generate_for(&PKCS_ECDSA_P384_SHA384).map_err(|e| e.to_string())? })
    }
}

/// Uses an invitation: `person` is who comes, `machine` what their device is
/// called. The answer is the way in from then on, and the workbook's name.
/// Asked again with the same `device`, the hub answers the same.
pub fn join(link: &Link, device: &Device, person: &str, machine: &str) -> Result<(Way, String), Fault> {
    let wait = Duration::from_secs(10);
    let tls = ClientTls::pinned(link.fingerprint).latest_only().map_err(|e| e.to_string())?;
    let tls = Named { tls, to: JOIN.into() };
    let ask = json!({"code": hex(&link.code), "key": hex(device.key.public_key_raw()),
                     "person": person, "machine": machine});
    let mut why = String::new();
    let asked = |host: &str, port: u16| -> io::Result<Value> {
        let mut last = io::Error::from(io::ErrorKind::NotFound);
        for at in (host, port).to_socket_addrs()? {
            let tcp = match TcpStream::connect_timeout(&at, wait) {
                Ok(tcp) => tcp,
                Err(e) => {
                    last = e;
                    continue;
                }
            };
            tcp.set_read_timeout(Some(wait))?;
            tcp.set_write_timeout(Some(wait))?;
            let mut s = tls.connect(tcp, host)?.stream;
            s.write_all(format!("{ask}\n").as_bytes())?;
            s.flush()?;
            let mut line = Vec::new();
            let mut byte = [0];
            while line.len() < LONGEST as usize && s.read(&mut byte)? == 1 && byte[0] != b'\n' {
                line.push(byte[0]);
            }
            return Ok(serde_json::from_slice(&line)?);
        }
        Err(last)
    };
    for (i, (host, port)) in link.at.iter().enumerate() {
        let is = match asked(host, *port) {
            Ok(is) => is,
            Err(e) => {
                why = e.to_string();
                continue;
            }
        };
        if let Some(code) = is["error"].as_str() {
            let code = match code {
                "used" => "invitation_used",
                "late" => "invitation_late",
                "failed" => "hub",
                _ => "invitation_unknown",
            };
            return Err(Fault::new(code, "the hub did not accept the invitation".into()));
        }
        let text = |name: &str| {
            is[name].as_str().map(str::to_owned).ok_or_else(|| Fault::from(format!("the hub gave no {name}")))
        };
        let mut at = link.at.clone();
        at.swap(0, i);
        let way = Way {
            at,
            fingerprint: link.fingerprint,
            book: text("book")?,
            device: text("device")?,
            certificate: text("certificate")?,
            key: device.key.serialize_pem(),
        };
        return Ok((way, text("name")?));
    }
    Err(Fault::new("hub_unreachable", why))
}
