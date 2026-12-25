//! Sums, units and percentages typed into the launcher, worked out by
//! `fend-core`. It has no network access, and no exchange rates are given to it.

use std::time::{Duration, Instant};

/// A sum that isn't done by then is given up.
const LIMIT: Duration = Duration::from_millis(50);
/// Longer text is no sum.
const MAX_CHARS: usize = 100;
/// fend reads by recursion, and a stack overflow would end the app: it gets a
/// large stack of its own and only shallow input.
const STACK: usize = 16 * 1024 * 1024;
const MAX_BRACKETS: usize = 16;

struct Deadline(Instant);

impl fend_core::Interrupt for Deadline {
    fn should_interrupt(&self) -> bool {
        Instant::now() >= self.0
    }
}

/// The answer to `text` when it is something to work out; `None` for words and
/// bare numbers.
pub fn eval(text: &str) -> Option<String> {
    let text = text.trim().replace('×', "*").replace('÷', "/");
    if text.chars().count() > MAX_CHARS
        || text.matches('(').count() > MAX_BRACKETS
        || !looks_like_a_sum(&text)
    {
        return None;
    }
    std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || work_out(&text))
        .ok()?
        .join()
        .ok()?
}

fn work_out(text: &str) -> Option<String> {
    let mut context = fend_core::Context::new();
    let deadline = Deadline(Instant::now() + LIMIT);
    let result = fend_core::evaluate_with_interrupt(text, &mut context, &deadline).ok()?;
    let answer = result.get_main_result().trim_start_matches("approx. ");
    (!answer.is_empty() && answer != text).then(|| answer.to_string())
}

/// Names like "min" or "m" are units to fend, so only text with a number and an
/// operation is given to it.
fn looks_like_a_sum(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_digit())
        && !is_date(text)
        && (text.contains(['+', '-', '*', '/', '^', '%', '!', '('])
            || [" to ", " in ", " of ", " mod "]
                .iter()
                .any(|w| text.contains(w)))
}

/// "2024-12-12", "12/12/2024": a file is looked for, not a sum.
fn is_date(text: &str) -> bool {
    ['-', '/', '.'].iter().any(|sep| {
        let parts: Vec<&str> = text.split(*sep).collect();
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            && (parts[0].len() == 4 || parts[2].len() == 4 || parts[2].len() == 2)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_units_and_percentages_are_answered() {
        assert_eq!(eval("12*7+3").as_deref(), Some("87"));
        assert_eq!(eval("6×7").as_deref(), Some("42"));
        assert_eq!(eval("15% of 200").as_deref(), Some("30"));
        assert_eq!(eval("2 km to m").as_deref(), Some("2000 m"));
    }

    #[test]
    fn words_dates_bare_numbers_and_currencies_are_not() {
        for no in [
            "42",
            "min",
            "windows 11",
            "7-zip",
            "2024-12-12",
            "1/0",
            "5 USD to EUR",
        ] {
            assert_eq!(eval(no), None, "{no}");
        }
    }

    #[test]
    fn huge_or_deeply_nested_input_stops() {
        let start = Instant::now();
        assert_eq!(eval("10^10^10^10"), None);
        assert_eq!(eval("100000000!"), None);
        eval(&format!("{}1+1{}", "(".repeat(16), ")".repeat(16)));
        eval(&format!("{}1", "-".repeat(99)));
        eval(&format!("{}1", "1^".repeat(49)));
        eval(&format!("1{}", "!".repeat(99)));
        eval(&format!("1+{}1", "sqrt ".repeat(19)));
        assert_eq!(eval(&"1+".repeat(500)), None);
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
