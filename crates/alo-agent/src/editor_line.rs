//! Text-only worker for a private editor session. No model output is ever
//! parsed as a tool call. The daemon must explicitly support local-only asks.
use super::{
    AtTheDaemonsSocket, THE_ROOT, TheDoor, the_door_of, the_one_door_we_can_reach,
    whoever_is_asking,
};
use alo_protocol::{Answered, FromAnAgent, ToAnAgent};
use std::{
    io::{self, BufRead, Read, Write},
    path::Path,
    process::ExitCode,
};

/// Handle a bounded line at a time. A closed pipe ends the session.
pub(super) fn serve() -> Result<ExitCode, String> {
    let root = Path::new(THE_ROOT);
    let at = match whoever_is_asking() {
        Some(uid) => the_door_of(root, uid),
        None => the_one_door_we_can_reach(root)?,
    };
    let mut input = io::stdin().lock();
    loop {
        let mut line = String::new();
        if input
            .by_ref()
            .take(8192)
            .read_line(&mut line)
            .map_err(|_| "Cannot read editor request")?
            == 0
        {
            return Ok(ExitCode::SUCCESS);
        }
        let frame = line.strip_suffix('\n').ok_or("Incomplete editor request")?;
        let (mode, text) = frame.split_once('\t').ok_or("Invalid editor request")?;
        let revised = generate(mode, text, |question| {
            let mut door =
                AtTheDaemonsSocket::opened(&at).map_err(|_| "Cannot reach the daemon")?;
            match door.asking(&FromAnAgent::Ask {
                answered: Answered::LocalWords,
                question,
            }) {
                Ok(ToAnAgent::Answered { text, .. }) => Ok(text),
                Ok(_) => Err("Local editor generation refused"),
                Err(_) => Err("No local answer"),
            }
        })?;
        writeln!(io::stdout().lock(), "{revised}").map_err(|_| "Editor disconnected")?;
    }
}

/// Retry malformed prose once. Never retry a refusal or a failed transport.
/// No edit has been submitted, and the rejected answer stays out of the prompt.
fn generate(
    mode: &str,
    text: &str,
    mut ask: impl FnMut(String) -> Result<String, &'static str>,
) -> Result<String, &'static str> {
    let question = prompt(mode, text).ok_or("Unsupported editor request")?;
    if mode == "shorter"
        && let Some(short) = alo_turn::draft_details::shorter_line(text)
    {
        return Ok(short);
    }
    let answer = ask(question)?;
    if let Some(line) = validated(mode, text, &answer) {
        return Ok(line.to_owned());
    }
    let instruction = match mode {
        "formal" => "Make this more professional. Keep the date and time.",
        "shorter" => "Use fewer words. Keep the date and time.",
        _ => "Draft a single short sentence.",
    };
    let second = ask(format!("{instruction} Return only one sentence.\n{text}"))?;
    validated(mode, text, &second)
        .map(str::to_owned)
        .ok_or("Revision needs review")
}

/// Keep each request independent of conversation history and the verb list.
fn prompt(mode: &str, text: &str) -> Option<String> {
    if text.trim().is_empty() || text.len() > 4000 || text.chars().any(char::is_control) {
        return None;
    }
    match mode {
        "draft" if text.to_ascii_lowercase().starts_with("draft ") => Some(format!(
            "Write a concise draft. Return one short sentence on one line. Do not invent dates, deadlines or names. {text}"
        )),
        "formal" => Some(format!(
            "Rewrite formally. Keep all details. Output one sentence only.\n{text:?}"
        )),
        "shorter" => Some(format!(
            "Shorten this text. Keep the weekday and time. One sentence only.\n{text}"
        )),
        _ => None,
    }
}

/// The editor must still verify the actual document after publication.
fn validated<'a>(mode: &str, before: &str, answer: &'a str) -> Option<&'a str> {
    let line = answer.trim();
    let line = line
        .strip_prefix('"')
        .and_then(|l| l.strip_suffix('"'))
        .unwrap_or(line);
    (!line.trim().is_empty()
        && line.len() <= 4000
        && !line.chars().any(char::is_control)
        && line != before
        && (mode != "shorter" || line.chars().count() < before.chars().count())
        && alo_turn::draft_details::preserves_schedule(before, line))
    .then_some(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_revision_boundaries_and_retry_instructions() {
        assert!(prompt("formal", &"x".repeat(4000)).is_some());
        assert_eq!(validated("shorter", "Meet now.", "Meet Bob."), None);
        for (mode, first, retry) in [
            (
                "formal",
                "Rewrite formally.",
                "Make this more professional.",
            ),
            ("shorter", "Shorten this text.", "Use fewer words."),
        ] {
            let input = "Please meet Friday.";
            let mut seen = Vec::new();
            let result = generate(mode, input, |question| {
                seen.push(question);
                Ok(if seen.len() == 1 {
                    input
                } else {
                    "Meet Friday."
                }
                .into())
            });
            assert_eq!(result.as_deref(), Ok("Meet Friday."));
            assert!(
                matches!(seen.as_slice(), [a, b] if a.starts_with(first) && b.starts_with(retry))
            );
        }
    }

    #[test]
    fn editor_turns_have_no_command_or_multiline_fallback() {
        assert!(prompt("run", "draft this").is_none());
        assert!(prompt("draft", "open email").is_none());
        assert!(prompt("formal", "hello\nshorter\tother").is_none());
        assert!(prompt("formal", &"a".repeat(4001)).is_none());
        assert_eq!(validated("formal", "Friday", "Thursday"), None);
        assert_eq!(validated("shorter", "Friday", "Please meet Friday"), None);
        assert_eq!(
            validated("draft", "Draft a note for Friday", "\"Join Friday.\""),
            Some("Join Friday.")
        );
        assert_eq!(validated("formal", "Hello", "A\nB"), None);
    }

    #[test]
    fn shorter_preserves_schedule_without_an_inference_round_trip() {
        let text = "We will hold a team meeting on Friday at 10 AM.";
        assert_eq!(
            generate("shorter", text, |_| Err("unnecessary inference")).as_deref(),
            Ok("We'll hold a team meeting on Friday at 10 AM.")
        );
        assert_eq!(
            generate("shorter", "Please meet on Tuesday.", |_| Ok(
                "Meet Tuesday.".to_owned()
            ))
            .as_deref(),
            Ok("Meet Tuesday.")
        );
        assert!(generate("shorter", "Meet Monday.", |_| Ok("Tuesday.".into())).is_err());
    }
    #[test]
    fn only_invalid_prose_gets_one_retry() {
        let request = "Draft an invitation for Friday at 10 AM.";
        let mut calls = 0;
        let result = generate("draft", request, |question| {
            calls += 1;
            assert!(question.contains(request));
            assert!(!question.contains("Monday"));
            Ok(if calls == 1 {
                "Monday"
            } else {
                "Join us Friday at 10 AM."
            }
            .into())
        });
        assert_eq!(calls, 2);
        assert_eq!(result.as_deref(), Ok("Join us Friday at 10 AM."));
        calls = 0;
        assert!(
            generate("draft", request, |_| {
                calls += 1;
                Ok("Monday".into())
            })
            .is_err()
        );
        assert_eq!(calls, 2);
        calls = 0;
        assert!(
            generate("draft", request, |_| {
                calls += 1;
                Err("Denied")
            })
            .is_err()
        );
        assert_eq!(calls, 1);
    }
}
