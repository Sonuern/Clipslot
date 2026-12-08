mod daemon;
mod proto;
mod ui;
mod tray;

use clap::{Parser, Subcommand};
use proto::{call, Request, SLOTS};
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(name = "clipslot", about = "Presse-papier avec historique et emplacements fixes")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Lance le démon (à placer dans les applications au démarrage)
    Daemon,
    /// Ouvre la fenêtre GTK4
    Ui,
    /// Charge l'emplacement N (1-5) et colle
    Paste { n: usize },
    /// Capture le contenu actuel du presse-papier dans l'emplacement N (1-5)
    Set { n: usize },
    /// Place l'entrée n° I de l'historique dans l'emplacement N
    Pin { n: usize, i: usize },
    /// Affiche emplacements et historique
    List,
    /// Vide l'historique (les emplacements sont conservés)
    Clear,
}

/// Simule Ctrl+V (Ctrl+Maj+V dans un terminal) dans la fenêtre active.
pub fn autopaste() {
    let class = Command::new("xdotool")
        .args(["getactivewindow", "getwindowclassname"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_lowercase())
        .unwrap_or_default();
    let terminals = [
        "terminal", "xterm", "kitty", "alacritty", "tilix", "terminator", "konsole", "wezterm",
    ];
    let combo = if terminals.iter().any(|t| class.contains(t)) {
        "ctrl+shift+v"
    } else {
        "ctrl+v"
    };
    let _ = Command::new("xdotool")
        .args(["key", "--clearmodifiers", combo])
        .status();
}

fn slot_index(n: usize) -> Result<usize, String> {
    if (1..=SLOTS).contains(&n) {
        Ok(n - 1)
    } else {
        Err(format!("l'emplacement doit être entre 1 et {SLOTS}"))
    }
}

fn run(cmd: Cmd) -> Result<(), String> {
    match cmd {
        Cmd::Daemon => daemon::run(),
        Cmd::Ui => {
            ui::run();
        }
        Cmd::Paste { n } => {
            call(&Request::Paste { slot: slot_index(n)? })?;
            autopaste();
        }
        Cmd::Set { n } => {
            call(&Request::Pin { slot: slot_index(n)?, index: 0 })?;
        }
        Cmd::Pin { n, i } => {
            call(&Request::Pin { slot: slot_index(n)?, index: i.saturating_sub(1) })?;
        }
        Cmd::Clear => {
            call(&Request::Clear)?;
        }
        Cmd::List => {
            let r = call(&Request::List)?;
            println!("== Emplacements ==");
            for (i, s) in r.slots.iter().enumerate() {
                println!("{}. {}", i + 1, s.lines().next().unwrap_or("(vide)"));
            }
            println!("\n== Historique ==");
            for (i, h) in r.history.iter().enumerate() {
                println!("{}. {}", i + 1, h.lines().next().unwrap_or(""));
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse().cmd) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("clipslot : {e}");
            ExitCode::FAILURE
        }
    }
}
