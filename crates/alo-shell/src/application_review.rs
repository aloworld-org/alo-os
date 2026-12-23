//! A short daemon question can stay inside the offered window. The full
//! approval card remains authoritative for anything that needs extra rows.
use crate::the_tasks_a_person_opened::WhichTask;
use crate::window_menu::WindowMenu;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::utils::{Logical, Point, Rectangle};

use std::sync::Arc;

/// Identity by allocation, not by the contents of the two empty markers.
#[derive(Clone, Debug, Default)]
pub(crate) struct Target(Arc<()>, Arc<()>);

impl Target {
    /// Capture one uninterrupted mapping and one metadata generation.
    pub(crate) fn new(mapping: Arc<()>, metadata: Arc<()>) -> Self {
        Self(mapping, metadata)
    }
}

impl PartialEq for Target {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) && Arc::ptr_eq(&self.1, &other.1)
    }
}
impl Eq for Target {}

/// Bound to the exact decision, placement and text the person opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Review {
    /// Exact visible window at review time.
    pub target: Target,
    /// Task to resume.
    pub which: WhichTask,
    /// The daemon's decision number.
    pub number: u64,
    /// Full text, never an ellipsis.
    pub sentence: String,
    /// Shell-owned card in the client bounds.
    pub panel: Rectangle<i32, Logical>,
}

impl WindowMenu {
    /// An attached review replaces only the composer. The compact card
    /// keeps its original anchor beneath the header.
    pub(crate) fn review_area(&self) -> Rectangle<i32, Logical> {
        let mut panel = self.panel;
        if self.thread.is_some() {
            panel.loc.y += panel.size.h - 100;
        }
        panel.size.h = 100;
        panel
    }
}

impl Review {
    /// Recheck the pending decision before taking it. This consumes the same
    /// one-shot daemon question as the full card, never a persistent grant.
    pub(crate) fn answer(
        &self,
        waiting: &mut crate::a_change_waiting_reaches_the_person::AChangeWaiting,
        task: &mut alo_tasks::ATask,
        allow: bool,
    ) -> Option<crate::a_change_waiting_reaches_the_person::TheAnswerGiven> {
        if waiting.simple_question_for(self.which) != Some(self.number)
            || task.permissions().asking() != Some(self.sentence.as_str())
            || task.paused()
            || !Self::fits(&self.sentence, self.panel.size.w)
        {
            return None;
        }
        if allow {
            waiting.allow_once(task)
        } else {
            waiting.deny(task)
        }
    }

    /// Use the same two rectangles for paint and input. Neither is preselected.
    pub fn choices(&self) -> [(Rectangle<i32, Logical>, bool); 2] {
        let x = self.panel.loc.x + 12;
        let y = self.panel.loc.y + 48;
        let w = (self.panel.size.w - 32) / 2;
        [
            (Rectangle::new((x, y).into(), (w, 40).into()), false),
            (Rectangle::new((x + w + 8, y).into(), (w, 40).into()), true),
        ]
    }

    /// The complete sentence must fit without wrapping even at a full em per glyph.
    pub fn fits(text: &str, width: i32) -> bool {
        !text.trim().is_empty()
            && text.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
            && i32::try_from(text.len()).is_ok_and(|n| n.saturating_mul(14) <= width - 28)
    }
}

/// The original window and a one-use answer channel.
#[derive(Debug)]
pub(crate) struct CopyQuestion {
    /// Original surface.
    surface: WlSurface,
    /// Original task.
    pub(crate) which: WhichTask,
    /// Mapping and document metadata generation.
    target: Target,
    /// Client for the exact prepared snapshot.
    question: alo_changing::editor_copy::Question,
    /// Expire even if the worker has disconnected.
    opened: std::time::Instant,
}
impl CopyQuestion {
    /// Check the card was made for this exact offer.
    pub(crate) fn matches(&self, r: &Review) -> bool {
        r.number == self.question.number && r.which == self.which && r.target == self.target
    }
}
impl crate::Server {
    /// Install a daemon-backed question for the active editor.
    pub fn review_editor_copy(
        &mut self,
        surface: &WlSurface,
        which: WhichTask,
        question: alo_changing::editor_copy::Question,
    ) -> bool {
        let Some(target) = self.surfaces.review_target(surface) else {
            return false;
        };
        let copy = CopyQuestion {
            surface: surface.clone(),
            which,
            target,
            question,
            opened: std::time::Instant::now(),
        };
        if self.alo_in_a_window.copy.is_some() || !self.copy_is_live(&copy) {
            return false;
        }
        self.alo_in_a_window.copy = Some(copy);
        true
    }
    /// A reassigned, stopped or remapped window can never authorize the copy.
    pub(crate) fn copy_is_live(&self, c: &CopyQuestion) -> bool {
        c.opened.elapsed() < std::time::Duration::from_secs(115)
            && self.application_task(&c.surface) == Some(c.which)
            && self.surfaces.review_target(&c.surface).as_ref() == Some(&c.target)
            && self.tasks().is_in_application(c.which)
            && self.tasks().the(c.which).is_some_and(|task| {
                !task.paused() && task.what_is_happening() == alo_tasks::words::ALO_IS_WORKING
            })
    }
    /// Only a live, unambiguous single decision for this application.
    pub(crate) fn review_here(&self, surface: &WlSurface, field: &WindowMenu) -> Option<Review> {
        let which = self.application_task(surface)?;
        let task = self.tasks().the(which)?;
        if let Some(copy) = &self.alo_in_a_window.copy
            && copy.which == which
            && self.copy_is_live(copy)
        {
            let sentence = format!("Save Documents/{}?", copy.question.name);
            let mut panel = field.review_area();
            let visible = self
                .the_window_a_band_hangs_from(surface, self.the_scale_an_edge_is_measured_at())
                .intersection(Rectangle::from_size(self.the_room_an_edge_is_clamped_in()))?;
            if field.thread.is_none() {
                panel.size.w = (visible.size.w - 16).min(456);
                panel.loc.x = visible.loc.x + visible.size.w - panel.size.w - 8;
            }
            if !Review::fits(&sentence, panel.size.w) {
                return None;
            }
            return visible.contains_rect(panel).then(|| Review {
                target: copy.target.clone(),
                which,
                number: copy.question.number,
                sentence,
                panel,
            });
        }
        let number = self.the_change_waiting.simple_question_for(which)?;
        let sentence = task.permissions().asking()?;
        if task.paused()
            || self.settings_places.is_none()
            || field.panel.size.w < 268
            || !Review::fits(sentence, field.panel.size.w)
        {
            return None;
        }
        let panel = field.review_area();
        let window =
            self.the_window_a_band_hangs_from(surface, self.the_scale_an_edge_is_measured_at());
        let visible =
            window.intersection(Rectangle::from_size(self.the_room_an_edge_is_clamped_in()))?;
        let target = self.surfaces.review_target(surface)?;
        visible.contains_rect(panel).then(|| Review {
            target,
            which,
            number,
            sentence: sentence.to_owned(),
            panel,
        })
    }

    /// Review is an explicit action. Opening it never answers the daemon.
    pub(crate) fn review_or_inspect(&mut self, surface: &WlSurface, which: WhichTask) {
        if self.help_with_this_window(surface)
            && let Some((_, field)) = self.the_open_panel(surface)
            && field.is_composer()
            && let Some(review) = self.review_here(surface, &field)
            && review.which == which
        {
            self.alo_in_a_window.review = Some(review);
        } else {
            self.inspect_application_task(which);
        }
    }

    /// A fresh hit on the same live decision is required. Any mismatch,
    /// outside click or dismissal leaves the change unanswered.
    pub(crate) fn press_review(
        &mut self,
        surface: &WlSurface,
        menu: &WindowMenu,
        at: Point<i32, Logical>,
    ) {
        let opened = self.alo_in_a_window.review.take().filter(|review| {
            self.surfaces.review_target(surface).as_ref() == Some(&review.target)
                && self.application_task(surface) == Some(review.which)
                && self.whose_window_field_has_the_keyboard().as_ref() == Some(surface)
        });
        self.the_panel_closes_and_the_band_lets_go(surface);
        let Some(review) = opened.filter(|r| menu.review.as_ref() == Some(r)) else {
            return;
        };
        let Some((_, allow)) = review
            .choices()
            .into_iter()
            .find(|(area, _)| area.contains(at))
        else {
            return;
        };
        if self
            .alo_in_a_window
            .copy
            .as_ref()
            .is_some_and(|c| c.matches(&review))
        {
            if let Some(copy) = self.alo_in_a_window.copy.take()
                && self.copy_is_live(&copy)
            {
                let _ = copy.question.decision.try_send(allow);
            }
            return;
        }
        let Some(places) = self.settings_places.as_ref() else {
            return;
        };
        let daemon = std::sync::Arc::new(alo_changing::TheDaemonsDoor::at(places.daemon()));
        let Some(task) = self.the_tasks.the_mut(review.which) else {
            return;
        };
        let waiting = &mut self.the_change_waiting;
        if let Some(given) = review.answer(waiting, task, allow) {
            let goes_on = waiting.the_turn_goes_on();
            self.the_answers.carry(
                review.which,
                task.answers_given().each().len().saturating_sub(1),
                given,
                waiting.the_turn_it_held(),
                goes_on,
                daemon,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reusing_a_title_or_remapping_does_not_restore_review_authority() {
        let first = Target::default();
        assert_eq!(first, first.clone());
        assert_ne!(first, Target::new(first.0.clone(), Arc::default()));
        assert_ne!(first, Target::new(Arc::default(), first.1.clone()));
        assert_ne!(first, Target::default());
    }

    #[test]
    fn short_questions_and_distinct_choices_only() {
        let review = Review {
            target: Target::default(),
            which: WhichTask::numbered(1),
            number: 4,
            sentence: "Open Editor?".into(),
            panel: Rectangle::new((30, 20).into(), (300, 100).into()),
        };
        assert!(Review::fits(&review.sentence, 300));
        for unsafe_text in [
            "",
            "  ",
            "Open?\nReplace",
            "Open?\u{202e}",
            "Do something too long to show in full",
        ] {
            assert!(!Review::fits(unsafe_text, 300));
        }
        let [(no, deny), (yes, allow)] = review.choices();
        assert!(!deny && allow);
        assert!(review.panel.contains_rect(no) && review.panel.contains_rect(yes));
        assert!(no.intersection(yes).is_none());
    }
}
