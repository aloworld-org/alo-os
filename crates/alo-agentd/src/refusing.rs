//! Everything this crate refuses, and who reads it.
//!
//! Ten types, divided by what somebody has to do about them. [`NotDescribed`]
//! is the file a machine is described by, [`NotTwoSides`] and [`NotAUser`] are
//! a machine described wrongly, [`NotBound`] is a machine whose socket cannot be
//! put where it belongs, [`NotACaller`] is one connection that will not be served,
//! [`NotHeard`] is one connection that cannot go on being read,
//! [`NotReadAgain`] is the person's grants not being read a second time,
//! [`NotHosting`] is a workspace this machine advertises nothing about because
//! its file cannot be believed,
//! [`NotServed`] is the service itself stopping, and [`NotStarted`] is the
//! process: the one that gathers the rest, because a process ends in exactly
//! one of them.
//!
//! # The line between one connection and the service
//!
//! [`NotACaller`] and [`NotHeard`] are about somebody at the other end of a
//! socket, and the service survives every one of them: the connection goes and
//! the machine goes on. [`NotServed`] is the other kind — a turn that could not
//! be begun, a wait the kernel would not take, a record that cannot be written
//! — and it is what ends the process. [`NotACaller::is_only_this_connection`]
//! is where the first of those two questions is answered, because a service
//! that guessed would either die on a stranger or serve on with no evidence.
//!
//! # These are English, and that is the decision rather than an omission
//!
//! Every refusal in the rest of this workspace is an `alo_strings::Said`,
//! because a person in front of the machine reads it. Nothing here is read by
//! that person. *This directory belongs to somebody else*, *this login is not
//! in that group*, *another daemon is already listening*: those are read out of
//! a service log by whoever is standing the machine up, and they are
//! `alo_shortcuts::DefaultsError`'s reader — the one fixing a release rather
//! than the one using it. `crates/alo-agentd/src/lib.rs` has the whole
//! argument, including what happens to [`NotACaller::Stranger`] on the day
//! there is a shell to show it on.
//!
//! # They say what to do
//!
//! `alo-models`' rule, and every sentence below is held to it: a refusal names
//! the path, the user or the group somebody has to go and change, because a
//! daemon that says *permission denied* has told whoever is on call the one
//! thing they already knew.

use std::path::PathBuf;

use thiserror::Error;

/// A number that is not a user or a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NotAUser {
    /// `-1`, which is what a Unix call answers with when there is no user.
    #[error(
        "-1 is what a Unix call answers with when there is no user at all; name the user alo-agentd is to run as"
    )]
    NoSuchUser,
    /// `-1`, arriving where a group belongs.
    #[error(
        "-1 is what a Unix call answers with when there is no group at all; name the group the agent is in"
    )]
    NoSuchGroup,
}

/// Why this machine's description was not believed.
///
/// Every one of these ends with nothing running: a service that started under a
/// description it could not read would be a service running under whatever the
/// last one said, which is the failure this type exists to prevent rather than a
/// degraded mode.
///
/// The first four are about the **file** rather than about what is in it, and
/// they are here for the reason [`NotBound::SomebodyElses`] is: whoever can
/// write the file that names the agent's login can name themselves the agent.
#[derive(Debug, Error)]
pub enum NotDescribed {
    /// The description is a symbolic link.
    #[error(
        "{at} is a symbolic link, so what alo-agentd would really read is decided by whoever can change the link; make it a file"
    )]
    ALink {
        /// The link.
        at: PathBuf,
    },
    /// Something is at that path and it is not an ordinary file.
    #[error("{at} is not an ordinary file; alo-agentd is described by one file and reads no other")]
    NotAFile {
        /// What is in the way.
        at: PathBuf,
    },
    /// The description belongs to somebody who is neither this process nor root.
    #[error(
        "{at} belongs to user {owner}, who is neither the person alo-agentd runs as nor root, and could name themselves this machine's agent; give the file to root or to the person"
    )]
    SomebodyElses {
        /// The description.
        at: PathBuf,
        /// Who owns it.
        owner: u32,
    },
    /// The description can be written by somebody who does not own it.
    #[error(
        "{at} is mode {mode:04o}, so somebody who does not own it can rewrite what this machine says about itself; take the write bits off the group and off everybody else"
    )]
    Loose {
        /// The description.
        at: PathBuf,
        /// The permission bits it really has.
        mode: u32,
    },
    /// The description could not be read.
    #[error("could not read {at}: {why}")]
    Unreadable {
        /// The description.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
    /// The description is not what this alo OS reads.
    #[error(
        "{at} says format {format}, and this alo-agentd reads format {reads} and every earlier one; a description written for a newer alo OS is not guessed at"
    )]
    AnotherFormat {
        /// The description.
        at: PathBuf,
        /// What it says it is.
        format: u32,
        /// The newest shape this service reads.
        reads: u32,
    },
    /// The description states a policy in a shape that could not have carried
    /// one.
    #[error(
        "{at} says format {format} and has a [questions] section in it, which arrived in format {reads}; an alo OS reading format {format} would ignore that section and send this organisation's questions wherever the person chose, so the file is refused rather than half-honoured — say format {reads}"
    )]
    APolicyNeedsANewerShape {
        /// The description.
        at: PathBuf,
        /// What it says it is.
        format: u32,
        /// The shape a policy needs.
        reads: u32,
    },
    /// The description names the places applications may come from in a shape
    /// that could not have carried them.
    #[error(
        "{at} says format {format} and has an [applications] section in it, which arrived in format {reads}; an alo OS reading format {format} would not enforce that section and would install applications from any place the person set up, so the file is refused rather than half-honoured — say format {reads}"
    )]
    PlacesNeedANewerShape {
        /// The description.
        at: PathBuf,
        /// What it says it is.
        format: u32,
        /// The shape the section needs.
        reads: u32,
    },
    /// The description states a proxy in a shape that could not have carried
    /// one.
    #[error(
        "{at} says format {format} and has a [proxy] section in it, which arrived in format {reads}; an alo OS reading format {format} would not honour that section and would take every road out straight onto a network where the proxy is often the only route, so the file is refused rather than half-honoured — say format {reads}"
    )]
    AProxyNeedsANewerShape {
        /// The description.
        at: PathBuf,
        /// What it says it is.
        format: u32,
        /// The shape the section needs.
        reads: u32,
    },
    /// A password was written into the description.
    ///
    /// The one refusal in this file that never repeats what it read: a password
    /// in a refusal is a password in a service log, which is the thing this
    /// sentence exists to get off the disk.
    #[error(
        "{what} carries a password, and a password never goes in this file (ADR 0022); write the name the proxy wants as proxy.sign-in-as, put the password in the keyring, and name it in proxy.password-in-keyring"
    )]
    AProxyPasswordInTheFile {
        /// The key it was written under.
        what: &'static str,
    },
    /// The proxy section names a way out this service has never heard of.
    #[error(
        "proxy.goes-through is \"{said}\", which is no way out this alo OS knows; it is one of {every}, and a proxy that could not be read is refused rather than treated as no proxy"
    )]
    NoWayOutNamedThat {
        /// What the description said.
        said: String,
        /// Every way out it could have said.
        every: String,
    },
    /// A key is written beside a way out that would ignore it.
    #[error(
        "{key} is written beside proxy.goes-through = \"{goes_through}\", which would ignore it; a key somebody believes is sending this machine's traffic through a proxy and is not is refused — take it out, or say the way out it belongs to"
    )]
    AProxyKeyThatDoesNothing {
        /// The way out it was written beside.
        goes_through: String,
        /// The key that does nothing.
        key: &'static str,
    },
    /// The proxy is an address and no address is named.
    #[error(
        "proxy.goes-through is \"an-address\" and neither proxy.http nor proxy.https names one, so every road out would go straight out under a setting that says otherwise; name the proxy, or say proxy.goes-through = \"nothing\""
    )]
    NoProxyAddressNamed,
    /// The proxy is an automatic configuration and none is named.
    #[error(
        "proxy.goes-through is \"a-configuration\" and proxy.configuration names none, so there is nothing to ask where each connection should go; name the address the network publishes it at"
    )]
    NoConfigurationNamed,
    /// What is written under a proxy key is not a proxy address.
    #[error(
        "{what} is {said:?}, which is not a proxy address; write it as http://host:port or https://host:port, with the port the proxy answers on"
    )]
    NotAProxyAddress {
        /// The key in the description.
        what: &'static str,
        /// What the description said.
        said: String,
    },
    /// What is written as an automatic configuration is not an address.
    #[error(
        "proxy.configuration is {said:?}, which is not an address this machine could fetch a configuration from; write it as http://host/path or https://host/path"
    )]
    NotAConfigurationAddress {
        /// What the description said.
        said: String,
    },
    /// A place excepted from the proxy is not a host or a domain.
    #[error(
        "proxy.except names {said:?}, which is not a host or a domain; write a host as it is spelt, or a domain and everything under it as .example.com — the list is refused whole rather than half-honoured, because a machine sending traffic somewhere nobody chose is what it exists to prevent"
    )]
    NotAnExceptedPlace {
        /// What the description said.
        said: String,
    },
    /// A name the proxy is signed in as is not one.
    #[error(
        "proxy.sign-in-as is {said:?}, which is not a name a proxy can be signed in as; give the name the proxy wants, on one line"
    )]
    NotASignInName {
        /// What the description said.
        said: String,
    },
    /// The keyring name a proxy's password is kept under is not a name.
    #[error("proxy.password-in-keyring is not a name a password can be kept under: {why}")]
    NotAKeyringName {
        /// What `alo-proxy` said about it.
        why: alo_proxy::NotAName,
    },
    /// One half of a sign-in was written and the other was not.
    #[error(
        "{written} is written and {missing} is not, so the proxy would be asked for a name with nowhere to find its password; write both, or neither"
    )]
    HalfASignIn {
        /// The half that was written.
        written: &'static str,
        /// The half that was not.
        missing: &'static str,
    },
    /// A place permitted by name is not a name a place could have.
    #[error(
        "applications.may-come-from names {said:?}, which could never be what this machine calls a place applications come from — letters, digits, '.', '_' and '-', not beginning with '-'; a list that could not be read is refused rather than treated as unrestricted"
    )]
    NotAPlaceName {
        /// What the description said.
        said: String,
    },
    /// The same place is permitted twice.
    #[error(
        "applications.may-come-from names {named:?} more than once; that is usually a line copied and not edited, so the place that was meant is missing — name each place once"
    )]
    APlaceNamedTwice {
        /// The place, as it was written the second time.
        named: String,
    },
    /// The bound names somewhere this service has never heard of.
    #[error(
        "questions.may-go is \"{said}\", which is nowhere this alo OS knows; it is one of {every}, and a bound that could not be read is refused rather than treated as unrestricted"
    )]
    NowhereNamedThat {
        /// What the description said.
        said: String,
        /// Every place it could have said.
        every: String,
    },
    /// The bound is a region and no region is named.
    #[error(
        "questions.may-go is \"in-a-region\" and questions.region names none, so there is no region to hold anything to; name it as the organisation says it — \"the EU\", \"Switzerland\""
    )]
    NoRegionNamed,
    /// A region is named beside a bound that has no use for one.
    #[error(
        "questions.region is written beside questions.may-go = \"{may_go}\", which bounds by something other than a region and would ignore it; a key somebody believes is bounding their questions and is not is refused — take it out, or say \"in-a-region\""
    )]
    ARegionThatBoundsNothing {
        /// The bound it was written beside.
        may_go: String,
    },
    /// The description is not the shape a description is.
    #[error("{at} is not a machine description: {why}")]
    NotUnderstood {
        /// The description.
        at: PathBuf,
        /// What the reader said, naming the line and the key.
        why: Box<toml::de::Error>,
    },
    /// The two logins are not two.
    #[error("{0}")]
    NotTwoSides(#[from] NotTwoSides),
    /// A number in the description is not a user or a group.
    #[error("{0}")]
    NotAUser(#[from] NotAUser),
    /// The agent has no name for the grants to be about.
    #[error(
        "agent.name is empty, so no grant could name this machine's agent; give the agent the name its grants are made to"
    )]
    Anonymous,
    /// The agent's name is one this machine makes out to a paired machine.
    ///
    /// `machine:` and an identity is what a grant to a machine down the
    /// corridor is made to (`alo_nearby::Origin::principal`), and an agent
    /// called that would be answered by that machine's grants — a local
    /// agent acting under a pairing nobody made for it. Refused where the
    /// name is read, before anything is opened; `crate::serving` refuses it
    /// again before a turn, for a service handed the name any other way.
    #[error(
        "agent.name is {named}, which is how a grant to a paired machine is spelt, and a local agent may not be called by a machine's name; give the agent a name of its own"
    )]
    NamesAMachine {
        /// What the description said.
        named: String,
    },
    /// A length of time that is no time at all.
    #[error(
        "{what} is 0, and a turn or a proposal that lasts no time at all is refused at the moment it begins rather than served; give it a length in whole seconds"
    )]
    NoTimeAtAll {
        /// The key in the description.
        what: &'static str,
    },
    /// A length of time longer than a turn or a proposal may be.
    #[error(
        "{what} is {seconds} seconds, and the longest either may be is {at_most}; an approval is never a session (CLAUDE.md)"
    )]
    TooLong {
        /// The key in the description.
        what: &'static str,
        /// What it said.
        seconds: u64,
        /// The longest it may be.
        at_most: u64,
    },
    /// A path that is not absolute.
    #[error(
        "{what} is {at}, which is relative to whatever directory alo-agentd happened to be started in; give it a path beginning with /"
    )]
    NotAbsolute {
        /// The key in the description.
        what: &'static str,
        /// What it said.
        at: PathBuf,
    },
}

/// Why this machine cannot be described as having two sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum NotTwoSides {
    /// The person and the agent are one login.
    #[error(
        "the person and the agent are both user {uid}, so the socket would have one door and not two; give the agent a user of its own"
    )]
    OneUser {
        /// The user both were named as.
        uid: u32,
    },
    /// The agent is root.
    #[error(
        "the agent is named as root, which is authority the person themselves does not have (ADR 0001 §2); give the agent an unprivileged user"
    )]
    AgentAsRoot,
}

/// Why there is no socket to listen on.
///
/// In every one of these, nothing is listening and no socket belonging to
/// anybody else has been removed.
#[derive(Debug, Error)]
pub enum NotBound {
    /// The machine would not say who this process is running as.
    #[error("could not tell who alo-agentd is running as: {0}")]
    NotAUser(#[from] NotAUser),
    /// The port presence advertises, or the socket discovery is answered on,
    /// could not be bound.
    ///
    /// Discovery setup failed, or no TCP listener bound and no retryable port
    /// conflict has a kernel let-go subscription. A port held by another program
    /// in both families can instead wait for that notification while discovery
    /// and the person's door serve. Presence names the protocol's port, not the
    /// identity of whoever happens to hold it.
    #[error("could not bind {what}: {why}")]
    NoWire {
        /// Which of the two.
        what: &'static str,
        /// What the machine said.
        why: std::io::Error,
    },
    /// This process is not the user it was told the person is.
    #[error(
        "alo-agentd is running as user {us} but was told the person is user {told}; it must run as the person it opens the person's door for (ADR 0001 §2)"
    )]
    NotThePerson {
        /// The user this process is really running as.
        us: u32,
        /// The user it was told the person is.
        told: u32,
    },
    /// The directory every person's door goes in is not on this machine.
    ///
    /// ADR 0017 gives it to the image, so this is a machine that booted without
    /// it rather than one nobody has set up: the daemon says which directory and
    /// who makes it, and makes nothing.
    #[error(
        "{at} is not there, and alo-agentd does not create it; the image makes it at boot through tmpfiles.d, 0755 and owned by root, and every person's socket goes in a directory of their own beneath it (ADR 0017)"
    )]
    NoParent {
        /// The directory the image makes.
        at: PathBuf,
    },
    /// The directory the socket goes in could not be made.
    #[error("could not make the directory {at} for the socket: {why}")]
    NoDirectory {
        /// Where it would have gone.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
    /// Something is at that path and it is not a directory.
    #[error(
        "{at} is not a directory; move whatever is there, and the socket will be made beside it"
    )]
    NotADirectory {
        /// What is in the way.
        at: PathBuf,
    },
    /// The directory is a symbolic link, so where the socket really goes is
    /// whatever the link says today.
    #[error(
        "{at} is a symbolic link, so where the socket would really go is decided by whoever can change the link; make it a directory"
    )]
    ALink {
        /// The link.
        at: PathBuf,
    },
    /// The directory belongs to somebody else.
    #[error(
        "{at} belongs to user {owner}, who could replace the socket in it and be talked to instead of alo-agentd; give the person a directory of their own"
    )]
    SomebodyElses {
        /// The directory.
        at: PathBuf,
        /// Who owns it.
        owner: u32,
    },
    /// Whatever is at the path could not be looked at.
    #[error("could not read {at}: {why}")]
    Unreadable {
        /// The path.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
    /// The path could not be handed to the agent's group.
    #[error(
        "could not give {at} to group {group}: {why}; the person alo-agentd runs as has to be a member of that group"
    )]
    NotOurGroup {
        /// The path.
        at: PathBuf,
        /// The group it was to be handed to.
        group: u32,
        /// What the machine said.
        why: std::io::Error,
    },
    /// The permissions could not be set.
    #[error("could not set the permissions on {at}: {why}")]
    NotShutTo {
        /// The path.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
    /// Another daemon answered on that socket.
    #[error(
        "something is already listening on {at}; stop the alo-agentd that is running before starting another"
    )]
    AlreadyRunning {
        /// The socket.
        at: PathBuf,
    },
    /// Something that is not a socket is where the socket goes.
    #[error(
        "{at} is not a socket, and alo-agentd will not delete a file it did not make; move it out of the way"
    )]
    NotOurSocket {
        /// What is in the way.
        at: PathBuf,
    },
    /// A socket nobody is listening on could not be removed.
    #[error("nothing is listening on the socket {at} and it could not be removed either: {why}")]
    NotRemoved {
        /// The socket.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
    /// The socket could not be bound.
    #[error("could not listen on {at}: {why}")]
    NotBoundTo {
        /// The socket.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
}

/// Why a connection will not be served.
#[derive(Debug, Error)]
pub enum NotACaller {
    /// The connection could not be accepted at all.
    #[error("could not accept a connection: {why}")]
    NotAccepted {
        /// What the machine said.
        why: std::io::Error,
    },
    /// The kernel would not say who was at the other end — so nobody is
    /// served, because who is calling is the whole of what the door decides on.
    #[error("the kernel would not say who is at the other end of a connection: {why}")]
    NotAsked {
        /// What the machine said.
        why: std::io::Error,
    },
    /// What the kernel said was not a user.
    #[error("the kernel answered with something that is not a user: {0}")]
    NotAUser(#[from] NotAUser),
    /// Somebody who is neither the person nor the agent.
    #[error(
        "user {uid} is neither the person nor the agent on this machine, so the connection was closed without an answer"
    )]
    Stranger {
        /// Who it was.
        uid: u32,
    },
}

impl NotACaller {
    /// Whether this is one connection going wrong rather than the machine.
    ///
    /// Only a stranger. A machine that would not accept, a kernel that would
    /// not say who is calling and a number that is not a user are all the
    /// machine, and a service that carried on through them would be one
    /// answering the door without knowing which door it is — which is the whole
    /// of what [`crate::Sides`] decides.
    ///
    /// It is a method rather than a `matches!` at the one place that asks,
    /// because the day a fourth way of not being a caller is added, this is
    /// where somebody has to answer whether the service lives through it.
    #[must_use]
    pub const fn is_only_this_connection(&self) -> bool {
        matches!(self, Self::Stranger { .. })
    }
}

/// Why a connection cannot go on being read.
///
/// All three end the connection, and two of them are **answered in words
/// first**: `docs/contracts/daemon-protocol.md` says a message that is not
/// acted on is refused and never dropped, and a line this service cannot go on
/// reading is still a message somebody sent. The words are
/// `alo_protocol::NotUnderstood`'s rather than this crate's — see
/// [`NotHeard::what_to_say`] — so nothing here is a sentence a person reads.
#[derive(Debug, Error)]
pub enum NotHeard {
    /// A line with no ending inside the bound this machine reads to.
    #[error(
        "a message of {was} bytes arrived with no line ending in it; send one message per line"
    )]
    TooLong {
        /// How much was read before the read gave up.
        was: usize,
    },
    /// Bytes that are not text.
    #[error("a message arrived that is not text; send UTF-8")]
    NotText,
    /// The machine would not read or write the connection.
    #[error("a connection could not be read or answered on: {0}")]
    Broken(std::io::Error),
}

/// Why the service stopped.
///
/// Every one of these is **the machine** rather than a client: a stranger, a
/// message that is not a request and a caller that hangs up mid-message are all
/// served and survived, and none of them reaches this type.
#[derive(Debug, Error)]
pub enum NotServed {
    /// No task may start with a guessed or reused identity.
    #[error("the system could not assign a task identifier")]
    NoTaskIdentity,
    /// A turn could not be begun, so the connection that arrived cannot be
    /// served and neither can the next one.
    ///
    /// The grant an invocation makes is the one thing a turn cannot start
    /// without, and nothing about the next agent would be different.
    #[error(
        "a turn could not be begun for the agent this machine has: {why:?}; check the agent's name and the grants it holds"
    )]
    NoTurn {
        /// What the capability model said.
        why: alo_capability::GrantError,
    },
    /// The kernel would not wait on the socket and its connections.
    #[error("could not wait on the socket and its connections: {why}")]
    NotWaiting {
        /// What the machine said.
        why: std::io::Error,
    },
    /// A connection could not be taken, for a reason that is not one caller.
    #[error("could not take a connection: {0}")]
    NotTaken(#[from] NotACaller),
    /// Something happened and there is no record of it.
    ///
    /// The one refusal here that is a promise rather than a fault. `CLAUDE.md`
    /// asks that every execution and every refusal leaves a record, and a
    /// service that went on acting once it could not write one would be doing
    /// exactly what that sentence exists to prevent. What is wrong is on the
    /// disk and `alo-keeping` has already said what; this is the service
    /// refusing to be the thing that carries on regardless.
    #[error(
        "something happened on this machine and could not be written down, so nothing further will be done; make room on the disk holding the record and start alo-agentd again"
    )]
    NothingIsWrittenDown,
    /// A thread went into a turn's boundary and could not be brought back out.
    ///
    /// The second refusal here that is a promise rather than a fault, and it is
    /// the worse of the two. There is a thread in this process inside a control
    /// group belonging to a turn that has ended, so the kernel refuses it
    /// everything outside a grant that no longer exists — which fails closed,
    /// and is why `alo-bounding` leaves it in there rather than taking the
    /// kernel's entry away underneath it. A service that carried on would be a
    /// service leaking a thread per turn into a boundary nobody can lift.
    #[error(
        "a thread of this service went into a turn's boundary and could not be brought back out, so nothing further will be done; the reason is above, and alo-agentd has to be started again"
    )]
    AThreadIsInsideATurn,
    /// The network's door onto the machine could not be made.
    ///
    /// A turn or a change that would last no time or more than a day, which
    /// the description already refused; answered rather than assumed away,
    /// because the door is made from the same two numbers.
    #[error("the network's door could not be opened: {0}")]
    NoDoorway(#[from] alo_corridor::NotADoorway),
    /// The agent this machine has is called by a machine's name.
    ///
    /// `crate::Described` refuses it where the name is read; this is the
    /// same refusal at the door, for a service handed the name any other
    /// way, so that no turn is ever begun for an agent that would be
    /// answered by a paired machine's grants.
    #[error(
        "this machine's agent is called {named}, which is how a grant to a paired machine is spelt; no turn is begun for it"
    )]
    AnAgentNamedAMachine {
        /// The name.
        named: String,
    },
    /// The port presence advertises would not accept, or the discovery
    /// socket would not read: the machine's, not a message's.
    ///
    /// A message that could not be read or answered is one connection and
    /// is survived; this is the listener itself refusing, after `poll` said
    /// somebody was there, which a service cannot go on from without spinning.
    #[error("the port presence advertises could not be served on: {0}")]
    TheWire(alo_nearby::NotNearby),
    /// A remote turn could not begin and took the machine with it.
    ///
    /// `alo_corridor::Judged::NotBegun` has already ended the service by the
    /// time this could be answered; it is here so that the road that hands
    /// the machine back has a sentence for a state it should never see.
    #[error(
        "the machine was lost when a remote turn could not begin, so nothing further will be done; alo-agentd has to be started again"
    )]
    TheMachineWasLost,
}

/// Why what a person granted was not read again.
///
/// English, like everything else here, and for the same reason: the person in
/// front of the machine is told **one** sentence
/// (`crate::rereading::what_to_say`), because there is one thing for them to do
/// about all of these — nothing. Which of them it was is read out of a service
/// log by whoever goes and looks at the file, and both of these name it.
///
/// **The grants are untouched in both.** A refusal here leaves the service
/// serving under exactly the list it already had, which is what stops a machine
/// forgetting what was granted because somebody chmodded a file.
#[derive(Debug, Error)]
pub enum NotReadAgain {
    /// The file is there and is not one to believe, or will not read.
    ///
    /// Carried whole from `alo-remembering` rather than reworded: that crate
    /// already names the file and says what was wrong with it, and a second
    /// sentence here would be a second account of one fact.
    #[error("what is granted was not read again: {0}")]
    NotBelievable(#[from] alo_remembering::NotRemembered),
    /// The list read back holds the handle this turn's own grant is under.
    ///
    /// A grant an invocation made is not in the file and is carried across the
    /// replacement under the handle it already has, so that the turn can give it
    /// back. A file that has handed that handle to something else is refused
    /// rather than merged — see `crate::rereading`.
    #[error(
        "what is granted was not read again: {0}; the list on the disk uses a handle this turn's own grant is under, so nothing was replaced"
    )]
    ATurnsOwnGrant(String),
}

/// Why this machine advertises no workspace, although a file says it hosts one.
///
/// English, read out of a service log by whoever installed the workspace
/// server — which is `crate::hosting`'s file and the package that wrote it.
/// **None of these stops the service**: a machine whose workspace file cannot
/// be believed is still a machine to serve the person at, and it advertises
/// no workspace rather than one somebody else could have named. Every arm names
/// the thing to go and change.
#[derive(Debug, Error)]
pub enum NotHosting {
    /// The path is a symbolic link.
    #[error(
        "{} is a symbolic link, and which workspace this machine hosts is read only from the \
         file itself; no workspace is advertised",
        at.display()
    )]
    ALink {
        /// Where the link is.
        at: PathBuf,
    },
    /// Something is at the path, and it is not a file.
    #[error("{} is not a file; no workspace is advertised", at.display())]
    NotAFile {
        /// Where it is.
        at: PathBuf,
    },
    /// The file belongs to somebody other than root.
    #[error(
        "{} belongs to uid {owner}, and which workspace this machine hosts is believed only from \
         root, which installs the server; no workspace is advertised",
        at.display()
    )]
    NotRoots {
        /// Where it is.
        at: PathBuf,
        /// Who owns it.
        owner: u32,
    },
    /// The file can be written by its group or by the world.
    #[error(
        "{} is writable by its group or by anyone (mode {mode:o}), so somebody other than root \
         could say what this machine advertises; no workspace is advertised",
        at.display()
    )]
    WritableByOthers {
        /// Where it is.
        at: PathBuf,
        /// The mode it has.
        mode: u32,
    },
    /// The file would not read.
    #[error("{} could not be read: {why}; no workspace is advertised", at.display())]
    NotRead {
        /// Where it is.
        at: PathBuf,
        /// What the machine said.
        why: std::io::Error,
    },
    /// The file is not TOML at all.
    #[error("{} is not TOML: {why}; no workspace is advertised", at.display())]
    NotTheShape {
        /// Where it is.
        at: PathBuf,
        /// What would not parse, in the parser's words.
        why: String,
    },
    /// The file carries a key that is not `port`.
    #[error(
        "{} carries `{key}`, and the one key it may carry is `port`; no workspace is advertised",
        at.display()
    )]
    AnotherKey {
        /// Where it is.
        at: PathBuf,
        /// The key that is not on the list.
        key: String,
    },
    /// The file does not say which port.
    #[error("{} does not say `port`; no workspace is advertised", at.display())]
    NoPort {
        /// Where it is.
        at: PathBuf,
    },
    /// `port` is not a whole number.
    #[error(
        "`port` in {} is `{said}`, which is not a whole number; no workspace is advertised",
        at.display()
    )]
    NotANumber {
        /// Where it is.
        at: PathBuf,
        /// What it says instead, as TOML spells it.
        said: String,
    },
    /// `port` is a number no TCP port has.
    #[error(
        "`port` in {} is {port}, and a port is from 1 to 65535; no workspace is advertised",
        at.display()
    )]
    NotAPort {
        /// Where it is.
        at: PathBuf,
        /// The number it says.
        port: i64,
    },
    /// `port` is the port this machine's own wire answers on.
    #[error(
        "`port` in {} is {port}, which is the port alo-agentd itself answers proposals, verbs and \
         questions on, not a workspace's; no workspace is advertised",
        at.display()
    )]
    TheWiresOwnPort {
        /// Where it is.
        at: PathBuf,
        /// The port.
        port: u16,
    },
}

/// Why there is no service on this machine.
///
/// The process's own refusal, and the one type that gathers the others: a
/// process ends in exactly one of these, so this is what a service log holds
/// when `alo-agentd` did not come up. Every one of them leaves nothing running
/// — no socket bound, no turn begun, nothing written down — which is what makes
/// a failed start safe to retry rather than something to clean up after.
///
/// It is **not** how a running service reports trouble. A stranger at the door,
/// a message that is not a request and a caller that hangs up are all served
/// and survived, and [`NotServed`] is the narrower type for the ones that end a
/// service that had already started.
#[derive(Debug, Error)]
pub enum NotStarted {
    /// The machine would not say who this process is running as.
    #[error("could not tell who alo-agentd is running as: {0}")]
    NotAUser(#[from] NotAUser),
    /// This process is root.
    ///
    /// ADR 0001 §2, and the check `crate::side` deliberately left here:
    /// refusing a *number in a file* that says the agent is root is one thing,
    /// and it has been done since item 21e. This is the other — a process that
    /// really is root, whatever any file says.
    #[error(
        "alo-agentd is running as root, and it holds a person's authority rather than a machine's (ADR 0001 §2); start it as a user service of the signed-in person"
    )]
    AsRoot,
    /// This process was started into somebody else's session.
    ///
    /// `crate::session` is the whole argument. The short of it: the daemon runs
    /// as the person and the session it is given is meant to be theirs, so a
    /// variable naming another login's runtime directory or bus is a machine
    /// wired wrongly — and the one thing it must never do is go on and use it.
    #[error(
        "alo-agentd was started with {variable}={named}, which is not the session of user {person}, whose agent this service is — that session is at {theirs}; start it from the person's own user manager rather than pointing it at another login's session"
    )]
    NotThePersonsSession {
        /// Which variable said it.
        variable: &'static str,
        /// What the variable said.
        named: String,
        /// Whose session this service is.
        person: u32,
        /// What the variable would have to say.
        theirs: String,
    },
    /// This machine's description was not believed.
    #[error("{0}")]
    NotDescribed(#[from] NotDescribed),
    /// alo OS's own words contradict each other.
    ///
    /// Not this machine's fault and not fixable on it — see
    /// `alo_saying::NotCollected`.
    #[error("{0}")]
    NotCollected(#[from] alo_saying::NotCollected),
    /// This crate's own three strings could not be added to the machine's
    /// vocabulary.
    #[error("alo-agentd's own words could not be declared: {0}")]
    NotDeclared(#[from] crate::words::WordsError),
    /// There is no record to write what happens down in.
    ///
    /// The one refusal here that is not this crate's English, and the reason
    /// the vocabulary is loaded before the record is opened: `alo-keeping`
    /// already words a record that will not open, and a second sentence written
    /// here would be this file disagreeing with the one a person is shown.
    #[error(
        "nothing that happens on this machine could be written down: {said}; alo-agentd will not run without a record"
    )]
    NoRecord {
        /// What `alo-keeping` said, in the language this machine loaded.
        said: String,
    },
    /// The grants this machine kept could not be believed.
    ///
    /// Not *there are no grants* — a machine nobody has picked a folder on yet
    /// starts perfectly well and refuses everything an agent asks for, in the
    /// grants' own words. This is a grants file that exists and is not one:
    /// somebody else's, writable by somebody else, a link, or edited into a
    /// shape `alo-capability` will not make a grant from.
    ///
    /// It stops the process for the reason a description that will not parse
    /// does. Whoever can write that file says what this machine's agent may
    /// reach, and a daemon that went on under an empty list would make
    /// *somebody tampered with your grants* look exactly like *you have not
    /// granted anything yet*.
    #[error(
        "the grants this machine kept could not be believed: {why}; alo-agentd will not serve under a list of grants it cannot read"
    )]
    NoGrants {
        /// What `alo-remembering` said about the file.
        why: String,
    },
    /// The grants this machine kept in one file could not be made a person's.
    ///
    /// The one move in `alo_remembering::whose`, run before any grant is read: a
    /// machine installed before
    /// `docs/decisions/0088-a-machines-grants-belong-to-a-person.md` keeps
    /// `/var/lib/alo/grants.toml`, with no person in it, and this is the step to
    /// a file of the person's own.
    ///
    /// **Not *there was nothing to move*, and not *this machine could not tell
    /// whose they were*.** Both of those are ordinary machines and neither stops
    /// anything: the first is every machine installed since, and the second
    /// moves nothing, says so in a file beside the folder, and lets the person
    /// start with no grants — which is the only answer ADR 0001 §3 permits. This
    /// is the move itself failing: a folder that is not there, an old file this
    /// machine would not believe, a new one it could not write.
    ///
    /// It stops the process for [`NotStarted::NoGrants`]'s reason, one step
    /// earlier. A daemon that went on would serve under whichever of the two
    /// files it happened to find, and *your grants did not move* would look
    /// exactly like *you have not granted anything yet*.
    #[error(
        "the grants this machine kept could not be made this person's: {why}; alo-agentd will not serve under grants it cannot say the owner of"
    )]
    GrantsNotMoved {
        /// What `alo-remembering` said about the move.
        why: String,
    },
    /// The pairings this machine kept could not be believed.
    ///
    /// The same refusal as [`NotStarted::NoGrants`] about the other file in
    /// that folder, for the same reason: whoever can write it says which
    /// machines may ask this one, and a daemon that went on paired with
    /// nothing would make *somebody tampered with your pairings* look exactly
    /// like *you have not paired with anything yet*. A machine that has
    /// simply never paired starts perfectly well.
    #[error(
        "the pairings this machine kept could not be believed: {why}; alo-agentd will not serve under a list of pairings it cannot read"
    )]
    NoPairings {
        /// What `alo-remembering` said about the file.
        why: String,
    },
    /// The names this person gave the machines this one is paired with are
    /// there and could not be believed.
    ///
    /// Stopped on for the pairings' reason: whoever could write that file could
    /// put one machine's name on another machine's evidence, and a service that
    /// shrugged would make *somebody edited your names* look like *you named
    /// nothing*. No file at all is a person who has named nothing, and starts.
    #[error(
        "the names this machine kept for the machines it is paired with could not be believed: {why}; alo-agentd will not serve under names it cannot read"
    )]
    NoMachineNames {
        /// What `alo-remembering` said about the file.
        why: String,
    },
    /// The socket could not be put where it belongs.
    #[error("{0}")]
    NotBound(#[from] NotBound),
    /// The verbs this machine offers could not be declared.
    ///
    /// Holds `alo-turn`'s own type rather than one family's, so the message
    /// names which family refused. It was `alo_files::Declaring` until
    /// 2026-10-13, when there was only one family and the question had no
    /// answer to get wrong.
    #[error("the verbs this machine can carry out could not be declared: {0}")]
    NoVerbs(#[from] alo_turn::TheVerbsWouldNotDeclare),
    /// The catalogue built into this image does not hold.
    ///
    /// English rather than a word from the vocabulary, and for the reason
    /// `alo-models` gives its own `CatalogueError`: the catalogue is a file
    /// signed with the release, so whoever reads this is fixing that file
    /// rather than using the machine. A service that started without one would
    /// be a service that cannot say which models it offers while looking
    /// perfectly healthy.
    #[error(
        "the model catalogue built into this image does not hold: {why}; it is shipped with the release, so this is a build to fix rather than a machine"
    )]
    NoCatalogue {
        /// What `alo-models` said about the file.
        why: String,
    },
    /// There is no boundary to run a turn's work inside.
    ///
    /// ADR 0015's *a turn whose boundary cannot be applied does not run*, asked
    /// of the service rather than of one turn: everything a machine could not
    /// do about it is the same on the next turn as on this one, so a daemon that
    /// started anyway would be a daemon refusing everything an agent asked for
    /// while looking perfectly healthy. What is wrong is underneath the daemon —
    /// a kernel that publishes no type information, one whose security modules
    /// do not include `bpf`, or a service with no control group subtree of its
    /// own — and `docs/hardware.md` has the three checks in the order they fail
    /// in.
    #[error(
        "a turn's work cannot be bounded on this machine: {why}; alo-agentd will not run without a boundary, because a turn that cannot be bounded does not run (ADR 0015)"
    )]
    NoBoundary {
        /// What `alo-bounding` said, in English, for whoever is standing this
        /// machine up.
        why: String,
    },
    /// There is no way to ask this service to stop.
    #[error(
        "could not make the pair a stop arrives on: {why}; alo-agentd is not started without one, because a service that cannot be asked to stop can only be killed"
    )]
    NoStop {
        /// What the machine said.
        why: std::io::Error,
    },
    /// `SIGTERM` could not be made to ask the service to stop.
    #[error(
        "could not arrange for SIGTERM to stop alo-agentd: {why}; without it a stop would kill the service mid-turn"
    )]
    NoHandler {
        /// What the machine said.
        why: std::io::Error,
    },
    /// The service started and then stopped for a reason that is the machine's.
    #[error("{0}")]
    NotServed(#[from] NotServed),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A refusal names the thing somebody has to go and change.** Every one
    /// of these is read by a person on call at an hour they did not choose, and
    /// a path or a number they can act on is the difference between a fix and
    /// an investigation.
    #[test]
    fn every_refusal_names_what_to_go_and_change() {
        let said = NotBound::SomebodyElses {
            at: PathBuf::from("/run/alo/1000"),
            owner: 1001,
        }
        .to_string();
        assert!(said.contains("/run/alo/1000"));
        assert!(said.contains("1001"));

        let said = NotTwoSides::OneUser { uid: 1000 }.to_string();
        assert!(said.contains("1000"));

        let said = NotACaller::Stranger { uid: 65534 }.to_string();
        assert!(said.contains("65534"));
    }

    /// **And so does every refusal about the description**, which is read by
    /// the same person at the same hour: the file, the number, and the key.
    #[test]
    fn every_refusal_about_a_description_names_what_to_go_and_change() {
        let said = NotDescribed::SomebodyElses {
            at: PathBuf::from("/etc/alo/agentd.toml"),
            owner: 1001,
        }
        .to_string();
        assert!(said.contains("/etc/alo/agentd.toml"), "{said}");
        assert!(said.contains("1001"), "{said}");

        let said = NotDescribed::Loose {
            at: PathBuf::from("/etc/alo/agentd.toml"),
            mode: 0o666,
        }
        .to_string();
        assert!(said.contains("0666"), "{said}");

        let said = NotDescribed::NotAbsolute {
            what: "record.path",
            at: PathBuf::from("record"),
        }
        .to_string();
        assert!(said.contains("record.path"), "{said}");
    }

    /// **A missing `/run/alo` says who makes it**, because whoever reads it is
    /// looking at a machine that booted without something the image was meant to
    /// put there — and *no such file or directory* would send them to the daemon
    /// instead (ADR 0017).
    #[test]
    fn a_missing_root_names_the_directory_and_who_makes_it() {
        let said = NotBound::NoParent {
            at: PathBuf::from("/run/alo"),
        }
        .to_string();
        assert!(said.contains("/run/alo"), "{said}");
        assert!(said.contains("tmpfiles.d"), "{said}");
        assert_ne!(
            said,
            NotBound::NoDirectory {
                at: PathBuf::from("/run/alo/1000"),
                why: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            }
            .to_string(),
            "the image's directory and the person's are two things to go and change"
        );
    }

    /// The two logins and the two numbers that are not users travel into a
    /// description's refusal as themselves, so what a reader is told about the
    /// file is what `crate::side` and `crate::caller` already said.
    #[test]
    fn what_the_logins_refused_is_carried_into_the_description() {
        let refused = NotDescribed::from(NotTwoSides::OneUser { uid: 1000 });
        assert!(refused.to_string().contains("1000"), "{refused}");

        let refused = NotDescribed::from(NotAUser::NoSuchGroup);
        assert!(refused.to_string().contains("group"), "{refused}");
    }

    /// A number that is not a user arrives at a connection as a refusal of that
    /// connection, rather than as something a caller could be served under.
    #[test]
    fn a_number_that_is_not_a_user_refuses_the_connection() {
        let refusal = NotACaller::from(NotAUser::NoSuchUser);
        assert!(matches!(
            refusal,
            NotACaller::NotAUser(NotAUser::NoSuchUser)
        ));
    }

    /// The two configuration refusals say which of the two sides is wrong,
    /// because *the agent is root* and *both are one login* are different
    /// mornings for whoever is reading them.
    #[test]
    fn the_two_configuration_refusals_are_told_apart() {
        assert_ne!(
            NotTwoSides::AgentAsRoot.to_string(),
            NotTwoSides::OneUser { uid: 0 }.to_string()
        );
        assert!(NotTwoSides::AgentAsRoot.to_string().contains("ADR 0001"));
    }

    /// **A stranger is the only one connection here**, and every other way of
    /// not being a caller stops the service. A machine that would not say who
    /// is calling cannot answer the door at all, because which door it is *is*
    /// who is calling — so carrying on would be serving somebody unidentified.
    #[test]
    fn only_a_stranger_is_one_connection_rather_than_the_machine() {
        assert!(NotACaller::Stranger { uid: 65534 }.is_only_this_connection());

        for why in [
            NotACaller::NotAccepted {
                why: std::io::Error::from(std::io::ErrorKind::ConnectionAborted),
            },
            NotACaller::NotAsked {
                why: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            },
            NotACaller::NotAUser(NotAUser::NoSuchUser),
        ] {
            assert!(!why.is_only_this_connection(), "{why}");
        }
    }

    /// **A service that stopped says which kind of thing stopped it**, because
    /// *make room on the disk* and *give the agent a name the grants know* send
    /// whoever is on call to two different places.
    #[test]
    fn a_service_that_stopped_says_what_to_go_and_change() {
        let said = NotServed::NothingIsWrittenDown.to_string();
        assert!(said.contains("written down"));
        assert!(said.contains("disk"), "{said}");

        let said = NotServed::NotTaken(NotACaller::Stranger { uid: 65534 }).to_string();
        assert!(said.contains("65534"), "{said}");
    }

    /// **A line that cannot be read says how much arrived**, which is what
    /// tells whoever is looking at it apart from a client sending nothing at
    /// all.
    #[test]
    fn a_line_that_could_not_be_read_says_how_much_of_it_there_was() {
        let said = NotHeard::TooLong { was: 1_048_577 }.to_string();
        assert!(said.contains("1048577"), "{said}");
        assert_ne!(said, NotHeard::NotText.to_string());
    }

    /// **A process that did not start says what to go and change too**, and
    /// each of these is a different place to go: a service file, a disk, a
    /// kernel that would not take a handler.
    #[test]
    fn a_process_that_did_not_start_says_what_to_go_and_change() {
        let said = NotStarted::AsRoot.to_string();
        assert!(said.contains("root"), "{said}");
        assert!(said.contains("user service"), "{said}");

        let said = NotStarted::NoRecord {
            said: "there is no room left on the disk holding the record".to_owned(),
        }
        .to_string();
        assert!(said.contains("no room left"), "{said}");

        let said = NotStarted::NoHandler {
            why: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        }
        .to_string();
        assert!(said.contains("SIGTERM"), "{said}");
    }

    /// **What a process gathers, it carries whole.** Every refusal it did not
    /// make itself reaches the service log as the sentence whoever made it
    /// wrote — the rule the rest of this workspace keeps about a person's
    /// language, asked here about the one reader who has none.
    #[test]
    fn a_process_carries_the_refusal_somebody_else_made() {
        let stranger = NotACaller::Stranger { uid: 65534 };
        let inside = NotServed::NotTaken(stranger).to_string();
        assert_eq!(
            NotStarted::NotServed(NotServed::NotTaken(NotACaller::Stranger { uid: 65534 }))
                .to_string(),
            inside
        );

        let missing = NotBound::NoParent {
            at: PathBuf::from("/run/alo"),
        };
        assert_eq!(
            NotStarted::NotBound(NotBound::NoParent {
                at: PathBuf::from("/run/alo")
            })
            .to_string(),
            missing.to_string()
        );
    }
}
