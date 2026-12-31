// SPDX-License-Identifier: GPL-3.0-or-later
//! What is left of a crash: who starts the game by a double click has no terminal to read it in.

use std::io::Write;
use std::panic::PanicHookInfo;

use crate::settings;

/// From now on, a crash is written to `crash.txt` too, beside the settings, after the ones before.
pub fn keep() {
    let to_the_terminal = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |crash| {
        to_the_terminal(crash);
        // Nothing more to do if it cannot be written: the game is falling already.
        let _ = write(&report(crash));
    }));
}

fn write(report: &str) -> std::io::Result<()> {
    let Some(folder) = settings::folder() else { return Ok(()) };
    std::fs::create_dir_all(&folder)?;
    std::fs::File::options().create(true).append(true).open(folder.join("crash.txt"))?.write_all(report.as_bytes())
}

/// The version, the system, where it happened and what it said, in a line.
fn report(crash: &PanicHookInfo) -> String {
    let place = crash.location().map_or("somewhere".to_owned(), |l| l.to_string());
    let said = crash.payload_as_str().unwrap_or("nothing");
    format!("game {} on {}, at {place}: {said}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn a_crash_says_where_and_what() {
        let (told, reports) = channel();
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |crash| told.send(report(crash)).unwrap()));
        let _ = std::panic::catch_unwind(|| panic!("no {} here", "light"));
        std::panic::set_hook(before);
        // Another test may fall meanwhile.
        let all: Vec<String> = reports.try_iter().collect();
        assert!(all.iter().any(|r| r.contains("crash.rs:") && r.ends_with(": no light here\n")), "{all:?}");
    }
}
