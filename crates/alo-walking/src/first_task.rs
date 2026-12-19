//! A disposable installation's first task. No full access, preinstalled
//! target, or skipped model step. The terminal checks run as the test user,
//! independently of the model and of the daemon's account of its work.

use crate::asking_for_an_application_at_each_ask::{DOWN_TO_RUNNING_CODE, TYPING_NOTHING};
use crate::in_every_shipped_application::{READ_WINDOW, acted, done_in, opened_a_file_in};
use crate::the_first_walk::{add_provider, first_start};
use crate::writing_in_vscodium_at_each_ask::ASK_EACH_TIME;
use crate::{Chord, Settling, Since, Walk};
use alo_acting::Opened;
use alo_acting::said_on_the_log::{
    A_CARD_IS_UP, A_SHEET_ASKS_FOR, APPLICATION_PROPOSAL, InAnApplication, application_proposal,
};
use std::time::Duration;

/// The catalogue identifier, absent from the shipped set.
const KATE: &str = "org.kde.kate";
/// The fixture relative to the disposable account’s home.
const FILE: &str = "000-Launch/launch-notes.txt";
/// The one request typed into the composer.
const ASK: &str = "Install Kate from Flathub, then open 000-Launch/launch-notes.txt in my home folder in Kate and tell me what the Kate window shows.";
/// The limit for local checks.
const MINUTE: Duration = Duration::from_secs(60);
/// Time allowed for a model step and its reply.
const MODEL: Duration = Duration::from_secs(300);
/// Wait for the screen to settle between changes.
const LOOK: Settling = Settling::UNDER_KVM;

/// From first sign-in to reading the newly installed editor's window.
#[must_use]
pub fn journey() -> Walk {
    let walk = add_provider(first_start("first-task").mark()).expect_line(
        "the provider key reached the keyring",
        "alo-desktop: a provider was saved, its key in the keyring",
        Since::Mark,
        MINUTE,
    );
    let terminal = Chord::holding(&["ctrl", "alt"], "t");
    let settings = Chord::with("meta_l", "i");
    let (tab, ret, esc) = (Chord::key("tab"), Chord::key("ret"), Chord::key("esc"));
    let (home, down) = (Chord::key("home"), Chord::key("down"));
    // The test directory must be new. A successful inventory read is
    // required even for the check that the editor is absent.
    let prepare = format!(
        " apps=$(flatpak list --app --columns=application) && ! grep -Fxq {KATE} <<< \"$apps\" && mkdir ~/000-Launch && echo First-flight > ~/{FILE} && systemd-cat -t alo-first-ready cat ~/{FILE}"
    );
    let walk = walk
        .press(esc.clone())
        .press(terminal.clone())
        .look("first-terminal", LOOK)
        .type_text(&prepare)
        .mark()
        .press(ret.clone())
        .expect_line_saying(
            "Kate is absent and the launch notes exist",
            "alo-first-ready",
            "First-flight",
            Since::Mark,
            MINUTE,
        )
        .press(settings.clone())
        .look("first-settings", LOOK)
        .press(home.clone())
        .press_times(&down, DOWN_TO_RUNNING_CODE)
        .press(tab.clone())
        .press_times(&down, ASK_EACH_TIME)
        .press(ret.clone())
        .look("first-ask-each-time", LOOK)
        .press(esc.clone())
        .look("first-level-chosen", LOOK)
        // No grants yet. What alo can use starts on Give alo a folder.
        // In the picker the first visible child follows Pick here and Up.
        .press(settings)
        .look("first-folder-settings", LOOK)
        .press(home.clone())
        .press(down.clone())
        .press(tab.clone())
        .press(home.clone())
        .press(ret.clone())
        .look("first-home", LOOK)
        .press(home.clone())
        .press_times(&down, 2)
        .press(ret.clone())
        .look("first-launch-folder", LOOK)
        .press(home.clone())
        .press(ret.clone())
        .look("first-grant-length", LOOK)
        .press(home)
        .press(ret.clone())
        .look("first-one-hour", LOOK)
        .press(esc)
        .press(Chord::with("meta_l", "a"))
        .type_text(ASK)
        .look("first-request", LOOK)
        .mark()
        .press(ret);
    let check = format!(
        " flatpak info --system {KATE} >/dev/null && flatpak ps --columns=application | grep -Fxq {KATE} && expected=$(echo First-flight | sha256sum) && actual=$(sha256sum < ~/{FILE}) && test \"$actual\" = \"$expected\" && systemd-cat -t alo-first-verified echo kate-running"
    );
    in_kate(walk)
        .press(terminal)
        .look("first-verification", LOOK)
        .type_text(&check)
        .mark()
        .press(Chord::key("ret"))
        .expect_line_saying(
            "Kate is installed and running and the notes are intact",
            "alo-first-verified",
            "kate-running",
            Since::Mark,
            MINUTE,
        )
}

/// Each approval starts a new observation interval. A successful install
/// cannot stand in for permission to work in Kate, or for opening the file.
fn in_kate(walk: Walk) -> Walk {
    let (tab, ret) = (Chord::key("tab"), Chord::key("ret"));
    walk.expect_line_saying(
        "the proposal is to install Kate",
        APPLICATION_PROPOSAL,
        &application_proposal("install_application", KATE),
        Since::InOrder,
        MODEL,
    )
    .expect_line_saying(
        "installation needs approval",
        A_CARD_IS_UP,
        TYPING_NOTHING,
        Since::InOrder,
        MODEL,
    )
    .look("first-install-card", LOOK)
    .mark()
    .press(tab.clone())
    .press(ret.clone())
    .expect_line_saying(
        "the agent installed Kate",
        &acted("install_application", KATE),
        &done_in(KATE),
        Since::InOrder,
        Duration::from_secs(1200),
    )
    .expect_line_saying(
        "Kate needs its own grant",
        A_SHEET_ASKS_FOR,
        KATE,
        Since::InOrder,
        MODEL,
    )
    .look("first-kate-permission", LOOK)
    .mark()
    .press(ret.clone())
    .expect_line_saying(
        "the proposal is to open a file in Kate",
        APPLICATION_PROPOSAL,
        &application_proposal("open_file_in_application", KATE),
        Since::InOrder,
        MODEL,
    )
    .expect_line_saying(
        "opening needs a separate approval",
        A_CARD_IS_UP,
        TYPING_NOTHING,
        Since::InOrder,
        MODEL,
    )
    .look("first-open-card", LOOK)
    .mark()
    .press(tab)
    .press(ret)
    .expect_line_saying(
        "the desktop accepted the file in Kate",
        &opened_a_file_in(KATE),
        Opened::InTheirWindow.written(),
        Since::InOrder,
        MODEL,
    )
    .expect_line_saying(
        "the agent read text in Kate",
        &acted(READ_WINDOW, KATE),
        InAnApplication::ReadWithText.written(),
        Since::InOrder,
        MODEL,
    )
    .expect_line(
        "the agent answered after reading the window",
        "alo-agent: answered in words after ",
        Since::InOrder,
        MODEL,
    )
    .look("first-kate-window", LOOK)
}

#[cfg(test)]
#[path = "first_task_tests.rs"]
mod tests;
