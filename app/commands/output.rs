/// Artisan-style terminal output — mirrors Laravel's console component.
///
/// Laravel output reference:
///   INFO  → blue bg / white text    `<info>` / `$this->info()`
///   WARN  → yellow bg / black text  `<warn>` / `$this->warn()`
///   ERROR → red bg / white text     `<error>` / `$this->error()`
///   ✓     → green check             task success
///   table → aligned key/value pairs `$this->table()`
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

// ── Log-level tags ────────────────────────────────────────────────────────────

/// `  INFO  message`  — blue bg, white bold text (Laravel default)
pub fn info(msg: &str) {
    println!("  {} {}", " INFO ".on_blue().white().bold(), msg);
}

/// `  WARN  message`  — yellow bg, black bold text
pub fn warn(msg: &str) {
    println!("  {} {}", " WARN ".on_yellow().black().bold(), msg);
}

/// `  ERROR  message` — red bg, white bold text (to stderr)
pub fn error(msg: &str) {
    eprintln!("  {} {}", " ERROR ".on_red().white().bold(), msg);
}

/// `  ✓  message` — green check, used for individual success steps
pub fn success(msg: &str) {
    println!("  {} {}", "✓".green().bold(), msg);
}

/// Dimmed secondary text — used for sub-steps inside a command
pub fn line(msg: &str) {
    println!("  {}", msg.dimmed());
}

// ── Task / two-column output ──────────────────────────────────────────────────

/// Print a two-column task line, like Laravel's `$this->task()`:
/// ```text
///   Creating admin user ............... DONE
///   Running migrations ................ DONE
/// ```
pub fn task(label: &str, status: TaskStatus) {
    let width = 50usize;
    let dots_len = width.saturating_sub(label.len() + 1);
    let dots = ".".repeat(dots_len).dimmed();
    let status_str = match status {
        TaskStatus::Done => "DONE".green().bold(),
        TaskStatus::Skipped => "SKIPPED".yellow().bold(),
        TaskStatus::Failed => "FAILED".red().bold(),
    };
    println!("  {label} {dots} {status_str}");
}

pub enum TaskStatus {
    Done,
    Skipped,
    Failed,
}

// ── Table output ──────────────────────────────────────────────────────────────

/// Print an aligned key/value table, like Laravel's `$this->table()`:
/// ```text
///   ┌──────────────┬──────────────────────────┐
///   │ Key          │ Value                    │
///   ├──────────────┼──────────────────────────┤
///   │ Environment  │ local                    │
///   │ Debug        │ true                     │
///   └──────────────┴──────────────────────────┘
/// ```
pub fn table(headers: (&str, &str), rows: &[(&str, &str)]) {
    let key_w = rows
        .iter()
        .map(|(k, _)| k.len())
        .max()
        .unwrap_or(0)
        .max(headers.0.len());
    let val_w = rows
        .iter()
        .map(|(_, v)| v.len())
        .max()
        .unwrap_or(0)
        .max(headers.1.len());

    let kw = key_w + 2;
    let vw = val_w + 2;

    let top = format!("  ┌{:─<kw$}┬{:─<vw$}┐", "", "");
    let mid = format!("  ├{:─<kw$}┼{:─<vw$}┤", "", "");
    let bot = format!("  └{:─<kw$}┴{:─<vw$}┘", "", "");

    println!("{}", top.dimmed());
    println!(
        "  │ {:<key_w$} │ {:<val_w$} │",
        headers.0.bold(),
        headers.1.bold(),
    );
    println!("{}", mid.dimmed());
    for (k, v) in rows {
        println!("  │ {k:<key_w$} │ {v:<val_w$} │");
    }
    println!("{}", bot.dimmed());
}

// ── Progress spinner ──────────────────────────────────────────────────────────

/// Create a spinner with Laravel-style cyan dots animation.
/// Call `.finish_and_clear()` when done, then use `output::task()`.
pub fn spinner(msg: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
            .template("{spinner:.cyan} {msg}")
            .unwrap(),
    );
    pb.set_message(msg.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}

/// Create a determinate progress bar for known-length operations:
/// ```text
///   Seeding posts  ████████████░░░░░░░░  3/5
/// ```
pub fn progress_bar(len: u64, msg: &str) -> ProgressBar {
    let pb = ProgressBar::new(len);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("  {msg}\n  {bar:40.cyan/blue} {pos}/{len}")
            .unwrap()
            .progress_chars("█░"),
    );
    pb.set_message(msg.to_string());
    pb
}

// ── Banner ────────────────────────────────────────────────────────────────────

/// Print the application banner:
/// ```text
///
///   LAXUM  v0.1.0
///
/// ```
pub fn banner(name: &str, version: &str) {
    println!(
        "\n  {}  {}\n",
        name.to_uppercase().cyan().bold(),
        format!("v{version}").dimmed(),
    );
}

// ── Newline helper ────────────────────────────────────────────────────────────

pub fn newline() {
    println!();
}
