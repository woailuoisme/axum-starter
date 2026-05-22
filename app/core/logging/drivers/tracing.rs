use crate::core::logging::contracts::LoggingBootstrapper;
use chrono::{FixedOffset, Local, Utc};
use chrono_tz::Tz;
use std::fmt;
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

struct ConfiguredTimer {
    timezone: LogTimezone,
    format: String,
}

impl FormatTime for ConfiguredTimer {
    fn format_time(&self, w: &mut tracing_subscriber::fmt::format::Writer<'_>) -> fmt::Result {
        let now = Utc::now();
        match &self.timezone {
            LogTimezone::Local => {
                let local_time = now.with_timezone(&Local);
                write!(w, "{}", local_time.format(&self.format))
            },
            LogTimezone::Utc => {
                write!(w, "{}", now.format(&self.format))
            },
            LogTimezone::Fixed(offset) => {
                let offset_time = now.with_timezone(offset);
                write!(w, "{}", offset_time.format(&self.format))
            },
            LogTimezone::Tz(tz) => {
                let tz_time = now.with_timezone(tz);
                write!(w, "{}", tz_time.format(&self.format))
            },
        }
    }
}

impl LoggingBootstrapper for TracingLogging {
    fn init(&self) {
        let config = crate::configs::config();
        let timer = ConfiguredTimer {
            timezone: parse_timezone(&config.app.timezone),
            format: config.app.datetime_format.clone(),
        };

        let filter = tracing_subscriber::EnvFilter::try_new(&self.filter)
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("laxum=debug"));

        let error_layer = tracing_error::ErrorLayer::default();

        if self.json {
            let subscriber = tracing_subscriber::registry()
                .with(filter)
                .with(error_layer)
                .with(tracing_subscriber::fmt::layer().json().with_timer(timer));
            let _ = tracing::subscriber::set_global_default(subscriber);
        } else {
            let subscriber = tracing_subscriber::registry()
                .with(filter)
                .with(error_layer)
                .with(tracing_subscriber::fmt::layer().with_timer(timer));
            let _ = tracing::subscriber::set_global_default(subscriber);
        }

        // Redirect standard log crate output to tracing subscriber
        let _ = tracing_log::LogTracer::init();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_timezone() {
        // Test local/utc
        match parse_timezone("local") {
            LogTimezone::Local => {},
            _ => panic!("Expected Local"),
        }
        match parse_timezone("  UTC  ") {
            LogTimezone::Utc => {},
            _ => panic!("Expected Utc"),
        }

        // Test named timezone (chrono_tz)
        match parse_timezone("Asia/Shanghai") {
            LogTimezone::Tz(tz) => {
                assert_eq!(tz.name(), "Asia/Shanghai");
            },
            _ => panic!("Expected Tz(Asia/Shanghai)"),
        }

        // Test fixed offsets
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
}
