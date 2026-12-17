use std::collections::HashMap;
use std::io::{IsTerminal, Write};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Default)]
struct ConsoleState {
    indentation: usize,
    timers: HashMap<String, Instant>,
}

fn with_state(action: impl FnOnce(&mut ConsoleState)) {
    static STATE: OnceLock<Mutex<ConsoleState>> = OnceLock::new();
    let mut state = STATE
        .get_or_init(|| Mutex::new(ConsoleState::default()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    action(&mut state);
}

fn write_line(state: &ConsoleState, message: &str, stderr: bool) {
    let indentation = "  ".repeat(state.indentation);
    let output = format!("{}{}\n", indentation, message.replace('\n', &format!("\n{indentation}")));
    if stderr {
        let _ = std::io::stderr().lock().write_all(output.as_bytes());
    } else {
        let _ = std::io::stdout().lock().write_all(output.as_bytes());
    }
}

fn write_warning(message: &str) {
    // Runtime warnings are immediate and independent of console groups.
    let _ = writeln!(std::io::stderr().lock(), "Warning: {message}");
}

fn log_timer(label: &str, end: bool) {
    with_state(|state| {
        let started = if end {
            state.timers.remove(label)
        } else {
            state.timers.get(label).copied()
        };
        match started {
            Some(started) => {
                let message = format!("{label}: {:.3}ms", started.elapsed().as_secs_f64() * 1000.0);
                write_line(state, &message, false);
            }
            None => {
                let method = if end { "timeEnd" } else { "timeLog" };
                write_warning(&format!("No such label '{label}' for console.{method}()"));
            }
        }
    });
}

pub fn log(message: &str) {
    with_state(|state| write_line(state, message, false));
}

pub fn error(message: &str) {
    with_state(|state| write_line(state, message, true));
}

pub fn warn(message: &str) {
    with_state(|state| write_line(state, message, true));
}

pub fn info(message: &str) {
    with_state(|state| write_line(state, message, false));
}

pub fn debug(message: &str) {
    with_state(|state| write_line(state, message, false));
}

pub fn clear() {
    with_state(|_| {
        let stdout = std::io::stdout();
        if stdout.is_terminal() && std::env::var("TERM").ok().as_deref() != Some("dumb") {
            let mut output = stdout.lock();
            let _ = output.write_all(b"\x1b[1;1H\x1b[0J");
            let _ = output.flush();
        }
    });
}

pub fn group(label: &str) {
    with_state(|state| {
        write_line(state, label, false);
        state.indentation += 1;
    });
}

pub fn groupCollapsed(label: &str) {
    group(label);
}

pub fn groupEnd() {
    with_state(|state| state.indentation = state.indentation.saturating_sub(1));
}

pub fn time(label: &str) {
    with_state(|state| {
        if state.timers.contains_key(label) {
            write_warning(&format!("Label '{label}' already exists for console.time()"));
        } else {
            state.timers.insert(label.to_owned(), Instant::now());
        }
    });
}

pub fn timeEnd(label: &str) {
    log_timer(label, true);
}

pub fn timeLog(label: &str) {
    log_timer(label, false);
}
