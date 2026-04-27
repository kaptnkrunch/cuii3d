//! Debug utilities — crash logging, structured debug log, CLI diagnostics

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

// ─── Crash Logging (T01) ────────────────────────────────────────────────

static CRASH_HOOK_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Install a global panic hook that writes a crash log file before exiting.
/// Safe to call multiple times — only the first call takes effect.
pub fn install_crash_handler() {
    if CRASH_HOOK_INSTALLED.swap(true, Ordering::SeqCst) {
        return;
    }

    let prev_hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |info| {
        let crash_log = generate_crash_log(info);
        let path = write_crash_log(&crash_log);

        log::error!("\n{}", crash_log);
        if let Ok(ref p) = path {
            log::error!("\n[Crash] Full log written to: {}", p.display());
        }

        prev_hook(info);
    }));
}

fn generate_crash_log(info: &std::panic::PanicHookInfo) -> String {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let payload = info
        .payload()
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| info.payload().downcast_ref::<String>().map(|s| s.as_str()))
        .unwrap_or("<unknown>");

    let location = info
        .location()
        .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
        .unwrap_or_else(|| "<unknown>".to_string());

    let backtrace = std::backtrace::Backtrace::force_capture();

    let thread = std::thread::current().name().unwrap_or("main").to_string();

    format!(
        "═══════════════════════════════════════════════════════\n\
         C U I I 3 D   C R A S H   L O G\n\
         ═══════════════════════════════════════════════════════\n\
         Timestamp : {}\n\
         Thread    : {}\n\
         Message   : {}\n\
         Location  : {}\n\
         Backtrace :\n\
         {}\n\
         ═══════════════════════════════════════════════════════\n",
        now, thread, payload, location, backtrace
    )
}

fn write_crash_log(content: &str) -> Result<PathBuf, std::io::Error> {
    let dir = crash_log_dir();
    std::fs::create_dir_all(&dir)?;

    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let path = dir.join(format!("crash_{}.log", now));
    let mut file = File::create(&path)?;
    file.write_all(content.as_bytes())?;
    Ok(path)
}

fn crash_log_dir() -> PathBuf {
    PathBuf::from("logs/crashes")
}

// ─── Debug Log System (T02) ─────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Trace => write!(f, "TRACE"),
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

/// Thread-safe debug logger that writes to both stderr and an optional file.
pub struct DebugLog {
    min_level: LogLevel,
    log_file: Option<std::sync::Mutex<File>>,
    prefix: String,
}

impl DebugLog {
    /// Create a new logger that writes to stderr at the given minimum level.
    pub fn stderr(min_level: LogLevel) -> Self {
        Self {
            min_level,
            log_file: None,
            prefix: String::new(),
        }
    }

    /// Create a logger that writes to stderr *and* a log file.
    pub fn with_file(min_level: LogLevel, path: &PathBuf) -> Self {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(std::sync::Mutex::new);

        Self {
            min_level,
            log_file: file,
            prefix: String::new(),
        }
    }

    /// Set a prefix prepended to every log line (e.g. "[Client]").
    pub fn with_prefix(mut self, prefix: &str) -> Self {
        self.prefix = prefix.to_string();
        self
    }

    pub fn log(&self, level: LogLevel, module: &str, message: &str) {
        if level < self.min_level {
            return;
        }

        let ts = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();

        let line = format!(
            "{:.3} {} {} [{}] {}",
            ts, self.prefix, level, module, message
        );

        log::info!("{}", line);

        if let Some(ref file) = self.log_file {
            if let Ok(mut f) = file.lock() {
                let _ = writeln!(f, "{}", line);
            }
        }
    }

    pub fn trace(&self, module: &str, msg: &str) {
        self.log(LogLevel::Trace, module, msg);
    }
    pub fn debug(&self, module: &str, msg: &str) {
        self.log(LogLevel::Debug, module, msg);
    }
    pub fn info(&self, module: &str, msg: &str) {
        self.log(LogLevel::Info, module, msg);
    }
    pub fn warn(&self, module: &str, msg: &str) {
        self.log(LogLevel::Warn, module, msg);
    }
    pub fn error(&self, module: &str, msg: &str) {
        self.log(LogLevel::Error, module, msg);
    }
}

impl Default for DebugLog {
    fn default() -> Self {
        Self::stderr(LogLevel::Info)
    }
}

// ─── CLI Debug Command (T03) ────────────────────────────────────────────

/// Collects diagnostic information about the engine state and prints it.
pub fn print_debug_info() {
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    log::info!("╔══════════════════════════════════════════════╗");
    log::info!("║         C U I I 3 D  v2.1  Debug Info         ║");
    log::info!("╠══════════════════════════════════════════════╣");
    log::info!("║ Timestamp : {:<28}║", now);
    log::info!("║ Platform  : {:<28}║", std::env::consts::OS);
    log::info!("║ Arch      : {:<28}║", std::env::consts::ARCH);
    log::info!("║ Threads   : {:<28}║", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1));
    log::info!("║ Rust      : {:<28}║", "Unknown");
    log::info!("╚══════════════════════════════════════════════╝");

    // Environment
    log::info!("\n[Environment]");
    for (key, val) in std::env::vars() {
        if key.starts_with("WGPU_") || key.starts_with("RUST_") || key.starts_with("VULKAN_") {
            log::info!("  {} = {}", key, val);
        }
    }

    // Crash log directory
    let crash_dir = crash_log_dir();
    if crash_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(&crash_dir) {
            let count = entries.count();
            log::info!(
                "\n[Crash Logs] {} file(s) in {}",
                count,
                crash_dir.display()
            );
        }
    } else {
        log::info!("\n[Crash Logs] No crash logs found");
    }

    // GPU info (best-effort)
    log::info!("\n[GPU]");
    log::info!("  (GPU info available in client mode only)");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_level_ordering() {
        assert!(LogLevel::Trace < LogLevel::Debug);
        assert!(LogLevel::Debug < LogLevel::Info);
        assert!(LogLevel::Info < LogLevel::Warn);
        assert!(LogLevel::Warn < LogLevel::Error);
    }

    #[test]
    fn test_debug_log_filters_below_min() {
        let log = DebugLog::stderr(LogLevel::Warn);
        // Should not panic even though level is below min
        log.debug("test", "this should be filtered");
    }

    #[test]
    fn test_debug_log_prints_at_or_above_min() {
        let log = DebugLog::stderr(LogLevel::Debug);
        log.debug("test", "this should print");
        log.info("test", "this should also print");
    }

    #[test]
    fn test_crash_log_dir_is_deterministic() {
        let dir = crash_log_dir();
        assert!(dir.ends_with("rustengine/crashes"));
    }
}
