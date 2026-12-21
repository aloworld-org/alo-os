//! Private one-shot editor review. Run both calls on the editor worker.
//! The connection is the scope of the approval. No reconnect or replay.
use alo_protocol::editor_copy::{Reply, Request, Snapshot};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};

/// The only value the compositor needs for the review.
#[derive(Debug)]
pub struct Question {
    /// Challenge bound to the daemon-held snapshot.
    pub number: u64,
    /// Target child of Documents.
    pub name: String,
    /// Single-use response.
    pub decision: std::sync::mpsc::SyncSender<bool>,
}

/// Never put the buffer in task history.
pub struct Ticket {
    /// Authenticated connection to the daemon.
    stream: UnixStream,
    /// Immutable snapshot.
    snapshot: Snapshot,
    /// Challenge issued for this copy.
    number: u64,
}

/// Exchange one bounded record without reconnecting.
fn exchange(stream: &mut UnixStream, request: &Request) -> Option<Reply> {
    let line = request.line()?;
    writeln!(stream, "{line}").ok()?;
    let mut reply = String::new();
    BufReader::new(stream)
        .take(512)
        .read_line(&mut reply)
        .ok()?;
    Reply::read(reply.strip_suffix('\n')?)
}
impl Ticket {
    /// Request a review from the local daemon without writing a file.
    #[must_use]
    pub fn prepare(socket: &Path, snapshot: Snapshot) -> Option<Self> {
        let mut stream = UnixStream::connect(socket).ok()?;
        stream.set_read_timeout(Some(Duration::from_secs(8))).ok()?;
        stream
            .set_write_timeout(Some(Duration::from_secs(3)))
            .ok()?;
        let request = Request::ReviewEditorCopyV1(snapshot);
        let Reply::Review(number) = exchange(&mut stream, &request)? else {
            return None;
        };
        let Request::ReviewEditorCopyV1(snapshot) = request else {
            return None;
        };
        Some(Self {
            stream,
            snapshot,
            number,
        })
    }
    /// Post a question off the frame loop and check the document again
    /// after a genuine click. Closing the review drops its only sender.
    pub fn decide(
        mut self,
        show: impl FnOnce(Question),
        current: impl FnOnce(&Snapshot) -> bool,
    ) -> Reply {
        let (decision, answer) = std::sync::mpsc::sync_channel(1);
        show(Question {
            number: self.number,
            name: self.snapshot.name.clone(),
            decision,
        });
        let allow =
            answer.recv_timeout(Duration::from_secs(115)) == Ok(true) && current(&self.snapshot);
        let result = exchange(
            &mut self.stream,
            &Request::AnswerEditorCopyV1 {
                number: self.number,
                allow,
            },
        );
        if !allow {
            return Reply::Denied;
        }
        match result {
            Some(Reply::Saved) => Reply::Saved,
            Some(Reply::Denied) => Reply::Denied,
            _ => Reply::Unverified,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    /// A real socket pair exercises one answer and a missing acknowledgement.
    fn decide(click: Option<bool>, same: bool, ack: Option<Reply>) -> Reply {
        let (stream, mut server) = UnixStream::pair().unwrap();
        let ticket = Ticket {
            stream,
            number: 8,
            snapshot: Snapshot {
                app: "editor".into(),
                owner: ":1.1".into(),
                object: "/doc".into(),
                text: "sample".into(),
                name: "Doc.txt".into(),
            },
        };
        let reader = std::thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(&server).read_line(&mut line).unwrap();
            assert!(
                matches!(Request::read(&line),Some(Request::AnswerEditorCopyV1 { number:8, allow }) if allow == (click==Some(true) && same))
            );
            if let Some(reply) = ack {
                writeln!(server, "{}", reply.line().unwrap()).unwrap();
            }
        });
        let result = ticket.decide(
            |q| {
                if let Some(choice) = click {
                    q.decision.try_send(choice).unwrap();
                    assert!(q.decision.try_send(true).is_err());
                }
            },
            |s| same && s.text == "sample",
        );
        reader.join().unwrap();
        result
    }
    #[test]
    fn only_a_current_explicit_allow_can_publish() {
        for click in [None, Some(false)] {
            assert_eq!(decide(click, true, Some(Reply::Denied)), Reply::Denied);
        }
        assert_eq!(
            decide(Some(true), false, Some(Reply::Denied)),
            Reply::Denied
        );
        assert_eq!(decide(Some(true), true, None), Reply::Unverified);
        assert_eq!(decide(Some(true), true, Some(Reply::Saved)), Reply::Saved);
    }
}
