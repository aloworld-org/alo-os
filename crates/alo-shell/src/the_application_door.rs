//! The door itself: who is at it, what they asked, and what they are told.
//!
//! `docs/contracts/application-door.md` is the published surface.
//! [ADR 0108](../../../docs/decisions/0108-the-compositor-carries-an-application-verb-out-and-needs-no-token-to.md)
//! is why there is a door and why no token crosses it.
//! [`crate::the_application_doors_place`] is where it lives and what it
//! refuses to be served at; this file is what happens once it is.
//!
//! # Nothing here waits, and that is the whole shape of the file
//!
//! This is read from a compositor's frame loop. A door that blocked — on an
//! `accept`, on a read, or on a write — would be a door any process of the
//! person's could use to stop every window on the machine from drawing, by
//! connecting and saying nothing. A read timeout does not fix that; it only
//! decides how long the freeze is, and a tenth of a frame is still a stutter
//! somebody can cause on purpose.
//!
//! So **a connection is held across frames**: everything is non-blocking,
//! [`TheApplicationDoor::answered`] takes whatever bytes have arrived and
//! returns, and a caller that has written half a line is read again next
//! frame. A caller that
//! writes nothing is dropped when its patience runs out, and the number held at
//! once is bounded, so a process opening connections in a loop costs this door
//! a fixed amount of memory and no time at all.
//!
//! # Who is asking is the kernel's answer, not the caller's
//!
//! `SO_PEERCRED` is the user the kernel recorded when `connect` was called. It
//! is not a field in the request and a caller cannot set it. Anybody who is not
//! the person is **closed with nothing written on it** — which is
//! `daemon-protocol.md`'s rule for a stranger and its reason: an answer tells
//! whoever knocked that there is an alo OS here.
//!
//! The check happens **before a byte is read**, so a stranger's line is never
//! parsed, never acted on and never recorded.

mod desktop_install;

use std::io::{ErrorKind, Read as _, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};

use alo_acting::{Answer, Request, ToCount, ToWorkIn};

use crate::a_click_at_the_door::AskedToClick;
use crate::a_file_alo_opens::AskedToOpenAFile;
use crate::a_picture_at_the_door::{AskedToPicture, SendingAPicture};
use crate::a_text_at_the_door::{AskedToType, ReadingText, SoFar};
use crate::alo_at_work::AskedToWork;
use crate::counting_during_their_commands::AskedToCount;

use crate::the_application_doors_place::{NoDoor, ThePlace};

/// Whatever carries an act out against this machine's windows.
///
/// **A trait rather than a direct call into [`crate::Server`]**, for the reason
/// `alo_shell::an_application_is_started`'s `AsksAnApplicationToStart` is a
/// function type: it makes the door testable without a compositor, and a door
/// is the half worth testing on its own. The compositor's implementation lives
/// in `crate::an_application_verb_is_carried_out`.
///
/// It answers [`Answer`] and never a refusal of its own, because *may this run*
/// was decided by the turn before the line was written (ADR 0108). A compositor
/// that could refuse for permission would be a second place deciding it.
pub trait CarriesOutAnApplicationVerb {
    /// Do this, and say what happened.
    fn carrying_out(&mut self, acting: &alo_acting::Acting) -> Answer;

    /// The window the person was working in just before the terminal they are
    /// typing in — the answer to `front`.
    fn the_window_before_this_terminal(&mut self) -> alo_acting::InFront;

    /// Where this shell's own tree is on the accessibility bus — the answer to
    /// `alo-tree`.
    fn where_alos_tree_is(&self) -> alo_acting::WhereAlosTreeIs;

    /// Start this application with this link, as a person's press starts it —
    /// the answer to `open-link`, which the open-with portal asks on the
    /// person's behalf (the owner, 2026-11-12).
    fn opening_a_link(&mut self, asked: &alo_acting::ToOpenALink) -> Answer;
}

/// How many callers may be part-way through a line at once.
///
/// One is the daemon. The rest of the room is for a daemon restarting while an
/// old connection has not been noticed yet. **A bound rather than a queue**: a
/// process of the person's own opening connections in a loop then costs a fixed
/// amount of memory, and the alternative is a compositor whose memory is set by
/// whoever is rudest.
pub(crate) const AS_MANY_AS_WAIT: usize = 8;

/// How many frames a caller may hold a connection without finishing a line.
///
/// The daemon writes its line in the same breath as connecting, so one frame is
/// the ordinary case and this is sixty of them — about a second at 60Hz.
/// Counted in **visits rather than seconds** because that is what this file can
/// see: it has no clock, and a compositor that is not drawing is not one a
/// caller is waiting on either.
pub(crate) const PATIENCE: u8 = 60;

/// One caller, part-way through saying something.
struct Waiting {
    /// Their connection, not blocking.
    talking: UnixStream,
    /// What has arrived so far, which may not be a whole line.
    heard: Vec<u8>,
    /// How many visits are left before this is dropped.
    patience: u8,
}

/// The compositor's application door.
pub struct TheApplicationDoor {
    /// Where it lives, so it can be taken away.
    place: ThePlace,
    /// The socket, not blocking.
    listening: UnixListener,
    /// The person this machine is signed in as, by the kernel's account.
    person: u32,
    /// Callers part-way through a line.
    waiting: Vec<Waiting>,
    /// Callers who asked to count what an application sends, for the desktop
    /// to take (ADR 0148).
    counting: Vec<AskedToCount>,
    /// alo asking to work in an application, for the desktop to take (ADR
    /// 0143 Q6).
    working: Vec<AskedToWork>,
    /// The portal asking the person to choose what opens a link, for the
    /// desktop's *Open with* sheet to take (`choose-link`, 2026-11-12).
    choosing: Vec<crate::the_open_with_sheet::AskedToChoose>,
    /// The portal asking the person to choose a file, for the desktop's file
    /// chooser to take (`choose-file`, 2026-11-17).
    choosing_files: Vec<crate::the_file_chooser::AskedForAFile>,
    /// alo answering the file chooser with a file the person approved, for
    /// the desktop to carry out (`alo-chooses-file`, 2026-11-17).
    alo_answering: Vec<crate::alo_answers_the_file_chooser::AloAnswering>,
    /// Texts alo asked to type, part-way read (ADR 0153).
    reading: Vec<ReadingText>,
    /// Typing asked for and read whole, for the compositor to carry out.
    typing: Vec<AskedToType>,
    /// Files alo asked to open in an application, for the desktop to open
    /// and answer (2026-11-14).
    opening: Vec<AskedToOpenAFile>,
    /// Pictures alo asked for, for the compositor to take and answer
    /// (`picture-of`, ADR 0147 §1).
    picturing: Vec<AskedToPicture>,
    /// Answers with a picture in them, part-way sent.
    sending: Vec<SendingAPicture>,
    /// Clicks alo asked for, for the compositor to carry out and answer
    /// (`click-at`, ADR 0147 as amended 2026-11-17).
    clicking: Vec<AskedToClick>,
}

impl TheApplicationDoor {
    /// Serve a door at `place` for `person`.
    ///
    /// # Errors
    ///
    /// [`NoDoor`] — and a compositor reads every one of them as *serve no door
    /// and keep running*, which is `the_application_doors_place`'s own
    /// documentation. Nothing is bound when one is returned.
    pub fn served(place: ThePlace, person: u32) -> Result<Self, NoDoor> {
        let listening = place.prepared(person)?;
        Ok(Self {
            place,
            listening,
            person,
            waiting: Vec::new(),
            counting: Vec::new(),
            working: Vec::new(),
            choosing: Vec::new(),
            choosing_files: Vec::new(),
            alo_answering: Vec::new(),
            reading: Vec::new(),
            typing: Vec::new(),
            opening: Vec::new(),
            picturing: Vec::new(),
            sending: Vec::new(),
            clicking: Vec::new(),
        })
    }

    /// A door admitting a uid that is not the one the directory belongs to.
    ///
    /// **Two checks, varied apart.** On a real machine the person who owns
    /// `/run/alo/<uid>` and the person admitted at the door are the same, and
    /// [`Self::served`] takes one number for both. They are still two
    /// different checks, and a test that cannot vary them cannot test the
    /// second at all: *the stranger is closed with nothing written* is the one
    /// thing standing between the agent and this door, and it has to be
    /// provable without being two users.
    #[cfg(test)]
    pub(crate) fn admitting(place: ThePlace, listening: UnixListener, person: u32) -> Self {
        Self {
            place,
            listening,
            person,
            waiting: Vec::new(),
            counting: Vec::new(),
            working: Vec::new(),
            choosing: Vec::new(),
            choosing_files: Vec::new(),
            alo_answering: Vec::new(),
            reading: Vec::new(),
            typing: Vec::new(),
            opening: Vec::new(),
            picturing: Vec::new(),
            sending: Vec::new(),
            clicking: Vec::new(),
        }
    }

    /// How many callers are part-way through a line, for a test about the bound.
    #[cfg(test)]
    pub(crate) fn how_many_are_waiting(&self) -> usize {
        self.waiting.len()
    }

    /// The socket this door is on, for a caller to be told where to knock.
    #[must_use]
    pub fn socket(&self) -> &std::path::Path {
        self.place.socket()
    }

    /// Take whatever has arrived, answer every whole line, and return.
    ///
    /// Answers how many acts were carried out, which is what a caller logs or
    /// counts. **Never waits**: see this file's own documentation.
    pub fn answered(&mut self, carrying_out: &mut dyn CarriesOutAnApplicationVerb) -> usize {
        self.let_them_in();
        let acted = self.hear_them_out(carrying_out);
        self.go_on_reading();
        self.go_on_sending();
        acted
    }

    /// Every picture alo asked for since the last time this was asked, for the
    /// compositor to take and answer (`picture-of`).
    pub fn asked_to_picture(&mut self) -> Vec<AskedToPicture> {
        std::mem::take(&mut self.picturing)
    }

    /// Every click alo asked for since the last time this was asked, for the
    /// compositor to carry out and answer (`click-at`).
    pub fn asked_to_click(&mut self) -> Vec<AskedToClick> {
        std::mem::take(&mut self.clicking)
    }

    /// Send an answer with a picture in it as far as the socket takes now, and
    /// keep the rest to send on the next visit — never waiting.
    pub fn sending(&mut self, answer: SendingAPicture) {
        self.sending.extend(answer.sent_on());
    }

    /// Send on every answer part-way sent.
    fn go_on_sending(&mut self) {
        for answer in std::mem::take(&mut self.sending) {
            self.sending.extend(answer.sent_on());
        }
    }

    /// Every typing alo asked for since the last time this was asked, read
    /// whole, for the compositor to carry out and answer (ADR 0153).
    pub fn asked_to_type(&mut self) -> Vec<AskedToType> {
        std::mem::take(&mut self.typing)
    }

    /// Read on through every text part-way read, never waiting.
    fn go_on_reading(&mut self) {
        for reading in std::mem::take(&mut self.reading) {
            self.so_far(reading.looked_at());
        }
    }

    /// Keep a text that is still arriving, and hand on one that is whole.
    fn so_far(&mut self, so_far: SoFar) {
        match so_far {
            SoFar::Arriving(reading) => self.reading.push(reading),
            SoFar::Whole(asked) => self.typing.push(asked),
            SoFar::Dropped => {}
        }
    }

    /// Every caller who has asked to count what an application sends since the
    /// last time this was asked, handed over with its connection (ADR 0148).
    ///
    /// **The door does not answer these.** Whether a count can begin depends on
    /// the counter and on what is installed, which the desktop holds; the door
    /// only reads the line and hands the connection on, still not blocking.
    pub fn asked_to_count(&mut self) -> Vec<AskedToCount> {
        std::mem::take(&mut self.counting)
    }

    /// Every time alo has asked to work in an application since the last time
    /// this was asked, handed over with its connection — answered by the
    /// desktop, which holds the copies, the counter and the indicator.
    pub fn asked_to_work(&mut self) -> Vec<AskedToWork> {
        std::mem::take(&mut self.working)
    }

    /// Every file alo has asked to open in an application since the last time
    /// this was asked, handed over with its connection — answered by the
    /// desktop, which holds alo's copies and reads where the person lets alo
    /// work (`crate::a_file_alo_opens`).
    pub fn asked_to_open_files(&mut self) -> Vec<AskedToOpenAFile> {
        std::mem::take(&mut self.opening)
    }

    /// Every time the portal has asked the person to choose what opens a link
    /// since the last time this was asked, handed over with its connection —
    /// answered by the desktop's *Open with* sheet when the person has.
    pub fn asked_to_choose(&mut self) -> Vec<crate::the_open_with_sheet::AskedToChoose> {
        std::mem::take(&mut self.choosing)
    }

    /// Every time the portal has asked the person to choose a file since the
    /// last time this was asked, handed over with its connection — answered by
    /// the desktop's file chooser when the person has.
    pub fn asked_for_files(&mut self) -> Vec<crate::the_file_chooser::AskedForAFile> {
        std::mem::take(&mut self.choosing_files)
    }

    /// Every answer alo was approved to give the file chooser since the last
    /// time this was asked, handed over with its connection.
    pub fn alo_answers_the_file_chooser(
        &mut self,
    ) -> Vec<crate::alo_answers_the_file_chooser::AloAnswering> {
        std::mem::take(&mut self.alo_answering)
    }

    /// Take the door away. The socket goes; the daemon's directory stays.
    pub fn taken_away(&self) {
        self.place.taken_away();
    }

    /// Accept everybody waiting, refusing anyone who is not the person.
    ///
    /// A stranger is closed **with nothing written on it**, and before a byte
    /// of theirs is read.
    fn let_them_in(&mut self) {
        loop {
            if self.waiting.len() >= AS_MANY_AS_WAIT {
                return;
            }
            let talking = match self.listening.accept() {
                Ok((talking, _)) => talking,
                // Nobody else is waiting, which is the ordinary answer.
                Err(why) if why.kind() == ErrorKind::WouldBlock => return,
                Err(why) if why.kind() == ErrorKind::Interrupted => continue,
                // The socket itself has gone wrong. Nothing here can mend it,
                // and a door that cannot accept is a door that answers nothing
                // — which is the same as no door, and the verbs say
                // `could-not-ask`.
                Err(_) => return,
            };
            if !self.is_the_person(&talking) {
                drop(talking);
                continue;
            }
            if talking.set_nonblocking(true).is_err() {
                drop(talking);
                continue;
            }
            self.waiting.push(Waiting {
                talking,
                heard: Vec::new(),
                patience: PATIENCE,
            });
        }
    }

    /// Whether the kernel says the person is at the other end.
    ///
    /// **Asked of the connection and not of the socket.** `SO_PEERCRED` on a
    /// socket with no peer answers with process zero, and a listening socket is
    /// not a connection — so the type is what keeps this honest, exactly as in
    /// `alo_agentd::unix`.
    fn is_the_person(&self, talking: &UnixStream) -> bool {
        rustix::net::sockopt::socket_peercred(talking)
            .is_ok_and(|peer| peer.uid.as_raw() == self.person)
    }

    /// Read what has arrived from everybody, answer whole lines, drop the rest.
    fn hear_them_out(&mut self, carrying_out: &mut dyn CarriesOutAnApplicationVerb) -> usize {
        let mut acted = 0;
        let mut still_waiting = Vec::with_capacity(self.waiting.len());
        for mut caller in std::mem::take(&mut self.waiting) {
            match caller.read_a_little() {
                // A whole line, so this connection is finished either way.
                HowFarAlong::ALine(line) => {
                    if let Some(id) = line.strip_prefix("install-flathub-v1 ") {
                        let _ = desktop_install::requested(caller.talking, id.to_owned());
                        continue;
                    }
                    // **A count holds its connection**, so it is handed on
                    // rather than answered, with whatever was said after it.
                    // **`front` and `alo-tree` are one word each**, read
                    // before anything that takes an application.
                    let one_word = if alo_acting::is_front(&line) {
                        Some(carrying_out.the_window_before_this_terminal().written())
                    } else if alo_acting::is_alo_tree(&line) {
                        Some(carrying_out.where_alos_tree_is().written())
                    } else {
                        None
                    };
                    if let Some(answer) = one_word {
                        let _ = caller.talking.write_all(answer.as_bytes());
                        let _ = caller.talking.write_all(b"\n");
                        let _ = caller.talking.flush();
                        drop(caller.talking);
                        continue;
                    }
                    // **The person choosing what opens a link** holds its
                    // connection while the sheet is up, so it is handed on.
                    match alo_acting::ToChooseALink::read(&line) {
                        Some(Ok(asked)) => {
                            self.choosing
                                .push(crate::the_open_with_sheet::AskedToChoose::of(
                                    asked,
                                    caller.talking,
                                ));
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **And alo answering the file chooser**, which the
                    // desktop carries out on its next frame.
                    match alo_acting::ToAnswerAFileChooser::read(&line) {
                        Some(Ok(asked)) => {
                            self.alo_answering.push(
                                crate::alo_answers_the_file_chooser::AloAnswering::of(
                                    asked,
                                    caller.talking,
                                ),
                            );
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **And so does the person choosing a file**.
                    match alo_acting::ToChooseAFile::read(&line) {
                        Some(Ok(asked)) => {
                            self.choosing_files
                                .push(crate::the_file_chooser::AskedForAFile::of(
                                    asked,
                                    caller.talking,
                                ));
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **A link the person followed** is one line in and one
                    // word out, like an act, and longer than one may be.
                    match alo_acting::ToOpenALink::read(&line) {
                        Some(Ok(asked)) => {
                            let answer = carrying_out.opening_a_link(&asked);
                            if matches!(answer, Answer::Acted) {
                                acted += 1;
                            }
                            let _ = caller.talking.write_all(answer.written().as_bytes());
                            let _ = caller.talking.write_all(b"\n");
                            let _ = caller.talking.flush();
                            drop(caller.talking);
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **A file alo was approved to open** is handed on with
                    // its connection: where it opens is the desktop's to
                    // decide and to answer (`crate::a_file_alo_opens`).
                    match alo_acting::ToOpenAFile::read(&line) {
                        Some(Ok(asked)) => {
                            self.opening
                                .push(AskedToOpenAFile::of(asked, caller.talking));
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **A picture alo asked for** is handed on with its
                    // connection: the compositor takes it and answers.
                    // **A click alo asked for**, handed on the same way: the
                    // compositor carries it out in the frame and answers.
                    match alo_acting::ToClick::read(&line) {
                        Some(Ok(asked)) => {
                            self.clicking.push(AskedToClick::of(asked, caller.talking));
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    match alo_acting::ToPicture::read(&line) {
                        Some(Ok(asked)) => {
                            self.picturing
                                .push(AskedToPicture::of(asked, caller.talking));
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **A text alo asked to type** follows its line, as many
                    // bytes as the line says, read on across frames (ADR 0153).
                    match alo_acting::ToType::read(&line) {
                        Some(Ok(asked)) => {
                            let after = what_followed(&caller.heard);
                            let begun = ReadingText::begun(asked, caller.talking, after);
                            self.so_far(begun);
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    // **And so does alo working in an application**, for the
                    // same reason.
                    match ToWorkIn::read(&line) {
                        Some(Ok(asked)) => {
                            let after = what_followed(&caller.heard);
                            self.working
                                .push(AskedToWork::of(asked, caller.talking, after));
                            continue;
                        }
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    match ToCount::read(&line) {
                        Some(Ok(asked)) => {
                            let after = what_followed(&caller.heard);
                            self.counting
                                .push(AskedToCount::of(asked, caller.talking, after));
                            continue;
                        }
                        // Meant as a count and not one: a caller with a bug,
                        // closed with nothing said, as any other line that is
                        // not a request.
                        Some(Err(_)) => {
                            drop(caller.talking);
                            continue;
                        }
                        None => {}
                    }
                    let answer = match Request::read(&line) {
                        Ok(request) => {
                            let answer = carrying_out.carrying_out(request.acting());
                            if matches!(answer, Answer::Acted) {
                                acted += 1;
                            }
                            answer.written()
                        }
                        // **Not a request is not an answer either.** The three
                        // words `NotRead` tells apart are for whoever is fixing
                        // a caller, and this wire has one word out. A caller
                        // that cannot write a request is a caller with a bug,
                        // and `could-not-ask` would blame the machine for it.
                        Err(_) => {
                            drop(caller.talking);
                            continue;
                        }
                    };
                    let _ = caller.talking.write_all(answer.as_bytes());
                    let _ = caller.talking.write_all(b"\n");
                    let _ = caller.talking.flush();
                    drop(caller.talking);
                }
                // Part of one, or nothing yet. Next frame.
                HowFarAlong::NotYet => {
                    caller.patience = caller.patience.saturating_sub(1);
                    if caller.patience > 0 {
                        still_waiting.push(caller);
                    }
                }
                // Gone, or said more than a request may be.
                HowFarAlong::Finished => drop(caller.talking),
            }
        }
        self.waiting = still_waiting;
        acted
    }
}

/// Whatever a caller said after its first line, which is the start of its next.
fn what_followed(heard: &[u8]) -> Vec<u8> {
    heard
        .iter()
        .position(|byte| *byte == b'\n')
        .and_then(|end| heard.get(end + 1..))
        .map(<[u8]>::to_vec)
        .unwrap_or_default()
}

/// How far one caller has got.
enum HowFarAlong {
    /// A whole line, without its newline.
    ALine(String),
    /// Nothing, or part of a line. Ask again.
    NotYet,
    /// The caller has gone, or has said too much to be saying a request.
    Finished,
}

impl Waiting {
    /// Take whatever bytes have arrived, and say how far along this caller is.
    ///
    /// **Bounded by the longest line any act may be** — a `choose-link`'s,
    /// `alo_acting::choosing_a_link::THE_MOST`, since 2026-11-12 — so a caller
    /// cannot make the compositor hold a line while it writes one. Every
    /// other act's own reader still refuses a line longer than
    /// `Request::THE_MOST`. A caller that has written more than a line may be
    /// is finished with rather than truncated: a truncated line could be a
    /// different, valid request.
    fn read_a_little(&mut self) -> HowFarAlong {
        let mut arrived = [0_u8; Request::THE_MOST];
        loop {
            match self.talking.read(&mut arrived) {
                // The caller has gone without finishing a line.
                Ok(0) => return HowFarAlong::Finished,
                Ok(read) => {
                    let Some(said) = arrived.get(..read) else {
                        return HowFarAlong::Finished;
                    };
                    self.heard.extend_from_slice(said);
                    if self.heard.len() > alo_acting::choosing_a_link::THE_MOST {
                        return HowFarAlong::Finished;
                    }
                    if let Some(end) = self.heard.iter().position(|byte| *byte == b'\n') {
                        let Some(line) = self.heard.get(..end) else {
                            return HowFarAlong::Finished;
                        };
                        return match std::str::from_utf8(line) {
                            Ok(line) => HowFarAlong::ALine(line.to_owned()),
                            // Not text at all, so not a request. Said here
                            // rather than left to `Request::read`, which takes
                            // a `&str` and would never see it.
                            Err(_) => HowFarAlong::Finished,
                        };
                    }
                }
                Err(why) if why.kind() == ErrorKind::WouldBlock => return HowFarAlong::NotYet,
                Err(why) if why.kind() == ErrorKind::Interrupted => {}
                Err(_) => return HowFarAlong::Finished,
            }
        }
    }
}
