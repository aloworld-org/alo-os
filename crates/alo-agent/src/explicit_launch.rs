//! Bind a standalone “Open App” to one installed application. The shell's
//! inventory identifies a target. Only the daemon can authorize the launch.
use alo_capability::Given;
use alo_instructing::{AStep, WhatItMayReach};
use alo_protocol::{Argument, Done, FromAnAgent};

/// An exact, single-word app name or final component of its desktop ID.
pub(crate) fn target<'a>(request: &str, reach: &'a WhatItMayReach) -> Result<Option<&'a str>, ()> {
    let request = request.trim();
    let Some((verb, name)) = request.strip_suffix('.').unwrap_or(request).split_once(' ') else {
        return Ok(None);
    };
    if !verb.eq_ignore_ascii_case("open")
        || name.is_empty()
        || !name.chars().all(char::is_alphanumeric)
    {
        return Ok(None);
    }
    let Some(installed) = reach.applications() else {
        return Ok(None);
    };
    let mut matches = installed.applications().iter().filter(|(id, label)| {
        label.eq_ignore_ascii_case(name)
            || id
                .rsplit('.')
                .next()
                .is_some_and(|part| part.eq_ignore_ascii_case(name))
    });
    let first = matches.next();
    if matches.next().is_some() {
        return Err(());
    }
    Ok(first.map(|(id, _)| id.as_str()))
}

/// Canonical form for comparing both model output and resumed history.
pub(crate) fn proposal(id: &str) -> FromAnAgent {
    FromAnAgent::Propose {
        verb: "open_application".into(),
        given: vec![Argument::of("application", Given::text(id))],
    }
}

/// A launch receipt confirms the request was sent, not window readiness.
pub(crate) fn confirmed(id: &str, history: &[AStep]) -> bool {
    matches!(history, [step] if proposal(id).written().is_ok_and(|line| step.matches_request(&line))
        && crate::window_controls::executed(step) == Some(Done::of_an_application_act("open", id)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alo_instructing::TheApplicationsInstalled;

    #[test]
    fn only_a_unique_installed_name_is_a_launch() {
        let reach = WhatItMayReach::nothing().with_these_applications(Some(
            TheApplicationsInstalled::of([
                ("org.example.Reader", Some("Books")),
                ("org.other.Books", Some("Library")),
                ("org.example.Editor", Some("Notepad")),
                ("org.example.More", Some("Editor Plus")),
            ]),
        ));
        assert_eq!(target("Open Books.", &reach), Err(()));
        assert_eq!(
            target("open NOTEPAD", &reach),
            Ok(Some("org.example.Editor"))
        );
        assert_eq!(
            target("Open Reader.", &reach),
            Ok(Some("org.example.Reader"))
        );
        for text in [
            "Close Reader",
            "Open Editor Plus",
            "Open notes.txt",
            "Open Reader and print",
            "Open Missing",
            "Open .",
        ] {
            assert_eq!(target(text, &reach), Ok(None), "{text}");
        }
        assert_eq!(target("Open Reader", &WhatItMayReach::not_said()), Ok(None));
    }
}
