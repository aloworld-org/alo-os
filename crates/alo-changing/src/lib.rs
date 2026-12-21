//! A person's change to the grants reaches the file the daemon re-reads.
//!
//! The daemon's half of *a change reaches the running daemon* exists and is
//! tested: `alo-agentd`'s `rereading.rs` answers a knock
//! (`alo_protocol::FromAPerson::Granted`, which deliberately carries nothing)
//! by re-reading `/var/lib/alo/grants.toml` whole, so a grant missing from the
//! file is a grant revoked. Until this crate the **person's half had no
//! owner**: a grant made through `alo-picking` or a revocation made through
//! `alo-granted` changed a `Grants` in one process's memory and reached no
//! daemon and no next sign-in, unless a surface hand-wrote the composition —
//! write the file, then knock — which is order-sensitive glue of exactly the
//! kind this repository turns into tested values. A knock sent before the
//! write re-reads the old list, and nothing anywhere would say so.
//!
//! # The order is held by shape
//!
//! [`Changing`] is that composition as one value. Both of its doors —
//! [`Changing::granted`] and [`Changing::revoked`] — end in the same private
//! function, and that function is the only caller of [`Knocking::knock`] in
//! this crate: the knock happens after `alo_remembering::kept` has answered,
//! or it does not happen at all. There is no method that knocks without
//! writing, no method that writes without offering to knock, and no order for
//! a caller to get wrong.
//!
//! The change is applied to a **copy** of the list, the copy is written, and
//! only then does it replace the list the caller holds. So a write that fails
//! leaves everything as it was — the file (which `kept` replaces whole or not
//! at all), the list in memory, and the daemon, which is never knocked for a
//! change that did not land ([`NotChanged`]).
//!
//! # A pairing is revoked the way a grant is
//!
//! `docs/features.md` promises what has been granted to what in **one list,
//! revoked the same way**, and pairings are on it. [`Changing::revoked`] takes
//! a [`Row`] — a grant's `alo_granted::Seen` or a [`SeenPairing`] — and both
//! answer [`Gone`]. A pairing's file is the daemon's alone, so its revocation
//! is asked over the daemon's existing `revoke-pairing` door and what the
//! daemon said is carried back: done, done until a restart, or refused in the
//! daemon's own words — never a refusal reported as done. There is no
//! *revoke everything*, and no road here from an agent: a revocation is one
//! row a person chose.
//!
//! # A machine with no daemon is not an error
//!
//! The knock is a courtesy to a daemon that happens to be running, not a
//! condition of the change. With nobody at the door the change already stands
//! on the disk, and the daemon that starts at the next sign-in reads it the
//! way it reads everything — which is the state this repository shipped with
//! before the knock existed. [`Stood`] says which of the three things
//! happened, because a person revoking something worrying is owed the
//! difference between *the running agent has already been told* and *it takes
//! effect at the next sign-in*.
//!
//! # What this crate cannot do, by construction
//!
//! **It cannot grant anything a person did not pick.** A grant arrives as an
//! `alo_picking::Chosen`, whose folder is sealed in that crate, so the only
//! grant this crate can carry to the disk is one a person's own pick made.
//!
//! **It cannot revoke by number.** A revocation arrives as an
//! `alo_granted::Seen` — a row derived from the machine's own list, with no
//! constructor from text — so a revocation carried here lands on a grant the
//! machine really holds, or on nothing at all.
//!
//! **It cannot be reached from an agent's door.** `alo-agentd` does not
//! depend on this crate, and this crate depends on no daemon, no turn and no
//! record; the daemon's own `rereading.rs` shows that nothing arriving on the
//! socket writes a byte of the grants file, and an agent sending the knock is
//! refused there in words. The manifest test in this crate is what keeps
//! tomorrow's build honest about it, the same way `alo-clipboard` keeps a
//! turn out of the clipboard.
//!
//! # Map
//!
//! | | |
//! |---|---|
//! | [`changing`] | The composition: applied to a copy, kept whole, then the knock |
//! | [`outcome`] | What a grant and a revocation each come to |
//! | [`stood`] | Where the change stands with the running daemon |
//! | [`row`] | One row of the one list: a grant or a pairing |
//! | [`seen_pairing`] | A pairing's row, from the daemon's answer or its file |
//! | [`knocking`] | The daemon's door as the person's side sees it |
//! | [`unpairing`] | The daemon's pairing door, and what it answers |
//! | [`the_door`] | Both, as the one door [`Changing`] holds |
//! | [`door`] | The real socket client, and its patience |
//! | [`keeping_github_sign_ins`] | The desktop asks the daemon to keep a GitHub sign-in in the record |
//! | [`refusing`] | The ways a change does not happen, in words |
//! | [`words`] | Every string this crate can say, and the English beside each |

#![doc(html_root_url = "https://github.com/aloworld-org/alo-os")]

#[cfg(unix)]
pub mod answered;
#[cfg(unix)]
pub mod answering;
#[cfg(unix)]
mod asking_what_is_wanted;
#[cfg(unix)]
pub mod changing;
#[cfg(unix)]
pub mod door;
#[cfg(unix)]
pub mod editor_copy;
#[cfg(unix)]
pub mod keeping_github_sign_ins;
pub mod knocking;
pub mod outcome;
pub mod refusing;
pub mod row;
pub mod seen_pairing;
pub mod stood;
pub mod the_door;
pub mod unpairing;
#[cfg(unix)]
pub mod where_the_door_is;
pub mod words;

/// Re-exported because [`TheDaemonsDoor::keep_a_github_sign_in`] takes one:
/// what happened at GitHub, as the record keeps it.
#[cfg(unix)]
pub use alo_protocol::{AtGitHub, WhyNotSignedIn};
/// Re-exported because [`Answering::waiting`] hands these back: a caller
/// that cannot name one cannot hold it in a signature or a test.
///
/// **Unix only, as the wire is**: `alo-protocol` is a Unix dependency of this
/// crate, because the daemon's door is a Unix socket.
#[cfg(unix)]
pub use alo_protocol::{Done, Standing, Touched, what_the_agent_says_back::InventoryObservation};
#[cfg(unix)]
pub use answered::Answered;
#[cfg(unix)]
pub use answering::Answering;
#[cfg(unix)]
pub use asking_what_is_wanted::AskingWhatIsWanted;
#[cfg(unix)]
pub use changing::Changing;
#[cfg(unix)]
pub use door::TheDaemonsDoor;
#[cfg(unix)]
pub use keeping_github_sign_ins::GitHubSignInNotKept;
pub use knocking::Knocking;
pub use outcome::{Gone, Made};
pub use refusing::NotChanged;
pub use row::Row;
pub use seen_pairing::SeenPairing;
pub use stood::Stood;
pub use the_door::Door;
pub use unpairing::{RevokingPairings, Unpaired};
#[cfg(unix)]
pub use where_the_door_is::{THE_ROOT, THE_SOCKET, the_door_beneath, this_persons_door};
pub use words::{Word, WordsError, changing_words, declare_into};
