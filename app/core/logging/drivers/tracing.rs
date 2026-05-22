use crate::core::logging::contracts::LoggingBootstrapper;
use chrono::{FixedOffset, Local, Utc};
use chrono_tz::Tz;
use std::fmt;
use std::path::PathBuf;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::time::FormatTime;
use tracing_subscriber::prelude::*;

pub struct TracingLogging {
    filter: String,
    json: bool,
}

impl TracingLogging {
    #[must_use]
    pub fn from_config() -> Self {
        let config = crate::configs::config();
        Self {
            filter: config.logging.level.clone(),
            json: config.app.env == "production",
        }
    }
}

// ── 时区支持 ──────────────────────────────────────────────────────────────────

enum LogTimezone {
    Local,
    Utc,
    Fixed(FixedOffset),
    Tz(Tz),
}

fn parse_timezone(tz_str: &str) -> LogTimezone {
    let tz_trimmed = tz_str.trim();
    if tz_trimmed.eq_ignore_ascii_case("local") {
        return LogTimezone::Local;
    }
    if tz_trimmed.eq_ignore_ascii_case("utc") {
        return LogTimezone::Utc;
    }
    if let Ok(tz) = tz_trimmed.parse::<Tz>() {
        return LogTimezone::Tz(tz);
    }
    if let Some(offset) = parse_fixed_offset(tz_trimmed) {
        return LogTimezone::Fixed(offset);
    }
    LogTimezone::Utc
}

fn parse_fixed_offset(s: &str) -> Option<FixedOffset> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let sign = match s.chars().next() {
        Some('+') => 1,
        Some('-') => -1,
        _ => return None,
    };
    let rest = &s[1..];
    let parts: Vec<&str> = rest.split(':').collect();
    let (hours, minutes) = if parts.len() == 2 {
        let h = parts[0].parse::<i32>().ok()?;
        let m = parts[1].parse::<i32>().ok()?;
        (h, m)
    } else if rest.len() == 4 {
        let h = rest[0..2].parse::<i32>().ok()?;
        let m = rest[2..4].parse::<i32>().ok()?;
        (h, m)
    } else if rest.len() == 2 || rest.len() == 1 {
        let h = rest.parse::<i32>().ok()?;
        (h, 0)
    } else {
        return None;
    };

    let secs = sign * (hours * 3600 + minutes * 60);
    FixedOffset::east_opt(secs)
}

// ── 时间格式化 ────────────────────────────────────────────────────────────────

/// Clone 友好的时区枚举（用于多 layer 复用）
#[derive(Clone)]
enum CloneableTimezone {
    Local,
    Utc,
    Fixed(FixedOffset),
    Tz(Tz),
}

impl From<LogTimezone> for CloneableTimezone {
    fn from(tz: LogTimezone) -> Self {
        match tz {
            LogTimezone::Local => Self::Local,
            LogTimezone::Utc => Self::Utc,
            LogTimezone::Fixed(o) => Self::Fixed(o),
            LogTimezone::Tz(t) => Self::Tz(t),
        }
    }
}

#[derive(Clone)]
struct ConfiguredTimer {
    timezone: CloneableTimezone,
    format: String,
}

impl FormatTime for ConfiguredTimer {
    fn format_time(&self, w: &mut tracing_subscriber::fmt::format::Writer<'_>) -> fmt::Result {
        let now = Utc::now();
        match &self.timezone {
            CloneableTimezone::Local => {
                write!(w, "{}", now.with_timezone(&Local).format(&self.format))
            },
            CloneableTimezone::Utc => {
                write!(w, "{}", now.format(&self.format))
            },
            CloneableTimezone::Fixed(offset) => {
                write!(w, "{}", now.with_timezone(offset).format(&self.format))
            },
            CloneableTimezone::Tz(tz) => {
                write!(w, "{}", now.with_timezone(tz).format(&self.format))
            },
        }
    }
}

// ── 旧日志文件自动清理 ────────────────────────────────────────────────────────

/// 扫描 `log_dir` 目录，删除文件名匹配 `{filename_prefix}.YYYY-MM-DD` 且
/// 超过 `keep_days` 天的旧日志文件。`keep_days == 0` 时跳过清理。
fn cleanup_old_logs(log_dir: &str, filename_prefix: &str, keep_days: u32) {
    if keep_days == 0 {
        return;
    }

    let dir = PathBuf::from(log_dir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return; // 目录不存在时静默跳过
    };

    let cutoff = Utc::now() - chrono::Duration::days(i64::from(keep_days));
    let prefix = format!("{filename_prefix}.");

    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        // 只处理匹配前缀的文件，例如 "laxum.log.2026-05-01"
        let Some(date_part) = name_str.strip_prefix(&prefix) else {
            continue;
        };

        // 解析日期后缀 YYYY-MM-DD
        let Ok(file_date) = chrono::NaiveDate::parse_from_str(date_part, "%Y-%m-%d") else {
            continue;
        };

        let file_datetime = file_date
            .and_hms_opt(0, 0, 0)
            .map_or_else(Utc::now, |dt| dt.and_utc());

        if file_datetime < cutoff {
            let path = entry.path();
            if let Err(e) = std::fs::remove_file(&path) {
                // 删除失败不 panic，仅打印到 stderr 避免循环依赖 tracing
                eprintln!("[log-cleanup] failed to remove {}: {e}", path.display());
            }
        }
    }
}

/// 启动后台清理任务：程序启动时立即执行一次，之后每 24 小时执行一次。
/// 需要在 Tokio runtime 已启动后调用。
pub fn spawn_log_cleanup_task(log_dir: String, filename_prefix: String, keep_days: u32) {
    if keep_days == 0 {
        return;
    }
    tokio::spawn(async move {
        // 启动时立即清理一次，处理上次未清理的残留文件
        cleanup_old_logs(&log_dir, &filename_prefix, keep_days);

        let interval = tokio::time::Duration::from_hours(24);
        let mut ticker = tokio::time::interval(interval);
        ticker.tick().await; // 跳过第一个立即触发的 tick

        loop {
            ticker.tick().await;
            cleanup_old_logs(&log_dir, &filename_prefix, keep_days);
        }
    });
}

// ── 非阻塞 guard 持有者（防止 appender 被 drop）─────────────────────────────

/// 持有 tracing-appender 的非阻塞 guard，必须在程序生命周期内存活。
/// 通过 `OnceLock` 全局持有，确保日志不丢失。
static _DAILY_GUARD: std::sync::OnceLock<tracing_appender::non_blocking::WorkerGuard> =
    std::sync::OnceLock::new();

// ── 初始化实现 ────────────────────────────────────────────────────────────────

impl LoggingBootstrapper for TracingLogging {
    fn init(&self) {
        let config = crate::configs::config();
        let daily_cfg = &config.logging.channels.daily;

        let timer = ConfiguredTimer {
            timezone: CloneableTimezone::from(parse_timezone(&config.app.timezone)),
            format: config.app.datetime_format.clone(),
        };

        let filter = tracing_subscriber::EnvFilter::try_new(&self.filter)
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("laxum=debug"));

        let error_layer = tracing_error::ErrorLayer::default();

        // ── Daily file appender（类似 Laravel daily channel）─────────────────
        // 生成文件：{path}/{filename}.{YYYY-MM-DD}，每天午夜自动轮转
        let file_appender =
            RollingFileAppender::new(Rotation::DAILY, &daily_cfg.path, &daily_cfg.filename);
        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        // 持有 guard，防止后台写入线程提前退出导致日志丢失
        let _ = _DAILY_GUARD.set(guard);

        if self.json || daily_cfg.json {
            // 生产环境：stderr + 文件 均使用 JSON 格式
            let stderr_layer = tracing_subscriber::fmt::layer()
                .json()
                .with_timer(timer.clone());

            let file_layer = tracing_subscriber::fmt::layer()
                .json()
                .with_timer(timer)
                .with_writer(non_blocking)
                .with_ansi(false); // 文件不需要 ANSI 颜色码

            let subscriber = tracing_subscriber::registry()
                .with(filter)
                .with(error_layer)
                .with(stderr_layer)
                .with(file_layer);

            let _ = tracing::subscriber::set_global_default(subscriber);
        } else {
            // 开发环境：stderr 人类可读，文件也使用人类可读格式
            let stderr_layer = tracing_subscriber::fmt::layer().with_timer(timer.clone());

            let file_layer = tracing_subscriber::fmt::layer()
                .with_timer(timer)
                .with_writer(non_blocking)
                .with_ansi(false); // 文件不需要 ANSI 颜色码

            let subscriber = tracing_subscriber::registry()
                .with(filter)
                .with(error_layer)
                .with(stderr_layer)
                .with(file_layer);

            let _ = tracing::subscriber::set_global_default(subscriber);
        }

        // 将第三方库的 log::xxx! 统一桥接到 tracing subscriber
        let _ = tracing_log::LogTracer::init();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    // ── parse_timezone ────────────────────────────────────────────────────────

    #[test]
    fn test_parse_timezone() {
        match parse_timezone("local") {
            LogTimezone::Local => {},
            _ => panic!("Expected Local"),
        }
        match parse_timezone("  UTC  ") {
            LogTimezone::Utc => {},
            _ => panic!("Expected Utc"),
        }
        match parse_timezone("Asia/Shanghai") {
            LogTimezone::Tz(tz) => {
                assert_eq!(tz.name(), "Asia/Shanghai");
            },
            _ => panic!("Expected Tz(Asia/Shanghai)"),
        }
        match parse_timezone("+08:00") {
            LogTimezone::Fixed(offset) => {
                assert_eq!(offset.local_minus_utc(), 8 * 3600);
            },
            _ => panic!("Expected Fixed offset +08:00"),
        }
        match parse_timezone("-05:00") {
            LogTimezone::Fixed(offset) => {
                assert_eq!(offset.local_minus_utc(), -5 * 3600);
            },
            _ => panic!("Expected Fixed offset -05:00"),
        }
        match parse_timezone("+03") {
            LogTimezone::Fixed(offset) => {
                assert_eq!(offset.local_minus_utc(), 3 * 3600);
            },
            _ => panic!("Expected Fixed offset +03"),
        }
        match parse_timezone("invalid") {
            LogTimezone::Utc => {},
            _ => panic!("Expected default to Utc on invalid timezone"),
        }
    }

    // ── cleanup_old_logs ──────────────────────────────────────────────────────

    /// 创建唯一临时目录，避免并行测试冲突
    fn temp_log_dir(suffix: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();
        let dir = std::env::temp_dir().join(format!("laxum-log-test-{suffix}-{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    /// 在目录中创建一个日志文件，返回完整路径
    fn create_log_file(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
        let path = dir.join(name);
        fs::write(&path, b"log content").expect("write log file");
        path
    }

    #[test]
    fn cleanup_skips_when_keep_days_is_zero() {
        let dir = temp_log_dir("skip");
        // 创建一个 30 天前的文件
        create_log_file(&dir, "laxum.log.2020-01-01");

        cleanup_old_logs(dir.to_str().unwrap(), "laxum.log", 0);

        // days=0 时不删除任何文件
        assert!(dir.join("laxum.log.2020-01-01").exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn cleanup_removes_files_older_than_keep_days() {
        let dir = temp_log_dir("remove");
        // 创建一个明确超期的文件（2020 年，远超 14 天）
        let old_file = create_log_file(&dir, "laxum.log.2020-01-01");

        cleanup_old_logs(dir.to_str().unwrap(), "laxum.log", 14);

        assert!(!old_file.exists(), "old file should be deleted");
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn cleanup_keeps_recent_files() {
        let dir = temp_log_dir("keep");
        // 创建今天的文件（不应被删除）
        let today = Utc::now().format("%Y-%m-%d").to_string();
        let recent_file = create_log_file(&dir, &format!("laxum.log.{today}"));

        cleanup_old_logs(dir.to_str().unwrap(), "laxum.log", 14);

        assert!(recent_file.exists(), "recent file should be kept");
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn cleanup_ignores_files_with_wrong_prefix() {
        let dir = temp_log_dir("prefix");
        // 不匹配前缀的文件不应被删除
        let other_file = create_log_file(&dir, "other.log.2020-01-01");

        cleanup_old_logs(dir.to_str().unwrap(), "laxum.log", 14);

        assert!(
            other_file.exists(),
            "non-matching file should not be deleted"
        );
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn cleanup_ignores_files_with_invalid_date_suffix() {
        let dir = temp_log_dir("invalid-date");
        // 前缀匹配但日期格式不对，不应被删除
        let bad_file = create_log_file(&dir, "laxum.log.not-a-date");

        cleanup_old_logs(dir.to_str().unwrap(), "laxum.log", 14);

        assert!(
            bad_file.exists(),
            "file with invalid date should not be deleted"
        );
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn cleanup_silently_skips_nonexistent_directory() {
        // 目录不存在时不应 panic
        cleanup_old_logs("/tmp/laxum-nonexistent-dir-xyz", "laxum.log", 14);
    }

    #[test]
    fn cleanup_removes_only_expired_keeps_recent() {
        let dir = temp_log_dir("mixed");
        let today = Utc::now().format("%Y-%m-%d").to_string();

        let old_file = create_log_file(&dir, "laxum.log.2020-06-15");
        let recent_file = create_log_file(&dir, &format!("laxum.log.{today}"));

        cleanup_old_logs(dir.to_str().unwrap(), "laxum.log", 14);

        assert!(!old_file.exists(), "old file should be deleted");
        assert!(recent_file.exists(), "recent file should be kept");
        fs::remove_dir_all(dir).ok();
    }

    // ── spawn_log_cleanup_task ────────────────────────────────────────────────

    #[tokio::test]
    async fn spawn_cleanup_task_with_zero_days_does_not_spawn() {
        // days=0 直接返回，不 panic
        spawn_log_cleanup_task("storage/logs".to_string(), "laxum.log".to_string(), 0);
    }

    #[tokio::test]
    async fn spawn_cleanup_task_runs_initial_cleanup() {
        let dir = temp_log_dir("spawn");
        let old_file = create_log_file(&dir, "laxum.log.2020-01-01");

        spawn_log_cleanup_task(
            dir.to_str().unwrap().to_string(),
            "laxum.log".to_string(),
            14,
        );

        // 给后台任务一点时间执行初始清理
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        assert!(
            !old_file.exists(),
            "spawn task should delete old file on startup"
        );
        fs::remove_dir_all(dir).ok();
    }
}
