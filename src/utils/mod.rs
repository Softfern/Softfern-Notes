//! Small pure helpers shared across the UI and services.

use chrono::{Local, TimeZone};

/// Formats a millisecond timestamp for the notes list.
pub fn format_modified(timestamp_ms: i64) -> String {
    let date = Local.timestamp_millis_opt(timestamp_ms).single();
    match date {
        Some(date) => {
            let today = Local::now().date_naive();
            if date.date_naive() == today {
                date.format("%H:%M").to_string()
            } else if today.signed_duration_since(date.date_naive()).num_days() == 1 {
                "Yesterday".to_owned()
            } else {
                date.format("%d %b %Y").to_string()
            }
        }
        None => "Unknown".to_owned(),
    }
}

pub fn days_since(timestamp_ms: i64) -> i64 {
    let now = chrono::Utc::now().timestamp_millis();
    now.saturating_sub(timestamp_ms) / 86_400_000
}

pub fn format_full(timestamp_ms: i64) -> String {
    Local
        .timestamp_millis_opt(timestamp_ms)
        .single()
        .map(|date| date.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| "Unknown".to_owned())
}

pub fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut result: String = text.chars().take(max_chars).collect();
    result.push('…');
    result
}

/// Escapes a file name for safe export.
pub fn safe_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "note".to_owned()
    } else {
        trimmed.chars().take(80).collect()
    }
}

/// Replaces all occurrences of `from` with `to` and reports the count.
pub fn replace_all(text: &str, from: &str, to: &str) -> (String, usize) {
    if from.is_empty() {
        return (text.to_owned(), 0);
    }
    (text.replace(from, to), text.matches(from).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_filename_escapes_illegal_characters() {
        assert_eq!(safe_filename("a/b:c?.md"), "a_b_c_.md");
        assert_eq!(safe_filename("  ...  "), "note");
    }

    #[test]
    fn replace_counts_matches() {
        let (text, count) = replace_all("one two one", "one", "1");
        assert_eq!(text, "1 two 1");
        assert_eq!(count, 2);
        assert_eq!(replace_all("abc", "", "x").1, 0);
    }

    #[test]
    fn truncate_unicode() {
        assert_eq!(truncate("héllo wörld", 5), "héllo…");
    }
}
