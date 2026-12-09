// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! uscan — offline `debian/watch` scan: parse watch entries, extract
//! upstream versions from candidate filenames/URLs, compare against the
//! changelog version.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_uscan::{latest_changelog_version, newest_version, parse_watch, status, Status};

const USAGE: &str = "usage: uscan [options] <command> [args]\n\
\x20  scan FILE...         scan candidate filenames/URLs listed in FILEs\n\
\x20                        (one per line); prints newest upstream version\n\
\x20  status UPSTREAM DEBIAN   compare two versions\n\
\x20options:\n\
\x20      --watch=FILE     debian/watch path (default debian/watch)\n\
\x20      --changelog=FILE changelog path (default debian/changelog)\n\
\x20  -h, --help           this help\n";

fn main() -> ExitCode {
    let mut watch_path = PathBuf::from("debian/watch");
    let mut changelog_path = PathBuf::from("debian/changelog");
    let mut positional: Vec<String> = Vec::new();
    for a in env::args().skip(1) {
        if let Some(v) = a.strip_prefix("--watch=") {
            watch_path = PathBuf::from(v);
        } else if let Some(v) = a.strip_prefix("--changelog=") {
            changelog_path = PathBuf::from(v);
        } else {
            positional.push(a);
        }
    }
    if positional.iter().any(|a| a == "-h" || a == "--help") || positional.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(if positional.is_empty() { 2 } else { 0 });
    }

    match positional[0].as_str() {
        "status" => {
            if positional.len() < 3 {
                eprintln!("uscan: status requires UPSTREAM DEBIAN");
                return ExitCode::from(2);
            }
            let s = status(&positional[1], &positional[2]);
            let label = match s {
                Status::UpToDate => "up to date",
                Status::NewUpstream => "new upstream version",
                Status::DebianNewer => "debian newer",
            };
            println!("{label}");
            ExitCode::SUCCESS
        }
        "scan" => {
            if positional.len() < 2 {
                eprintln!("uscan: scan requires at least one candidates FILE");
                return ExitCode::from(2);
            }
            let watch_text = match fs::read_to_string(&watch_path) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("uscan: cannot read {}: {e}", watch_path.display());
                    return ExitCode::from(1);
                }
            };
            let wf = match parse_watch(&watch_text) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("uscan: {}: {e}", watch_path.display());
                    return ExitCode::from(1);
                }
            };
            let mut candidates = Vec::new();
            for f in &positional[1..] {
                match fs::read_to_string(f) {
                    Ok(t) => candidates.extend(t.lines().map(str::to_string)),
                    Err(e) => {
                        eprintln!("uscan: cannot read {f}: {e}");
                        return ExitCode::from(1);
                    }
                }
            }
            let debian_ver = fs::read_to_string(&changelog_path)
                .ok()
                .and_then(|t| latest_changelog_version(&t));
            let mut found = false;
            for e in &wf.entries {
                if let Some(up) = newest_version(e, &candidates) {
                    found = true;
                    match &debian_ver {
                        Some(dv) => {
                            let s = status(&up, dv);
                            let label = match s {
                                Status::UpToDate => "up to date",
                                Status::NewUpstream => "NEW UPSTREAM",
                                Status::DebianNewer => "debian newer",
                            };
                            println!("{}: upstream {up} vs debian {dv} — {label}", e.url);
                        }
                        None => println!("{}: upstream {up} (no changelog version)", e.url),
                    }
                }
            }
            if !found {
                println!("no upstream versions matched");
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("uscan: unknown command {other:?}");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
