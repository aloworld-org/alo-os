//! The agent service: the socket it listens on, which of its two doors a
//! caller is on, and the turn it holds while an agent is connected.
//!
//! `crates/alo-protocol` settled what a client may say to this machine and what
//! it is told back, and it settled it as **two doors**: an agent asks for
//! reads, proposes changes and puts questions to a model; a person approves,
//! declines and asks what is waiting. `docs/contracts/daemon-protocol.md` says
//! why — if one door took both, the side that proposed a change could approve
//! it, and ADR 0001 §5 would be true of the capability model and false of the
//! socket in front of it.
//!
//! That document also says the division is **not decided by the message**:
//! nothing a client sends says who it is, there is no `agent` field, no `as`,
//! and no token that could be copied. This crate is what decides it instead.
//!
//! # The kernel says who is calling, and nothing else is asked
//!
//! [`Listening::next`] accepts a connection and asks the kernel, through
//! `SO_PEERCRED`, for the process, user and group at the other end of it. That
//! answer is not a claim the caller made: it is recorded by the kernel when the
//! connection is established and there is nothing a client can put on the wire
//! to change it. [`Sides`] then maps the user to [`Side::Agent`] or
//! [`Side::Person`], and everybody else is a stranger the door does not open
//! for.
//!
//! **The two are two users.** [`Sides::of`] refuses to be built from one user
//! twice, so a machine on which the agent and the person are the same login is
//! a machine this crate will not open a socket for at all — rather than one
//! where both doors quietly become one. That is what makes `alo-protocol`'s
//! division a division rather than a convention.
//!
//! **The process id decides nothing.** It is carried because whoever is
//! diagnosing a machine wants it, and it is never asked a question: a pid is
//! reused, so a pid checked at one moment is a statement about a different
//! process at the next. The user is the identity; see [`caller`].
//!
//! # The permissions are the second lock, not the first
//!
//! A socket anybody can connect to is a privileged service anybody can make
//! work, so [`Listening::at`] puts the socket in a directory of the person's
//! own — `/run/alo/<uid>`, ADR 0017 — with mode `0750`, and hands that
//! directory to the group the agent is in. Nobody outside the person and that
//! group can reach the path at all, and the socket itself is `0660` on top of
//! that.
//!
//! **It is `/run/alo` and not the person's session directory**, and that is the
//! one thing here found by running the service rather than by reading anything:
//! `logind` makes `$XDG_RUNTIME_DIR` `0700` and the agent is a login of its own,
//! so the door the agent is meant to use was unreachable on every real machine
//! while being exactly the right mode. [`place`] has the whole argument.
//!
//! The directory is what closes the window between binding a socket and setting
//! its mode: for those few instructions the socket carries whatever the
//! process's umask left, and it does not matter, because reaching it means
//! traversing a directory that was created `0750` before the socket existed.
//!
//! And the directory is **checked, not assumed**: one that is a symbolic link,
//! or is not a directory, or belongs to somebody else is refused rather than
//! used, because whoever owns the directory a socket lives in can replace the
//! socket, and every client on the machine would then be talking to them.
//!
//! # One machine, two connections, one turn
//!
//! `alo_turn::Turning` borrows the machine mutably and there is one machine, so
//! there is one turn. A turn belongs to an **agent's** connection; an approval
//! belongs to the **person's**, on the other door. A service that read one
//! connection to the end before looking at the other would therefore stop dead
//! at the first proposal — the agent waiting to be told what happened, and the
//! message that would tell it arriving on a connection nobody is reading.
//!
//! [`Serving`] is the answer, and it is one thread with no locks in it: nothing
//! inside a turn blocks, so the only thing to wait for is *somebody saying
//! something*, and that is one `unix::ready` over the socket, both
//! connections and the end a stop arrives on. The machine is a local variable
//! that one loop owns. [`serving`] is the whole argument.
//!
//! A turn is an agent's connection and ends when it closes, so **one turn at a
//! time means one agent at a time**: a second is refused in words. Nothing on
//! the wire begins or ends a turn, which is `alo-protocol`'s decision kept as
//! the shape of the code rather than as a rule to remember.
//!
//! # What a machine says about itself
//!
//! [`Described`] is everything this service is handed rather than decides: the
//! two logins, the agent's name as the grants know it, how long a turn lasts and
//! a change waits for an answer, and where the record goes and how long it is
//! kept. It is read from one file, whose path and shape are
//! `docs/contracts/machine-description.md` because whoever installs or manages a
//! machine writes it.
//!
//! The file is **checked before it is parsed** — [`trusting`] — for the reason
//! [`place`] checks a directory: the description names which login is the agent,
//! so whoever can rewrite it can name themselves this machine's agent and be
//! served correctly. Where the socket goes is not in it and no longer needs to
//! be: it is `/run/alo/<uid>` for the person the description already names, so a
//! key for it would be a second answer to a question the two logins settle.
//!
//! # The one thing it does on an interval, and only when it is told to
//!
//! A record kept for a number of days is a promise about a file that goes on
//! ageing whether or not anybody is talking to their agent, so a machine under
//! such a rule wakes up once an hour to remove what it no longer keeps
//! ([`ageing`]). A machine that keeps everything — which is what one ships with
//! — sleeps in one call until somebody says something, exactly as it did before
//! there was a timer at all. The rule makes the timer; nothing else does.
//!
//! What is removed is `alo-keeping`'s and is decided by a rule and a moment,
//! with no way to name an entry. What this crate adds is *when*, and where: in
//! the rounds between turns, because a [`Turning`] holds the machine while one
//! is under way and there is nothing here to ask.
//!
//! [`Turning`]: alo_turn::Turning
//!
//! # The process, and what is left in it
//!
//! `src/main.rs` is the process and it is three dozen lines, because everything
//! it decides is [`starting`]: refusing to run as root at all (ADR 0001 §2),
//! the machine's one vocabulary and this crate's three strings on top of it,
//! and the assembling of the [`Machine`] a turn happens against. What is left
//! in the `main` is the order those happen in, what a service log is told, and
//! what an exit code means — which is the part no test can reach, because it
//! reads `/etc/alo/agentd.toml` and opens a record on a real disk.
//!
//! [`signalling`] is the other half of [`stopping`]: `SIGTERM` writes one byte
//! to a descriptor and nothing else, which is all a signal handler may do.
//!
//! [`Machine`]: alo_turn::Machine
//!
//! # What this crate deliberately does not do
//!
//! **It does not know which model or provider answers a question.** [`doing`]
//! refuses one in words, and it is the true sentence about a machine where
//! nobody has chosen either rather than a placeholder. What a machine says
//! about itself has no key for it yet, and where a question may be answered is
//! the person's (ADR 0008) rather than the description's — a queue item of its
//! own.
//!
//! **It does not make, widen or keep a grant.** No request on this socket
//! grants anything: `alo-protocol` has three requests from an agent and four
//! from a person, and none of the seven. What a person granted is read out of
//! the file `alo-remembering` keeps it in — once at start-up, and again
//! whenever the person's own side says that what is granted has changed, which
//! is a knock carrying no grant, no path and no duration ([`rereading`]). What
//! travels below `src/main.rs` is that list and a way to **read** the file it
//! came from; there is nothing anywhere under this crate that writes it.
//! On a machine where nobody has picked a folder the list is empty, every verb
//! is refused in the grants' own words and every refusal is written down, which
//! is the capability model running rather than missing.
//!
//! **It decides nothing an agent asks for.** Every verb is
//! `alo_capability::Verbs`', every grant question is `alo_capability::Grants`',
//! every refusal inside a turn is worded by whoever refused it, and this crate
//! carries the sentence rather than writing a second one. [`words`] is three
//! strings, and that is what it is three rather than thirty.
//!
//! # Almost nothing here is said in anybody's language
//!
//! A directory that belongs to somebody else, a group this login is not in, a
//! socket another daemon is already listening on: those are read out of a
//! service log by whoever is standing the machine up, and they are
//! `alo_shortcuts::DefaultsError`'s reader one layer down — the person fixing
//! the machine rather than the person using it. [`refusing`] keeps its English
//! for them.
//!
//! What [`words`] declares is the three refusals that reach somebody through a
//! connection: a second agent, a second shell, and a question put to a model on
//! a machine where nothing has been chosen to answer one. The stranger at the
//! door is still nobody's sentence, because a stranger is told nothing at all.
//!
//! # This crate is Linux
//!
//! A Unix socket's peer credentials have no portable spelling, and alo OS boots
//! Linux. On any other host every module below is compiled out and the crate is
//! empty — not stubbed, not refusing at runtime, absent — so that a workspace
//! built on a developer's laptop is honest about having no daemon in it. What
//! runs the tests is the Linux host; `docs/autonomy/LOOP.md` says how.

#![doc(html_root_url = "https://github.com/aloworld-org/alo-os")]

#[cfg(all(test, target_os = "linux"))]
mod a_cable_pulled_and_plugged_in_again;
#[cfg(all(test, target_os = "linux"))]
mod a_cable_re_laid_between_two_readings;
/// A change an agent asked for: carried out at once at full access, and put to
/// the person at every other level (ADR 0149).
#[cfg(target_os = "linux")]
pub mod a_change_asked_for;
#[cfg(all(test, target_os = "linux"))]
mod a_discovery_answer_leaves_on_the_network_it_arrived_on;
#[cfg(all(test, target_os = "linux"))]
mod a_dock_with_a_dozen_adapters;
#[cfg(all(test, target_os = "linux"))]
mod a_link_local_cable_re_laid_with_its_hardware_address;
#[cfg(all(test, target_os = "linux"))]
mod a_machine_reachable_on_both_networks;
#[cfg(all(test, target_os = "linux"))]
mod a_machine_that_missed_what_the_kernel_said;
#[cfg(all(test, target_os = "linux"))]
mod a_paired_machine_on_two_networks_with_one_address;
#[cfg(all(test, target_os = "linux"))]
mod a_paired_machine_over_link_local;
pub mod a_persons_own_question;
#[cfg(target_os = "linux")]
pub mod a_place_to_return_to;
#[cfg(all(test, target_os = "linux"))]
mod a_port_another_program_let_go_of;
#[cfg(all(test, target_os = "linux"))]
mod a_port_held_over_ipv6_at_start;
#[cfg(all(test, target_os = "linux"))]
mod a_proposal_measured_on_the_network_it_arrived_on;
#[cfg(target_os = "linux")]
pub mod a_provider_ready_to_be_asked;
#[cfg(target_os = "linux")]
mod a_stop_while_asking;
pub mod ageing;
#[cfg(target_os = "linux")]
pub mod answering;
#[cfg(target_os = "linux")]
mod answering_discovery;
#[cfg(target_os = "linux")]
pub mod arrived_on;
#[cfg(target_os = "linux")]
pub mod at_the_compositors_door;
#[cfg(target_os = "linux")]
pub mod bounding;
#[cfg(target_os = "linux")]
pub mod caller;
#[cfg(all(test, target_os = "linux"))]
mod changing_the_proxy_under_the_description;
#[cfg(target_os = "linux")]
pub mod choosing_to_answer;
#[cfg(target_os = "linux")]
pub mod corridor;
#[cfg(target_os = "linux")]
pub mod counting_alos_commands;
#[cfg(target_os = "linux")]
pub mod described;
#[cfg(target_os = "linux")]
pub mod describing;
#[cfg(target_os = "linux")]
pub mod doing;
#[cfg(target_os = "linux")]
pub mod editor_access;
#[cfg(target_os = "linux")]
pub mod editor_review;
#[cfg(target_os = "linux")]
mod geany;
#[cfg(target_os = "linux")]
pub mod hearing;
#[cfg(target_os = "linux")]
pub mod holding;
#[cfg(target_os = "linux")]
pub mod hosting;
#[cfg(target_os = "linux")]
pub mod how_applications_start_here;
#[cfg(all(test, target_os = "linux"))]
mod installing_under_the_description;
#[cfg(target_os = "linux")]
pub mod interfaces_that_went;
#[cfg(target_os = "linux")]
pub mod joining;
#[cfg(target_os = "linux")]
pub mod keeping_github_sign_ins;
#[cfg(target_os = "linux")]
pub mod keeping_names;
#[cfg(target_os = "linux")]
pub mod keeping_pairings;
#[cfg(target_os = "linux")]
pub mod knocking;
#[cfg(target_os = "linux")]
pub mod lasting;
#[cfg(target_os = "linux")]
pub mod lines;
#[cfg(target_os = "linux")]
pub mod listeners;
#[cfg(target_os = "linux")]
pub mod listening;
#[cfg(target_os = "linux")]
pub mod listening_over_ipv6;
#[cfg(target_os = "linux")]
pub mod listing_workspaces;
#[cfg(target_os = "linux")]
pub mod looking;
#[cfg(target_os = "linux")]
pub mod machine_wide_proxy;
#[cfg(target_os = "linux")]
pub mod names;
#[cfg(target_os = "linux")]
pub mod naming_machines;
#[cfg(target_os = "linux")]
pub mod network;
#[cfg(target_os = "linux")]
pub mod networks;
#[cfg(target_os = "linux")]
pub mod opening_workspaces;
#[cfg(target_os = "linux")]
pub mod pairing;
#[cfg(target_os = "linux")]
pub mod permitted_places;
#[cfg(target_os = "linux")]
pub mod place;
/// Whether the person's level of running code lets alo publish a folder.
#[cfg(target_os = "linux")]
pub mod publishing_at_this_level;
#[cfg(target_os = "linux")]
pub mod putting_back;
#[cfg(target_os = "linux")]
pub mod questioned;
#[cfg(target_os = "linux")]
pub mod questions;
#[cfg(target_os = "linux")]
pub mod reaching;
#[cfg(target_os = "linux")]
pub mod refusing;
#[cfg(target_os = "linux")]
pub mod rereading;
#[cfg(target_os = "linux")]
pub mod responding;
/// One command where no verb fits, decided by the person's level (ADR 0149).
#[cfg(target_os = "linux")]
pub mod running_a_command;
/// The road a publication's command runs on: the command road (ADR 0149).
#[cfg(target_os = "linux")]
pub mod running_a_publication;
/// A command written as `sudo ...`, run as administrator after the person's
/// password, every time (ADR 0150).
#[cfg(target_os = "linux")]
pub mod running_as_administrator;
/// What the person is told about a change carried out at full access, on
/// every road a change takes (ADR 0149).
#[cfg(target_os = "linux")]
pub mod saying_it_was_done_without_asking;
#[cfg(target_os = "linux")]
mod scoped_note;
#[cfg(target_os = "linux")]
pub mod what_files_open_with_here;
/// What the kernel says about this machine's interfaces. **`alo-interfaces`'
/// reader, re-exported** so every `crate::route_messages` path in this service
/// reads as it did: the reader moved into a crate of its own on 2026-10-30 so
/// the desktop could use it without depending on this service.
#[cfg(target_os = "linux")]
pub use alo_interfaces::route_messages;
#[cfg(target_os = "linux")]
mod desktop_installer;
#[cfg(target_os = "linux")]
pub mod serving;
#[cfg(target_os = "linux")]
pub mod session;
#[cfg(target_os = "linux")]
pub mod settings;
#[cfg(target_os = "linux")]
pub mod side;
#[cfg(target_os = "linux")]
pub mod signalling;
#[cfg(all(test, target_os = "linux"))]
mod signing_in_to_a_proxy_that_asks_who_you_are;
#[cfg(target_os = "linux")]
pub mod starting;
#[cfg(target_os = "linux")]
pub mod stopping;
#[cfg(target_os = "linux")]
pub mod surface;
#[cfg(target_os = "linux")]
pub mod terms;
#[cfg(target_os = "linux")]
pub mod the_bracket_this_turn_takes;
/// The desktops told when a command alo ran needs a GitHub sign-in, so the
/// sign-in sheet can go up (the owner's approval of 2026-11-13).
#[cfg(target_os = "linux")]
pub mod the_desktops_told_github_needs_a_sign_in;
/// The grants a door is asked against, as the person's level is now — at full
/// access, everything the account can reach (ADR 0149).
#[cfg(target_os = "linux")]
pub mod the_grants_as_the_level_is_now;
#[cfg(target_os = "linux")]
pub mod the_persons_windows;
#[cfg(all(test, target_os = "linux"))]
mod the_proxy_on_the_road_a_question_takes;
#[cfg(target_os = "linux")]
pub mod the_road_out;
#[cfg(target_os = "linux")]
pub mod the_runtime;
#[cfg(target_os = "linux")]
pub mod told_of_a_move;
#[cfg(target_os = "linux")]
pub mod told_of_a_port_let_go;
#[cfg(target_os = "linux")]
pub mod trusting;
#[cfg(all(test, target_os = "linux"))]
mod two_machines_with_no_ipv4;
#[cfg(all(test, target_os = "linux"))]
mod two_machines_with_no_ipv4_find_each_other_again;
#[cfg(target_os = "linux")]
pub mod unhosted;
pub mod unix;
#[cfg(target_os = "linux")]
pub mod watchers;
#[cfg(target_os = "linux")]
mod what_a_client_is_told_a_verb_did;
pub mod what_is_advertised;
#[cfg(target_os = "linux")]
pub mod what_is_installed_here;
#[cfg(target_os = "linux")]
pub mod wire;
#[cfg(target_os = "linux")]
pub mod words;

#[cfg(all(test, target_os = "linux"))]
mod testing;

#[cfg(target_os = "linux")]
pub use ageing::{Ageing, EVERY};
#[cfg(target_os = "linux")]
pub use answering::what_a_person_said;
#[cfg(target_os = "linux")]
pub use arrived_on::{ArrivedOn, the_network_it_arrived_on, the_network_of};
#[cfg(target_os = "linux")]
pub use bounding::ByTheKernel;
#[cfg(target_os = "linux")]
pub use caller::{Caller, Gid, Uid};
#[cfg(target_os = "linux")]
pub use described::{Bounds, Described, THE_DESCRIPTION};
#[cfg(target_os = "linux")]
pub use describing::{
    ALSO_READ, APPLICATIONS_SINCE, PROXY_SINCE, QUESTIONS_SINCE, THE_FORMAT, is_a_shape_we_read,
};
#[cfg(target_os = "linux")]
pub use doing::what_an_agent_said;
#[cfg(target_os = "linux")]
pub use hearing::{Heard, Judging, NOT_A_MESSAGE, NOT_FOR_THIS_WIRE};
#[cfg(target_os = "linux")]
pub use holding::Holding;
#[cfg(target_os = "linux")]
pub use hosting::{Hosted, THE_HOSTED_WORKSPACE, advertised, hosted_at};
#[cfg(target_os = "linux")]
pub use joining::Joining;
#[cfg(target_os = "linux")]
pub use keeping_names::TheNamesFile;
#[cfg(target_os = "linux")]
pub use keeping_pairings::ThePairingsFile;
#[cfg(target_os = "linux")]
pub use knocking::Knocking;
#[cfg(target_os = "linux")]
pub use lasting::Lasting;
#[cfg(target_os = "linux")]
pub use lines::Line;
#[cfg(target_os = "linux")]
pub use listening::{Accepted, Listening};
#[cfg(target_os = "linux")]
pub use looking::{LookingFor, WHILE_LOOKING, around_at, found_at, found_by_name};
#[cfg(target_os = "linux")]
pub use names::{KeepingNames, NothingKeepsNames, TheNames};
#[cfg(target_os = "linux")]
pub use network::{KeepingPairings, NothingKeepsPairings, Shared, TheNetwork};
#[cfg(target_os = "linux")]
pub use networks::{
    Interface, Network, discovery_networks, every_discovery_network, link_local_networks,
};
#[cfg(target_os = "linux")]
pub use pairing::Nearby;
#[cfg(target_os = "linux")]
pub use place::{Place, THE_ROOT};
#[cfg(target_os = "linux")]
pub use questioned::{
    ANSWERS_ELSEWHERE, NO_MODEL_HERE, NOT_A_QUESTION, NOT_ANSWERED_HERE, NOT_PERMITTED,
    NOTHING_ANSWERED, Questioned, Replied,
};
#[cfg(target_os = "linux")]
pub use questions::{Questions, TheBound, WhatAnswers};
#[cfg(target_os = "linux")]
pub use refusing::{
    NotACaller, NotAUser, NotBound, NotDescribed, NotHeard, NotHosting, NotReadAgain, NotServed,
    NotStarted, NotTwoSides,
};
#[cfg(target_os = "linux")]
pub use rereading::{Remembering, ThePersonsFile, WhatIsGranted};
#[cfg(target_os = "linux")]
pub use serving::{Served, Serving};
#[cfg(target_os = "linux")]
pub use session::in_the_persons_session;
#[cfg(target_os = "linux")]
pub use settings::{of_a_session, this_sessions_own, what_this_person_chose};
#[cfg(target_os = "linux")]
pub use side::{Side, Sides};
#[cfg(target_os = "linux")]
pub use signalling::on_sigterm;
#[cfg(target_os = "linux")]
pub use starting::{not_as_root, until_stopped, what_this_machine_says};
#[cfg(target_os = "linux")]
pub use stopping::{Stop, Waking};
#[cfg(target_os = "linux")]
pub use surface::{AtThePersonsDoor, NobodyToShowItTo};
#[cfg(target_os = "linux")]
pub use terms::{NoNameYet, Terms};
#[cfg(target_os = "linux")]
pub use the_desktops_told_github_needs_a_sign_in::TheDesktopsToldGitHubNeedsASignIn;
#[cfg(target_os = "linux")]
pub use the_road_out::{NotTaken, TheRoadOut};
#[cfg(target_os = "linux")]
pub use unhosted::Unhosted;
#[cfg(target_os = "linux")]
pub use watchers::Watchers;
#[cfg(target_os = "linux")]
pub use what_is_advertised::Advertising;
#[cfg(target_os = "linux")]
pub use wire::{Knocked, THE_IDENTITY, THE_WIRE_PORT, Wire};
#[cfg(target_os = "linux")]
pub use words::{EVERY_WORD, Word, WordsError, agentd_words, declare_into};
