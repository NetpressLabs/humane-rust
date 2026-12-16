use std::time::{Duration, SystemTime};

pub struct TimeOptions {
    pub include_seconds: bool,
    pub approximate: bool,
    pub when_nil: String,
}

impl Default for TimeOptions {
    fn default() -> Self {
        TimeOptions {
            include_seconds: false,
            approximate: true,
            when_nil: String::new(),
        }
    }
}

pub fn distance_in_time(
    at: Option<SystemTime>,
    relative_to: SystemTime,
    opts: &TimeOptions,
) -> String {
    let Some(at) = at else {
        return opts.when_nil.clone();
    };

    let (d, future) = match relative_to.duration_since(at) {
        Ok(d) => (d, false),
        Err(e) => (e.duration(), true),
    };

    if !opts.include_seconds && d < Duration::from_secs(30) {
        return if future {
            "in less than a minute".into()
        } else {
            "less than a minute ago".into()
        };
    }

    if opts.include_seconds && d < Duration::from_secs(60) {
        return wrap(&pluralize(d.as_secs(), "second"), future);
    }

    let distance_in_minutes = (d.as_secs_f64() / 60.0 + 0.5) as u64;

    let (text, approximable) = match distance_in_minutes {
        1 => ("1 minute".to_string(), false),
        0..=44 => (pluralize(distance_in_minutes, "minute"), false),
        45..=89 => ("1 hour".to_string(), true),
        90..=1439 => (
            pluralize((distance_in_minutes as f64 / 60.0 + 0.5) as u64, "hour"),
            true,
        ),
        1440..=2519 => ("1 day".to_string(), false),
        _ => (
            pluralize((distance_in_minutes as f64 / 1440.0 + 0.5) as u64, "day"),
            false,
        ),
    };

    let text = if opts.approximate && approximable {
        format!("about {text}")
    } else {
        text
    };

    wrap(&text, future)
}

pub fn time_ago(at: SystemTime, opts: &TimeOptions) -> String {
    distance_in_time(Some(at), SystemTime::now(), opts)
}

fn wrap(text: &str, future: bool) -> String {
    if future {
        format!("in {text}")
    } else {
        format!("{text} ago")
    }
}

fn pluralize(n: u64, unit: &str) -> String {
    if n == 1 {
        format!("1 {unit}")
    } else {
        format!("{n} {unit}s")
    }
}
