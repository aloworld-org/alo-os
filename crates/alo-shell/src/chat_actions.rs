//! Session-local chat organisation. Only settled tasks may be deleted.
use super::{Navigation, TOP, WhichTask};
use crate::composer_keys::ComposerKey;
use unicode_segmentation::UnicodeSegmentation as _;

/// A short suggestion derived locally from the first request.
pub(crate) fn short_title(text: &str) -> String {
    let line = text
        .split_whitespace()
        .take(9)
        .collect::<Vec<_>>()
        .join(" ");
    line.graphemes(true).take(48).collect()
}

/// Only display metadata. Never rewrite a request to rename a conversation.
#[derive(Debug, Default)]
pub(crate) struct Meta {
    /// Local title override.
    title: Option<String>,
    /// Listed first.
    pinned: bool,
    /// Hidden from the regular list.
    archived: bool,
}

/// An interaction belongs to a stable task number, never a row index.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    /// Browse titles.
    List,
    /// Filter titles within this list.
    Search(String),
    /// Show actions for this window.
    Menu(WhichTask),
    /// Editing a title, with its text and whether all of it is selected.
    Rename(WhichTask, String, bool),
    /// Ask before removing a conversation.
    Confirm(WhichTask),
    /// Explain why deletion is unavailable.
    Busy(WhichTask),
}
impl Mode {
    /// Target of an action, if any.
    pub(super) fn target(&self) -> Option<WhichTask> {
        match self {
            Self::List | Self::Search(_) => None,
            Self::Menu(id) | Self::Rename(id, ..) | Self::Confirm(id) | Self::Busy(id) => Some(*id),
        }
    }
}

/// Labels used by the native drawer.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Tools {
    /// Row under the pointer.
    pub(super) hover: Option<usize>,
    /// Chat numbers marked as pinned.
    pub(super) pins: Vec<usize>,
    /// Search control.
    pub(super) search: String,
    /// Switch to the other list.
    pub(super) toggle: String,
    /// Prefix for a pinned row.
    pub(super) pinned: String,
    /// No titles matched.
    pub(super) empty: String,
    /// Hint for the inline editor.
    pub(super) edit: String,
    /// Which interaction to draw.
    pub(super) mode: Mode,
    /// Current action labels in hit order.
    pub(super) options: Vec<String>,
}

impl Navigation {
    /// New windows close transient UI only.
    pub(crate) fn reset_window(&mut self) {
        let meta = std::mem::take(&mut self.meta);
        *self = Self {
            meta,
            ..Self::default()
        };
    }
    /// Optional display name.
    pub(crate) fn title(&self, id: usize) -> Option<&str> {
        self.meta.get(&id)?.title.as_deref()
    }
    /// Pinned rows precede the rest.
    pub(crate) fn pinned(&self, id: usize) -> bool {
        self.meta.get(&id).is_some_and(|m| m.pinned)
    }
    /// Search within either the current or archived list.
    pub(crate) fn visible(&self, id: usize, title: &str) -> bool {
        self.meta.get(&id).is_some_and(|m| m.archived) == self.archive
            && match &self.mode {
                Mode::Search(query) => self
                    .title(id)
                    .unwrap_or(title)
                    .to_lowercase()
                    .contains(&query.trim().to_lowercase()),
                _ => true,
            }
    }
    /// Translate the current actions for the expanded list.
    pub(crate) fn tools(&self, strings: &alo_strings::Strings, hover: Option<usize>) -> Tools {
        use alo_tasks::words as w;
        let say = |word: alo_strings::Word| {
            strings
                .say(&word.key(), &alo_strings::Filling::nothing())
                .into_text()
        };
        let options = match self.mode {
            Mode::Menu(id) => vec![
                w::CHAT_RENAME,
                if self.pinned(id.at()) {
                    w::CHAT_UNPIN
                } else {
                    w::CHAT_PIN
                },
                if self.archive {
                    w::CHAT_RESTORE
                } else {
                    w::CHAT_ARCHIVE
                },
                w::CHAT_DELETE,
                w::CHAT_CANCEL,
            ],
            Mode::Confirm(_) => vec![
                w::CHAT_REMOVE,
                w::CHAT_KEEP,
                w::CHAT_CONFIRM,
                w::CHAT_CANCEL,
            ],
            Mode::Busy(_) => vec![w::CHAT_BUSY, w::CHAT_CANCEL],
            _ => vec![],
        };
        Tools {
            hover,
            mode: self.mode.clone(),
            pins: self
                .meta
                .keys()
                .copied()
                .filter(|id| self.pinned(*id))
                .collect(),
            search: say(w::CHAT_SEARCH),
            toggle: say(if self.archive {
                w::CHAT_CHATS
            } else {
                w::CHAT_ARCHIVED
            }),
            pinned: say(w::CHAT_PINNED),
            empty: say(w::CHAT_EMPTY),
            edit: say(w::CHAT_EDIT),
            options: options.into_iter().map(say).collect(),
        }
    }
}

/// Backspace removes one displayed character.
fn edit(value: &mut String, key: ComposerKey) {
    match key {
        ComposerKey::Erase => {
            if let Some((at, _)) = value.grapheme_indices(true).next_back() {
                value.truncate(at);
            }
        }
        ComposerKey::Letter(c)
            if !c.is_control() && value.len() < 256 && value.graphemes(true).count() < 64 =>
        {
            value.push(c)
        }
        _ => {}
    }
}

/// First option under the selected title.
pub(super) const MENU_TOP: u32 = TOP + 56;
/// One full clickable row.
pub(super) const ITEM: u32 = 44;

impl crate::Server {
    /// Resolve actions only against this workspace's currently listed windows.
    pub(super) fn chat_option(&mut self, y: u32) {
        let mode = self.tasks().chats.mode.clone();
        let Some(id) = mode.target() else { return };
        if !self.chat_ids().contains(&id) {
            self.tasks_mut().chats.mode = Mode::List;
            return;
        }
        let Some(down) = y.checked_sub(MENU_TOP) else {
            return;
        };
        let index = down / ITEM;
        let settled = self
            .tasks()
            .the(id)
            .is_some_and(|t| t.may_close_without_asking() && t.held().is_none());
        let title = self
            .tasks()
            .chats
            .title(id.at())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                self.tasks()
                    .the(id)
                    .map(|t| short_title(&t.in_the_panel().request))
                    .unwrap_or_default()
            });
        let nav = &mut self.tasks_mut().chats;
        nav.mode = Mode::List;
        match (mode, index) {
            (Mode::Menu(_), 0) => nav.mode = Mode::Rename(id, title, true),
            (Mode::Menu(_), 1) => {
                let meta = nav.meta.entry(id.at()).or_default();
                meta.pinned = !meta.pinned;
                nav.offset = 0;
            }
            (Mode::Menu(_), 2) => {
                let meta = nav.meta.entry(id.at()).or_default();
                meta.archived = !meta.archived;
                nav.offset = 0;
            }
            (Mode::Menu(_), 3) => {
                nav.mode = if settled {
                    Mode::Confirm(id)
                } else {
                    Mode::Busy(id)
                }
            }
            (Mode::Confirm(_), 2) if settled => {
                if self.the_person_closes_a_task(id)
                    == crate::closing_a_task_window::WhatClosingCameTo::Closed
                    && let Some(task) = self.tasks_mut().the_mut(id)
                {
                    task.discard_finished_chat();
                }
            }
            _ => {}
        }
    }

    /// The editor and search field never forward Enter to a task or approval.
    pub(crate) fn chat_key(&mut self, which: WhichTask, key: ComposerKey) -> bool {
        let nav = &self.tasks().chats;
        if nav.open != Some(which) || nav.mode == Mode::List {
            return false;
        }
        let valid = nav
            .mode
            .target()
            .is_none_or(|id| self.chat_ids().contains(&id));
        let nav = &mut self.tasks_mut().chats;
        if !valid || key == ComposerKey::Clear {
            nav.mode = Mode::List;
            return true;
        }
        match &mut nav.mode {
            Mode::Rename(id, value, selected) => {
                if key == ComposerKey::Ask {
                    if !value.trim().is_empty() {
                        nav.meta.entry(id.at()).or_default().title = Some(value.trim().to_owned());
                        nav.mode = Mode::List;
                    }
                } else if matches!(key, ComposerKey::Letter(_) | ComposerKey::Erase) {
                    if *selected {
                        value.clear();
                        *selected = false;
                    }
                    edit(value, key);
                }
            }
            Mode::Search(query) => {
                edit(query, key);
                nav.offset = 0;
            }
            _ => {}
        }
        true
    }
}
