//! Authenticate a Flatpak instance report before looking up the editor.
//! Another concurrently launched child may inherit the same descriptor.
//! A connected Unix datagram carries kernel credentials for each write.

use std::io::{self, IoSliceMut};
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixDatagram;
use std::process::{Child, Command};

use rustix::net::{RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, ReturnFlags, recvmsg};

/// The child remains unreaped while the sender PID is being checked.
/// Discard this channel on cancellation, timeout or the first reply. The
/// caller must still reap the child and check the active page and grant.
pub struct InstanceReply {
    /// Remains owned until no further packet can be accepted.
    child: Child,
    /// Consumed on the first datagram, including an invalid one.
    receiver: Option<UnixDatagram>,
}

impl InstanceReply {
    /// Prepare the trusted launch command with its instance descriptor.
    /// Only the spawn itself needs an inheritable descriptor.
    ///
    /// # Errors
    /// Refuse a missing channel, rejected command or failed launch.
    pub fn start(prepare: impl FnOnce(i32) -> io::Result<Command>) -> io::Result<Self> {
        let (receiver, sender) = UnixDatagram::pair()?;
        receiver.set_nonblocking(true)?;
        rustix::net::sockopt::set_socket_passcred(&receiver, true)?;
        let mut command = prepare(sender.as_raw_fd())?;
        rustix::io::fcntl_setfd(&sender, rustix::io::FdFlags::empty())?;
        let child = command.spawn()?;
        drop(sender);
        Ok(Self {
            child,
            receiver: Some(receiver),
        })
    }

    /// Poll once. No reply yet returns `Ok(None)`. Never wait on the desktop
    /// thread. The caller must enforce its own deadline and check Stop.
    ///
    /// # Errors
    /// Reject invalid, truncated, foreign or already consumed reports.
    pub fn poll(&mut self) -> io::Result<Option<String>> {
        let socket = self.receiver.take().ok_or(io::ErrorKind::BrokenPipe)?;
        match receive(&socket, self.child.id()) {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                self.receiver = Some(socket);
                Ok(None)
            }
            reply => reply.map(Some),
        }
    }

    /// End observation and return the launcher for normal child management.
    #[must_use]
    pub fn into_child(self) -> Child {
        self.child
    }
}

/// Accept just one bounded datagram from the expected launcher.
fn receive(socket: &UnixDatagram, pid: u32) -> io::Result<String> {
    let mut bytes = [0_u8; 32];
    let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmCredentials(1))];
    let mut ancillary = RecvAncillaryBuffer::new(&mut space);
    let msg = recvmsg(
        socket,
        &mut [IoSliceMut::new(&mut bytes)],
        &mut ancillary,
        RecvFlags::CMSG_CLOEXEC,
    )?;
    if msg
        .flags
        .intersects(ReturnFlags::TRUNC | ReturnFlags::CTRUNC)
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut controls = ancillary.drain();
    let Some(RecvAncillaryMessage::ScmCredentials(sender)) = controls.next() else {
        return Err(io::ErrorKind::PermissionDenied.into());
    };
    if u32::try_from(sender.pid.as_raw_pid()).ok() != Some(pid)
        || sender.uid != rustix::process::getuid()
    {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    bytes
        .get(..msg.bytes)
        .and_then(alo_launching::an_instance_number)
        .ok_or(io::ErrorKind::InvalidData.into())
}

#[cfg(test)]
#[path = "instance_reply_tests.rs"]
mod tests;
