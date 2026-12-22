//! Single explicit native file request. The model must preserve the exact
//! path. Opening and verification remain on the authorized daemon side.
use alo_capability::Given;
use alo_protocol::{Argument, FromAnAgent};

/// Only accept an unambiguous single absolute path.
pub(crate) fn target(request: &str) -> Option<&str> {
    let mut parts = request.split_ascii_whitespace();
    let (open, path, inside, app) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    (open.eq_ignore_ascii_case("open")
        && inside.eq_ignore_ascii_case("in")
        && app.trim_end_matches('.').eq_ignore_ascii_case("geany")
        && parts.next().is_none()
        && path.starts_with('/')
        && path.len() <= 1024
        && path.split('/').skip(1).all(|part| {
            !matches!(part, "" | "." | "..")
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
        }))
    .then_some(path)
}

/// Ask for structured data only, with no tool-selection authority.
pub(crate) fn question(request: &str) -> String {
    format!(
        "Translate the request into a JSON array with three strings. Return only the array. Example: Open /home/user/example.txt in Geany -> [\"open_file_in_application\",\"geany\",\"/home/user/example.txt\"].\nRequest: {request}"
    )
}

/// Refuse a changed path, editor, action or second operation.
pub(crate) fn proposal(path: &str, text: &str) -> Option<FromAnAgent> {
    let raw = text.trim();
    let json = raw
        .strip_prefix("```json")
        .and_then(|v| v.strip_suffix("```"))
        .unwrap_or(raw);
    let [verb, app, file] = serde_json::from_str::<[String; 3]>(json).ok()?;
    if verb != "open_file_in_application" || app != "geany" || file != path {
        return None;
    }
    Some(FromAnAgent::Propose {
        verb,
        given: vec![
            Argument::of("application", Given::text(app)),
            Argument::of("path", Given::text(file)),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_requested_file_can_be_proposed() {
        assert_eq!(target("Open /work/a.txt in Geany."), Some("/work/a.txt"));
        let limit = format!("/{}", "x".repeat(1023));
        assert_eq!(
            target(&format!("Open {limit} in Geany")),
            Some(limit.as_str())
        );
        assert!(target(&format!("Open {limit}x in Geany")).is_none());
        for other in [
            "Open /work/a.txt in Other",
            "Open /work/a.txt on Geany",
            "Open /work/a.txt in Geany extra",
            "Open /work/a? in Geany",
            "Open a.txt in Geany",
            "Open /work/../a in Geany",
            "Open /a in Geany and save",
            "Delete /work/a in Geany",
        ] {
            assert_eq!(target(other), None);
        }
        let answer = r#"["open_file_in_application","geany","/work/a.txt"]"#;
        assert!(proposal("/work/a.txt", answer).is_some());
        assert!(proposal("/work/a.txt", &format!("```json\n{answer}\n```")).is_some());
        assert!(proposal("/work/a.txt", &format!("{answer} {answer}")).is_none());
        assert!(proposal("/private/a.txt", answer).is_none());
        assert!(proposal("/work/a.txt", &answer.replace("geany", "other")).is_none());
        assert!(
            proposal(
                "/work/a.txt",
                &answer.replace("open_file_in_application", "run")
            )
            .is_none()
        );
    }
}
