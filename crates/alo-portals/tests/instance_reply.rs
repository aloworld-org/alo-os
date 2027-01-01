//! Real Linux credentials on a private socket, with synthetic instance IDs.
#![cfg(target_os = "linux")]
use alo_portals::{HeldProcess, instance_reply::InstanceChannel};
use std::io::{self, ErrorKind, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

/// Pin a test process while it still exists.
fn hold(pid: u32) -> io::Result<HeldProcess> {
    HeldProcess::opened_for(pid).ok_or(ErrorKind::NotFound.into())
}

#[test]
fn only_the_launched_child_can_answer_once() -> io::Result<()> {
    let (channel, sender) = InstanceChannel::pair()?;
    let mut child = Command::new("/bin/sh")
        .args(["-c", "read -r line && printf 12345 && read -r done"])
        .stdin(Stdio::piped())
        .stdout(Stdio::from(std::os::fd::OwnedFd::from(sender)))
        .spawn()?;
    let mut reply = channel.bind(hold(child.id())?);
    assert_eq!(reply.poll()?, None);
    let mut input = child.stdin.take().ok_or(ErrorKind::BrokenPipe)?;
    input.write_all(b"go\n")?;
    let mut value = None;
    for _ in 0..200 {
        value = reply.poll()?;
        if value.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    input.write_all(b"done\n")?;
    assert!(child.wait()?.success());
    assert_eq!(value.as_deref(), Some("12345"));
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::BrokenPipe)
    );
    Ok(())
}

#[test]
fn unrelated_writer_cannot_supply_an_instance() -> io::Result<()> {
    let (channel, other) = InstanceChannel::pair()?;
    let mut child = Command::new("/bin/cat").stdin(Stdio::piped()).spawn()?;
    let mut reply = channel.bind(hold(child.id())?);
    other.send(b"42")?;
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::PermissionDenied)
    );
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::BrokenPipe)
    );
    assert!(child.wait()?.success());
    Ok(())
}

#[test]
fn a_reaped_launcher_cannot_identify_an_editor() -> io::Result<()> {
    let (channel, sender) = InstanceChannel::pair()?;
    let mut child = Command::new("/bin/cat").stdin(Stdio::piped()).spawn()?;
    let mut reply = channel.bind(hold(child.id())?);
    assert!(child.wait()?.success());
    sender.send(b"42")?;
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::BrokenPipe)
    );
    Ok(())
}
