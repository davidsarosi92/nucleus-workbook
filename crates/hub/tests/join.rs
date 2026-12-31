// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Joining by a link, and who a workbook is shared with (`PLAN.md` 4.1).

use std::path::PathBuf;
use std::time::Duration;

use workbook_book::Workbook;
use workbook_book::{Change, Id};
use workbook_hub::{Host, Role};
use workbook_share::reach::{Device, Way, join};

const SILENCE: Duration = Duration::from_secs(5);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("workbook-hub-{}", Id::new())))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn goods(name: &str) -> Workbook {
    let mut b = Workbook::in_memory().unwrap();
    b.change(&Change::AddSheet { name: name.into(), before: None }).unwrap();
    b
}

fn who(way: &Way) -> Result<String, nucleus_client::Error> {
    let r = way.connect(SILENCE)?.rows("SELECT current_user::text", &[])?;
    Ok(format!("{:?}", r[0][0]))
}

fn code<T>(r: Result<T, workbook_book::Fault>) -> &'static str {
    r.err().map_or("fine", |e| e.code)
}

#[test]
fn a_device_joins_by_a_link_alone_and_once() {
    let f = Folder::new();
    let host = Host::at(&f.0).unwrap();
    assert_eq!(code(Host::at(&f.0)), "hub_in_use");
    let (stock, owner) = host.take_in(goods("Goods").engine().database(), "Stock", "Anna").unwrap();
    let (other, _) = host.take_in(goods("Other").engine().database(), "Other", "Anna").unwrap();
    assert_eq!(code(host.invite(stock, owner, &[])), "port");
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();

    let bela = host.add(stock, "Béla", Role::Editor).unwrap();
    let old = host.invite(stock, bela, &[]).unwrap();
    // Nowhere, and then the hub.
    let link = host.invite(stock, bela, &[("127.0.0.1".into(), 1)]).unwrap().to_string();
    let link: workbook_share::link::Link = link.parse().unwrap();
    let laptop = Device::new().unwrap();
    assert_eq!(code(join(&old, &laptop, "Béla", "laptop")), "invitation_unknown");
    let (way, name) = join(&link, &laptop, "Kovács Béla\n", "laptop").unwrap();
    assert_eq!((&name[..], &way.book), ("Stock", &stock.to_string()));
    assert_ne!(way.at[0].1, 1, "the one that answered is first");
    assert!(who(&way).unwrap().contains(&way.device));

    // An answer lost is given again; a code does not let two in.
    assert_eq!(join(&link, &laptop, "", "").unwrap().0.device, way.device);
    assert_eq!(code(join(&link, &Device::new().unwrap(), "Eve", "phone")), "invitation_used");
    let all = host.people(stock).unwrap();
    assert_eq!(all.len(), 2);
    assert!(all[0].invited && !all[1].invited);
    assert_eq!((&all[1].name[..], &all[1].devices[0].name[..]), ("Kovács Béla", "laptop"));

    // A way into one workbook is none into another.
    let elsewhere = Way { book: other.to_string(), ..way.clone() };
    assert!(who(&elsewhere).is_err());
    assert!(who(&Way { book: "nothing".into(), ..way.clone() }).is_err());

    // To another hub it does not speak at all.
    let mut false_one = link.clone();
    false_one.fingerprint[0] ^= 1;
    assert_eq!(code(join(&false_one, &laptop, "Béla", "laptop")), "hub_unreachable");

    // Both of Béla's come in, then one is lost, then they are gone with all they had.
    let phone = Device::new().unwrap();
    let (second, _) = join(&host.invite(stock, bela, &[]).unwrap(), &phone, "", "phone").unwrap();
    who(&second).unwrap();
    host.drop_device(stock, &way.device).unwrap();
    assert!(who(&way).is_err() && who(&second).is_ok());
    assert_eq!(code(join(&link, &laptop, "", "")), "invitation_used", "a lost device does not come back");
    let unused = host.invite(stock, bela, &[]).unwrap();
    host.drop_person(stock, bela).unwrap();
    assert!(who(&second).is_err());
    assert_eq!(code(join(&unused, &Device::new().unwrap(), "", "")), "invitation_unknown");
    assert_eq!(code(host.invite(stock, bela, &[])), "no_person");
    assert_eq!(host.people(stock).unwrap().len(), 1);

    // An owner stays.
    join(&host.invite(stock, owner, &[]).unwrap(), &Device::new().unwrap(), "", "mine").unwrap();
    assert_eq!(code(host.drop_person(stock, owner)), "last_owner");
}

#[test]
fn a_hub_is_the_same_when_opened_again() {
    let f = Folder::new();
    let host = Host::at(&f.0).unwrap();
    let (stock, owner) = host.take_in(goods("Goods").engine().database(), "Stock", "Anna").unwrap();
    let at = host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let (way, _) =
        join(&host.invite(stock, owner, &[]).unwrap(), &Device::new().unwrap(), "", "mine").unwrap();
    let backup = host.back_up(stock, "2026-12-30").unwrap();
    let late = host.add(stock, "Béla", Role::Reader).unwrap();
    host.close();
    assert!(who(&way).is_err(), "a closed hub answers");
    drop(host);

    let host = Host::at(&f.0).unwrap();
    assert_eq!(host.books(), [(stock, "Stock".to_owned())]);
    assert_eq!(host.open_at(), None, "it opens only when told to");
    host.open(at).unwrap();
    who(&way).unwrap();
    // A backup has the users of its day, and their devices come in.
    assert_eq!(host.people(stock).unwrap().len(), 2);
    host.go_back(stock, &backup).unwrap();
    assert!(host.people(stock).unwrap().iter().all(|p| p.id != late));
    who(&way).unwrap();
    for day in 1..=20 {
        host.back_up(stock, &format!("2027-01-{day:02}")).unwrap();
    }
    assert_eq!(std::fs::read_dir(backup.parent().unwrap()).unwrap().count(), 14);

    host.let_go(stock).unwrap();
    assert!(who(&way).is_err() && host.books().is_empty());
    assert_eq!(code(host.people(stock)), "not_shared");
}
