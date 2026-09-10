use std::collections::HashMap;
use std::io::{IsTerminal, Write};
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;
use crate::UnknownType;

#[derive(Default)]
struct PurustConsoleState {
    indentation: usize,
    timers: HashMap<String, Instant>,
}

fn purust_console_effect(action: impl Fn(&mut PurustConsoleState) + 'static) -> UnknownType {
    static STATE: OnceLock<Mutex<PurustConsoleState>> = OnceLock::new();
    crate::Value::Func1(purust_core::Func1::Shared(Rc::new(move |_| {
        let mut state = STATE.get_or_init(|| Mutex::new(PurustConsoleState::default()))
            .lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        action(&mut state);
        crate::Value::Unit
    })))
}

fn purust_console_write(state: &PurustConsoleState, message: &str, stderr: bool) {
    let message = purust_core::purust_string_to_utf8_lossy(message);
    let indentation = "  ".repeat(state.indentation);
    let output = format!("{}{}\n", indentation, message.replace('\n', &format!("\n{}", indentation)));
    if stderr {
        let _ = std::io::stderr().lock().write_all(output.as_bytes());
    } else {
        let _ = std::io::stdout().lock().write_all(output.as_bytes());
    }
}

fn purust_console_message(message: String, stderr: bool) -> UnknownType {
    purust_console_effect(move |state| purust_console_write(state, &message, stderr))
}

fn purust_console_warning(message: &str) {
    // Runtime warnings are immediate and independent of console groups.
    let _ = writeln!(std::io::stderr().lock(), "Warning: {}", purust_core::purust_string_to_utf8_lossy(message));
}

fn purust_console_timer(label: String, end: bool) -> UnknownType {
    purust_console_effect(move |state| {
        let started = if end {
            state.timers.remove(&label)
        } else {
            state.timers.get(&label).copied()
        };
        match started {
            Some(started) => {
                let message = format!("{}: {:.3}ms", label, started.elapsed().as_secs_f64() * 1000.0);
                purust_console_write(state, &message, false);
            }
            None => {
                let method = if end { "timeEnd" } else { "timeLog" };
                purust_console_warning(&format!("No such label '{}' for console.{}()", label, method));
            }
        }
    })
}

pub fn Effect_Console_log(message: String) -> UnknownType {
    purust_console_message(message, false)
}

pub fn Effect_Console_error(message: String) -> UnknownType {
    purust_console_message(message, true)
}

pub fn Effect_Console_warn(message: String) -> UnknownType {
    purust_console_message(message, true)
}

pub fn Effect_Console_info(message: String) -> UnknownType {
    purust_console_message(message, false)
}

pub fn Effect_Console_debug(message: String) -> UnknownType {
    purust_console_message(message, false)
}

pub fn Effect_Console_clear() -> UnknownType {
    purust_console_effect(|_| {
        let stdout = std::io::stdout();
        if stdout.is_terminal() && std::env::var("TERM").ok().as_deref() != Some("dumb") {
            let mut output = stdout.lock();
            let _ = output.write_all(b"\x1b[1;1H\x1b[0J");
            let _ = output.flush();
        }
    })
}

pub fn Effect_Console_group(label: String) -> UnknownType {
    purust_console_effect(move |state| {
        purust_console_write(state, &label, false);
        state.indentation += 1;
    })
}

pub fn Effect_Console_groupCollapsed(label: String) -> UnknownType {
    Effect_Console_group(label)
}

pub fn Effect_Console_groupEnd() -> UnknownType {
    purust_console_effect(|state| state.indentation = state.indentation.saturating_sub(1))
}

pub fn Effect_Console_time(label: String) -> UnknownType {
    purust_console_effect(move |state| {
        if state.timers.contains_key(&label) {
            purust_console_warning(&format!("Label '{}' already exists for console.time()", label));
        } else {
            state.timers.insert(label.clone(), Instant::now());
        }
    })
}

pub fn Effect_Console_timeEnd(label: String) -> UnknownType {
    purust_console_timer(label, true)
}

pub fn Effect_Console_timeLog(label: String) -> UnknownType {
    purust_console_timer(label, false)
}
