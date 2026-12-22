//! Optional native Geany session. Only query a fresh, dedicated instance
//! after a granted file open. Never enumerate the user's usual editors.
use std::fs::{self, File, Metadata};
use std::io::{Read, Write};
use std::os::unix::{fs::MetadataExt, net::UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Local to one dispatch. Keeping the inode pinned prevents inode reuse.
pub(crate) struct Pending {
    /// Private endpoint reserved for this editor.
    socket: PathBuf,
    /// Keep the approved inode alive.
    pinned: File,
    /// Original identity and change time.
    before: Metadata,
}

impl Pending {
    /// Capture the approved target before dispatch.
    pub(crate) fn before(asked: &alo_acting::ToOpenAFile) -> Option<Self> {
        if asked.application().identifier() != "geany" {
            return None;
        }
        let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
        let dir = runtime.symlink_metadata().ok()?;
        if !runtime.is_absolute()
            || !dir.is_dir()
            || dir.mode() & 0o077 != 0
            || dir.uid() != rustix::process::geteuid().as_raw()
        {
            return None;
        }
        let socket = runtime.join("alo-geany.sock");
        if socket.symlink_metadata().err()?.kind() != std::io::ErrorKind::NotFound {
            return None;
        }
        let pinned = pin(asked.file())?;
        let before = pinned.metadata().ok()?;
        before.is_file().then_some(Self {
            socket,
            pinned,
            before,
        })
    }

    /// Require both editor evidence and stable file identity.
    pub(crate) fn confirmed(self, file: &Path) -> bool {
        let until = Instant::now() + Duration::from_secs(12);
        while Instant::now() < until {
            if let Some(stream) = connect(&self.socket) {
                return peer_is_geany(&stream)
                    && exact(stream, file)
                    && self.pinned.metadata().is_ok_and(|m| same(&self.before, &m))
                    && pin(file)
                        .and_then(|f| f.metadata().ok())
                        .is_some_and(|m| same(&self.before, &m));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }
}

/// Hold a path without reading its contents or following a final symlink.
fn pin(file: &Path) -> Option<File> {
    use rustix::fs::{Mode, OFlags, open};
    open(
        file,
        OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()
    .map(File::from)
}

/// Check the inode and change time.
fn same(a: &Metadata, b: &Metadata) -> bool {
    (a.dev(), a.ino(), a.ctime(), a.ctime_nsec()) == (b.dev(), b.ino(), b.ctime(), b.ctime_nsec())
}

/// Do not block on a full listen queue.
fn connect(path: &Path) -> Option<UnixStream> {
    use rustix::net::{
        AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with,
    };
    let fd = socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::NONBLOCK | SocketFlags::CLOEXEC,
        None,
    )
    .ok()?;
    connect(&fd, &SocketAddrUnix::new(path).ok()?).ok()?;
    let stream = UnixStream::from(fd);
    stream.set_nonblocking(false).ok()?;
    Some(stream)
}

/// Only query a same-user system Geany process.
fn peer_is_geany(stream: &UnixStream) -> bool {
    let Ok(peer) = rustix::net::sockopt::socket_peercred(stream) else {
        return false;
    };
    peer.uid == rustix::process::geteuid()
        && fs::read_link(format!("/proc/{}/exe", peer.pid.as_raw_nonzero()))
            .is_ok_and(|p| p == Path::new("/usr/bin/geany"))
}

/// Geany's doclist response ends with LF, ETX and EOF. Require the
/// complete single-document response. Never send it the expected path.
fn exact(mut stream: UnixStream, file: &Path) -> bool {
    let mut expected = file.as_os_str().as_encoded_bytes().to_vec();
    if expected.iter().any(u8::is_ascii_control) || !file.is_absolute() {
        return false;
    }
    expected.extend_from_slice(b"\n\x03");
    // Geany accepts several commands per connection. End our request
    // stream so the editor can close after its single response.
    let wait = Duration::from_secs(8);
    if stream.set_write_timeout(Some(wait)).is_err()
        || stream.write_all(b"doclist\n").is_err()
        || stream.shutdown(std::net::Shutdown::Write).is_err()
    {
        return false;
    }
    let until = Instant::now() + wait;
    let mut buffer = [0; 512];
    let mut rest = expected.as_slice();
    loop {
        if stream
            .set_read_timeout(Some(until.saturating_duration_since(Instant::now())))
            .is_err()
        {
            return false;
        }
        match stream.read(&mut buffer) {
            Ok(0) => return rest.is_empty(),
            Ok(count) => {
                let Some(tail) = buffer
                    .get(..count)
                    .and_then(|chunk| rest.strip_prefix(chunk))
                else {
                    return false;
                };
                rest = tail;
            }
            Err(_) => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_and_symlink_are_not_the_pinned_document() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("notes");
        fs::write(&path, "original")?;
        let pinned = pin(&path).ok_or_else(|| std::io::Error::other("pin"))?;
        let original = pinned.metadata()?;
        assert!(same(&original, &fs::metadata(&path)?));
        fs::rename(&path, dir.path().join("previous"))?;
        fs::write(&path, "original")?;
        assert!(!same(&original, &fs::metadata(&path)?));
        std::os::unix::fs::symlink(&path, dir.path().join("link"))?;
        assert!(
            pin(&dir.path().join("link"))
                .is_some_and(|link| link.metadata().is_ok_and(|m| !m.is_file()))
        );
        Ok(())
    }

    #[test]
    fn editor_can_wait_for_request_eof_before_closing() -> std::io::Result<()> {
        let (client, mut app) = UnixStream::pair()?;
        app.set_read_timeout(Some(Duration::from_secs(2)))?;
        let editor = std::thread::spawn(move || -> std::io::Result<()> {
            let mut query = String::new();
            app.read_to_string(&mut query)?;
            assert_eq!(query, "doclist\n");
            app.write_all(b"/work/notes.txt\n\x03")
        });
        let verified = exact(client, Path::new("/work/notes.txt"));
        editor
            .join()
            .map_err(|_| std::io::Error::other("editor"))??;
        assert!(verified);
        Ok(())
    }

    #[test]
    fn only_a_single_exact_document_counts() -> std::io::Result<()> {
        for (reply, expected) in [
            ("/work/notes.txt\n\x03", true),
            ("/other/notes.txt\n\x03", false),
            ("/work/notes.txt\n", false),
            ("/work/notes.txt\n/other\n\x03", false),
            ("/work/notes.txt\n\x03extra", false),
            ("", false),
        ] {
            let (client, mut app) = UnixStream::pair()?;
            assert!(!peer_is_geany(&client));
            app.write_all(reply.as_bytes())?;
            app.shutdown(std::net::Shutdown::Write)?;
            assert_eq!(exact(client, Path::new("/work/notes.txt")), expected);
            let mut query = String::new();
            app.read_to_string(&mut query)?;
            assert_eq!(query, "doclist\n");
        }
        Ok(())
    }
}
