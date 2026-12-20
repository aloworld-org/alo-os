//! A window offered with a request is a target, never a grant.
//! Only the daemon can perform a read or a press. Bind each proposed
//! activation to the latest observation and refresh after execution.
use alo_capability::Given;
use alo_instructing::{
    AStep, TheWindowOffered,
    working_in_an_application::{ACTIVATE_CONTROL, READ_WINDOW},
};
use alo_protocol::{Argument, Done, FromAnAgent, ToAnAgent};

/// Require exactly one textual value for a control argument.
fn argument<'a>(args: &'a [Argument], key: &str) -> Option<&'a str> {
    let mut matching = args.iter().filter(|a| a.named() == key);
    let Given::Text(text) = matching.next()?.given() else {
        return None;
    };
    matching.next().is_none().then_some(text)
}

/// Bind a press to a single enabled control from the latest complete read.
pub(crate) fn check(
    window: &TheWindowOffered,
    next: &FromAnAgent,
    steps: &[AStep],
) -> Result<(), &'static str> {
    let FromAnAgent::Propose { verb, given } = next else {
        return Ok(());
    };
    if verb != ACTIVATE_CONTROL {
        return Ok(());
    }
    let app = window.application();
    if app.is_empty() || window.title().is_empty() || argument(given, "application") != Some(app) {
        return Err(
            "No press sent. The offered window and application must be identified exactly.",
        );
    }
    let Some(ToAnAgent::Did(Done::WindowsShowed {
        application,
        windows,
        not_all_read: false,
        ..
    })) = steps
        .last()
        .and_then(|step| ToAnAgent::read(step.what_came_back()).ok())
    else {
        return Err(
            "No press sent. First read the offered application with accessible.read_window. If refused, stop and explain.",
        );
    };
    // activate_control names an application, not a surface. Do not rely on
    // focus or pick between two controls with identical names.
    let mut matches = windows
        .iter()
        .flat_map(|w| w.things.iter().map(move |t| (w, t)))
        .filter(|(_, t)| {
            Some(t.is.as_str()) == argument(given, "kind")
                && Some(t.name.as_str()) == argument(given, "name")
        });
    if application == app
        && let Some((w, t)) = matches.next()
        && w.title == window.title()
        && !t.name.is_empty()
        && !t.greyed_out
        && !t.cut_short
        && t.cannot_be_read.is_none()
        && matches.next().is_none()
    {
        Ok(())
    } else {
        Err(
            "No press sent. The enabled control was not uniquely identified in the offered window. Stop and explain.",
        )
    }
}

/// Recover the typed result from either kind of recorded execution.
pub(crate) fn executed(step: &AStep) -> Option<Done> {
    let line = step.what_came_back();
    Some(match ToAnAgent::read(line) {
        Ok(ToAnAgent::DoneWithoutAsking { did, .. }) => did,
        // The approved step uses the separate 'done' envelope, so it
        // never counts as an automatic action in history.
        Err(_) => {
            let value: serde_json::Value = serde_json::from_str(line).ok()?;
            serde_json::from_value(
                value
                    .get("tells")?
                    .get(crate::shown_after_an_answer::DONE)?
                    .get("did")?
                    .clone(),
            )
            .ok()?
        }
        _ => return None,
    })
}

/// Ask the daemon for new evidence only after a confirmed press.
pub(crate) fn refresh(window: &TheWindowOffered, step: &AStep) -> Option<FromAnAgent> {
    let did = executed(step)?;
    let Done::Pressed {
        application,
        unanswered: false,
        ..
    } = did
    else {
        return None;
    };
    if application.is_empty() || application != window.application() {
        return None;
    }
    Some(FromAnAgent::Read {
        verb: READ_WINDOW.into(),
        given: vec![Argument::of("application", Given::text(application))],
    })
}

/// A refresh must not pass a different application's contents to the model.
pub(crate) fn for_target(window: &TheWindowOffered, reply: &ToAnAgent) -> bool {
    matches!(reply, ToAnAgent::Did(Done::WindowsShowed { application, windows, .. })
        if application == window.application() && windows.iter().any(|w| w.title == window.title()))
}
