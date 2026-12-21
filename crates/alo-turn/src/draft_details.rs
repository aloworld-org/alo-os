//! Conservative checks before proposing or replacing draft text.
//! These compare explicit English weekdays and numeric AM/PM times only.
//! They cannot verify meaning or replace a person's review of the document.

/// Reject missing or contradictory details when the original specifies them.
/// A change of wording is not permission to move a meeting.
#[must_use]
pub fn preserves_schedule(original: &str, candidate: &str) -> bool {
    let (days, times) = schedule(original);
    let (new_days, new_times) = schedule(candidate);
    (days.is_empty() || days == new_days) && (times.is_empty() || times == new_times)
}

/// Keep the order and multiplicity so two appointments cannot trade times.
/// Treat punctuation around words as a boundary and 10 AM as 10:00am.
fn schedule(text: &str) -> (Vec<String>, Vec<String>) {
    let lower = text.to_ascii_lowercase();
    let mut parts = lower
        .split(|c: char| !c.is_alphanumeric() && c != ':')
        .map(|w| w.trim_matches(':'))
        .filter(|w| !w.is_empty())
        .peekable();
    let mut days = Vec::new();
    let mut times = Vec::new();
    while let Some(word) = parts.next() {
        if matches!(
            word,
            "monday" | "tuesday" | "wednesday" | "thursday" | "friday" | "saturday" | "sunday"
        ) {
            days.push(word.to_owned());
        }
        let (digits, suffix) = if let Some(time) = word.strip_suffix("am") {
            (time, "am")
        } else if let Some(time) = word.strip_suffix("pm") {
            (time, "pm")
        } else if let Some(&next @ ("am" | "pm")) = parts.peek() {
            (word, next)
        } else {
            continue;
        };
        let (h, m) = digits.split_once(':').unwrap_or((digits, "00"));
        if let (Ok(hour @ 1..=12), Ok(minute @ 0..=59)) = (h.parse::<u8>(), m.parse::<u8>()) {
            times.push(format!("{hour}:{minute:02}{suffix}"));
        }
    }
    (days, times)
}

/// A conservative first pass for shortening English prose. Only contract
/// unambiguous sentence-initial pronouns and future auxiliaries. Leave quoted
/// text, names and the entire remaining sentence alone.
#[must_use]
pub fn shorter_line(text: &str) -> Option<String> {
    if text.len() > 4000 || text.chars().any(char::is_control) {
        return None;
    }
    for (prefix, replacement) in [
        ("We will ", "We'll "),
        ("They will ", "They'll "),
        ("I will ", "I'll "),
        ("You will ", "You'll "),
        ("We are ", "We're "),
        ("They are ", "They're "),
        ("You are ", "You're "),
        ("I am ", "I'm "),
    ] {
        if let Some(rest) = text.strip_prefix(prefix)
            && rest.starts_with(char::is_alphabetic)
        {
            let line = format!("{replacement}{rest}");
            return preserves_schedule(text, &line).then_some(line);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::preserves_schedule;

    #[test]
    fn changing_the_meeting_is_not_a_revision() {
        let request = "Draft an invitation for Friday at 10 AM.";
        assert!(preserves_schedule(
            request,
            "Join Friday’s meeting at 10:00am!"
        ));
        for reply in [
            "The team had a 10-point lead.",
            "Join us at 10 AM",
            "Friday at 10 PM",
            "Friday at 10:30 AM",
            "Friday at 11am",
            "Friday",
            "Thursday at 10 AM",
            "Friday at 10 AM or 11 AM",
        ] {
            assert!(!preserves_schedule(request, reply), "{reply}");
        }
        assert!(!preserves_schedule("Friday", "Fridayish"));
        assert!(!preserves_schedule("10am", "I am ready"));
        assert!(preserves_schedule("I am ready", "Ready"));
    }
}
