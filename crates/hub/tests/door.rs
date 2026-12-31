// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Who comes in at the hub's door, and that it closes (`PLAN.md` §10).

mod net;
#[path = "../../share/tests/world/mod.rs"]
mod world;

use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use net::{Hub, SILENCE, SILENT, network};
use nucleus_client::{Client, Config, Error, sync};
use nucleus_embedded::{Database, MEMORY};
use nucleus_tls::ClientTls;
use workbook_hub::{Door, Identity, shut_out};
use workbook_share::reach::to_book;
use world::{make_device, open, run};

#[test]
fn only_the_hubs_devices_come_in() {
    let mut hub = Hub::new();
    let door = hub.door();
    let anna = hub.invite("anna", door.at());
    let bela = hub.invite("bela", door.at());
    let who = run(&mut anna.connect(SILENCE).unwrap(), "SELECT current_user::text");
    assert_eq!(who, [["anna"]]);

    // Without saying what for, and without TLS, nothing is said, not even that it is a nucleus.
    let start = Instant::now();
    let plain = Client::connect(Config {
        host: door.at().ip().to_string(),
        port: door.at().port(),
        user: "anna".into(),
        read_timeout: Some(SILENCE), // it is told at once: no silence
        ..Config::default()
    });
    match plain {
        Err(Error::Server(e)) => panic!("it answered: {e:?}"),
        Err(_) => assert!(start.elapsed() < Duration::from_secs(1), "left hanging"),
        Ok(_) => panic!("let in"),
    }

    let login = |user: &str, password: &str, tls: ClientTls| {
        Client::connect(Config {
            host: door.at().ip().to_string(),
            port: door.at().port(),
            user: user.into(),
            password: Some(password.into()),
            tls: Some(to_book(tls, net::BOOK)),
            ..Config::default()
        })
    };
    let refused = |r: Result<Client, Error>| match r {
        Err(Error::Server(e)) => assert_eq!(e.code, "28P01", "{e:?}"),
        Err(e) => panic!("{e}"),
        Ok(_) => panic!("let in"),
    };
    let print = hub.identity.fingerprint();
    let pinned = || ClientTls::pinned(print);
    let with = |w: &workbook_share::reach::Way| {
        pinned().with_client_certificate(w.certificate.as_bytes(), w.key.as_bytes()).unwrap()
    };
    // The administrator, by the password every new database has.
    refused(login("nucleus", "nucleus", pinned()));
    refused(login("nucleus", "nucleus", with(&anna)));
    // A device without its certificate, and with another's.
    refused(login("anna", "", pinned()));
    refused(login("anna", "", with(&bela)));
    // An administrator, even with a certificate the hub signed.
    run(&mut hub.admin, "CREATE ROLE boss LOGIN SUPERUSER");
    let signed = hub.identity.sign("boss").unwrap();
    refused(login(
        "boss",
        "",
        pinned().with_client_certificate(signed.certificate.as_bytes(), signed.key.as_bytes()).unwrap(),
    ));
    // One that another hub signed.
    let signed = Identity::new().unwrap().sign("anna").unwrap();
    let mut forged = anna.clone();
    (forged.certificate, forged.key) = (signed.certificate, signed.key);
    assert!(forged.connect(SILENCE).is_err());
    // And a device speaks to its own hub alone.
    let mut elsewhere = anna.clone();
    elsewhere.fingerprint = Identity::new().unwrap().fingerprint();
    assert!(elsewhere.connect(SILENCE).is_err());
}

#[test]
fn an_identity_is_the_same_when_read_again() {
    let mut hub = Hub::new();
    let (certificate, key) = hub.identity.pem();
    let again = Identity::read(certificate, key).unwrap();
    assert!(Identity::read("", key).is_err() && Identity::read(certificate, "").is_err());
    assert_eq!(again.fingerprint(), hub.identity.fingerprint());
    // What was signed before and after are both let in.
    let door = hub.door();
    let before = hub.invite("before", door.at());
    hub.identity = again;
    let after = hub.invite("after", door.at());
    before.connect(SILENCE).unwrap();
    after.connect(SILENCE).unwrap();
}

#[test]
fn closed_there_is_no_port_and_no_session() {
    let mut hub = Hub::new();
    let door = hub.door();
    let at = door.at();
    let anna = hub.invite("anna", at);
    let db = Database::open(MEMORY, "").unwrap();
    let mut d = open(&db);
    make_device(&mut d);
    let mut s = anna.connect(SILENCE).unwrap();
    sync::round(&mut d, &mut s, None).unwrap();
    // One waits, one says nothing at all.
    let idle = TcpStream::connect(at).unwrap();
    let mut waiting = anna.connect(Duration::from_secs(60)).unwrap();
    let waits = std::thread::spawn(move || {
        let db = Database::open(MEMORY, "").unwrap();
        let mut d = open(&db);
        make_device(&mut d);
        sync::round(&mut d, &mut waiting, None).unwrap();
        assert!(sync::round(&mut d, &mut waiting, Some(30_000)).is_err());
    });
    std::thread::sleep(Duration::from_millis(200));
    let start = Instant::now();
    door.close();
    println!("closed in {:?}", start.elapsed());
    assert!(start.elapsed() < Duration::from_millis(1500), "a session outlives the door");
    waits.join().unwrap();
    drop(idle);
    assert!(TcpStream::connect(at).is_err(), "the port is open");
    assert!(s.rows("SELECT 1", &[]).is_err(), "a session lives");
    // Offline changes go when it is open again, at the same place.
    run(&mut d, "INSERT INTO s (id, a) VALUES (uuidv7(), 'offline')");
    let _door = Door::open(net::rooms(&hub.db), &hub.identity, at).unwrap();
    sync::round(&mut d, &mut anna.connect(SILENCE).unwrap(), None).unwrap();
    assert_eq!(run(&mut hub.admin, "SELECT a FROM s"), [["offline"]]);
}

#[test]
fn a_lost_device_is_shut_out_alone() {
    let mut hub = Hub::new();
    let door = hub.door();
    let (laptop, phone) = (hub.invite("anna_laptop", door.at()), hub.invite("anna_phone", door.at()));
    let (mut l, mut p) = (laptop.connect(SILENCE).unwrap(), phone.connect(SILENCE).unwrap());
    shut_out(&mut hub.admin, "anna_phone").unwrap();
    std::thread::sleep(Duration::from_millis(100));
    assert!(p.rows("SELECT 1", &[]).is_err(), "its session lives");
    assert!(phone.connect(SILENCE).is_err(), "it comes in again");
    assert!(l.rows("SELECT 1", &[]).is_ok());
    assert!(laptop.connect(SILENCE).is_ok());
}

/// A laptop's lid closed, a cable pulled: nobody says that the other is gone.
#[test]
fn silence_is_taken_for_a_lost_connection() {
    let mut hub = Hub::new();
    let door = hub.door();
    let net = network(door.at(), 1);
    let anna = hub.invite("anna", net.at);
    let db = Database::open(MEMORY, "").unwrap();
    let mut d = open(&db);
    make_device(&mut d);
    let mut s = anna.connect(Duration::from_secs(1)).unwrap();
    sync::round(&mut d, &mut s, None).unwrap();
    net.is.store(SILENT, Ordering::SeqCst);
    let start = Instant::now();
    assert!(sync::round(&mut d, &mut s, Some(500)).is_err());
    assert!(start.elapsed() < Duration::from_secs(4), "{:?}", start.elapsed());
}
