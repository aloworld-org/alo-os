//! A single, fully specified installation. Keep ambiguous and composite
//! requests in the general planner. Only the daemon can authorize the change.

use alo_capability::Given;
use alo_protocol::{Argument, FromAnAgent};

/// Parse just "Install <application ID> from Flathub".
pub(crate) fn target(request: &str) -> Option<&str> {
    let mut words = request.split_whitespace();
    if !words.next()?.eq_ignore_ascii_case("install") {
        return None;
    }
    let id = words.next()?;
    if id.len() > 255
        || id.split('.').count() < 3
        || !id.split('.').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        })
        || !words.next()?.eq_ignore_ascii_case("from")
        || !matches!(
            words.next()?.to_ascii_lowercase().as_str(),
            "flathub" | "flathub."
        )
        || words.next().is_some()
    {
        return None;
    }
    Some(id)
}

/// Keep the model's task small. No catalogue or unrelated verbs are needed.
pub(crate) fn question(request: &str) -> String {
    format!(
        "Translate the request below into one JSON array of three strings: the action (install_application), the exact case-sensitive application ID, and the lowercase source. Return only the array. Example: Install org.example.Editor from Flathub -> [\"install_application\",\"org.example.Editor\",\"flathub\"].\nRequest: {request}"
    )
}

/// Fail closed on a different verb, application, source or extra operation.
pub(crate) fn proposal(id: &str, response: &str) -> Option<FromAnAgent> {
    let text = response.trim();
    let json = text
        .strip_prefix("```json")
        .and_then(|v| v.strip_suffix("```"))
        .unwrap_or(text);
    let [verb, app, source] = serde_json::from_str::<[String; 3]>(json).ok()?;
    if verb != "install_application" || app != id || source != "flathub" {
        return None;
    }
    Some(FromAnAgent::Propose {
        verb,
        given: vec![
            Argument::of("application", Given::text(app)),
            Argument::of("source", Given::text(source)),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_single_exact_install_can_use_the_short_plan() {
        assert_eq!(
            target("Install org.example.Editor from Flathub."),
            Some("org.example.Editor")
        );
        for other in [
            "Install Editor from Flathub",
            "Install org.example.Editor from Flathub and run it",
            "Install org.example.Editor from elsewhere",
            "Install org..Editor from flathub",
            "Don't install org.example.Editor from Flathub",
            "Install org.example.Editor; from Flathub",
        ] {
            assert!(target(other).is_none());
        }
    }

    #[test]
    fn application_identifiers_are_bounded_in_bytes() {
        let longest = format!("org.example.{}", "a".repeat(255 - "org.example.".len()));
        assert_eq!(
            target(&format!("Install {longest} from Flathub")),
            Some(longest.as_str())
        );
        assert_eq!(target(&format!("Install {longest}b from Flathub")), None);
    }

    #[test]
    fn the_model_cannot_change_the_target_or_add_an_action() {
        let id = "org.example.Editor";
        let valid = r#"["install_application","org.example.Editor","flathub"]"#;
        assert!(proposal(id, valid).is_some());
        assert!(proposal(id, &format!("```json\n{valid}\n```")).is_some());
        for other in [
            valid.replace("Editor", "editor"),
            valid.replace("flathub", "other"),
            valid.replace("install", "open"),
            format!("{valid}{valid}"),
            valid.replace(']', ",\"run\"]"),
        ] {
            assert!(proposal(id, &other).is_none());
        }
    }
}
