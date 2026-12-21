//! Keep the grant, intent, network indicator and inventory in the daemon.
//! Only the already-authorized Flatpak operation needs the active session.
//! Never fall back to another installer after dispatch.
use alo_applications::Application;
use alo_software::{Configured, Failed, SourceName, TheRentedTool, Tool};
use std::io::{Read as _, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The usual system inventory and the signed-in desktop's door.
pub(crate) struct DesktopInstaller {
    /// Queries stay independent of the session's acknowledgement.
    local: TheRentedTool,
    /// The compositor's existing private socket.
    socket: PathBuf,
}

impl DesktopInstaller {
    /// Use the same endpoint as the other application verbs.
    pub(crate) fn at(socket: &Path) -> Self {
        Self {
            local: TheRentedTool::on_this_machine(),
            socket: socket.into(),
        }
    }
}

/// A missing or ambiguous acknowledgement is never a reason to run again.
fn unavailable() -> Failed {
    Failed::DidNotAnswer {
        said: "No confirmed installation from the signed-in desktop".into(),
    }
}

/// Require the exact final acknowledgement including EOF.
fn dispatch(mut stream: UnixStream, id: &str) -> std::io::Result<bool> {
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    stream.set_read_timeout(Some(Duration::from_secs(300)))?;
    writeln!(stream, "install-flathub-v1 {id}")?;
    let mut reply = Vec::new();
    stream.take(4).read_to_end(&mut reply)?;
    Ok(reply == b"ok\n")
}

impl Tool for DesktopInstaller {
    fn sources(&self) -> Result<Vec<Configured>, Failed> {
        self.local.sources()
    }
    fn installed(&self) -> Result<Vec<String>, Failed> {
        self.local.installed()
    }
    fn open(&self) -> Result<Vec<String>, Failed> {
        self.local.open()
    }
    fn updates(&self, s: &SourceName) -> Result<Vec<String>, Failed> {
        self.local.updates(s)
    }
    fn update(&self, a: &Application) -> Result<(), Failed> {
        self.local.update(a)
    }
    fn remove(&self, a: &Application) -> Result<(), Failed> {
        self.local.remove(a)
    }
    fn install_a_file(&self, a: &Application, path: &Path) -> Result<(), Failed> {
        self.local.install_a_file(a, path)
    }
    fn install(&self, source: &SourceName, app: &Application) -> Result<(), Failed> {
        if source.as_str() != "flathub" || !self.local.through().is_straight() {
            return self.local.install(source, app);
        }
        let stream = UnixStream::connect(&self.socket).map_err(|_| unavailable())?;
        let peer = rustix::net::sockopt::socket_peercred(&stream).map_err(|_| unavailable())?;
        eprintln!("install-trace: reached desktop peer");
        if peer.uid != rustix::process::geteuid()
            || std::fs::read_link(format!("/proc/{}/exe", peer.pid.as_raw_nonzero()))
                .ok()
                .as_deref()
                != Some(Path::new("/usr/bin/alo-desktop"))
        {
            return Err(unavailable());
        }
        if dispatch(stream, app.identifier()).unwrap_or(false) {
            Ok(())
        } else {
            Err(unavailable())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_single_complete_acknowledgement_counts() -> std::io::Result<()> {
        use std::io::{BufRead as _, BufReader};
        for reply in ["ok\n", "ok", "ok\nok\n", "", "failed\n"] {
            let (client, server) = UnixStream::pair()?;
            let worker = std::thread::spawn(move || dispatch(client, "org.example.Editor"));
            let mut reader = BufReader::new(server);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            assert_eq!(line, "install-flathub-v1 org.example.Editor\n");
            reader.get_mut().write_all(reply.as_bytes())?;
            drop(reader);
            assert!(matches!(worker.join(),Ok(Ok(ok)) if ok==(reply=="ok\n")));
        }
        Ok(())
    }
}
