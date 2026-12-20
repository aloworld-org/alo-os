//! **Every surface this machine draws, read back off the accessibility bus.**
//!
//! `docs/autonomy/the-shell-plan.md` task 12: *the shell exposes every
//! surface's role, name and state to AT-SPI as `alo-access` decides them, and a
//! test reads the exposed tree over the bus for each surface the shell draws*.
//!
//! So nothing here reads `alo_shell::ReadAloudTree`. The tree is served on **a
//! real accessibility bus**, started by **at-spi2's own bus launcher** exactly
//! as a signed-in session starts it, embedded in **its registry** the way every
//! toolkit's bridge embeds one, and read back with `alo-adapters` — the agent's
//! own reader, which knows nothing about this crate and asks the questions a
//! screen reader asks. What is asserted is what crossed the bus.
//!
//! **That the agent's reader is the one used is the point, not a convenience.**
//! `alo_access::tree` argues that a blind person and an agent read one
//! description of this machine rather than two; if the agent's reader can read
//! every surface, the claim is measured rather than asserted. It also holds the
//! role numbers to the only other place in this workspace that has them.
//!
//! **What it cannot see is the shape of an answer.** The agent's reader is
//! built on zbus, as the shell is, and read a `GetChildAtIndex` sent as two
//! loose values as happily as one sent as the `(so)` libatspi requires — so
//! this file was green while Orca could not read a child. What a screen
//! reader's own library makes of the tree is
//! `alo-libatspi-walk`'s `tests/libatspi_reads_alos_tree.rs`'s.
//!
//! If a program this needs is missing the test fails rather than skipping: a
//! skipped test here would be green on a machine that proved nothing.

#![cfg(target_os = "linux")]
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "in a test, a panic on an unexpected None or Err is the failure being reported"
)]

#[path = "support/one_heavy_fixture_at_a_time.rs"]
mod one_heavy_fixture_at_a_time;

use std::io::{BufRead as _, BufReader};
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use alo_access::TurnedOn;
use alo_access::{Control, Surface};
use alo_adapters::{AccessibilityTree, AccessibleSession, Facts, NodeAt, Role};
use alo_portals::Sandboxes;
use alo_shell::{Decorations, FrameName, ReadAloudBus, ReadAloudTree};
use alo_strings::{Filling, Strings};

/// How long anything here is waited for.
const PATIENCE: Duration = Duration::from_secs(40);

/// The first of the two words `GetState` answers with holds the low states.
const FOCUSABLE: u32 = 11;
/// `ATSPI_STATE_FOCUSED`.
const FOCUSED: u32 = 12;
/// `ATSPI_STATE_IS_DEFAULT`.
const IS_DEFAULT: u32 = 39;
/// `ATSPI_STATE_CHECKED`.
const CHECKED: u32 = 4;

/// A program this test needs, wherever the machine keeps it.
fn found(candidates: &[&str], what: &str) -> PathBuf {
    for candidate in candidates {
        let at = PathBuf::from(candidate);
        if at.exists() {
            return at;
        }
    }
    panic!("{what} is not on this machine, so nothing here proved anything");
}

/// A program on the path.
fn on_the_path(program: &str) -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    for place in std::env::split_paths(&path) {
        let at = place.join(program);
        if at.exists() {
            return at;
        }
    }
    panic!("{program} is not on this machine, so nothing here proved anything");
}

/// Wait for something that takes a moment to be true.
fn waiting_for<T>(what: &str, mut ready: impl FnMut() -> Option<T>) -> T {
    let started = Instant::now();
    loop {
        if let Some(answer) = ready() {
            return answer;
        }
        assert!(
            started.elapsed() < PATIENCE,
            "{what} did not happen in {PATIENCE:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// A signed-in session of the test's own: its session bus, and on it the
/// accessibility bus and registry at-spi2 runs.
struct ASession {
    /// Where its files are.
    place: PathBuf,
    /// Its session bus.
    session: String,
    /// Its accessibility bus.
    accessibility: String,
    /// What it started, killed when it is dropped.
    processes: Vec<Child>,
    /// The process group everything above runs in, and everything **they**
    /// start too: the accessibility bus the launcher forks and the registry
    /// that bus activates are not ours to wait for, so they are reached here.
    group: Option<rustix::process::Pid>,
    /// Held while this session's processes are up, so this crate's other
    /// process-heavy fixture is not starting a headless compositor and seven
    /// children at the same moment. Dropped last, after the processes below.
    _heavy: one_heavy_fixture_at_a_time::TheOnlyHeavyFixture,
}

impl ASession {
    /// A session of this test's own, started.
    ///
    /// Waits for this crate's other heavy fixture first. On 2026-09-26 the gate
    /// on `main` failed here with *dbus-daemon printed no address* — a session
    /// bus that never came up rather than one that answered wrongly — and
    /// `one_heavy_fixture_at_a_time` says why that is worth serialising even
    /// though the cause was never proved.
    fn started() -> Self {
        let heavy = one_heavy_fixture_at_a_time::TheOnlyHeavyFixture::held();
        let place = std::env::temp_dir().join(format!(
            "alo-read-aloud-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&place).unwrap();
        let config = place.join("session.conf");
        std::fs::write(
            &config,
            format!(
                "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
                 \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n\
                 <busconfig>\n<type>session</type>\n<listen>unix:path={}</listen>\n\
                 <auth>EXTERNAL</auth>\n<policy context=\"default\">\n\
                 <allow send_destination=\"*\" eavesdrop=\"true\"/>\n<allow eavesdrop=\"true\"/>\n\
                 <allow own=\"*\"/>\n</policy>\n</busconfig>\n",
                place.join("session").display()
            ),
        )
        .unwrap();
        // The session bus leads a process group of its own, so that dropping
        // this reaches everything started under it — see `Drop`.
        let mut daemon = Command::new(on_the_path("dbus-daemon"))
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address"])
            .process_group(0)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let group = rustix::process::Pid::from_child(&daemon);
        let printed = daemon.stdout.take();
        // Owned before anything below can panic, so a bus that never answers
        // is still stopped on the way out.
        let mut this = Self {
            place,
            session: String::new(),
            accessibility: String::new(),
            _heavy: heavy,
            processes: vec![daemon],
            group: Some(group),
        };
        let mut session = String::new();
        BufReader::new(printed.unwrap())
            .read_line(&mut session)
            .unwrap();
        this.session = session.trim().to_owned();
        assert!(!this.session.is_empty(), "dbus-daemon printed no address");

        let launcher = found(
            &[
                "/usr/libexec/at-spi-bus-launcher",
                "/usr/lib/at-spi2-core/at-spi-bus-launcher",
                "/usr/lib/at-spi-bus-launcher",
            ],
            "at-spi-bus-launcher",
        );
        let mut command = Command::new(launcher);
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &this.place)
            .env("XDG_RUNTIME_DIR", &this.place)
            .env("DBUS_SESSION_BUS_ADDRESS", &this.session)
            .env("GSETTINGS_BACKEND", "memory")
            .env("LANG", "C.UTF-8")
            .arg("--launch-immediately")
            .process_group(group.as_raw_nonzero().get())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        this.processes.push(command.spawn().unwrap());
        this.accessibility = waiting_for("the accessibility bus being announced", || {
            AccessibleSession::announced_on(&this.session).ok()
        });
        this
    }

    /// A reader of this session's tree.
    fn reader(&self) -> AccessibleSession {
        AccessibleSession::at(
            &self.accessibility,
            Sandboxes::under(self.place.join("proc")),
        )
        .expect("the accessibility bus this test started")
    }
}

impl Drop for ASession {
    /// Stop everything this session started, including what its children
    /// started.
    ///
    /// **Killing the launcher does not stop the bus it launched.** The
    /// launcher forks the accessibility bus's own `dbus-daemon`, and a killed
    /// launcher never tells it to go: until 2026-10-28 every run of this file
    /// left one daemon behind per session, holding the file descriptors of
    /// whatever started the test, and on a machine whose builds share a lock
    /// that meant the lock was never let go. So the whole group is killed
    /// first, while the leader is still unwaited and its number cannot have
    /// been given to anybody else, and only then are our own children reaped.
    fn drop(&mut self) {
        if let Some(group) = self.group.take() {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
        for process in &mut self.processes {
            let _ = process.kill();
            let _ = process.wait();
        }
        let _ = std::fs::remove_dir_all(&self.place);
    }
}

/// Everything this machine can say, in English.
fn words() -> Strings {
    Strings::of(alo_saying::everything_this_machine_can_say().unwrap())
}

/// One word, as a person reads it.
fn said(strings: &Strings, control: &Control) -> String {
    strings
        .say(&control.name.key(), &Filling::nothing())
        .text()
        .to_owned()
}

/// Whether a set of states from the bus carries a bit.
fn carries(states: &[u32], bit: u32) -> bool {
    let low = u64::from(states.first().copied().unwrap_or(0));
    let high = u64::from(states.get(1).copied().unwrap_or(0));
    (low | (high << 32)) & (1 << bit) != 0
}

/// Everything under `at`, itself first, as the reader reads it.
fn everything(reader: &AccessibleSession, at: &NodeAt) -> Vec<(NodeAt, Facts)> {
    let facts = reader.facts(at).expect("a thing the tree said was there");
    let mut all = vec![(at.clone(), facts.clone())];
    for child in &facts.children {
        all.extend(everything(reader, child));
    }
    all
}

/// The shell's own tree, on a real bus, read back by the agent's reader.
fn the_tree_read_back() -> (ASession, Vec<(NodeAt, Facts)>) {
    let session = ASession::started();
    let strings = words();
    // Every surface up at once is not a machine; it is how one reading of the
    // bus can be held to every surface the shell draws. Which are really up is
    // the shell's own answer, and `the_showing_bit_says_which_surfaces_are_up`
    // is where that is held.
    let tree = ReadAloudTree::of(&strings, &Surface::ALL, &TurnedOn::nothing());
    let bus = ReadAloudBus::serving(&session.accessibility, &tree).expect("the tree is served");
    bus.embedded().expect("the registry embedded this machine");
    let reader = session.reader();
    let ours = waiting_for(
        "this machine's own tree being listed by the registry",
        || {
            reader
                .applications()
                .ok()?
                .into_iter()
                .find(|running| running.at.holder == bus.answers_as())
        },
    );
    let read = everything(&reader, &ours.at);
    // The bus is kept alive until the reading is done, and no longer.
    drop(bus);
    (session, read)
}

/// **Every surface the shell draws is on the bus, with the role, the name and
/// the state `alo-access` decided** — read back through the registry by the
/// agent's own reader.
#[test]
fn every_surface_is_read_back_as_alo_access_decided_it() {
    let (_session, read) = the_tree_read_back();
    let strings = words();
    let named: Vec<(&str, u32)> = read
        .iter()
        .map(|(_, facts)| (facts.name.as_str(), facts.role))
        .collect();
    for surface in Surface::ALL {
        for control in surface.read_aloud() {
            let name = said(&strings, &control);
            let (_, role) = named
                .iter()
                .find(|(said, _)| *said == name)
                .unwrap_or_else(|| {
                    panic!("{surface:?}: nothing on the bus is called {name:?}");
                });
            let kind = Role::of_the_tree(*role);
            let expected = match control.role {
                alo_access::Role::Window | alo_access::Role::Dialogue => Role::Window,
                alo_access::Role::Button => Role::Button,
                alo_access::Role::Label => Role::Label,
                alo_access::Role::Entry => Role::TextField,
                alo_access::Role::PasswordEntry => Role::PasswordField,
                alo_access::Role::Switch => Role::Switch,
                alo_access::Role::RadioButton => Role::RadioButton,
                alo_access::Role::Tab => Role::Tab,
                alo_access::Role::Heading => Role::Label,
                // **Since 2026-11-17 the agent's reader knows a slider and a
                // line of a list for what they are** (`alo_adapters::Role`'s
                // `Range` and `Item`). What the shell publishes is unchanged —
                // `SLIDER` and `LIST_ITEM`, which a screen reader reads as
                // before (`access_roles.rs`); only the agent's reading of them
                // moved, so this follows it.
                alo_access::Role::Slider => Role::Range,
                alo_access::Role::ListItem => Role::Item,
                // A list and a strip of state are laid out rather than read or
                // pressed, and the agent's reader calls each a part it walks
                // through.
                alo_access::Role::List | alo_access::Role::StatusBar => Role::Part,
            };
            assert_eq!(
                kind, expected,
                "{name:?} is read as the wrong kind of thing"
            );
            // **And a screen reader meets what it always met**: the published
            // `ATSPI_ROLE_LIST_ITEM` (32) and `ATSPI_ROLE_SLIDER` (51).
            match control.role {
                alo_access::Role::ListItem => assert_eq!(*role, 32, "{name:?}"),
                alo_access::Role::Slider => assert_eq!(*role, 51, "{name:?}"),
                _ => {}
            }
        }
    }
}

/// **A password field is a password field on the bus**, which is what stops
/// anything reading it as a field whose contents are read.
#[test]
fn the_password_field_crosses_the_bus_as_a_password_field() {
    let (_session, read) = the_tree_read_back();
    let strings = words();
    let password = said(
        &strings,
        &Control {
            role: alo_access::Role::PasswordEntry,
            name: alo_access::words::THE_PASSWORD,
            state: alo_access::State::CanBeUsed,
            setting: None,
            does: None,
        },
    );
    let (_, facts) = read
        .iter()
        .find(|(_, facts)| facts.name == password)
        .expect("the password field is on the bus");
    assert_eq!(Role::of_the_tree(facts.role), Role::PasswordField);
    assert!(
        !facts.has_text,
        "the password field offers its text to anything that asks"
    );
}

/// **Nothing arrives chosen** (ADR 0001): nothing on the bus reads as the
/// default, as focused, or as already on — on the approval surface above all,
/// where one of the two answers carries a change out.
#[test]
fn nothing_on_the_bus_reads_as_already_chosen() {
    let (_session, read) = the_tree_read_back();
    for (at, facts) in &read {
        for (bit, what) in [
            (IS_DEFAULT, "the default"),
            (FOCUSED, "focused"),
            (CHECKED, "already on"),
        ] {
            assert!(
                !carries(&facts.states, bit),
                "{} ({}) is read as {what}",
                facts.name,
                at.object
            );
        }
    }
}

/// **What a reader is offered is what the keyboard reaches**: everything
/// `alo-access` says can be used is focusable on the bus, and nothing else is.
#[test]
fn what_is_focusable_on_the_bus_is_where_the_keyboard_stops() {
    let (_session, read) = the_tree_read_back();
    let strings = words();
    for surface in Surface::ALL {
        for control in surface.read_aloud() {
            let name = said(&strings, &control);
            let (_, facts) = read
                .iter()
                .find(|(_, facts)| facts.name == name)
                .unwrap_or_else(|| panic!("{name:?} is not on the bus"));
            assert_eq!(
                carries(&facts.states, FOCUSABLE),
                Control::can_be_used(&control),
                "{name:?} is offered and unreachable, or reachable and not offered"
            );
        }
    }
}

/// **The approval surface is the sentence, then its two answers** — in that
/// order, on the bus, with nothing chosen (ADR 0001).
#[test]
fn the_approval_surface_reads_as_the_sentence_and_its_two_answers() {
    let (_session, read) = the_tree_read_back();
    let strings = words();
    let asked = said(
        &strings,
        &alo_access::the_approval_in_reading_order()[0].clone(),
    );
    let (_, dialogue) = read
        .iter()
        .find(|(_, facts)| facts.name == asked)
        .expect("the approval surface is on the bus");
    let inside: Vec<String> = dialogue
        .children
        .iter()
        .map(|child| {
            read.iter()
                .find(|(at, _)| at.object == child.object)
                .map(|(_, facts)| facts.name.clone())
                .unwrap_or_default()
        })
        .collect();
    let expected: Vec<String> = alo_access::the_approval_in_reading_order()
        .iter()
        .skip(1)
        .map(|control| said(&strings, control))
        .collect();
    assert_eq!(
        inside, expected,
        "the approval surface is read in another order"
    );
}

/// The names a reader finds under *the windows open*, read off a real bus.
///
/// Walks from the registry exactly as `the_tree_read_back` does, so what this
/// asserts is what a reader would actually be handed rather than what the tree
/// says it would hand over.
fn names_under_the_windows_open(session: &ASession, answers_as: &str) -> Vec<String> {
    let strings = words();
    // The list's own name, in this person's language, taken from the surface
    // that declares it rather than written out here.
    let list = Surface::Desktop
        .read_aloud()
        .into_iter()
        .find(|control| control.role == alo_access::Role::List)
        .map(|control| said(&strings, &control))
        .expect("the desktop is read as a list of the windows open");
    let reader = session.reader();
    let ours = waiting_for(
        "this machine's own tree being listed by the registry",
        || {
            reader
                .applications()
                .ok()?
                .into_iter()
                .find(|running| running.at.holder == answers_as)
        },
    );
    everything(&reader, &ours.at)
        .into_iter()
        .find(|(_, facts)| facts.name == list)
        .map(|(_, facts)| {
            facts
                .children
                .iter()
                .filter_map(|child| reader.facts(child).ok().map(|facts| facts.name))
                .collect()
        })
        .unwrap_or_default()
}

/// What a reader finds under each open window, read off the live bus.
///
/// Keyed by the window's own name, because the order of two windows is
/// `mapped_surfaces`' and asserting a position here would be asserting that
/// ring rather than this. Empty for a window the bus carries with nothing
/// under it, which is the state this was written to catch.
fn controls_under_each_window(session: &ASession, answers_as: &str) -> Vec<(String, Vec<String>)> {
    let strings = words();
    let list = Surface::Desktop
        .read_aloud()
        .into_iter()
        .find(|control| control.role == alo_access::Role::List)
        .map(|control| said(&strings, &control))
        .expect("the desktop is read as a list of the windows open");
    let reader = session.reader();
    let ours = waiting_for(
        "this machine's own tree being listed by the registry",
        || {
            reader
                .applications()
                .ok()?
                .into_iter()
                .find(|running| running.at.holder == answers_as)
        },
    );
    everything(&reader, &ours.at)
        .into_iter()
        .find(|(_, facts)| facts.name == list)
        .map(|(_, facts)| {
            facts
                .children
                .iter()
                .filter_map(|child| reader.facts(child).ok())
                .map(|window| {
                    let under = window
                        .children
                        .iter()
                        .filter_map(|under| reader.facts(under).ok().map(|facts| facts.name))
                        .collect();
                    (window.name, under)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// **The served tree follows what is open**, which is the half nothing held.
///
/// `ReadAloudBus::now_showing` replaces the objects on a live connection rather
/// than rebuilding it, because a window opening must not cost a reader every path
/// it was holding. This reads the bus back through the agent's own reader after a
/// window arrives, so what is asserted is what a reader would actually find —
/// not what the tree says it would.
///
/// The gap this closes is worth naming: the tree and the bus were both written
/// and both tested, and **nothing outside a test ever built either**, so a
/// screen reader on a running machine found no application at all. A test of the
/// tree proves the tree; only reading it off a bus proves anybody can hear it.
#[test]
fn the_served_tree_follows_the_windows_that_open() {
    let session = ASession::started();
    let strings = words();
    let showing = [Surface::Desktop];

    let empty = ReadAloudTree::of(&strings, &showing, &TurnedOn::nothing());
    let mut bus =
        ReadAloudBus::serving(&session.accessibility, &empty).expect("the tree is served");
    bus.embedded().expect("the registry embedded this machine");
    assert!(
        empty.the_windows_open_as_read().is_empty(),
        "no window is open and the list of windows is not empty"
    );

    // The same tree with two windows in it, published over the first.
    let opened = ReadAloudTree::of(&strings, &showing, &TurnedOn::nothing()).with_the_frames_open(
        &strings,
        &[
            (
                FrameName::Given("Ledger for March".to_owned()),
                Decorations::TheShellDraws,
            ),
            (FrameName::AnApplication, Decorations::TheShellDraws),
        ],
        &TurnedOn::nothing(),
    );
    bus.now_showing(&opened)
        .expect("the windows reached the bus");

    let heard = names_under_the_windows_open(&session, bus.answers_as());
    assert_eq!(
        heard,
        vec!["Ledger for March".to_owned(), "an application".to_owned()],
        "a reader on the bus did not hear the windows that opened"
    );

    // **And under each window, what can be done to it** - the owner's clause
    // of 2026-10-09 that a reader reaches the edge *without first hovering*.
    // Read back off the bus rather than off the tree, because a tree that is
    // right and a bus nobody can hear is the exact gap this file exists for.
    let wanted: Vec<String> = alo_shell::what_a_reader_is_told(Decorations::TheShellDraws)
        .into_iter()
        .map(|control| said(&strings, &control))
        .collect();
    // Three since 2026-11-09: Minimise, Window actions and Close
    // (`docs/design/the-window-controls.md`).
    assert_eq!(
        wanted,
        ["Minimise", "Window actions", "Close"],
        "{wanted:?}"
    );
    let found = controls_under_each_window(&session, bus.answers_as());
    // **The count before the contents.** Everything below is inside a loop, so
    // a bus that carried no list at all would come back empty and assert
    // nothing - a pass that means the opposite of what it reads like.
    assert_eq!(
        found.len(),
        2,
        "the bus did not carry two windows: {found:?}"
    );
    for (window, under) in found {
        assert_eq!(
            under, wanted,
            "a reader found {window} on the bus with nothing it could do to it"
        );
    }

    // And a window closing takes its path off rather than leaving it answering.
    let closed = ReadAloudTree::of(&strings, &showing, &TurnedOn::nothing()).with_the_frames_open(
        &strings,
        &[(
            FrameName::Given("Ledger for March".to_owned()),
            Decorations::TheShellDraws,
        )],
        &TurnedOn::nothing(),
    );
    bus.now_showing(&closed)
        .expect("the closing reached the bus");
    assert_eq!(
        names_under_the_windows_open(&session, bus.answers_as()),
        vec!["Ledger for March".to_owned()],
        "a reader was still told about a window that had gone"
    );
}

/// Each window under *the windows open* on the live bus: its name, and each
/// control under it with where it is.
fn windows_and_their_controls(
    session: &ASession,
    answers_as: &str,
) -> Vec<(String, Vec<(NodeAt, Facts)>)> {
    let strings = words();
    let list = Surface::Desktop
        .read_aloud()
        .into_iter()
        .find(|control| control.role == alo_access::Role::List)
        .map(|control| said(&strings, &control))
        .expect("the desktop is read as a list of the windows open");
    let reader = session.reader();
    let ours = waiting_for(
        "this machine's own tree being listed by the registry",
        || {
            reader
                .applications()
                .ok()?
                .into_iter()
                .find(|running| running.at.holder == answers_as)
        },
    );
    let (_, list) = everything(&reader, &ours.at)
        .into_iter()
        .find(|(_, facts)| facts.name == list)
        .expect("the bus carries the list of the windows open");
    list.children
        .iter()
        .map(|window| {
            let window = reader.facts(window).expect("a window the list named");
            let under = window
                .children
                .iter()
                .map(|control| {
                    let facts = reader.facts(control).expect("a control the window named");
                    (control.clone(), facts)
                })
                .collect();
            (window.name, under)
        })
        .collect()
}

/// **A screen reader finds Close on every task window, and pressing it does
/// what clicking it does** — read and pressed over a real accessibility bus
/// by the agent's own reader, then handed to the shell the way the desktop's
/// loop hands it.
///
/// The owner's decision of 2026-10-28: a finished task closes; a task alo is
/// still working on stays open (Stop is not built); and an action the control
/// does not have presses nothing.
#[test]
fn a_reader_finds_close_on_each_task_window_and_presses_it() {
    use std::os::unix::fs::PermissionsExt as _;

    use alo_models::InferenceSource;
    use alo_shell::closing_a_task_window::WhatClosingCameTo;
    use alo_shell::{Pressed, Server, WhatAReaderPressCameTo};
    use alo_tasks::ATask;
    use alo_tasks::conversation::Turn;

    let session = ASession::started();
    let strings = words();
    let showing = [Surface::Desktop];

    let runtime = tempfile::tempdir().unwrap();
    std::fs::set_permissions(runtime.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut server = Server::bind(runtime.path(), "a-reader-presses-close").unwrap();
    let done = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "tidy my invoices",
        InferenceSource::ThisMachine,
    ));
    let working = server.tasks_mut().and_now_this_one(ATask::asked_for(
        "explain an invoice",
        InferenceSource::ThisMachine,
    ));
    server.tasks_mut().put_whatever_has_nowhere_to_be(
        smithay::utils::Rectangle::new((0, 0).into(), (1280, 800).into()),
        alo_strings::Direction::LeftToRight,
        &[],
        100,
    );
    server
        .tasks_mut()
        .the_mut(done)
        .unwrap()
        .alo_says(Turn::from_alo("Your invoices are tidy."));

    let tree = server.read_aloud_with_the_frames_open(&strings, &showing, &TurnedOn::nothing());
    let mut bus = ReadAloudBus::serving(&session.accessibility, &tree).expect("the tree is served");
    bus.embedded().expect("the registry embedded this machine");

    let close = strings
        .say(&alo_access::words::CLOSE.key(), &Filling::nothing())
        .text()
        .to_owned();
    let found = windows_and_their_controls(&session, bus.answers_as());
    // **The count before the contents**, so a bus that carried no window
    // cannot pass the loop below by having nothing in it.
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["tidy my invoices", "explain an invoice"]);
    let reader = session.reader();
    let mut closes = Vec::new();
    for (window, under) in &found {
        // **Minimise, Window actions, then Close** — a task window goes into
        // the right-hand panel, still running (design `23:2`), and its panel
        // is pressed by the one road since 2026-11-21.
        let [(_, minimise), (_, actions), (at, facts)] = under.as_slice() else {
            panic!(
                "{window}: a reader found {under:?} under it, not Minimise, Window actions and Close"
            );
        };
        assert_eq!(
            actions.name,
            strings
                .say(
                    &alo_access::words::WINDOW_ACTIONS.key(),
                    &Filling::nothing()
                )
                .text(),
            "{window}: its middle control is not called Window actions"
        );
        assert_eq!(
            minimise.name,
            strings
                .say(&alo_access::words::MINIMISE.key(), &Filling::nothing())
                .text(),
            "{window}: its first control is not called Minimise"
        );
        assert_eq!(
            facts.name, close,
            "{window}: its control is not called Close"
        );
        assert_eq!(
            Role::of_the_tree(facts.role),
            Role::Button,
            "{window}: Close is not a button"
        );
        assert_eq!(
            reader.actions(at).expect("Close answers what it does"),
            std::slice::from_ref(&close),
            "{window}: Close does not say it can be pressed"
        );
        closes.push(at.clone());
    }

    // **An action Close does not have presses nothing.**
    assert!(!reader.act(&closes[0], 1).expect("the bus answered"));
    assert!(
        bus.pressed().is_empty(),
        "a refused press reached the shell"
    );

    // **A running task's Close is pressed and the task stays open.**
    assert!(reader.act(&closes[1], 0).expect("the bus answered"));
    let pressed = bus.pressed();
    assert_eq!(
        pressed,
        [Pressed::on_a_task_window(
            working,
            alo_shell::OnTheEdge::Close
        )]
    );
    assert_eq!(
        server.a_reader_pressed(pressed[0].clone()),
        WhatAReaderPressCameTo::ATaskWindow(WhatClosingCameTo::Asked)
    );
    assert!(server.tasks().is_open(working), "a running task was closed");

    // **A finished task's Close closes it**, and the reader is told so.
    assert!(reader.act(&closes[0], 0).expect("the bus answered"));
    let pressed = bus.pressed();
    assert_eq!(
        pressed,
        [Pressed::on_a_task_window(done, alo_shell::OnTheEdge::Close)],
        "one press, once"
    );
    assert_eq!(
        server.a_reader_pressed(pressed[0].clone()),
        WhatAReaderPressCameTo::ATaskWindow(WhatClosingCameTo::Closed)
    );
    assert!(
        !server.tasks().is_open(done),
        "the finished task did not close"
    );
    let after = server.read_aloud_with_the_frames_open(&strings, &showing, &TurnedOn::nothing());
    bus.now_showing(&after)
        .expect("the closing reached the bus");
    assert_eq!(
        names_under_the_windows_open(&session, bus.answers_as()),
        vec!["explain an invoice".to_owned()],
        "a reader was still told about the task window that closed"
    );
}

/// Every process on this machine that names `place` in its command line or
/// its environment, as `pid command`.
///
/// Read off `/proc` rather than asked of the fixture, because the fixture's
/// own list is exactly what missed the bus its launcher forked: what is
/// looked for is any process at all that belongs to this session, by the one
/// thing every one of them carries — the launcher, the bus it forks and the
/// registry that bus activates all inherit `XDG_RUNTIME_DIR`, and the session
/// bus names its configuration file on its command line.
fn still_running_under(place: &std::path::Path) -> Vec<String> {
    let wanted = place.as_os_str().as_encoded_bytes();
    let mentions = |bytes: &[u8]| bytes.windows(wanted.len()).any(|it| it == wanted);
    let mut found = Vec::new();
    for entry in std::fs::read_dir("/proc").unwrap().flatten() {
        let name = entry.file_name();
        let Some(pid) = name
            .to_str()
            .filter(|it| it.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        let command = std::fs::read(entry.path().join("cmdline")).unwrap_or_default();
        let environment = std::fs::read(entry.path().join("environ")).unwrap_or_default();
        if mentions(&command) || mentions(&environment) {
            let shown: String = String::from_utf8_lossy(&command).replace('\0', " ");
            found.push(format!("{pid} {shown}"));
        }
    }
    found
}

/// **Nothing a session started outlives it**, the bus its launcher forked
/// included.
///
/// Found on 2026-10-28 by the processes it left: each run of this file left
/// one accessibility bus per session alive for ever, and each held the file
/// descriptors of whatever started the test — on the build machine, a lock
/// every other build waited on. A process that has exited leaves an empty
/// command line, so a dead one is not counted.
#[test]
fn nothing_a_session_started_outlives_it() {
    let session = ASession::started();
    let place = session.place.clone();
    // The registry is activated on first use, so the session is used rather
    // than only started: a reader asks it what is running.
    session
        .reader()
        .applications()
        .expect("the registry answers");
    // **Proof the search can see the process that used to escape** before its
    // silence is believed: the launcher is found only through its environment,
    // and the bus it forks is the one that was left behind.
    let running = still_running_under(&place);
    for which in ["at-spi-bus-launcher", "at-spi2/accessibility.conf"] {
        assert!(
            running.iter().any(|it| it.contains(which)),
            "{which} was not found running under the session while it ran, so \
             this looks in the wrong place and its silence below would mean nothing: \
             {running:?}"
        );
    }
    drop(session);
    let started = Instant::now();
    let mut left = still_running_under(&place);
    while !left.is_empty() && started.elapsed() < PATIENCE {
        std::thread::sleep(Duration::from_millis(100));
        left = still_running_under(&place);
    }
    assert!(
        left.is_empty(),
        "the session was dropped and these are still running: {left:?}"
    );
}

/// **Each surface's own node carries the name a person types for it**, on the
/// real bus, and a person's command reaches a surface by that name through the
/// name the shell's tree answers as — the road `alo-app alo … --in settings`
/// takes (`docs/contracts/terminal-commands.md`, section 3).
#[test]
fn a_persons_command_reaches_a_surface_by_the_name_it_types() {
    let session = ASession::started();
    let strings = words();
    let tree = ReadAloudTree::of(&strings, &Surface::ALL, &TurnedOn::nothing());
    let bus = ReadAloudBus::serving(&session.accessibility, &tree).expect("the tree is served");
    bus.embedded().expect("the registry embedded this machine");
    let reader = session.reader();
    let ours = waiting_for(
        "this machine's own tree being listed by the registry",
        || {
            reader
                .applications()
                .ok()?
                .into_iter()
                .find(|running| running.at.holder == bus.answers_as())
        },
    );

    let root = reader.facts(&ours.at).expect("the root is there");
    let mut typed: Vec<String> = Vec::new();
    for surface_node in &root.children {
        for (key, value) in reader
            .attributes(surface_node)
            .expect("attributes are served")
        {
            if key == alo_access::THE_SURFACE_ATTRIBUTE {
                typed.push(value);
            }
        }
    }
    let mut expected: Vec<String> = Surface::ALL
        .into_iter()
        .map(|surface| surface.on_the_wire().to_owned())
        .collect();
    typed.sort_unstable();
    expected.sort_unstable();
    assert_eq!(
        typed, expected,
        "not every surface is on the bus under its typed name, once"
    );

    let alo = alo_adapters::Whose::AlosOwn {
        answers_as: bus.answers_as(),
    };
    let settings = alo_adapters::read_by_hand(&reader, alo, Some("settings"))
        .expect("Settings is reached by the name a person types");
    assert_eq!(
        settings.windows().len(),
        1,
        "--in settings reached more than Settings"
    );
    assert_eq!(
        alo_adapters::read_by_hand(&reader, alo, Some("places")).unwrap_err(),
        alo_adapters::NotWalked::NoSuchWindow,
        "a surface the shell does not publish was reached"
    );
    drop(bus);
}
