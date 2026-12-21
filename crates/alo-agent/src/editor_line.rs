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
        let question = prompt(mode, text).ok_or("Unsupported editor request")?;
        let mut door = AtTheDaemonsSocket::opened(&at).map_err(|_| "Cannot reach the daemon")?;
        let reply = door
            .asking(&FromAnAgent::Ask {
                answered: Answered::LocalWords,
                question,
            })
            .map_err(|_| "No local answer")?;
        let ToAnAgent::Answered { text: answer, .. } = reply else {
            return Err("Local editor generation refused".into());
        };
        let revised = validated(mode, text, &answer).ok_or("Revision needs review")?;
        writeln!(io::stdout().lock(), "{revised}").map_err(|_| "Editor disconnected")?;
    }
}

/// Keep each request independent of conversation history and the verb list.
fn prompt(mode: &str, text: &str) -> Option<String> {
    if text.trim().is_empty() || text.len() > 4000 || text.chars().any(char::is_control) {
        return None;
    }
    match mode {
        "draft" if text.to_ascii_lowercase().starts_with("draft ") => Some(text.to_owned()),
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
}
