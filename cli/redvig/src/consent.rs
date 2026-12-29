//! Asks once whether redvig may send usage statistics (specs/cli/telemetry.md). Without a yes of a person, nothing is
//! stored or sent.

use std::fs;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::path::Path;
use std::time::Duration;

const QUESTION: &str = "
May redvig send usage statistics, at most once a week? A random ID, the version, the platform, and how often each
command ran. Never your code, paths, or searches. To stop later: redvig telemetry off
Details: https://redvig.dev/privacy/
Send them? [y/N] ";
/// A yes. The no is `no-telemetry`, which was there before.
const ALLOWED: &str = "telemetry-allowed";
const REFUSED: &str = "no-telemetry";
/// How often it was asked without an answer, and the day of the last time.
const ASKED: &str = "telemetry-asked";
const TIMES: u64 = 3;
const PATIENCE: Duration = Duration::from_secs(60);

/// Agents that run commands, some of them in a terminal of their own. They must not answer for a person.
const AGENTS: &[&str] = &["CLAUDECODE", "CODEX_SANDBOX", "CODEX_THREAD_ID", "GEMINI_CLI", "CURSOR_AGENT", "KILO", "OPENCODE", "AI_AGENT", "AGENT"];

/// Whether a person said yes.
pub fn allowed(home: &Path) -> bool {
    home.join(ALLOWED).exists()
}

/// Stores a yes or a no. A no also deletes the ID and the numbers.
pub fn set(home: &Path, yes: bool) -> std::io::Result<()> {
    fs::create_dir_all(home)?;
    let gone = |name: &str| match fs::remove_file(home.join(name)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    };
    if yes {
        gone(REFUSED)?;
        fs::write(home.join(ALLOWED), "")?;
    } else {
        // First the switch: a server that runs looks at it before it writes.
        fs::write(home.join(REFUSED), "")?;
        gone(ALLOWED)?;
        forget(home)?;
    }
    let _ = gone(ASKED);
    Ok(())
}

/// Deletes the ID and the numbers.
pub fn forget(home: &Path) -> std::io::Result<()> {
    match fs::remove_dir_all(home.join("telemetry")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Whether to ask today: not twice a day, and not for ever.
fn due(home: &Path, today: u64) -> bool {
    let text = fs::read_to_string(home.join(ASKED)).unwrap_or_default();
    let mut numbers = text.split_whitespace().map_while(|n| n.parse::<u64>().ok());
    let (times, last) = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    // Before the question: another command at the same time must not ask too. Without the file it would ask each time.
    times < TIMES && (times == 0 || today > last) && fs::write(home.join(ASKED), format!("{} {today}\n", times + 1)).is_ok()
}

/// Asks the person at the terminal, if there is one. `installing`: the install script comes through a pipe, so only the
/// messages have to go to the terminal.
pub fn ask(home: &Path, today: u64, installing: bool) {
    let person = std::io::stderr().is_terminal() && (installing || std::io::stdin().is_terminal() && std::io::stdout().is_terminal());
    if !person || AGENTS.iter().any(|name| std::env::var_os(name).is_some()) || !home.is_dir() {
        return;
    }
    let Some((input, mut output)) = terminal() else { return };
    if !due(home, today) || write!(output, "{QUESTION}").and_then(|()| output.flush()).is_err() {
        return;
    }
    let (send, answer) = std::sync::mpsc::channel();
    // It may wait for ever; the process ends without it.
    std::thread::spawn(move || {
        let mut line = String::new();
        let read = BufReader::new(input).read_line(&mut line);
        let _ = send.send(read.is_ok_and(|n| n > 0).then_some(line));
    });
    let Ok(Some(line)) = answer.recv_timeout(PATIENCE) else {
        let _ = writeln!(output, "\nNo answer, so nothing is sent. `redvig telemetry on` turns them on.");
        return;
    };
    let yes = ["y", "yes"].iter().any(|y| line.trim().eq_ignore_ascii_case(y));
    let _ = match set(home, yes) {
        Ok(()) if yes => writeln!(output, "Thank you. `redvig telemetry off` turns them off."),
        Ok(()) => writeln!(output, "Nothing is sent. `redvig telemetry on` turns them on."),
        Err(e) => writeln!(output, "redvig: cannot store the answer, so nothing is sent: {e}"),
    };
}

/// The terminal itself, also when the standard input is a script.
#[cfg(unix)]
fn terminal() -> Option<(fs::File, fs::File)> {
    use std::os::fd::AsRawFd;
    unsafe extern "C" {
        fn tcgetpgrp(fd: i32) -> i32;
        fn getpgrp() -> i32;
    }
    let tty = fs::File::options().read(true).write(true).open("/dev/tty").ok()?;
    // SAFETY: an open file. A command in the background would be stopped when it reads.
    if unsafe { tcgetpgrp(tty.as_raw_fd()) != getpgrp() } {
        return None;
    }
    Some((tty.try_clone().ok()?, tty))
}

#[cfg(windows)]
fn terminal() -> Option<(fs::File, fs::File)> {
    let open = |name| fs::File::options().read(true).write(true).open(name).ok();
    Some((open("CONIN$")?, open("CONOUT$")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_no_deletes_and_a_yes_can_come_back() {
        let home = std::env::temp_dir().join(format!("redvig-consent-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        assert!(!allowed(&home));
        set(&home, true).unwrap();
        assert!(allowed(&home) && !home.join(REFUSED).exists());
        fs::create_dir(home.join("telemetry")).unwrap();
        fs::write(home.join("telemetry/state.json"), "{}").unwrap();
        set(&home, false).unwrap();
        assert!(!allowed(&home) && home.join(REFUSED).exists() && !home.join("telemetry").exists());
        set(&home, false).unwrap();
        set(&home, true).unwrap();
        assert!(allowed(&home) && !home.join(REFUSED).exists());

        // Three days, once a day.
        let asked: Vec<_> = [5, 5, 6, 6, 4, 9, 10, 11].into_iter().filter(|day| due(&home, *day)).collect();
        assert_eq!(asked, [5, 6, 9]);
        set(&home, false).unwrap();
        assert!(!home.join(ASKED).exists());
        fs::remove_dir_all(&home).unwrap();
    }
}
