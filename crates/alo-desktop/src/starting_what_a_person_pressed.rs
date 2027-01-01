//! **Starting the application a person pressed**, the way every Linux desktop
//! does.
//!
//! `alo_launching` decides; this acts on the decision over the session bus:
//!
//! - an entry that says `DBusActivatable=true` is sent `Activate` on its own bus
//!   name (`alo_portals::activated`), and the bus starts it;
//! - any other is started from its own `Exec` line, as a **transient service in
//!   the person's own systemd manager** — `StartTransientUnit`, under
//!   `app.slice`, named `app-alo-<id>@<n>.service` — handed alo's display.
//!
//! **No process is started by this desktop.** The person's manager starts the
//! program, in a unit of its own, so it is in their session and not a child of
//! the compositor: when the desktop restarts, systemd does not stop it. (Most
//! applications quit by themselves when the display they drew on goes away;
//! that is theirs to decide, and the unit does not outlive them.)
//!
//! **An approved agent `open` takes the same road.** The owner's decision of
//! 2026-10-31 (ADR 0108): after the person's approval and their grant for that
//! application, alo starts it exactly as a press would — still only an
//! installed application, by its identifier, from its entry's own `Exec`, never
//! a command anybody wrote. Until that day the agent's ask was sent over the
//! bus only. Who asked is still carried (`alo_shell::WhoAskedToStart`) and said
//! on the journal line, so the two can be told apart afterwards.
//!
//! **And so does a link the person followed** (the owner, 2026-11-12): the
//! open-with portal asks through the door's `open-link`, and the application
//! is started the same way **with the link** — `Open` with it over the bus,
//! or the entry's `%u` or `%U` filled with it — so a browser already running
//! opens it in a new tab by its own single-instance handling. An entry whose
//! command has nowhere to put a link is not started at all, rather than
//! started without the link.
//!
//! # Every refusal is said
//!
//! Each press that starts nothing writes one line naming the application and
//! the reason, before the shell's own *could not start it* line — so a person
//! asking *why did Firefox not open* is answered by the journal rather than by
//! a guess.

use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use alo_launching::{HowItStarts, TheEntry, WhyItCannotStart, WhyNotWithAFile, WhyNotWithALink};
use alo_shell::WhoAskedToStart;
use zbus::zvariant::Value;

/// What this desktop needs to start an application, gathered once.
pub struct HowThisMachineStartsThings {
    /// The session bus, kept open: a press must not wait for a handshake.
    connection: zbus::Connection,
    /// The `applications/` directories, most specific first.
    entries: Vec<PathBuf>,
    /// What a started application is handed, if it can be handed anything.
    handed: Option<Vec<String>>,
    /// Where a bare program name is looked for: this desktop's own `PATH`.
    search: Option<OsString>,
    /// Counts the starts, so two in one moment are two units.
    starts: AtomicU64,
}

impl HowThisMachineStartsThings {
    /// Display environment for a separately launched application.
    pub(crate) fn display(&self) -> Option<&[String]> {
        self.handed.as_deref()
    }

    /// Gather it: the bus, the places entries live, and the display.
    #[must_use]
    pub fn on(connection: zbus::Connection, wayland: &Path) -> Self {
        let looking = crate::what_this_machine_offers::WhereToLook::on_this_machine();
        let handed = alo_launching::what_an_application_is_handed(wayland, &looking.data_dirs);
        if handed.is_none() {
            eprintln!(
                "alo-desktop: the display at {} or the data folders are not a path an \
                 application can be handed, so an application started from its own command \
                 would have nowhere to draw and none will be",
                wayland.display()
            );
        }
        Self {
            connection,
            entries: looking.entries,
            handed,
            search: std::env::var_os("PATH"),
            starts: AtomicU64::new(0),
        }
    }

    /// Start `identifier` for whoever asked, and whether it was started.
    ///
    /// **One road for both**, by the owner's decision of 2026-10-31: the entry
    /// decides. Who asked changes only the journal's words.
    #[must_use]
    pub fn started(&self, identifier: &str, who: WhoAskedToStart) -> bool {
        let link = match &who {
            WhoAskedToStart::ALinkTheyFollowed(link) => Some(link.as_str().to_owned()),
            WhoAskedToStart::ThePerson | WhoAskedToStart::TheirAgent => None,
        };
        eprintln!(
            "alo-desktop: {identifier} is asked to start, {}",
            match who {
                WhoAskedToStart::ThePerson => "by the person's own press",
                WhoAskedToStart::TheirAgent => "by alo, with the person's approval",
                WhoAskedToStart::ALinkTheyFollowed(_) => {
                    "with a link the person followed in an application"
                }
            }
        );
        self.as_its_entry_says(identifier, link.as_deref())
    }

    /// **Open `file` in the person's own window of `identifier`** — where they
    /// chose *alo may work in your own window* — the road a press takes, with
    /// the file where the entry says a file goes (`open_file_in_application`,
    /// 2026-11-14): `Open` with its `file://` address over the bus, or the
    /// entry's own `%f`, `%F`, `%u` or `%U` filled with it.
    ///
    /// Answers where it opened or why it did not, for the daemon to record.
    #[must_use]
    pub fn started_with_a_file(&self, identifier: &str, file: &Path) -> alo_acting::Opened {
        use alo_acting::Opened;
        eprintln!(
            "alo-desktop: {identifier} is asked to open a file, by alo, with the person's \
             approval, in the person's own window as they chose"
        );
        let Some(text) = file.to_str() else {
            return Opened::CouldNotStart;
        };
        let Some(location) = alo_launching::where_the_entry_is(identifier, &self.entries) else {
            let _ = said(identifier, "no entry by that name is installed");
            return Opened::NotInstalled;
        };
        let Some(entry) = std::fs::read_to_string(&location)
            .ok()
            .as_deref()
            .and_then(TheEntry::read)
        else {
            let _ = said(identifier, "its entry could not be read");
            return Opened::CouldNotStart;
        };
        let road = match alo_launching::how_it_starts_with_a_file(
            identifier,
            &entry,
            location.to_str(),
            text,
        ) {
            Ok(road) => road,
            Err(WhyNotWithAFile::TakesNoFile) => {
                let _ = said(
                    identifier,
                    "its entry's command has nowhere to put a file (no %f, %F, %u or %U), so \
                     it was not started without the file",
                );
                return Opened::TakesNoFile;
            }
            Err(WhyNotWithAFile::CannotStart(why)) => {
                let _ = said(identifier, &the_reason(&why));
                return Opened::CouldNotStart;
            }
        };
        // A direct command or its bus fallback still goes through the normal
        // launcher. Only a granted, single-file Geany request gains a socket.
        let mut road = road;
        let command = match &mut road {
            HowItStarts::FromItsCommand(args) => Some(args),
            HowItStarts::OverTheBus { or_else } => or_else.as_mut(),
        };
        if let ("geany", Some(args), Some(runtime)) =
            (identifier, command, std::env::var_os("XDG_RUNTIME_DIR"))
            && let Some(program) = args.first().and_then(|name| {
                alo_launching::the_program(name, self.search.as_deref(), is_runnable)
            })
            && let Some(session) = geany_session(args, text, Path::new(&runtime), &program)
        {
            *args = session;
        }
        let started = match road {
            HowItStarts::OverTheBus { or_else } => {
                zbus::block_on(alo_portals::opened_in(&self.connection, identifier, file))
                    || or_else.is_some_and(|command| {
                        self.started_from_its_command(identifier, &entry, &command)
                    })
            }
            HowItStarts::FromItsCommand(command) => {
                self.started_from_its_command(identifier, &entry, &command)
            }
        };
        if started {
            Opened::InTheirWindow
        } else {
            Opened::CouldNotStart
        }
    }

    /// The one road: the entry decides — with `link` in it, where there is one.
    fn as_its_entry_says(&self, identifier: &str, link: Option<&str>) -> bool {
        let Some(location) = alo_launching::where_the_entry_is(identifier, &self.entries) else {
            return said(identifier, "no entry by that name is installed");
        };
        let Some(entry) = std::fs::read_to_string(&location)
            .ok()
            .as_deref()
            .and_then(TheEntry::read)
        else {
            return said(
                identifier,
                &format!("its entry at {} could not be read", location.display()),
            );
        };
        let road = match link {
            None => alo_launching::how_it_starts(identifier, &entry, location.to_str())
                .map_err(|why| the_reason(&why)),
            Some(link) => alo_launching::how_it_starts_with_a_link(
                identifier,
                &entry,
                location.to_str(),
                link,
            )
            .map_err(|why| match why {
                WhyNotWithALink::CannotStart(why) => the_reason(&why),
                WhyNotWithALink::TakesNoLink => {
                    "its entry's command has nowhere to put a link (no %u or %U), so it \
                             was not started without the link"
                        .to_owned()
                }
            }),
        };
        match road {
            Ok(HowItStarts::OverTheBus { or_else }) => {
                if self.over_the_bus(identifier, link) {
                    return true;
                }
                let Some(command) = or_else else {
                    return said(
                        identifier,
                        "the bus could not start it and its entry has no command of its own",
                    );
                };
                eprintln!(
                    "alo-desktop: the bus could not start {identifier}, so it is started from \
                     its own entry's command instead"
                );
                self.started_from_its_command(identifier, &entry, &command)
            }
            Ok(HowItStarts::FromItsCommand(command)) => {
                self.started_from_its_command(identifier, &entry, &command)
            }
            Err(why) => said(identifier, &why),
        }
    }

    /// `Activate` on the application's own bus name — or `Open` with the
    /// link, where it was started for one.
    fn over_the_bus(&self, identifier: &str, link: Option<&str>) -> bool {
        match link {
            None => zbus::block_on(alo_portals::activated(&self.connection, identifier)),
            Some(link) => {
                zbus::block_on(alo_portals::opened_at(&self.connection, identifier, link))
            }
        }
    }

    /// A transient service in the person's own manager, running this command.
    fn started_from_its_command(
        &self,
        identifier: &str,
        entry: &TheEntry,
        command: &[String],
    ) -> bool {
        let Some(mut handed) = self.handed.clone() else {
            return said(identifier, "there is no display to hand it");
        };
        // **Whether it describes itself, read again at this start** from the
        // person's own answer (`crate::telling_applications_to_describe_themselves`):
        // handed only where they answered, so a variable they set themselves
        // is otherwise left as their manager has it.
        let answer = crate::telling_applications_to_describe_themselves::the_persons_answer();
        if answer.chose {
            handed.extend(alo_launching::what_a_start_is_handed(answer.describe));
        }
        // **And how far its page is described**: completely only where the
        // person let alo work fully inside applications like VSCodium.
        let mut command = command.to_vec();
        command.extend(
            alo_launching::what_its_command_gains(
                alo_installed::is_drawn_by_chromium(identifier),
                answer.describe,
                answer.alo_works_fully,
            )
            .iter()
            .map(|it| (*it).to_owned()),
        );
        let Some((first, _)) = command.split_first() else {
            return said(identifier, "its command names nothing");
        };
        let Some(program) = alo_launching::the_program(first, self.search.as_deref(), is_runnable)
        else {
            return said(
                identifier,
                &format!("its command names {first}, which is not a program on this machine"),
            );
        };
        let Some(program) = program.to_str().map(str::to_owned) else {
            return said(identifier, "its program's path is not text a unit can hold");
        };
        let Some(unit) = alo_launching::the_unit_for(identifier, self.distinct()) else {
            return said(identifier, "its name is too long for a unit");
        };
        let folder = entry
            .folder
            .as_deref()
            .filter(|it| it.starts_with('/'))
            .unwrap_or("~");
        let properties: Vec<(&str, Value<'_>)> = vec![
            (
                "Description",
                Value::from(format!("{identifier}, started from the alo desktop")),
            ),
            (
                "ExecStart",
                Value::from(vec![(program, command.clone(), false)]),
            ),
            ("Environment", Value::from(handed)),
            ("WorkingDirectory", Value::from(folder)),
            ("Slice", Value::from("app.slice")),
            ("Type", Value::from("exec")),
            // An application whose first process hands over to another and
            // exits — LibreOffice's launcher does — is still running.
            ("ExitType", Value::from("cgroup")),
            ("CollectMode", Value::from("inactive-or-failed")),
        ];
        let auxiliary: Vec<(&str, Vec<(&str, Value<'_>)>)> = Vec::new();
        let asked = zbus::block_on(self.connection.call_method(
            Some("org.freedesktop.systemd1"),
            "/org/freedesktop/systemd1",
            Some("org.freedesktop.systemd1.Manager"),
            "StartTransientUnit",
            &(unit.as_str(), "fail", properties, auxiliary),
        ));
        match asked {
            Ok(_) => {
                eprintln!("alo-desktop: {identifier} was started as {unit}");
                true
            }
            Err(why) => said(
                identifier,
                &format!("the person's systemd manager would not start {unit}: {why}"),
            ),
        }
    }

    /// A number no other start from this desktop has had.
    fn distinct(&self) -> u64 {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |it| u64::try_from(it.as_nanos()).unwrap_or(u64::MAX));
        now.wrapping_add(self.starts.fetch_add(1, Ordering::Relaxed))
    }
}

/// Whether the file at `path` is one somebody may run.
fn is_runnable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|it| it.is_file() && it.permissions().mode() & 0o111 != 0)
}

/// Say why `identifier` was not started, and answer that it was not.
fn said(identifier: &str, why: &str) -> bool {
    eprintln!("alo-desktop: {identifier} was not started: {why}");
    false
}

/// A refusal, in the words the journal says it in.
fn the_reason(why: &WhyItCannotStart) -> String {
    match why {
        WhyItCannotStart::Deleted => "its entry says it is deleted (Hidden=true)".to_owned(),
        WhyItCannotStart::NotAnApplication => "its entry is not an application".to_owned(),
        WhyItCannotStart::NeedsATerminal => {
            "its entry asks for a terminal (Terminal=true), and a press opens none".to_owned()
        }
        WhyItCannotStart::NothingToStartItWith => {
            "its entry has no Exec line and is not started over the bus".to_owned()
        }
        WhyItCannotStart::ItsCommandIsMalformed(what) => {
            format!("its Exec line is not one the specification allows: {what:?}")
        }
    }
}

/// Keep the editor's normal session private. Opt in only for a plain native
/// file invocation. Never send a new file to a pre-existing control socket.
fn geany_session(
    command: &[String],
    file: &str,
    runtime: &Path,
    executable: &Path,
) -> Option<Vec<String>> {
    let [_, path] = command else {
        return None;
    };
    if executable != Path::new("/usr/bin/geany") {
        return None;
    }
    if path != file {
        return None;
    }
    if !Path::new(file).is_absolute() {
        return None;
    }
    let socket = alo_acting::opening_a_file::available_geany_socket(
        runtime,
        rustix::process::geteuid().as_raw(),
    )?;
    Some(vec![
        executable.to_str()?.to_owned(),
        "--no-session".into(),
        "--no-plugins".into(),
        format!("--config={}", runtime.join("alo-geany-profile").to_str()?),
        format!("--socket-file={}", socket.to_str()?),
        path.clone(),
    ])
}

#[cfg(test)]
mod geany_tests {
    use super::*;
    #[test]
    fn only_a_fresh_single_document_session_gets_a_socket() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700))?;
        let file = "/work/Report.txt";
        let args = ["geany".into(), file.into()];
        let geany = Path::new("/usr/bin/geany");
        assert!(geany_session(&args, file, dir.path(), Path::new("/tmp/geany")).is_none());
        assert!(
            geany_session(
                &["geany".into(), "report".into()],
                "report",
                dir.path(),
                geany
            )
            .is_none()
        );
        let result = geany_session(&args, file, dir.path(), geany);
        assert_eq!(
            result,
            Some(vec![
                "/usr/bin/geany".into(),
                "--no-session".into(),
                "--no-plugins".into(),
                format!("--config={}/alo-geany-profile", dir.path().display()),
                format!("--socket-file={}/alo-geany.sock", dir.path().display()),
                file.into()
            ])
        );
        assert!(geany_session(&args, "/archive/Report.txt", dir.path(), geany).is_none());
        assert!(geany_session(&args[..1], file, dir.path(), geany).is_none());
        std::fs::write(dir.path().join("alo-geany.sock"), b"occupied")?;
        assert!(geany_session(&args, file, dir.path(), geany).is_none());
        Ok(())
    }
}

#[cfg(test)]
mod launch_tests {
    use super::*;
    use zbus::zvariant::OwnedValue;

    /// A recorder on a private session bus. No program is executed.
    struct Manager(std::sync::mpsc::Sender<String>);

    #[zbus::interface(name = "org.freedesktop.systemd1.Manager")]
    impl Manager {
        fn start_transient_unit(
            &self,
            unit: String,
            _mode: String,
            _properties: Vec<(String, OwnedValue)>,
            _auxiliary: Vec<(String, Vec<(String, OwnedValue)>)>,
        ) {
            let _ = self.0.send(unit);
        }
    }

    #[test]
    fn only_a_successful_launch_is_reported_including_a_bus_fallback()
    -> Result<(), Box<dyn std::error::Error>> {
        let bus =
            alo_keyring_fixture::AKeyringOfOurOwn::a_bus_with_no_keyring_on_it("app-commands");
        let address = bus.address();
        let (send, events) = std::sync::mpsc::channel();
        let _manager = zbus::block_on(
            zbus::connection::Builder::address(address.as_str())?
                .name("org.freedesktop.systemd1")?
                .serve_at("/org/freedesktop/systemd1", Manager(send))?
                .build(),
        )?;
        let dir = tempfile::tempdir()?;
        let entry = dir.path().join("org.example.Demo.desktop");
        std::fs::write(
            &entry,
            "[Desktop Entry]\nType=Application\nName=Demo\nDBusActivatable=true\nExec=/usr/bin/true %F\n",
        )?;
        let mut launcher = HowThisMachineStartsThings {
            connection: zbus::block_on(
                zbus::connection::Builder::address(address.as_str())?.build(),
            )?,
            entries: vec![dir.path().to_owned()],
            handed: Some(Vec::new()),
            search: None,
            starts: AtomicU64::new(0),
        };
        let id = "org.example.Demo";
        let path = dir.path().join("notes");
        std::fs::write(&path, "hello")?;
        assert!(launcher.started(id, WhoAskedToStart::ThePerson));
        assert_eq!(
            launcher.started_with_a_file(id, &path),
            alo_acting::Opened::InTheirWindow
        );
        assert_eq!(events.try_iter().count(), 2);
        launcher.handed = None;
        assert!(!launcher.started(id, WhoAskedToStart::ThePerson));
        assert_eq!(
            launcher.started_with_a_file(id, &path),
            alo_acting::Opened::CouldNotStart
        );
        assert!(events.try_recv().is_err());
        Ok(())
    }
}
