// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Joining by a link, and who a workbook is shared with (`PLAN.md` 4.1).

use std::path::PathBuf;
use std::time::Duration;

use nucleus_embedded::{Database, MEMORY};
use serde_json::json;
use workbook_book::file;
use workbook_book::{Change, Desk, Id, Kind, Paper, Rules, Set, Shared, Workbook};
use workbook_hub::{Host, Role};
use workbook_share::copy;
use workbook_share::link::Link;
use workbook_share::reach::{Device, Way, bring, join};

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
fn a_hub_stopped_while_it_went_back_has_its_workbooks() {
    let f = Folder::new();
    let host = Host::at(&f.0).unwrap();
    let (stock, _) = host.take_in(goods("Goods").engine().database(), "Stock", "Anna").unwrap();
    drop(host);
    let at = |name: &str| f.0.join("books").join(stock.to_string()).join(name);
    // The one there was is aside, and the other was not put in its place; then it was ready to be.
    for whole in ["old", "new"] {
        std::fs::rename(at("db"), at(whole)).unwrap();
        std::fs::create_dir_all(at("old")).unwrap();
        let host = Host::at(&f.0).unwrap();
        assert_eq!(host.people(stock).unwrap().len(), 1, "{whole}");
        drop(host);
        assert!(!at("old").exists() && !at("new").exists());
    }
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
    host.go_back(stock, "2026-12-30").unwrap();
    assert!(host.people(stock).unwrap().iter().all(|p| p.id != late));
    who(&way).unwrap();
    assert_eq!(code(host.go_back(stock, "../x")), "no_backup");
    for day in 1..=20 {
        host.back_up(stock, &format!("2027-01-{day:02}")).unwrap();
    }
    assert_eq!(std::fs::read_dir(backup.parent().unwrap()).unwrap().count(), 14);

    host.let_go(stock).unwrap();
    assert!(who(&way).is_err() && host.books().is_empty());
    assert_eq!(code(host.people(stock)), "not_shared");
}

fn session(b: &Workbook) -> nucleus_client::Client {
    let s = b.engine().database().connect().unwrap();
    nucleus_client::Client::over(Box::new(s), nucleus_client::Config::default()).unwrap()
}

/// Every value of a workbook's sheets, in their order.
fn all(b: &mut Workbook) -> Vec<(String, Vec<Vec<Option<String>>>)> {
    b.refresh().unwrap();
    let sheets: Vec<_> = b.sheets().map(|s| (s.id, s.name.clone())).collect();
    sheets
        .into_iter()
        .map(|(id, name)| {
            let (view, n) = b.view(id).unwrap();
            let rows = b.rows(view, 0, n).unwrap().into_iter().map(|(_, r)| r).collect();
            b.close_view(view);
            (name, rows)
        })
        .collect()
}

#[test]
fn a_device_has_the_whole_workbook_and_both_go_on_with_it() {
    let f = Folder::new();
    let mut mine = goods("Goods");
    let sheet = mine.sheets().next().unwrap().id;
    let name = mine
        .change(&Change::AddColumn {
            sheet,
            name: "Name".into(),
            kind: Kind::Text,
            rules: Rules::default(),
            before: None,
        })
        .unwrap()[0];
    let new = (0..3).map(|i| [(name, format!("thing {i}"))].into()).collect();
    let rows = mine.change(&Change::AddRows { sheet, rows: new, before: None }).unwrap();
    let host = Host::at(&f.0).unwrap();
    let (stock, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();

    let mut copies: Vec<_> = ["office", "home"]
        .iter()
        .map(|machine| {
            let link = host.invite(stock, owner, &[]).unwrap();
            let (way, _) = join(&link, &Device::new().unwrap(), "", machine).unwrap();
            let folder = f.0.join(machine);
            let b = Workbook::open(&folder).unwrap();
            let mut h = way.connect(SILENCE).unwrap();
            copy::take(&mut session(&b), &mut h).unwrap();
            drop(b);
            // Opened again, as its sheets came by sync.
            let b = Workbook::open(&folder).unwrap();
            let d = session(&b);
            (b, d, h)
        })
        .collect();
    let was = all(&mut mine);
    assert_eq!(was[0].1.len(), 3);
    for (b, ..) in &mut copies {
        assert_eq!(all(b), was);
    }

    // Each changes a row of its own.
    for (i, (b, ..)) in copies.iter_mut().enumerate() {
        let cells = vec![Set { row: rows[i], column: name, value: Some(format!("changed {i}")) }];
        b.change(&Change::SetCells { sheet, cells }).unwrap();
    }
    for _ in 0..2 {
        for (_, d, h) in &mut copies {
            assert!(nucleus_client::sync::settle(d, h, 5).unwrap());
        }
    }
    let one = all(&mut copies[0].0);
    assert_eq!(one, all(&mut copies[1].0));
    let texts: Vec<_> = one[0].1.iter().map(|r| r[0].clone().unwrap()).collect();
    assert_eq!(texts, ["changed 0", "changed 1", "thing 2"]);
}

#[test]
fn a_shared_workbook_stays_on_this_computer_and_a_copy_of_it_is_only_data() {
    let f = Folder::new();
    let mut mine = goods("Goods");
    let sheet = mine.sheets().next().unwrap().id;
    mine.change(&Change::AddColumn {
        sheet,
        name: "Name".into(),
        kind: Kind::Text,
        rules: Rules::default(),
        before: None,
    })
    .unwrap();
    let rows = |n| Change::AddRows { sheet, rows: vec![Default::default(); n], before: None };
    mine.change(&rows(2)).unwrap();
    let host = Host::at(f.0.join("hub")).unwrap();
    let (stock, owner) = host.take_in(mine.engine().database(), "Stock", "Anna").unwrap();
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let (way, name) =
        join(&host.invite(stock, owner, &[]).unwrap(), &Device::new().unwrap(), "", "mine").unwrap();

    let desk = Desk::at(f.0.join("desk")).unwrap();
    let shared = Shared { name, way: serde_json::to_value(&way).unwrap(), over: None, paused: false };
    let paper = desk
        .new_shared(shared, |db| {
            let s = nucleus_client::Client::over(Box::new(db.connect().unwrap()), Default::default());
            copy::take(&mut s.unwrap(), &mut way.connect(SILENCE).unwrap())
        })
        .unwrap();
    let (id, is) = desk.shared().unwrap().remove(0);
    assert_eq!(is.name, "Stock");
    assert_eq!(code(desk.open_shared(id)), "open_elsewhere");
    paper.with(|b| b.change(&rows(1)).map(drop)).unwrap();
    assert!(!paper.unsaved().unwrap());

    // The copy is a workbook like any other, and is worked on without a hub.
    let file = f.0.join("copy.ncwb");
    paper.save(Some(&file), false).unwrap();
    assert_eq!(paper.path(), None);
    let copy = desk.open(&file, None).unwrap();
    let count = |p: &Paper| p.with(|b| Ok(all(b)[0].1.len())).unwrap();
    assert_eq!((count(&copy), count(&paper)), (3, 3));
    copy.with(|b| b.change(&rows(1)).map(drop)).unwrap();
    copy.close(true).unwrap();

    // Closed, it is still here, and is not taken for one that was left.
    paper.close(false).unwrap();
    drop(paper);
    assert!(desk.left().unwrap().is_empty());
    let again = desk.open_shared(id).unwrap();
    assert_eq!(count(&again), 3);
    drop(again);
    desk.forget_shared(id).unwrap();
    assert!(desk.shared().unwrap().is_empty());

    // One that did not come whole leaves nothing.
    let failed = desk.new_shared(is, |_| Err("no".into()));
    assert!(failed.is_err() && desk.shared().unwrap().is_empty());
}

#[test]
fn a_workbook_is_brought_by_a_link_and_managed_by_its_owner() {
    let f = Folder::new();
    std::fs::create_dir_all(&f.0).unwrap();
    let host = Host::at(f.0.join("hub")).unwrap();
    host.open("127.0.0.1:0".parse().unwrap()).unwrap();
    let file = f.0.join("stock.ncwb");
    file::save(goods("Goods").engine().database(), &file, None, Default::default()).unwrap();
    let link: Link = host.to_share(&[]).unwrap().to_string().parse().unwrap();
    let mine = Device::new().unwrap();

    // Not a workbook, more than a workbook, or not by a code: nothing of it stays.
    let bad = f.0.join("bad.ncwb");
    std::fs::write(&bad, "not a workbook").unwrap();
    assert_ne!(code(bring(&link, &mine, &bad, "Stock", "Anna", "mine")), "fine");
    let db = Database::open(MEMORY, "").unwrap();
    let mut c = nucleus_client::Client::over(Box::new(db.connect().unwrap()), Default::default()).unwrap();
    c.rows("CREATE TABLE wb_meta (key text PRIMARY KEY, value text NOT NULL)", &[]).unwrap();
    c.rows("CREATE ROLE wb_owner LOGIN", &[]).unwrap();
    file::save(&db, &bad, None, Default::default()).unwrap();
    assert_eq!(code(bring(&link, &mine, &bad, "Stock", "Anna", "mine")), "not_only_data");
    let other = Link { code: [1; 16], ..link.clone() };
    assert_eq!(code(bring(&other, &mine, &file, "Stock", "Anna", "mine")), "invitation_unknown");
    assert!(host.books().is_empty());
    assert_eq!(std::fs::read_dir(f.0.join("hub/books")).unwrap().count(), 0);

    let (way, name) = bring(&link, &mine, &file, "Stock", "Anna", "mine").unwrap();
    assert_eq!(name, "Stock");
    who(&way).unwrap();
    // Asked again, it is not brought twice; and the code brings no other.
    assert_eq!(bring(&link, &mine, &file, "Stock", "Anna", "mine").unwrap().0.device, way.device);
    assert_eq!(code(bring(&link, &Device::new().unwrap(), &file, "", "", "")), "invitation_used");
    assert_eq!(host.books().len(), 1);

    let ask = |way: &Way, q| way.manage(&q);
    let bela = ask(&way, json!({"do": "add", "name": "Béla", "role": "editor"})).unwrap();
    let invited = ask(&way, json!({"do": "invite", "person": bela})).unwrap();
    let link = way.link(invited.as_str().unwrap()).unwrap();
    let (his, _) = join(&link, &Device::new().unwrap(), "Béla", "laptop").unwrap();
    let is = ask(&way, json!({"do": "people"})).unwrap();
    assert_eq!(is["people"][1]["devices"][0]["name"], "laptop");
    // An editor does not manage, nor does an owner another's workbook.
    assert_eq!(code(ask(&his, json!({"do": "people"}))), "not_owner");
    let (stock, _) = host.take_in(goods("Other").engine().database(), "Other", "Eve").unwrap();
    let other = Way { book: stock.to_string(), ..way.clone() };
    assert_eq!(code(ask(&other, json!({"do": "people"}))), "not_owner");
    let me = is["people"][0]["id"].clone();
    assert_eq!(code(ask(&way, json!({"do": "drop_person", "person": &me}))), "last_owner");
    ask(&way, json!({"do": "drop_person", "person": bela})).unwrap();
    assert!(who(&his).is_err() && who(&way).is_ok());
    // A lost device of an owner's manages nothing either; the last one stays.
    let last = json!({"do": "drop_device", "device": way.device});
    assert_eq!(code(ask(&way, last)), "last_owner");
    let invited = ask(&way, json!({"do": "invite", "person": me})).unwrap();
    let link = way.link(invited.as_str().unwrap()).unwrap();
    join(&link, &Device::new().unwrap(), "", "second").unwrap();
    host.drop_device(way.book.parse().unwrap(), &way.device).unwrap();
    assert_eq!(code(ask(&way, json!({"do": "people"}))), "not_owner");
}
