//! A single private Documents copy. Only the authenticated person's connection
//! can stage and redeem it. The model never chooses or receives a grant.
use super::{Binding, CopyTarget, application};
use crate::Remembering;
use alo_adapters::NodeAt;
use alo_capability::{Grantee, Held};
use alo_protocol::editor_copy::{Reply, Request, Snapshot};
use std::{
    fs::OpenOptions,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, SystemTime},
};

/// Owned by one connection. No Debug output of document data.
#[derive(Default)]
pub(crate) struct CopyReview(Option<Offer>);
impl std::fmt::Debug for CopyReview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CopyReview")
    }
}
/// Every field is pinned before displaying the decision.
struct Offer {
    /// Snapshot from the desktop.
    snapshot: Snapshot,
    /// Original project grant.
    grant: Held,
    /// Selected directory descriptor and folder grant.
    target: CopyTarget,
    /// Expiry.
    until: SystemTime,
    /// Single-use challenge.
    number: u64,
}

impl CopyReview {
    /// Any intervening request discards the original offer.
    pub(crate) fn receive(
        &mut self,
        line: &str,
        source: &dyn Remembering,
        agent: &str,
        standing: Duration,
    ) -> Option<Reply> {
        let old = self.0.take();
        let request = Request::read(line)?;
        let (_, Some(home)) = crate::settings::this_sessions_own() else {
            return Some(Reply::Denied);
        };
        let documents = Path::new(&home).join("Documents");
        let who = Grantee::named(agent);
        Some(match request {
            Request::ReviewEditorCopyV1(snapshot) => {
                self.0 = Offer::prepare(snapshot, source, &who, &documents, standing);
                self.0
                    .as_ref()
                    .map_or(Reply::Denied, |o| Reply::Review(o.number))
            }
            Request::AnswerEditorCopyV1 { number, allow } => match old {
                Some(offer) if allow && number == offer.number => {
                    offer.publish(source, who, Path::new(alo_remembering::THE_FOLDER))
                }
                _ => Reply::Denied,
            },
        })
    }
}
impl Offer {
    /// Only a plain, visible, single-line draft in a granted application.
    fn prepare(
        snapshot: Snapshot,
        source: &dyn Remembering,
        who: &Grantee,
        documents: &Path,
        standing: Duration,
    ) -> Option<Self> {
        let stem = snapshot.name.strip_suffix(".txt")?;
        if !(1..=64).contains(&stem.len())
            || !stem
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            || snapshot.text.trim().is_empty()
            || snapshot.text.len() > 4000
            || snapshot.text.chars().any(char::is_control)
            || !snapshot.owner.starts_with(':')
            || !snapshot.object.starts_with('/')
            || snapshot.app.is_empty()
            || alo_capability::is_a_persons_own(&snapshot.app)
        {
            return None;
        }
        let mut bytes = [0; 8];
        getrandom::fill(&mut bytes).ok()?;
        let now = SystemTime::now();
        let until = now.checked_add(standing.min(Duration::from_secs(120)))?;
        let grant = application(source, who, &snapshot.app, now).ok()?;
        let binding = Binding {
            source,
            who: who.clone(),
            grant: grant.clone(),
            app: snapshot.app.clone(),
            document: NodeAt {
                holder: snapshot.owner.clone(),
                object: snapshot.object.clone(),
            },
            until,
            stopped: &AtomicBool::new(false),
        };
        let target = CopyTarget::open(&binding, documents, &snapshot.name).ok()?;
        Some(Self {
            snapshot,
            grant,
            target,
            until,
            number: u64::from_ne_bytes(bytes),
        })
    }

    /// Write only a random correlation number and phase, never the subject,
    /// path, bytes or inference. Refuse publication if intent cannot be synced.
    fn audit(&self, folder: &Path, phase: &str) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .mode(0o600)
            .custom_flags(
                rustix::fs::OFlags::NOFOLLOW.bits() as i32
                    | rustix::fs::OFlags::NONBLOCK.bits() as i32,
            )
            .open(folder.join("editor-copies.log"))?;
        if !file.metadata()?.is_file() {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        writeln!(file, "{} {phase}", self.number)?;
        file.sync_all()?;
        std::fs::File::open(folder)?.sync_all()
    }

    /// Approval consumes the review before attempting any write.
    fn publish(self, source: &dyn Remembering, who: Grantee, journal: &Path) -> Reply {
        let s = &self.snapshot;
        let binding = Binding {
            source,
            who,
            grant: self.grant.clone(),
            app: s.app.clone(),
            document: NodeAt {
                holder: s.owner.clone(),
                object: s.object.clone(),
            },
            until: self.until,
            stopped: &AtomicBool::new(false),
        };
        let current = || {
            binding.current(&s.app, &binding.document).is_ok()
                && self.target.valid(&binding, &self.target.folder)
        };
        if !current() || self.audit(journal, "intent").is_err() {
            return Reply::Denied;
        }
        let result = alo_files::editor_copy::save_copy_readback(
            &self.target.folder,
            &s.name,
            &s.text,
            current,
        );
        let (phase, reply) = match result {
            Ok(observed) if observed == s.text => ("verified", Reply::Saved),
            Err(alo_files::editor_copy::CopyFailure::Unverified) | Ok(_) => {
                ("unverified", Reply::Unverified)
            }
            Err(_) => ("failed", Reply::Denied),
        };
        if self.audit(journal, phase).is_ok() {
            reply
        } else {
            Reply::Unverified
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::ThePersonsFile;
    use alo_capability::{Grant, Grants, Reach};
    use std::fs;

    #[test]
    fn inline_copy_rechecks_grants_never_overwrites_and_records_no_content() {
        let root = tempfile::tempdir().unwrap();
        let docs = root.path().join("Documents");
        fs::create_dir(&docs).unwrap();
        let store = ThePersonsFile::at(&root.path().join("grants"));
        let mut grants = Grants::default();
        let now = SystemTime::now();
        let life = Duration::from_secs(600);
        let who = Grantee::named("alo");
        let grant = grants
            .grant(Grant::checked("alo", Reach::Application("l3afpad".into()), now, life).unwrap());
        grants.grant(Grant::checked("alo", Reach::Folder(docs.clone()), now, life).unwrap());
        alo_remembering::kept(store.path(), &grants, now).unwrap();
        let prepare = |name: &str| {
            Offer::prepare(
                Snapshot {
                    app: "l3afpad".into(),
                    owner: ":1.5".into(),
                    object: "/text".into(),
                    name: name.into(),
                    text: "private draft".into(),
                },
                &store,
                &who,
                &docs,
                life,
            )
        };
        assert!(prepare("../out.txt").is_none());
        let target = docs.join("Note.txt");
        let offer = prepare("Note.txt").unwrap();
        assert!(!target.exists());
        assert_eq!(
            offer.publish(&store, who.clone(), root.path()),
            Reply::Saved
        );
        assert_eq!(fs::read_to_string(&target).unwrap(), "private draft");
        assert_eq!(
            prepare("Note.txt")
                .unwrap()
                .publish(&store, who.clone(), root.path()),
            Reply::Denied
        );
        let audit = fs::read_to_string(root.path().join("editor-copies.log")).unwrap();
        assert!(
            audit.contains("verified") && !audit.contains("private") && !audit.contains("Note.txt")
        );
        let offer = prepare("Other.txt").unwrap();
        assert!(grants.revoke(grant));
        alo_remembering::kept(store.path(), &grants, now).unwrap();
        assert_eq!(
            offer.publish(&store, who.clone(), root.path()),
            Reply::Denied
        );
        assert!(!docs.join("Other.txt").exists());
    }
}
