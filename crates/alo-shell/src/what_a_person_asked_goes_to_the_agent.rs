//! **The join**: what a person typed leaves this process and an answer comes
//! back.
//!
//! Enter in the Dock's composer has recorded a request and opened a task window
//! since `the_composer_a_person_types_in` was written. **Nothing sent it
//! anywhere.** `direct_desktop`'s frame loop drained the request, made a window
//! for it, and that was the end of the road — so a person could ask and watch a
//! window open with nothing behind it.
//!
//! [ADR 0109](../../../docs/decisions/0109-a-persons-words-reach-the-agent-through-a-socket-systemd-opens-as-the-agent.md)
//! decided where it goes: a socket the person's group may open, which systemd
//! accepts and hands to one `alo-agent` running as **the agent's own user** —
//! the thing neither this process nor the daemon may do, because the shell runs
//! as the person and `alo-agentd` refuses to run as root.
//!
//! # Nothing here waits, and that is the whole shape of the file
//!
//! A turn is a model thinking and takes seconds. This is read from a compositor's
//! frame loop, so writing and waiting here would stop every window on the
//! machine from drawing until a provider answered.
//!
//! So each request is **handed to a thread of its own**: it connects, writes the
//! request, waits as long as it likes, and posts what came back down a channel.
//! The loop asks `TheAgentsDoor::whatever_came_back` once a frame, which never
//! blocks and usually answers with nothing.
//!
//! One thread per request is right rather than thrifty: ADR 0109 makes one
//! connection one process one turn on the other side too, so a pool here would
//! be a pool of things each waiting on its own turn anyway.
//!
//! # What this does not do
//!
//! **It does not approve anything.** What comes back is words — a sentence
//! waiting, an answer, or a refusal — and a change still waits on the person's
//! own door where every other one does.
//!
//! **It does not decide which model answers.** That is the daemon's, from the
//! person's settings (ADR 0008), and this never learns which one it was.
//!
//! **And it never names the agent's user.** The socket's mode is what decides
//! who may open it, and `SO_PEERCRED` on the other side is what tells the agent
//! whose words these are. Nothing on this wire carries an identity.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::time::Duration;

use alo_instructing::{TheConversationSoFar, ThePersonsFolders, TheWindowOffered};

use crate::what_the_agent_may_reach::WhatTheAgentMayReach;

/// Where a person's words are handed to their agent.
///
/// Part of ADR 0109's published arrangement, and the same path
/// `alo-asking.socket` listens on. Spelt here rather than read from the unit
/// because a compositor must not parse systemd's files to learn a filename —
/// and `tests/the_composer_reaches_the_agent.rs` holds this constant to the
/// unit, so the two cannot drift.
pub const WHERE_WORDS_GO: &str = "/run/alo-asking/socket";

/// How long one request may wait before this gives up on the machine.
///
/// Longer than a model takes and shorter than for ever. `alo-agent`'s own
/// patience at the daemon is five minutes, so this is that and a little: a
/// shorter one here would make this file the thing that decides how long a
/// model may take, which is `alo-models`' to decide.
const PATIENCE: Duration = Duration::from_secs(330);

/// Who asked, so an answer reaches the thing waiting for it.
///
/// **Two, since 2026-10-18.** It was `WhichTask` alone, and the order recorded
/// that widening it *cannot be built alone* because nothing would ever
/// construct a second arm. The owner's decision that an explanation comes
/// through the agent is what constructs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhoAsked {
    /// A task window the person opened from the Dock's composer.
    ATaskWindow(crate::the_tasks_a_person_opened::WhichTask),
    /// alo's own terminal, which asked what a command would do before it ran.
    ///
    /// **No identifier, because there is one terminal.** When there are more,
    /// this takes one — and a variant that carried a number nothing could check
    /// would be worse than adding it then.
    TheTerminal,
}

/// One socket lives for the whole request, including approval pauses. Linux
/// keeps its cookie stable across duplicate descriptors. It stays in memory
/// and carries no authority. Never guess an identity when the lookup fails.
#[derive(Debug, Default)]
struct Reports {
    /// Local identity for deduplicating step numbers across continuations.
    request: Option<u64>,
    /// Only complete records from the agent, separate from conversation text.
    actions: Vec<String>,
}

impl Reports {
    /// Apply even when Stop raced the reply or a later read failed.
    fn record(self, task: &mut alo_tasks::ATask) {
        use crate::an_answer_goes_off_the_frame::install_observation;
        use alo_protocol::what_the_agent_says_back::{ActionOutcome, OutcomeReport};
        let Some(request) = self.request else { return };
        // A continuation may arrive on a cloned descriptor. The task owns
        // the accepted prefix across all readers of this socket.
        let mut next = task.automatic_steps_for(request);
        for line in self.actions {
            let Some(report) = OutcomeReport::read(&line, next) else {
                continue;
            };
            match report.outcome {
                ActionOutcome::Execution(status) => {
                    let outcome = match status {
                        alo_protocol::ExecutionStatus::Completed => {
                            alo_tasks::ActionOutcome::Completed
                        }
                        alo_protocol::ExecutionStatus::Failed => alo_tasks::ActionOutcome::Failed,
                        alo_protocol::ExecutionStatus::Unknown => alo_tasks::ActionOutcome::Unknown,
                    };
                    task.automatic_action(request, report.step, report.sentence, outcome);
                }
                ActionOutcome::InstallerCompleted(observation) => {
                    let check = install_observation(observation);
                    task.automatic_install(request, report.step, report.sentence, check);
                }
            }
            next += 1;
        }
    }
}

/// What came back for one request.
///
/// **Not `Clone` and not compared whole**, because it can carry the request's
/// socket, which is neither: one request has one line to its agent, and a copy
/// of it would be a second person able to end that agent's turn.
#[derive(Debug)]
pub struct WhatCameBack {
    /// Reports remain local to the task that made this request.
    reports: Reports,
    /// Who asked, so an answer reaches the thing waiting for it.
    pub who: WhoAsked,
    /// What the agent said, in the person's own language already — every
    /// sentence it carries was worded by the crate that owns it.
    pub said: String,
    /// Whether this is the machine failing rather than an answer.
    ///
    /// Told apart because a person reads them differently: an answer belongs in
    /// the conversation, and *this machine could not be asked* belongs beside it
    /// as something wrong with the machine.
    pub the_machines_fault: bool,
    /// The socket this request was asked on, still open, when the agent
    /// answered.
    ///
    /// **It keeps the agent's turn alive.** An agent that proposed a change
    /// holds its turn — and the change in it — until this closes, and then
    /// leaves (`alo_agent::holding_the_turn`). So it is kept while the question
    /// is on the person's screen and dropped once they have answered; dropped
    /// at once, which is what happens to it for any other answer, it lets an
    /// agent with nothing waiting go immediately.
    pub the_turn: Option<UnixStream>,
    /// **Whether the person stopped this request**, and the agent has now
    /// gone: the one moment the window may say *stopped* (ADR 0139).
    pub stopped: bool,
    /// **Whether the agent paused its reply for the person's answer** and will
    /// go on after it (`docs/contracts/asking-socket.md`, *The turn goes on
    /// after an answer*): it ended what it said with
    /// `alo_protocol::what_the_agent_says_back::THE_REPLY_WAITS` and kept its
    /// side open. False for an agent that ended its reply by closing its side.
    pub the_turn_goes_on: bool,
}

impl WhatCameBack {
    /// Stop may have been pressed after the worker posted its reply.
    pub(crate) fn stop_requested(&self, local: Option<&alo_tasks::Stopping>) -> bool {
        self.stopped || matches!(local, Some(alo_tasks::Stopping::Asked))
    }

    /// Route evidence before handling a Stop, a new approval or a final reply.
    pub(crate) fn record_reports(
        &mut self,
        tasks: &mut crate::the_tasks_a_person_opened::TheTasks,
    ) {
        if let WhoAsked::ATaskWindow(which) = self.who
            && let Some(task) = tasks.the_mut(which)
        {
            std::mem::take(&mut self.reports).record(task);
        }
    }

    /// A request the person stopped, after the agent went.
    pub(crate) fn stopped(who: WhoAsked) -> Self {
        Self {
            who,
            said: String::new(),
            the_machines_fault: false,
            the_turn: None,
            stopped: true,
            the_turn_goes_on: false,
            reports: Reports::default(),
        }
    }
}

/// The door a person's words go out of.
pub struct TheAgentsDoor {
    /// Where to knock.
    socket: PathBuf,
    /// Threads post here; the frame loop drains.
    posting: Sender<WhatCameBack>,
    /// The requests still being read, so a Stop can reach one.
    running: crate::stopping_what_was_asked::TheRequestsRunning,
    /// What has come back and not been read.
    arriving: Receiver<WhatCameBack>,
}

impl Default for TheAgentsDoor {
    fn default() -> Self {
        Self::at(Path::new(WHERE_WORDS_GO))
    }
}

impl TheAgentsDoor {
    /// A door at this socket.
    #[must_use]
    pub fn at(socket: &Path) -> Self {
        let (posting, arriving) = channel();
        Self {
            socket: socket.to_owned(),
            posting,
            running: crate::stopping_what_was_asked::TheRequestsRunning::default(),
            arriving,
        }
    }

    /// Where this knocks, for a test to say so.
    #[must_use]
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Hand this request over, and return at once.
    ///
    /// **Never blocks.** The connecting, the writing and the waiting all happen
    /// on a thread of the request's own; what comes back arrives at
    /// [`Self::whatever_came_back`] some frames later.
    ///
    /// A machine with no socket there is not a failure worth stopping for — it
    /// is a machine where nothing is listening for a person's words, which is
    /// what a desktop with no daemon running looks like. It comes back as an
    /// answer saying so.
    /// `may_reach` is the folders this person has granted, and whether they
    /// chose full access. They travel with the request so the model is not
    /// left guessing a path, nor told it may reach nothing where it may reach
    /// everything their account can —
    /// `crate::what_the_agent_may_reach` holds why this side is the one that
    /// says so, and why naming a wrong one costs a round and nothing else.
    ///
    /// `their_folders` is where this person's home and standard folders are,
    /// read as they pressed Enter (`alo_instructing::ThePersonsFolders`), so
    /// the model names their real home rather than guessing one. A hint, as
    /// the folders granted are, and never a capability.
    pub fn ask(
        &self,
        who: WhoAsked,
        request: &str,
        may_reach: &WhatTheAgentMayReach,
        their_folders: Option<&ThePersonsFolders>,
    ) {
        self.ask_following(
            who,
            request,
            &TheConversationSoFar::nothing(),
            may_reach,
            their_folders,
        );
    }

    /// **Hand over a follow-up**, with the conversation so far: [`Self::ask`]
    /// with what was said before in that task window, so alo can tell what
    /// *and the April one too* refers to
    /// ([ADR 0138](../../../docs/decisions/0138-a-follow-up-is-sent-with-the-conversation-so-far.md)).
    ///
    /// `earlier` is built at the moment the person pressed Enter and not
    /// before — context offered, never watched — and it is already held to its
    /// bound. It leaves this process on this socket and nowhere else; whether
    /// it leaves the machine is the daemon's, under the indicator.
    pub fn ask_following(
        &self,
        who: WhoAsked,
        request: &str,
        earlier: &TheConversationSoFar,
        may_reach: &WhatTheAgentMayReach,
        their_folders: Option<&ThePersonsFolders>,
    ) {
        self.ask_about(who, request, earlier, None, may_reach, their_folders);
    }

    /// **Hand over a request about a window the person offered** with *Help
    /// with this window*: [`Self::ask_following`] with that window, read when
    /// they sent it, on the line after the conversation
    /// (`alo_instructing::TheWindowOffered`). [`None`] is a request about no
    /// window.
    ///
    /// **A hint, never a permission**: it reaches the model inside the
    /// question, and every verb is still decided by the daemon.
    pub fn ask_about(
        &self,
        who: WhoAsked,
        request: &str,
        earlier: &TheConversationSoFar,
        window: Option<&TheWindowOffered>,
        may_reach: &WhatTheAgentMayReach,
        their_folders: Option<&ThePersonsFolders>,
    ) {
        let socket = self.socket.clone();
        let request = request.to_owned();
        // **Every line, always**: the conversation's marker, the window's, the
        // person's folders', full access's and the applications installed,
        // each alone when there is nothing after it, so a current agent never
        // waits for a line that is not coming (`docs/contracts/asking-socket.md`).
        // **And that this shell tells the agent the person's answer**, so a
        // request with several changes goes on after each one (the eighth line).
        let earlier = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            earlier.written(),
            TheWindowOffered::the_line_for(window),
            ThePersonsFolders::the_line_for(their_folders),
            alo_instructing::at_full_access::the_line_for(may_reach.at_full_access),
            alo_instructing::TheApplicationsInstalled::the_line_for(
                may_reach.applications.as_ref()
            ),
            match who {
                WhoAsked::ATaskWindow(_) =>
                    alo_protocol::what_the_agent_says_back::WITH_OUTCOME_REPORTS.to_owned(),
                WhoAsked::TheTerminal =>
                    alo_protocol::what_the_agent_says_back::the_answer_follows_line(),
            }
        );
        let may_reach: Vec<std::path::PathBuf> = may_reach.folders.clone();
        let posting = self.posting.clone();
        self.running.reserve(who);
        let running = self.running.clone();
        // A thread that cannot be started is reported the same way a socket
        // that cannot be reached is: as something wrong with the machine,
        // beside the request rather than instead of it.
        let started = std::thread::Builder::new()
            .name("alo-asking".to_owned())
            .spawn(move || {
                let came_back =
                    ask_and_wait(&socket, &request, &earlier, &may_reach, &running, who);
                let stopped = running.ended(who);
                drop(posting.send(came_back.into_what_came_back(who, stopped)));
            });
        if let Err(why) = started {
            self.running.ended(who);
            drop(self.posting.send(WhatCameBack {
                who,
                said: format!("this machine could not ask: {why}"),
                the_machines_fault: true,
                the_turn: None,
                stopped: false,
                the_turn_goes_on: false,
                reports: Reports::default(),
            }));
        }
    }

    /// **Hear what the agent says next, after the person answered a change**
    /// and the shell told it what the answer did: the same reading as a
    /// request's, on the same socket, on a thread of its own, arriving at
    /// [`Self::whatever_came_back`] like any answer. A Stop reaches it as it
    /// reaches a request being answered.
    pub(crate) fn hear_the_rest(&self, who: WhoAsked, talking: UnixStream) {
        let posting = self.posting.clone();
        self.running.reserve(who);
        let running = self.running.clone();
        let started = std::thread::Builder::new()
            .name("alo-asking-on".to_owned())
            .spawn(move || {
                let came_back = match running.began(who, &talking) {
                    Ok(()) => what_the_agent_said(talking, who),
                    Err(why) => Said::TheMachine(why.to_string(), Reports::default()),
                };
                let stopped = running.ended(who);
                drop(posting.send(came_back.into_what_came_back(who, stopped)));
            });
        if let Err(why) = started {
            self.running.ended(who);
            drop(self.posting.send(WhatCameBack {
                who,
                said: format!("this machine could not hear the rest: {why}"),
                the_machines_fault: true,
                the_turn: None,
                stopped: false,
                the_turn_goes_on: false,
                reports: Reports::default(),
            }));
        }
    }

    /// **Stop the request from `who`** (ADR 0139): shut this side's sending
    /// half, which the agent hears as the person stopping. Answers whether a
    /// request was running and whether the Stop was handed over. *Stopped*
    /// arrives later, from [`Self::whatever_came_back`], when the agent's side
    /// has closed.
    pub fn stop(&self, who: WhoAsked) -> crate::stopping_what_was_asked::TheStop {
        self.running.stop(who)
    }

    /// **Stop a turn a card is holding open** for a person's answer: the same
    /// Stop, on the connection the card kept, with *stopped* said once the
    /// agent has gone. The change on the card lapses with the turn.
    pub fn stop_a_held_turn(&self, who: WhoAsked, turn: UnixStream) {
        crate::stopping_what_was_asked::stop_a_held_turn(who, turn, self.posting.clone());
    }

    /// Everything that has come back since this was last asked.
    ///
    /// **Drained rather than read**, so one answer reaches one window once —
    /// the same rule `Server::take_what_was_asked_of_alo` keeps at the other
    /// end of this road, and for the same reason.
    pub fn whatever_came_back(&self) -> Vec<WhatCameBack> {
        let mut came = Vec::new();
        loop {
            match self.arriving.try_recv() {
                Ok(what) => came.push(what),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return came,
            }
        }
    }
}

/// What one request's thread found.
enum Said {
    /// The agent answered, in words, on this socket — and whether it paused
    /// for the person's answer rather than closing its side.
    TheAgent(String, UnixStream, bool, Reports),
    /// The machine could not be asked.
    TheMachine(String, Reports),
}

impl Said {
    /// The same thing, addressed to whoever asked.
    fn into_what_came_back(self, who: WhoAsked, stopped: bool) -> WhatCameBack {
        match self {
            Self::TheAgent(said, socket, goes_on, reports) => WhatCameBack {
                reports,
                who,
                said,
                the_machines_fault: false,
                the_turn: Some(socket),
                stopped,
                the_turn_goes_on: goes_on,
            },
            Self::TheMachine(said, reports) => WhatCameBack {
                who,
                said,
                the_machines_fault: true,
                the_turn: None,
                stopped,
                the_turn_goes_on: false,
                reports,
            },
        }
    }
}

/// Connect, write the request, and read what comes back until it closes.
///
/// **Everything the agent wrote, not the first line.** `alo-agent` prints a
/// waiting change as two lines — the sentence is on the second — so reading one
/// would hand a person *a change is waiting for you to answer, as number 7* and
/// drop the sentence they are being asked to approve. Which is the one thing on
/// this wire that must never be lost.
///
/// `earlier` is the lines after the request: the conversation so far — the marker
/// alone for a first request — and the window offered, or its marker alone,
/// written **after** the request, where an agent
/// from before ADR 0138 never reads, so an older agent answers a follow-up as
/// a first request rather than mistaking the conversation for one.
fn ask_and_wait(
    socket: &Path,
    request: &str,
    earlier: &str,
    may_reach: &[std::path::PathBuf],
    running: &crate::stopping_what_was_asked::TheRequestsRunning,
    who: WhoAsked,
) -> Said {
    let machine =
        |why: &dyn std::fmt::Display| Said::TheMachine(format!("{why}"), Reports::default());

    let Ok(mut talking) = UnixStream::connect(socket) else {
        return Said::TheMachine(
            format!(
                "nothing is listening at {} for what you asked",
                socket.display()
            ),
            Reports::default(),
        );
    };
    // **Known as running from the moment it connects**, so a Stop pressed
    // while it is being written or answered reaches it (ADR 0139).
    if let Err(why) = running.began(who, &talking) {
        return machine(&why);
    }
    if let Err(why) = talking.set_read_timeout(Some(PATIENCE)) {
        return machine(&why);
    }
    if let Err(why) = talking.set_write_timeout(Some(PATIENCE)) {
        return machine(&why);
    }
    // **The folders this person granted, first, and only when there are any.**
    // A line that does not begin with the marker is the request itself, which
    // is what keeps `alo-ask` and every other caller written before this
    // working unchanged. Tab-separated because a folder may hold a space and
    // may not hold a tab on any filesystem alo OS stands up on.
    let folders = may_reach
        .iter()
        .map(|folder| folder.display().to_string())
        .collect::<Vec<String>>()
        .join("\t");
    // **A request is one line**, and a reply box takes a new line: joined with
    // a space, because a line break inside it would make its second half the
    // line after the request, which an agent reads as something else.
    let request = request.replace(['\r', '\n'], " ");
    let said = if folders.is_empty() {
        format!("{request}\n{earlier}\n")
    } else {
        format!("alo-may-reach:{folders}\n{request}\n{earlier}\n")
    };
    if let Err(why) = talking
        .write_all(said.as_bytes())
        .and_then(|()| talking.flush())
    {
        return machine(&why);
    }
    // **This end is not shut for writing**, and it was until 2026-10-26. A
    // shut writing side is a close the agent reads at once, and the agent now
    // waits on exactly that to learn the person has answered
    // (`alo_agent::holding_the_turn`) — so shutting it here ended every
    // agent's turn before the card it was holding open could be drawn.
    // `alo-agent` reads the folders, the request and the earlier conversation,
    // each a line, so it never needed the shut to know the request had ended.

    what_the_agent_said(talking, who)
}

/// Read what the agent says until it closes its side, or until it pauses for
/// the person's answer with
/// `alo_protocol::what_the_agent_says_back::THE_REPLY_WAITS` alone on a line.
///
/// **The pause is read only as a whole line**, and the agent puts a space in
/// front of any line of its own words that would be one, so a model cannot end
/// a reply early by writing it.
fn what_the_agent_said(talking: UnixStream, who: WhoAsked) -> Said {
    use alo_protocol::what_the_agent_says_back::{OUTCOME_PREFIX, REPORT_PREFIX};
    let requested = matches!(who, WhoAsked::ATaskWindow(_));
    let mut reports = Reports::default();
    let mut refused = false;
    let mut heard = String::new();
    let mut goes_on = false;
    let mut reading = BufReader::new(&talking);
    let fault = loop {
        let mut line = String::new();
        match reading.read_line(&mut line) {
            Ok(0) => break None,
            Ok(_)
                if line.trim_end_matches(['\r', '\n'])
                    == alo_protocol::what_the_agent_says_back::THE_REPLY_WAITS =>
            {
                goes_on = true;
                break None;
            }
            Ok(_)
                if requested
                    && line.strip_suffix('\n').is_some_and(|body| {
                        body.trim_end_matches('\r')
                            == alo_protocol::what_the_agent_says_back::REFUSED_V2
                    }) =>
            {
                refused = true;
            }
            // Inspect raw lines only. Trimming first would turn escaped model
            // text into a report. Drop incomplete envelopes even on EOF.
            Ok(_)
                if requested
                    && (line.starts_with(OUTCOME_PREFIX) || line.starts_with(REPORT_PREFIX)) =>
            {
                if line.starts_with(OUTCOME_PREFIX) && line.ends_with('\n') {
                    reports.actions.push(line);
                }
            }
            Ok(_) => heard.push_str(&line),
            Err(why) => break Some(why.to_string()),
        }
    };
    if !reports.actions.is_empty() {
        reports.request = rustix::net::sockopt::socket_cookie(&talking).ok();
    }
    if let Some(why) = fault {
        return Said::TheMachine(why, reports);
    }
    let heard = heard.trim();
    if heard.is_empty() {
        // Closed with nothing written, which is what the agent's own door does
        // to a caller it will not serve. From here it is the machine.
        return Said::TheMachine("your agent closed without answering".to_owned(), reports);
    }
    // Keep an explicit refusal out of the conversation's successful completion
    // path. The interruption keeps the reason and any prior action reports.
    if refused {
        return Said::TheMachine(heard.to_owned(), reports);
    }
    // **Handed back still open**, for `WhatCameBack::the_turn`'s reason.
    Said::TheAgent(heard.to_owned(), talking, goes_on, reports)
}

#[cfg(test)]
#[path = "what_a_person_asked_goes_to_the_agent_tests.rs"]
mod tests;
