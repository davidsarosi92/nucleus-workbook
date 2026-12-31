// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The hub without a window, for a computer that is always on.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;

use serde_json::{Value, json};
use workbook_book::Fault;
use workbook_hub::run;

const HELP: &str = "\
The hub of Nucleus Workbook: shared workbooks and their backups.

  nucleus-workbook-hub run          be the hub until stopped
  nucleus-workbook-hub open [port]  open its port, 7474 if nothing else is said
  nucleus-workbook-hub close        close it: nobody syncs until it is opened
  nucleus-workbook-hub at name:port also tell invitations this address, as it is
                                    reached from elsewhere (none: forget them)
  nucleus-workbook-hub link         a link by which one workbook can be shared here
  nucleus-workbook-hub state        what it has
  nucleus-workbook-hub install      start by itself when this user logs in
  nucleus-workbook-hub uninstall    not any more

  --folder <path>  before these: another folder than this user's own";

const NAME: &str = "org.nucleusdb.workbook.hub";

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let folder = if args.first().is_some_and(|a| a == "--folder") && args.len() > 1 {
        args.remove(0);
        Some(PathBuf::from(args.remove(0)))
    } else {
        workbook_book::desk::data_folder().map(|d| d.join("hub"))
    };
    let Some(folder) = folder else {
        eprintln!("This user has no folder for data: give one with --folder.");
        return ExitCode::FAILURE;
    };
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ask = |q: Value| run::ask(&folder, &q);
    let done = match args[..] {
        ["run"] => forever(&folder),
        ["open"] => ask(json!({"do": "set", "open": true})),
        ["open", port] => port
            .parse::<u16>()
            .map_err(|_| Fault::from("the port is a number up to 65535"))
            .and_then(|p| ask(json!({"do": "set", "open": true, "port": p}))),
        ["close"] => ask(json!({"do": "set", "open": false})),
        ["at"] => ask(json!({"do": "set", "also": []})),
        ["at", place] => match place.rsplit_once(':').and_then(|(h, p)| Some((h, p.parse::<u16>().ok()?))) {
            Some((host, port)) => ask(json!({"do": "set", "also": [[host, port]]})),
            None => Err("an address is name:port".into()),
        },
        ["link"] => ask(json!({"do": "link"})),
        ["state"] => ask(json!({"do": "state"})),
        ["install"] => install(&folder).map(|()| Value::Null),
        ["uninstall"] => uninstall().map(|()| Value::Null),
        _ => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
    };
    match done {
        Ok(Value::Null) => println!("Done."),
        Ok(Value::String(s)) => println!("{s}"),
        Ok(v) => println!("{v:#}"),
        Err(f) => {
            eprintln!("{}", f.text);
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

/// Where a window is the hub now, it is waited for.
fn forever(folder: &Path) -> Result<Value, Fault> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let mark = || std::fs::metadata(&me).and_then(|m| Ok((m.modified()?, m.len()))).ok();
    let (was, mut runs) = (mark(), false);
    // Until a newer program is in this one's place.
    while mark().is_none_or(|now| Some(now) == was) {
        if !runs {
            match run::run(folder) {
                Ok(()) => runs = true,
                Err(f) if f.code == "hub_in_use" => {}
                Err(f) => return Err(f),
            }
            if runs {
                println!("The hub is running.");
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    // What started it starts the new one, as it did not end well; Windows has nothing that does.
    #[cfg(windows)]
    let _ = Command::new(&me).arg("--folder").arg(folder).arg("run").spawn();
    std::process::exit(3);
}

/// The program that is to start by itself: a copy in the hub's own folder, so
/// that the app can be moved and replaced while it runs.
fn own(folder: &Path) -> Result<PathBuf, Fault> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    run::keep_program(folder, &me)
}

fn did(what: &mut Command) -> Result<(), Fault> {
    let is = what.output().map_err(|e| e.to_string())?;
    if is.status.success() {
        return Ok(());
    }
    Err(format!("{:?}: {}", what.get_program(), String::from_utf8_lossy(&is.stderr).trim()).into())
}

#[cfg(target_os = "macos")]
fn place() -> Result<PathBuf, Fault> {
    let home = std::env::var_os("HOME").ok_or("no HOME")?;
    Ok(PathBuf::from(home).join("Library/LaunchAgents").join(format!("{NAME}.plist")))
}

#[cfg(target_os = "macos")]
fn install(folder: &Path) -> Result<(), Fault> {
    let xml = |p: &Path| -> Result<String, Fault> {
        let s = p.to_str().ok_or("a folder's name is no text")?;
        Ok(s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;"))
    };
    let me = own(folder)?;
    let text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \
         \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n\
         <key>Label</key><string>{NAME}</string>\n<key>ProgramArguments</key><array><string>{}</string>\
         <string>--folder</string><string>{}</string><string>run</string></array>\n\
         <key>RunAtLoad</key><true/>\n<key>KeepAlive</key><true/>\n</dict></plist>\n",
        xml(&me)?,
        xml(folder)?
    );
    let at = place()?;
    std::fs::create_dir_all(at.parent().expect("it has one")).map_err(|e| e.to_string())?;
    let _ = Command::new("launchctl").arg("unload").arg(&at).output();
    std::fs::write(&at, text).map_err(|e| e.to_string())?;
    did(Command::new("launchctl").arg("load").arg(&at))
}

#[cfg(target_os = "macos")]
fn uninstall() -> Result<(), Fault> {
    let at = place()?;
    if at.exists() {
        did(Command::new("launchctl").arg("unload").arg(&at))?;
        std::fs::remove_file(&at).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn place() -> Result<PathBuf, Fault> {
    let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let home = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"));
    Ok(config.or(home).ok_or("no HOME")?.join("systemd/user").join(format!("{NAME}.service")))
}

#[cfg(target_os = "linux")]
fn install(folder: &Path) -> Result<(), Fault> {
    let quoted = |p: &Path| -> Result<String, Fault> {
        let s = p.to_str().ok_or("a folder's name is no text")?;
        let s = s.replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%").replace('$', "$$");
        Ok(format!("\"{s}\""))
    };
    let me = own(folder)?;
    let text = format!(
        "[Unit]\nDescription=Nucleus Workbook hub\n\n[Service]\nExecStart={} --folder {} run\n\
         Restart=on-failure\n\n[Install]\nWantedBy=default.target\n",
        quoted(&me)?,
        quoted(folder)?
    );
    let at = place()?;
    std::fs::create_dir_all(at.parent().expect("it has one")).map_err(|e| e.to_string())?;
    std::fs::write(&at, text).map_err(|e| e.to_string())?;
    did(Command::new("systemctl").args(["--user", "daemon-reload"]))?;
    did(Command::new("systemctl").args(["--user", "enable", "--now", &format!("{NAME}.service")]))?;
    println!("It runs while this user is logged in. To run always: loginctl enable-linger");
    Ok(())
}

#[cfg(target_os = "linux")]
fn uninstall() -> Result<(), Fault> {
    let at = place()?;
    if at.exists() {
        did(Command::new("systemctl").args(["--user", "disable", "--now", &format!("{NAME}.service")]))?;
        std::fs::remove_file(&at).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// What a user's own programs are started by at login.
#[cfg(windows)]
const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
fn install(folder: &Path) -> Result<(), Fault> {
    let me = own(folder)?;
    let line = format!("\"{}\" --folder \"{}\" run", me.display(), folder.display());
    did(Command::new("reg").args(["add", KEY, "/v", NAME, "/t", "REG_SZ", "/f", "/d", &line]))?;
    Command::new(me).arg("--folder").arg(folder).arg("run").spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(windows)]
fn uninstall() -> Result<(), Fault> {
    did(Command::new("reg").args(["delete", KEY, "/v", NAME, "/f"]))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn install(_: &Path) -> Result<(), Fault> {
    Err("not on this system".into())
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn uninstall() -> Result<(), Fault> {
    install(Path::new(""))
}
