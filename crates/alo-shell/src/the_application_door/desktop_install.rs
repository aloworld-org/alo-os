//! The system Flatpak helper applies its normal active-session policy.
//! Only the machine's agent daemon can ask. No shell, URLs, extra flags,
//! arbitrary sources or arbitrary Flatpak refs are accepted.
use alo_software::{Catalogue, TheRentedTool, Tool};
use std::io::Write as _;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Only one install may be in flight. Never queue another effect.
static BUSY: AtomicBool = AtomicBool::new(false);

/// A same-user socket alone is insufficient. Verify the service identity
/// supplied by the kernel, never a PID or executable supplied on the wire.
fn daemon(stream: &UnixStream) -> std::io::Result<()> {
    let peer = rustix::net::sockopt::socket_peercred(stream)?;
    let pid = peer.pid.as_raw_nonzero();
    authorize(
        peer.uid.as_raw(),
        &std::fs::read_to_string(format!("/proc/{pid}/cgroup"))?,
        &std::fs::read_link(format!("/proc/{pid}/exe"))?,
    )
}

/// All three attributes must independently match.
fn authorize(uid: u32, groups: &str, exe: &Path) -> std::io::Result<()> {
    let service = groups.lines().any(|line| {
        line.strip_prefix("0::")
            .is_some_and(|path| Path::new(path).starts_with("/system.slice/alo-agentd.service"))
    });
    if uid == rustix::process::geteuid().as_raw()
        && service
        && exe == Path::new("/usr/bin/alo-agentd")
    {
        Ok(())
    } else {
        Err(std::io::ErrorKind::PermissionDenied.into())
    }
}

/// Only the exact catalogue ID from the built-in Flathub list.
fn listed<'a>(catalogue: &'a Catalogue, id: &str) -> Option<&'a alo_software::Listed> {
    catalogue.every().iter().find(|app| {
        app.application().identifier() == id
            && matches!(
                (app.source().as_str(), app.signed_release()),
                ("flathub", None)
            )
    })
}

/// Start outside the frame loop. Absence of the final acknowledgement is
/// inconclusive. The daemon still checks the machine's own inventory.
pub(super) fn requested(mut stream: UnixStream, id: String) -> std::io::Result<()> {
    daemon(&stream)?;
    BUSY.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map_err(|_| std::io::ErrorKind::WouldBlock)?;
    std::thread::Builder::new()
        .name("desktop-install".into())
        .spawn(move || {
            let installed = Catalogue::decided().is_ok_and(|catalogue| {
                listed(&catalogue, &id).is_some_and(|app| {
                    TheRentedTool::on_this_machine()
                        .install(app.source(), app.application())
                        .is_ok()
                })
            });
            if installed {
                let _ = stream.write_all(b"ok\n");
            }
            BUSY.store(false, Ordering::Release);
        })
        .inspect_err(|_| BUSY.store(false, Ordering::Release))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_catalogue_identifiers_can_reach_flatpak() -> Result<(), alo_software::NotCatalogued> {
        let catalogue = Catalogue::decided()?;
        assert!(listed(&catalogue, "org.kde.kate").is_some());
        for id in [
            "",
            "--user",
            "org.example.unlisted",
            "org.kde.kate x",
            "org.kde.kate\n",
            "org.kde.kate//stable",
        ] {
            assert!(listed(&catalogue, id).is_none());
        }
        Ok(())
    }
    #[test]
    fn neither_a_matching_name_nor_a_matching_group_alone_is_sufficient() {
        let uid = rustix::process::geteuid().as_raw();
        let service = "0::/system.slice/alo-agentd.service";
        let exe = Path::new("/usr/bin/alo-agentd");
        assert!(authorize(uid, service, exe).is_ok());
        assert!(authorize(uid.wrapping_add(1), service, exe).is_err());
        assert!(authorize(uid, service, Path::new("/tmp/alo-agentd")).is_err());
        for other in [
            "",
            "0::/user.slice/alo-agentd.service",
            "0::/system.slice/alo-agentd.service-copy",
            "1::/system.slice/alo-agentd.service",
        ] {
            assert!(authorize(uid, other, exe).is_err());
        }
    }

    #[test]
    fn same_user_without_daemon_identity_is_refused() -> std::io::Result<()> {
        let (a, b) = UnixStream::pair()?;
        assert!(requested(a, "org.example.unlisted".into()).is_err());
        drop(b);
        Ok(())
    }
}
