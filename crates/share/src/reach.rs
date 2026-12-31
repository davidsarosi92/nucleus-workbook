// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A device's way to its hub: over TLS 1.3, to the one certificate the
//! invitation named, with a certificate of the device's own (`PLAN.md` §10);
//! and how it gets that, [`join`].

use std::fmt;
use std::fs::File;
use std::io::{self, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use nucleus_client::{Client, Config, Error, Secured, Stream, Tls};
use nucleus_tls_client::ClientTls;
use rcgen::{KeyPair, PKCS_ECDSA_P384_SHA384};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use workbook_book::Fault;

use crate::link::{For, Link, hex, unhex};

/// The first words of a connection, before its TLS: which workbook it is
/// about, as one hub has several behind one port. A line of at most 64 bytes.
pub const HELLO: &str = "NCWB1 ";
/// Said in the place of a workbook by one that has an invitation only.
pub const JOIN: &str = "join";
/// Said by one that brings a new workbook.
pub const NEW: &str = "new";
/// Said before a workbook by an owner who asks who it is shared with.
pub const MANAGE: &str = "manage ";
/// The longest answer.
const LONGEST: usize = 1 << 20;
/// How long the hub may take to take a workbook in.
const TAKING_IN: Duration = Duration::from_secs(600);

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
        let tls = to_book(self.tls()?, &self.book);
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

/// The codes a hub may answer with, as the window knows them.
fn known(code: &str) -> &'static str {
    match code {
        "used" => "invitation_used",
        "late" => "invitation_late",
        "unknown" => "invitation_unknown",
        "not_owner" => "not_owner",
        "not_shared" => "not_shared",
        "last_owner" => "last_owner",
        "no_person" => "no_person",
        "no_device" => "no_device",
        "not_a_workbook" => "not_a_workbook",
        "not_only_data" => "not_only_data",
        "newer" => "newer",
        "disk" => "hub_disk",
        _ => "hub",
    }
}

/// A line of JSON.
fn line(s: &mut dyn Stream) -> io::Result<Value> {
    let (mut line, mut byte) = (Vec::new(), [0]);
    while line.len() < LONGEST && s.read(&mut byte)? == 1 && byte[0] != b'\n' {
        line.push(byte[0]);
    }
    if line.is_empty() {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(serde_json::from_slice(&line)?)
}

/// Asks the hub one thing, wherever of `at` it answers, and sends it `file` if
/// it is ready for that. Which of `at` it was, and the answer.
fn ask(
    at: &[(String, u16)],
    tls: &Named,
    q: &Value,
    file: Option<&Path>,
) -> Result<(usize, Map<String, Value>), Fault> {
    let wait = Duration::from_secs(10);
    let one = |host: &str, port: u16| -> io::Result<Value> {
        let mut last = io::Error::from(io::ErrorKind::NotFound);
        for at in (host, port).to_socket_addrs()? {
            let tcp = match TcpStream::connect_timeout(&at, wait) {
                Ok(tcp) => tcp,
                Err(e) => {
                    last = e;
                    continue;
                }
            };
            // Taking a large workbook in takes the hub a while.
            tcp.set_read_timeout(Some(if file.is_some() { TAKING_IN } else { wait }))?;
            tcp.set_write_timeout(Some(wait))?;
            let mut s = tls.connect(tcp, host)?.stream;
            s.write_all(format!("{q}\n").as_bytes())?;
            s.flush()?;
            let mut is = line(&mut *s)?;
            if let (Some(file), true) = (file, is["go"] == true) {
                io::copy(&mut File::open(file)?, &mut s)?;
                s.flush()?;
                is = line(&mut *s)?;
            }
            return Ok(is);
        }
        Err(last)
    };
    let mut why = String::new();
    for (i, (host, port)) in at.iter().enumerate() {
        match one(host, *port) {
            Ok(Value::Object(is)) => {
                return match is.get("error").and_then(Value::as_str) {
                    Some(code) => {
                        let text = is.get("text").and_then(Value::as_str).unwrap_or("the hub said no");
                        Err(Fault::new(known(code), text.into()))
                    }
                    None => Ok((i, is)),
                };
            }
            Ok(_) => why = "the hub's answer is none".into(),
            Err(e) => why = e.to_string(),
        }
    }
    Err(Fault::new("hub_unreachable", why))
}

/// The way in that the hub gave, and the workbook's name.
fn way(link: &Link, device: &Device, i: usize, is: &Map<String, Value>) -> Result<(Way, String), Fault> {
    let text = |name: &str| {
        let is = is.get(name).and_then(Value::as_str).map(str::to_owned);
        is.ok_or_else(|| Fault::from(format!("the hub gave no {name}")))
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
    Ok((way, text("name")?))
}

fn pinned(link: &Link, to: &str) -> Result<Named, Fault> {
    let tls = ClientTls::pinned(link.fingerprint).latest_only().map_err(|e| e.to_string())?;
    Ok(Named { tls, to: to.into() })
}

/// Uses an invitation: `person` is who comes, `machine` what their device is
/// called. The answer is the way in from then on, and the workbook's name.
/// Asked again with the same `device`, the hub answers the same.
pub fn join(link: &Link, device: &Device, person: &str, machine: &str) -> Result<(Way, String), Fault> {
    let q = json!({"code": hex(&link.code), "key": hex(device.key.public_key_raw()),
                   "person": person, "machine": machine});
    let (i, is) = ask(&link.at, &pinned(link, JOIN)?, &q, None)?;
    way(link, device, i, &is)
}

/// Brings a workbook to the hub, from `file`, which has no password: from then
/// on it is shared there as `name`, and `person` is its owner. Else as [`join`].
pub fn bring(
    link: &Link,
    device: &Device,
    file: &Path,
    name: &str,
    person: &str,
    machine: &str,
) -> Result<(Way, String), Fault> {
    let size = file.metadata().map_err(|e| Fault::new("disk", e.to_string()))?.len();
    let q = json!({"code": hex(&link.code), "key": hex(device.key.public_key_raw()), "name": name,
                   "person": person, "machine": machine, "size": size});
    let (i, is) = ask(&link.at, &pinned(link, NEW)?, &q, Some(file))?;
    way(link, device, i, &is)
}

impl Way {
    fn tls(&self) -> io::Result<ClientTls> {
        ClientTls::pinned(self.fingerprint)
            .with_client_certificate(self.certificate.as_bytes(), self.key.as_bytes())?
            .latest_only()
    }

    /// The link for somebody invited by this `code`, as the hub gave it.
    pub fn link(&self, code: &str) -> Option<Link> {
        let code = unhex(code)?.try_into().ok()?;
        // An address of this very computer is nothing to anybody else.
        let mut at = self.at.clone();
        at.retain(|(h, _)| h != "127.0.0.1" || self.at.len() == 1);
        Some(Link { what: For::Join, at, fingerprint: self.fingerprint, code })
    }

    /// Asks the hub about whom the workbook is shared with, or changes that:
    /// for its owners alone. What may be asked is in the hub's `Host::manage`.
    pub fn manage(&self, q: &Value) -> Result<Value, Fault> {
        let tls = Named { tls: self.tls().map_err(|e| e.to_string())?, to: format!("{MANAGE}{}", self.book) };
        let (_, mut is) = ask(&self.at, &tls, q, None)?;
        Ok(is.remove("ok").unwrap_or_default())
    }
}
