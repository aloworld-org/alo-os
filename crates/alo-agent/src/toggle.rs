//! Discover a switch or checkbox by its exact label in the offered window.
//! Only the daemon can press it. A press never proves the new state.
use alo_capability::{Given, Verbs};
use alo_instructing::{
    AStep, TheWindowOffered,
    working_in_an_application::{ACTIVATE_CONTROL, READ_WINDOW},
};
use alo_protocol::{Argument, Done, FromAnAgent, ToAnAgent};

/// A goal, without any cached control identity or authority.
pub(crate) struct Toggle<'a> {
    /// The person supplied this window.
    window: &'a TheWindowOffered,
    /// Compare the whole label, never a partial match.
    label: &'a str,
    /// Desired state, making repeated requests idempotent.
    wanted: bool,
}

impl<'a> Toggle<'a> {
    /// Only an explicit goal triggers this plan.
    pub(crate) fn requested(
        window: &'a TheWindowOffered,
        request: &'a str,
        verbs: &Verbs,
    ) -> Option<Self> {
        verbs.of(READ_WINDOW)?;
        verbs.of(ACTIVATE_CONTROL)?;
        let text = request.trim();
        let lower = text.to_ascii_lowercase();
        let (prefix, wanted) = [
            ("turn on ", true),
            ("turn off ", false),
            ("please turn on ", true),
            ("please turn off ", false),
        ]
        .into_iter()
        .find(|(prefix, _)| lower.starts_with(prefix))?;
        let label = text.get(prefix.len()..)?.trim().trim_end_matches('.');
        (!label.is_empty() && !window.title().is_empty() && !window.application().is_empty())
            .then_some(Self {
                window,
                label,
                wanted,
            })
    }

    /// Require one readable, enabled control across the application's windows.
    fn state(&self, step: &AStep) -> Option<(String, String, bool)> {
        let ToAnAgent::Did(Done::WindowsShowed {
            application,
            windows,
            not_all_read: false,
            ..
        }) = ToAnAgent::read(step.what_came_back()).ok()?
        else {
            return None;
        };
        if application != self.window.application() {
            return None;
        }
        let mut found = windows
            .iter()
            .flat_map(|w| w.things.iter().map(move |t| (w, t)))
            .filter(|(_, t)| {
                matches!(t.is.as_str(), "switch" | "check_box")
                    && t.name.eq_ignore_ascii_case(self.label)
            });
        let (w, t) = found.next()?;
        if found.next().is_some()
            || w.title != self.window.title()
            || t.greyed_out
            || t.cut_short
            || t.cannot_be_read.is_some()
        {
            return None;
        }
        Some((t.is.clone(), t.name.clone(), t.on?))
    }

    /// Either issue one request or stop. Refresh after a press is shared
    /// with the normal control path, including approval resumption.
    pub(crate) fn next(&self, steps: &[AStep]) -> Result<Option<FromAnAgent>, &'static str> {
        let app = || Argument::of("application", Given::text(self.window.application()));
        let uncertain =
            "I couldn't verify the requested switch state. Check the application before retrying.";
        match steps {
            [] => Ok(Some(FromAnAgent::Read {
                verb: READ_WINDOW.into(),
                given: vec![app()],
            })),
            [initial] => {
                let (kind, name, on) = self
                    .state(initial)
                    .ok_or("I couldn't identify one readable switch or checkbox with that name.")?;
                if on == self.wanted {
                    return Ok(None);
                }
                Ok(Some(FromAnAgent::Propose {
                    verb: ACTIVATE_CONTROL.into(),
                    given: vec![
                        app(),
                        Argument::of("kind", Given::text(kind)),
                        Argument::of("name", Given::text(name)),
                    ],
                }))
            }
            [initial, pressed, after] => {
                let Some(Done::Pressed {
                    application,
                    kind,
                    name,
                    unanswered: false,
                }) = crate::window_controls::executed(pressed)
                else {
                    return Err(uncertain);
                };
                if application == self.window.application()
                    && self.state(initial) == Some((kind.clone(), name.clone(), !self.wanted))
                    && self.state(after) == Some((kind, name, self.wanted))
                {
                    Ok(None)
                } else {
                    Err(uncertain)
                }
            }
            _ => Err(uncertain),
        }
    }

    /// Only claim the observed state, including when no press was needed.
    pub(crate) fn confirmed(&self) -> String {
        let state = if self.wanted { "on" } else { "off" };
        format!("I verified that {} is {state}.", self.label)
    }
}
