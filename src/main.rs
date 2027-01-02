#![forbid(unsafe_code)]

//! sigmaos-monitor — registry CLI with persistent key/value store.
//!
//! Commands:
//!   register <key> <value> | unregister <key> | get <key> | list | stats
//!
//! Store: `--store PATH`, `$SIGMAOS_MONITOR_STORE`, else
//! `$XDG_STATE_HOME/sigmaos/monitor.db`.

use sigmaos_monitor::Registry;
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-monitor: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-monitor [--store PATH] <command>\n\
         \n\
         commands:\n\
         \x20 register <key> <value>\n\
         \x20 unregister <key>\n\
         \x20 get <key>\n\
         \x20 list\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_MONITOR_STORE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/monitor.db"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/monitor.db"))
        })
        .unwrap_or_else(|| PathBuf::from("monitor.db"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--store requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut reg = match Registry::load_from(&path) {
        Ok(r) => r,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "register" => {
            let (k, v) = match (rest.first(), rest.get(1)) {
                (Some(k), Some(v)) => (k.clone(), v.clone()),
                _ => usage(),
            };
            if let Err(e) = reg.register(k, v) {
                return fail(e);
            }
            dirty = true;
        }
        "unregister" => {
            let k = match rest.first() {
                Some(k) => k,
                None => usage(),
            };
            if let Err(e) = reg.remove(k) {
                return fail(e);
            }
            dirty = true;
        }
        "get" => {
            let k = match rest.first() {
                Some(k) => k,
                None => usage(),
            };
            match reg.get(k) {
                Some(v) => println!("{v}"),
                None => return fail("no entry {k:?}"),
            }
        }
        "list" => {
            for (k, v) in reg.entries() {
                println!("{k}\t{v}");
            }
        }
        "stats" => println!("entries: {}", reg.len()),
        _ => usage(),
    }

    if dirty {
        if let Err(e) = reg.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
