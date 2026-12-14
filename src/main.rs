//! jse-gui desktop entry: the same CLI as the terminal editor, the Native
//! Shell windowed front end instead of the terminal UI.

use jse::cli::{Invocation, parse_args, print_usage};
use jse::session::load_session;
use jse::ui::{FileSession, Outcome};

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flags = match parse_args(&args) {
        Ok(Invocation::Help) => {
            print_usage();
            return 0;
        }
        Ok(Invocation::Version) => {
            println!("{}", jse::version::version_line());
            return 0;
        }
        Ok(Invocation::Edit(flags)) => flags,
        Err(msg) => {
            eprintln!("{msg}");
            print_usage();
            return 2;
        }
    };

    if flags.files.is_empty() {
        eprintln!(
            "no config file: pass <config.(json|jsonc|yaml|yml|toml)> as a positional argument, or start without arguments and use Browse"
        );
        return 2;
    }

    let mut sessions: Vec<FileSession> = Vec::with_capacity(flags.files.len());
    for config in &flags.files {
        match load_session(config, &flags.schema, flags.force, flags.pick, false) {
            Ok(s) => sessions.push(s),
            Err(e) => {
                eprintln!("{e}");
                return e.exit_code();
            }
        }
    }

    let schema = flags.schema.clone();
    let force = flags.force;
    let pick = flags.pick;
    let open: jse_gui::OpenFn = std::sync::Arc::new(move |p| {
        load_session(p, &schema, force, pick, false).map_err(|e| e.to_string())
    });
    let outcome: Outcome = jse_gui::run(sessions, Some(open));
    if let Some(err) = &outcome.err {
        eprintln!("gui: {err}");
        return 1;
    }
    if outcome.aborted {
        println!("Aborted, no changes written");
        return 130;
    }
    if !outcome.saved {
        println!("No changes, nothing written");
        return 0;
    }
    for p in &outcome.saved_files {
        println!("Saved to {p}");
    }
    0
}
