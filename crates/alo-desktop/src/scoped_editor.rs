//! A separate Text Editor in the person's session, never a private profile.
//! The daemon has checked the application and file grants. A launch reply
//! alone proves neither the page shown nor authority to read or edit it.

use alo_acting::Opened;
use alo_launching::{TheEntry, flatpak_instance::standalone_editor};
use alo_portals::{
    HeldProcess,
    instance_reply::{InstanceChannel, InstanceReply},
};
use alo_shell::a_file_alo_opens::AskedToOpenAFile;
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Shorter than the daemon's five-second socket timeout.
const WAIT: Duration = Duration::from_secs(4);

/// Both the start and receipt must fit inside the same budget.
fn on_time(elapsed: Duration) -> bool {
    elapsed < WAIT
}

/// The process and session boundaries, supplied by the desktop.
pub(crate) struct Host {
    /// Build the launcher command for the validated executable.
    pub(crate) command: fn(&str) -> Command,
    /// Read the login environment.
    pub(crate) session: fn() -> Result<Vec<String>, String>,
}

/// Retain children for nonblocking reaping, never for reusing a window.
#[derive(Default)]
pub(crate) struct Editors(Vec<Launch>);

/// One specific child, even if several instances have the same app ID.
struct Launch {
    /// Always reaped, including after a lost reply.
    child: Child,
    /// Discard the connection, file name and channel at the first outcome.
    pending: Option<(AskedToOpenAFile, InstanceReply, Instant)>,
}

impl Editors {
    /// No fallback to shared activation, including on an uncertain launch.
    pub(crate) fn open(
        &mut self,
        ask: AskedToOpenAFile,
        entries: &[PathBuf],
        display: Option<&[String]>,
        host: &Host,
    ) -> bool {
        let began = Instant::now();
        let Some((child, channel)) = launch(&ask, entries, display, began, host) else {
            ask.answered(Opened::CouldNotStart);
            return false;
        };
        let pending =
            HeldProcess::opened_for(child.id()).map(|held| (ask, channel.bind(held), began));
        let bound = pending.is_some();
        self.0.push(Launch { child, pending });
        bound
    }

    /// Poll once per frame. A missing or invalid receipt closes the connection
    /// without claiming that nothing ran or starting the editor a second time.
    pub(crate) fn poll(&mut self, now: Instant) {
        self.0.retain_mut(|launch| {
            if let Some((ask, mut reply, began)) = launch.pending.take()
                && on_time(now.saturating_duration_since(began))
            {
                match reply.poll() {
                    Ok(Some(instance)) => {
                        let Ok(id) = instance.parse::<std::num::NonZeroU32>() else {
                            return matches!(launch.child.try_wait(), Ok(None));
                        };
                        eprintln!("alo-desktop: verified standalone Text Editor launcher");
                        eprintln!(
                            "alo-desktop: {}",
                            alo_acting::said_on_the_log::a_file_was_opened(
                                ask.application(),
                                Opened::InTheirWindow,
                            )
                        );
                        ask.answered(Opened::Standalone(id));
                    }
                    Ok(None) => launch.pending = Some((ask, reply, began)),
                    Err(_) => {}
                }
            }
            matches!(launch.child.try_wait(), Ok(None))
        });
    }
}

/// Start only the installed command selected for the granted path.
fn launch(
    ask: &AskedToOpenAFile,
    entries: &[PathBuf],
    display: Option<&[String]>,
    began: Instant,
    host: &Host,
) -> Option<(Child, InstanceChannel)> {
    let location = alo_launching::where_the_entry_is(ask.application(), entries)?;
    let entry = TheEntry::read(&std::fs::read_to_string(location).ok()?)?;
    let (channel, writer) = InstanceChannel::pair().ok()?;
    let plan = standalone_editor(&entry, ask.file(), writer.as_raw_fd())?;
    let (program, args) = plan.split_first()?;
    let mut handed = display?.to_vec();
    let answer = crate::telling_applications_to_describe_themselves::the_persons_answer();
    if answer.chose {
        handed.extend(alo_launching::what_a_start_is_handed(answer.describe));
    }
    let session = (host.session)().ok()?;
    let mut command = (host.command)(program);
    command
        .args(args)
        .env_clear()
        .envs(alo_launching::alos_copy_starts_with(&session, &handed))
        .current_dir(std::env::var_os("HOME")?)
        .stdin(Stdio::null());
    if !on_time(began.elapsed()) {
        return None;
    }
    rustix::io::fcntl_setfd(&writer, rustix::io::FdFlags::empty()).ok()?;
    let child = command.spawn().ok()?;
    drop(writer);
    Some((child, channel))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_at_the_deadline_is_too_late() {
        assert!(on_time(Duration::from_millis(3999)));
        assert!(!on_time(Duration::from_secs(4)));
        assert!(!on_time(Duration::from_secs(5)));
    }
}
