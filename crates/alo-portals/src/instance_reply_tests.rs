//! Exercise actual Linux sender credentials, including a second writer.
use super::*;
use std::io::ErrorKind;
use std::process::Stdio;
use std::time::Duration;

#[test]
fn only_the_launched_child_can_answer_once() -> io::Result<()> {
    let mut reply = InstanceReply::start(|fd| {
        let mut cmd = Command::new("/bin/bash");
        cmd.arg("-c")
            .arg(format!("read -r line && printf 12345 >&{fd}"))
            .stdin(Stdio::piped());
        Ok(cmd)
    })?;
    assert_eq!(reply.poll()?, None);
    use std::io::Write as _;
    reply
        .child
        .stdin
        .take()
        .ok_or(ErrorKind::BrokenPipe)?
        .write_all(b"go\n")?;
    let mut value = None;
    for _ in 0..200 {
        value = reply.poll()?;
        if value.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(value.as_deref(), Some("12345"));
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::BrokenPipe)
    );
    assert!(reply.into_child().wait()?.success());
    Ok(())
}

#[test]
fn unrelated_writer_cannot_supply_an_instance() -> io::Result<()> {
    let (receiver, other) = UnixDatagram::pair()?;
    rustix::net::sockopt::set_socket_passcred(&receiver, true)?;
    let child = Command::new("/bin/true").spawn()?;
    let mut reply = InstanceReply {
        child,
        receiver: Some(receiver),
    };
    other.send(b"42")?;
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::PermissionDenied)
    );
    assert_eq!(
        reply.poll().err().map(|e| e.kind()),
        Some(ErrorKind::BrokenPipe)
    );
    assert!(reply.into_child().wait()?.success());
    Ok(())
}

#[test]
fn no_credentials_or_incomplete_number_gives_no_identity() -> io::Result<()> {
    let (receiver, other) = UnixDatagram::pair()?;
    let pid = std::process::id();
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
