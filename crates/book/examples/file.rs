// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! How long a workbook takes to save and to open, and how large it is:
//! `cargo run --release -p workbook-book --example file -- <new folder> <rows>`
//!
//! `-- open <file> <new folder>` opens and saves one alone,
//! with nucleus's options in `FILE_OPTIONS` (`cache=64MB`).
//!
//! Beside our file the other way is measured: the workbook closed, and its
//! folder's files copied into one, compressed as nucleus compresses.

use std::io::Write;
use std::path::Path;
use std::time::Instant;

use nucleus_client::{Client, Config};
use nucleus_embedded::Database;
use workbook_book::file::{Lock, Mark, load, save};

fn size(p: &Path) -> u64 {
    let Ok(all) = std::fs::read_dir(p) else { return std::fs::metadata(p).map_or(0, |m| m.len()) };
    all.map(|f| size(&f.unwrap().path())).sum()
}

fn files(p: &Path, out: &mut Vec<std::path::PathBuf>) {
    for f in std::fs::read_dir(p).unwrap() {
        let f = f.unwrap().path();
        if f.is_dir() { files(&f, out) } else { out.push(f) }
    }
}

/// What this program holds in memory, in MB, where `ps` can say it.
fn memory() -> u64 {
    let me = std::process::id().to_string();
    let ps = std::process::Command::new("ps").args(["-o", "rss=", "-p", &me]).output();
    ps.ok().and_then(|o| String::from_utf8(o.stdout).ok()?.trim().parse::<u64>().ok()).unwrap_or(0) / 1024
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [open, file, folder] = &args[..]
        && open == "open"
    {
        let t = Instant::now();
        let db = Database::open(folder, &std::env::var("FILE_OPTIONS").unwrap_or_default()).unwrap();
        load(Path::new(file), None, &db).unwrap();
        println!("opened in {:.3} s, {} MB of memory", t.elapsed().as_secs_f64(), memory());
        let t = Instant::now();
        save(&db, Path::new(file), None, Mark::default()).unwrap();
        println!("saved in {:.3} s, {} MB of memory", t.elapsed().as_secs_f64(), memory());
        return;
    }
    let [dir, rows] = &args[..] else { panic!("<new folder> <rows>") };
    let dir = std::path::absolute(dir).unwrap();
    std::fs::create_dir(&dir).expect("a new folder");
    let work = dir.join("work");
    let open = |p: &Path| Database::open(p.to_str().unwrap(), "").unwrap();
    let say = |what: &str, since: Instant, bytes: u64| {
        println!(
            "{what:<34} {:>9.3} s {:>9.2} MB, {:>5} MB of memory",
            since.elapsed().as_secs_f64(),
            bytes as f64 / 1e6,
            memory()
        );
    };

    let db = open(&work);
    let mut c = Client::over(Box::new(db.connect().unwrap()), Config::default()).unwrap();
    let t = Instant::now();
    let mut run = |sql: &str| c.execute(sql, &[]).unwrap_or_else(|e| panic!("{sql}: {e}")).count;
    run("CREATE TABLE s (id uuid PRIMARY KEY, day date, customer text, item text, amount numeric, \
         price numeric(12,2), paid boolean, due date, note text, place bigint)");
    run(&format!(
        "INSERT INTO s SELECT gen_random_uuid(), date '2024-01-01' + (n % 900)::int, 'Vevő ' || (n::bigint * 7919 % 5000), \
         'Cikk ' || (n::bigint * 104729 % 20000), n % 40 + 1, (n::bigint * 37 % 100000) / 10.0, n % 3 = 0, \
         date '2024-02-01' + (n % 900)::int, CASE WHEN n % 5 = 0 THEN 'megjegyzés ' || md5(n::text) END, n \
         FROM generate_series(1, {rows}) AS g(n)"
    ));
    run("CREATE INDEX s_customer ON s (customer)");
    say(&format!("{rows} rows made"), t, size(&work));

    for (name, password) in [("save", None), ("save, with a password", Some("titok"))] {
        let file = dir.join(name.replace(", ", "-").replace(' ', "-"));
        let lock = password.map(|p| Lock::new(p).unwrap()); // once, when it is given
        let t = Instant::now();
        let bytes = save(&db, &file, lock.as_ref(), Mark::default()).unwrap();
        say(name, t, bytes);
        let back = dir.join("back");
        let t = Instant::now();
        let again = open(&back);
        load(&file, password, &again).unwrap();
        say("  open", t, size(&back));
        again.close().unwrap();
        std::fs::remove_dir_all(&back).unwrap();
    }

    // Saved by itself after each change, for a while.
    let before = size(&work);
    for i in 0..10 {
        run(&format!("UPDATE s SET note = 'x{i}' WHERE place % 100 = {i}"));
        save(&db, &dir.join("save"), None, Mark::default()).unwrap();
    }
    println!(
        "{:<34} {:>11} {:>9.2} MB, from {:.2}",
        "the folder after 10 more",
        "",
        size(&work) as f64 / 1e6,
        before as f64 / 1e6
    );

    drop(c);
    let t = Instant::now();
    db.close().unwrap();
    say("close", t, size(&work));
    let t = Instant::now();
    let mut all = Vec::new();
    files(&work, &mut all);
    let one = dir.join("folder");
    let mut f = std::fs::File::create(&one).unwrap();
    for p in &all {
        for piece in std::fs::read(p).unwrap().chunks(16 << 20) {
            let mut out = Vec::new();
            nucleus_storage::lz::compress(piece, &mut out);
            f.write_all(&out).unwrap();
        }
    }
    f.sync_all().unwrap();
    say("the closed folder, compressed", t, size(&one));
}
