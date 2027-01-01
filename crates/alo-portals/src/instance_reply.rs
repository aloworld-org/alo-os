//! Authenticate a Flatpak instance report before looking up the editor.
//! Another concurrently launched child may inherit the same descriptor.
//! A connected Unix datagram carries kernel credentials for each write.

use crate::HeldProcess;
use std::io::{self, IoSliceMut};
use std::mem::MaybeUninit;
use std::os::unix::net::UnixDatagram;

use rustix::net::{RecvAncillaryBuffer, RecvAncillaryMessage, RecvFlags, ReturnFlags, recvmsg};

/// Receiver created before the desktop launches Flatpak.
pub struct InstanceChannel(UnixDatagram);

impl InstanceChannel {
    /// Return the receiver and the close-on-exec writer. Only the launcher
    /// should arrange inheritance of the writer, immediately before spawn.
    ///
    /// # Errors
    /// Refuse a missing channel, blocking reads or missing credentials.
    pub fn pair() -> io::Result<(Self, UnixDatagram)> {
        let (receiver, sender) = UnixDatagram::pair()?;
        receiver.set_nonblocking(true)?;
        rustix::net::sockopt::set_socket_passcred(&receiver, true)?;
        Ok((Self(receiver), sender))
    }

    /// Bind once to the process held by the desktop before it reaps the child.
    #[must_use]
    pub fn bind(self, launcher: HeldProcess) -> InstanceReply {
        InstanceReply {
            launcher,
            receiver: Some(self.0),
        }
    }
}

/// Discard on cancellation or timeout. A reply identifies only an instance.
/// The caller must still verify the active page, pinned file and live grant.
pub struct InstanceReply {
    /// A process descriptor prevents accepting a recycled PID.
    launcher: HeldProcess,
    /// Consumed on the first packet, including an invalid one.
    receiver: Option<UnixDatagram>,
}

impl InstanceReply {
    /// Poll once. No reply yet returns `Ok(None)`. Never wait on the desktop
    /// thread. The caller must enforce its own deadline and check Stop.
    ///
    /// # Errors
    /// Reject invalid, truncated, foreign or already consumed reports.
    pub fn poll(&mut self) -> io::Result<Option<String>> {
        let socket = self.receiver.take().ok_or(io::ErrorKind::BrokenPipe)?;
        let packet = receive(&socket, self.launcher.number());
        if !self.launcher.is_still_alive() {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        match packet {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                self.receiver = Some(socket);
                Ok(None)
            }
            reply => reply.map(Some),
        }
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
    if msg.flags.contains(ReturnFlags::TRUNC) || msg.flags.contains(ReturnFlags::CTRUNC) {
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
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn incomplete_control_data_invalidates_even_a_valid_number() -> io::Result<()> {
        use rustix::net::{SendAncillaryBuffer, SendAncillaryMessage, SendFlags, sendmsg};
        use std::io::IoSlice;
        use std::os::fd::AsFd;
        let (receiver, other) = UnixDatagram::pair()?;
        rustix::net::sockopt::set_socket_passcred(&receiver, true)?;
        // The receiver only has space for the mandatory sender credentials.
        let file = std::fs::File::open("/dev/null")?;
        let fds = [file.as_fd()];
        let mut space = [MaybeUninit::uninit(); rustix::cmsg_space!(ScmRights(1))];
        let mut ancillary = SendAncillaryBuffer::new(&mut space);
        assert!(ancillary.push(SendAncillaryMessage::ScmRights(&fds)));
        sendmsg(
            &other,
            &[IoSlice::new(b"42")],
            &mut ancillary,
            SendFlags::empty(),
        )?;
        let pid = rustix::process::getpid().as_raw_pid().unsigned_abs();
        assert_eq!(
            receive(&receiver, pid).err().map(|e| e.kind()),
            Some(ErrorKind::InvalidData)
        );
        Ok(())
    }

    #[test]
    fn no_credentials_or_incomplete_number_gives_no_identity() -> io::Result<()> {
        let (receiver, other) = UnixDatagram::pair()?;
        let pid = rustix::process::getpid()
            .as_raw_nonzero()
            .get()
            .unsigned_abs();
        other.send(b"42")?;
        assert_eq!(
            receive(&receiver, pid).err().map(|e| e.kind()),
            Some(ErrorKind::PermissionDenied)
        );
        rustix::net::sockopt::set_socket_passcred(&receiver, true)?;
        for bytes in [
            b"".as_slice(),
            b"12x",
            b"123456789012345678901",
            b"1\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0x",
        ] {
            other.send(bytes)?;
            assert_eq!(
                receive(&receiver, pid).err().map(|e| e.kind()),
                Some(ErrorKind::InvalidData)
            );
        }
        Ok(())
    }
}
