# Contract — what a person's shell sends their agent

Status: public surface. The socket and its first line are
[ADR 0109](../decisions/0109-a-persons-words-reach-the-agent-through-a-socket-systemd-opens-as-the-agent.md)
(2026-10-14); the folders line was added on 2026-10-24; the earlier
conversation was added on 2026-10-28 by
[ADR 0138](../decisions/0138-a-follow-up-is-sent-with-the-conversation-so-far.md);
the window offered was added on 2026-11-10, and where the person's folders are
the same day; whether the person chose full access was added on 2026-11-11; the
turn going on after an answer was added on 2026-11-15.
This document was written on 2026-10-28: until then the lines were described only
in code, in two places that held each other to nothing.

## The socket

`/run/alo-asking/socket`, opened by the person's shell, accepted by
`alo-asking.socket` and handed to one `alo-agent` running as the agent's own
user. **One connection is one request and one turn.** Which person asked is the
kernel's answer (`SO_PEERCRED`), never a field.

The shell is `crates/alo-shell`'s `what_a_person_asked_goes_to_the_agent.rs`;
the agent is `crates/alo-agent`'s `what_the_person_sent.rs`.

## What the shell writes

Up to eight lines, each ending in a newline, written at once:

| Line | When | Shape |
|---|---|---|
| 1 | only when the person has granted folders | `alo-may-reach:` and the folders, separated by a tab |
| 2 | always | **the request**, in the person's own words, on one line — a line break the person typed is written as a space |
| 3 | always, from a shell that knows this line | `alo-earlier:` and the conversation so far, or nothing after the marker for a first request |
| 4 | always, from a shell that knows this line | `alo-this-window:` and the window the person offered, or nothing after the marker for a request about no window |
| 5 | always, from a shell that knows this line | `alo-their-folders:` and where the person's home and standard folders are, or nothing after the marker where the shell knows no home |
| 6 | always, from a shell that knows this line | `alo-full-access:` and `yes` when the person chose full access, or nothing after the marker at every other level |
| 7 | always, from a shell that knows this line | `alo-their-applications:` and the applications installed, each by identifier and name, or nothing after the marker where the shell knows none |
| 8 | always, from a shell that knows this line | `alo-answer-follows:` and `yes` when this shell tells the agent the person's answer on this socket, so the turn goes on after it (*The turn goes on after an answer*, below), or `v1` or `v2` for continuation with automatic reports, or nothing after the marker |

The folders are **a hint for the model, never a capability**: every verb is
still decided by `alo-agentd` against the grants it reads itself. So is the
window.

### Where the person's folders are

*Added 2026-11-10, after a boot walk where the model named
`/Users/username/Documents` on a machine whose home is `/var/home/alo`.*

One JSON object on one line after the marker, holding exactly two fields:

```text
alo-their-folders:{"home":"/var/home/anna","folders":{"Documents":"/var/home/anna/Dokumente"}}
```

| Field | Means |
|---|---|
| `home` | The person's home folder, as their session names it: an absolute path |
| `folders` | Each standard folder by what it is for (`Documents`, `Downloads`, `Pictures`) and where it is, under the name it really has — read from `~/.config/user-dirs.dirs`, the record `alo-their-folders` writes when the account is made. Only folders the record names and that exist are listed; at most 16 (`alo_instructing::THE_MOST_FOLDERS`) |

**When.** Read on the person's side **at the moment they send the request**, for that
request only. **It is the machine's layout and never what is in a folder.** Like the
folders granted, it **allows nothing**: the model is told where things are, that it
must not name another computer's layout, and that what it may reach is decided as for
any other path (`alo_instructing::ThePersonsFolders::told`). It reaches a provider
only inside the question.

**Refused, in words, and nothing driven:** a fifth line that does not begin with
`alo-their-folders:`, one that is not the JSON above or has any other field, a home
or a folder that is not an absolute path, and a line over
`alo_instructing::THE_LONGEST_FOLDERS_LINE` bytes. A shell that sends four lines is
answered with no home said, after the fifth is waited for briefly.

### Whether the person chose full access

*Added 2026-11-11, after a boot walk where a person at full access asked what
folders were in the window they offered and was told nothing had been granted.*
Full access has no folder grants
([ADR 0149](../decisions/0149-full-access-is-everything-the-person-can-do.md)), so
line 1 is never sent there, and a model shown no folders was told that every read
would be refused.

```text
alo-full-access:yes
```

**When.** Read on the person's side from `/var/lib/alo/how-code-runs.toml`
(`docs/contracts/how-code-runs-file.md`) **at the moment they send the request**,
by the rule `alo-agentd` keeps: only an explicit full access is `yes`; not chosen
and a file that will not read are the marker alone. The agent cannot read that
file itself (`0700 alo alo`, ADR 0109), which is why the shell says it.

**It allows nothing.** `alo-agentd` reads the level again at each read, proposal
and approval. At `yes` the model is told it may reach what the person's account
can open, and **no folder is named** (`alo_instructing::WhatItMayReach::told`).

**Refused, in words, and nothing driven:** a sixth line that does not begin with
`alo-full-access:`, or that has anything after the marker but `yes`. A shell
that sends five lines is answered as below full access, after the sixth is waited
for briefly.

### The applications installed

*Added 2026-11-14 by the owner's decision, "Yes, send app names", after a boot
walk where* open vscodium *was refused on a machine that had
`com.vscodium.codium`. [ADR 0001](../decisions/0001-the-capability-model.md),
§4 as amended that day.*

One JSON object on one line after the marker: each application's identifier,
and the name its desktop entry gives it — or its identifier, where it gives
none.

```text
alo-their-applications:{"com.vscodium.codium":"VSCodium","org.gnome.Geary":"Geary"}
```

**When.** Taken on the person's side **at the moment they send the request**,
from what their shell already holds to draw the Dock, for that request only.
**Names and identifiers, and nothing else.** It **allows nothing**: the model is
told to name the identifier of the application meant and not to install a
stand-in, and every application verb is decided by `alo-agentd` against the
grants and the installed list it reads itself
(`alo_instructing::TheApplicationsInstalled::told`). It reaches a provider only
inside the question, under the egress indicator.

At most 512 applications (`alo_instructing::THE_MOST_APPLICATIONS`), identifiers
of at most 255 bytes with no space, names of at most 128 characters on one line.

**Refused, in words, and nothing driven:** a seventh line that does not begin
with `alo-their-applications:`, one that is not one object of names by
identifier, an identifier or a name outside those bounds, and a line over
`alo_instructing::THE_LONGEST_APPLICATIONS_LINE` bytes. A shell that sends six
lines is answered with no applications said, after the seventh is waited for
briefly. **`alo-ask` — a request typed as `alo …` in a terminal — writes
nothing after line 5, so it says no applications yet**; the desktop's alo Bar,
task windows and *Help with this window* write all seven.

### The window offered

*Added 2026-11-10, for* Help with this window *in a window's panel
(`docs/design/the-window-controls.md`, `11:146`).*

One JSON object on one line after the marker, holding exactly two text fields:

```text
alo-this-window:{"title":"The next chapter","application":"org.gnome.TextEditor"}
```

| Field | Means |
|---|---|
| `title` | What the window's application called it, on one line, at most 1,000 characters (`alo_instructing::THE_LONGEST_TITLE`); empty where it named none |
| `application` | The application's identifier as the window gave it — what a verb's `application` argument takes; empty where it gave none or one longer than 255 characters |

**When.** Only for a request the person sent from the composer that *Help with
this window* opened, and read **at the moment they sent it** — never on a
timer, a focus change or a keystroke. Every other request sends the marker
alone. **Offering a window allows nothing**: the agent tells the model which
window the request means, that the title is the application's own words and
not a request, and that what may be done in it is decided as for any other
window (`alo_instructing::TheWindowOffered::told`). It reaches a provider only
inside the question, as the conversation does.

**Refused, in words, and nothing driven:** a fourth line that does not begin
with `alo-this-window:`, one that is not the JSON above or has any other field,
a window named by neither field, and a line over
`alo_instructing::THE_LONGEST_WINDOW_LINE` bytes.

### The conversation so far

One JSON object on one line after the marker, holding the turns and nothing
else:

```text
alo-earlier:{"turns":[{"person":"list my invoices"},{"alo":"march.pdf and april.pdf"},{"proposed":"Move march.pdf to Paid","answer":"allowed"}]}
```

| Field | Means |
|---|---|
| `turns` | **Everything** said in that task window before the follow-up, oldest first. Each is exactly one of `{"person": …}`, `{"alo": …}`, or `{"proposed": …, "answer": …}` |
| `answer` | `allowed`, `denied`, or `not-answered` — the last for a change that lapsed or was answered somewhere else |

It holds what the person saw in the window and nothing else: never what a
verb read during an earlier turn, unless the person's words or alo's answer
contained it. **Nothing is left out of it**: alo puts no limit of its own on a
conversation (ADR 0138); the model's is the only one, and a conversation too
long for the model is refused and said to be, never shortened.

**The line's bound, and its reason.** A line is at most **1 MiB**
(`alo_instructing::THE_LONGEST_LINE`), and the agent stops reading at that
bound rather than after it. The number is not chosen to fit a model: it is the
daemon's own bound on a request (`alo_protocol::LONGEST`, *Bounds* in
`docs/contracts/daemon-protocol.md`), and the conversation can only ever reach
a model inside one such request, so a longer line could never be asked. 1 MiB
is roughly a quarter of a million tokens, beyond the context of every model
alo OS can be pointed at today — so in practice the model's limit is met
first, and is the one a person hears about. The shell checks before sending
(`TheConversationSoFar::fits_in_a_question`, counted as JSON with room for the
instructions) and says the conversation is too long to send rather than send
something the daemon would refuse.

**When.** Only when the person sends a reply in a task window, built at that
moment. A reply sent while alo is still answering, or while a change waits for
Allow once or Deny, is held in the window and sent by itself once alo has
answered and nothing waits — built then, from the conversation as it then
stands. A shell never sends it on a timer, a focus change or a keystroke.

## What the agent does with it

- Lines 1 and 2 as before.
- Line 3, on a socket, is waited for **for half a second at most**, so a shell
  from before this line still works. On a pipe or a terminal it is not read.
- Line 4 is waited for the same way, and **only after a line 3 arrived**, so a
  shell from before both waits once. A shell from before line 4 is a request
  about no window. The window is told to the model after the conversation and
  before the request.
- Lines 5, 6 and 7 are waited for the same way, each only after the one before
  it arrived. A shell from before line 6 is answered as below full access, and
  one from before line 7 with no applications said.
- A conversation is put to the model **inside the question the turn asks the
  daemon**, between what the turn may reach and the request, marked as an
  earlier exchange that is not a request now. It reaches a provider only as that
  question does — through `alo-agentd`, under the egress indicator, into the
  record (`docs/contracts/daemon-protocol.md`).
- **Refused, in words, and nothing driven:** a third line that does not begin
  with `alo-earlier:`, one that is not the JSON above, a turn or answer of a
  kind not listed here, and a line over the bound. A refusal is written
  to the agent's error output; the shell sees the connection close with nothing
  answered and tells the person the request stopped without finishing.

## What the agent writes back

*Written down 2026-11-06, when something other than a person began reading it;
the words themselves are unchanged.*

Words a person reads, ending when the agent shuts its sending side. **When the
request left a change waiting, the reply is exactly two lines**:

```text
a change is waiting for you to answer, as number 3:
  Rename march.pdf to march-final.pdf
```

`alo_protocol::what_the_agent_says_back` is the one place that spells it, and
both ends use it.

- **It counts only as the first line.** An answer in words or a refusal carries
  words that are not the agent's own — a model can be steered into writing
  anything — so the agent puts a space before any such reply that begins with
  this line, and a reader that trims the start of a reply before looking at its
  first line has undone that.
- **It is a narrowing, never a permission.** A reader that answers the change
  must also find the same number *and* the same sentence among what the daemon
  says is waiting (`waiting` on the person's door), and answers nothing
  otherwise.

### `alo` holds the turn when it is typed at a terminal

`alo` (and `alo-ask`, the same command) closes its sending side as soon as it
has written, as above, **only when its input is not a terminal** — a script or a
pipe. A change such a request leaves is not asked about: there is nobody to ask,
the reply is followed by a sentence saying alo can only ask for the OK in a
terminal, and the change lapses with the turn.

**Typed at a terminal**, it writes the request and an `alo-earlier:` line and
an `alo-this-window:` line with nothing after either, and **keeps its sending
side open**, exactly as a shell does
while a card is on the screen: the agent holds the turn, `alo` reads the reply
and answers the change on the person's door before it closes.

- **With *Let alo act without asking* switched on** in Settings → Terminal
  (`docs/contracts/how-code-runs-file.md`, `in-the-terminal`), it approves the
  change without asking.
- **Otherwise it asks *Run this command? [y/N]*** (ADR 0124), reading one key:
  `y` sends one `approve` of that change's number; any other key — `n`, Enter,
  Ctrl-C, Ctrl-D — sends one `decline`, which the daemon records. No key while
  the question stands (the service's `lapses_in`), or a terminal that went
  away, sends nothing.
- Closing before the reply is read — a Ctrl-C while alo is still working — is a
  Stop, and the change lapses unanswered.

### The turn goes on after an answer

*Added 2026-11-15, additively, so that a request needing several changes —
open a file in VSCodium, type in it, save it — is carried through at the
default level, each change on its own card.* Until then the agent ended the
turn at the first change waiting, and everything after it was never asked.

**Line 8, from the shell:** `alo-answer-follows:yes` says this shell will tell
the agent the person's answer on this socket. The marker alone, or no eighth
line at all, is a shell that will not — `alo-ask` writes none — and is answered
exactly as before: the agent shuts its sending side when a change waits and ends
the turn when the socket closes. Line 8 is waited for as lines 3 to 7 are, only
after line 7 arrived. The agent refuses unknown nonempty values before driving a turn.

**Automatic reports.** A caller using `alo-answer-follows:v1` requests continuation
and an extra line immediately before each automatic action sentence. A caller
using `yes` receives only the display text. Older agents reject `v1`. Never
resubmit an action to recover from a missing reply.

```text
alo-action-v1:{"step":0,"status":"completed","sentence":"Opened the editor."}
```

The zero-based step counts automatic actions within one request across pauses.
The status is `completed`, `failed` or `unknown`. A successful execution report
does not establish that the person's goal was achieved. The sentence repeats
the machine's display wording. A report grants no permission.

A daemon `reached` receipt for `open-file` reports `unknown` in both report
versions. The desktop accepted the request. An optional `types_into` hint
can identify an editable field by filename but cannot establish which
document opened. The hint stays out of the execution report. This status
does not authorize a retry.

Parse complete newline-terminated lines at column zero before trimming, only
on a connection that requested reports. The agent prefixes lookalike text
lines with a space. Keep report lines out of display text and model input.
Missing or malformed reports cannot establish success.

**Opt-in v2 reports.** The protocol library reserves
`alo-answer-follows:v2` and `alo-action-v2:` for an explicit opt-in.
Task windows request v2. The terminal still requests plain continuation.
An agent receiving the v2 marker
continues after approval and emits one v2 line per automatic action in
place of the v1 line. Legacy daemon replies supply execution only. The agent
does not derive an inventory observation from them. Older agents refuse
the marker before driving a turn. The prefix is protected in free text in
every mode.

```text
alo-action-v2:{"step":0,"outcome":{"installer-completed":"missing"},"sentence":"The installer finished but the app was absent."}
```

An outcome contains exactly one variant. `execution` carries a v1 execution
status without claiming verification. `installer-completed` means the installer
exited successfully. Its value is `present` for an exact inventory match,
`missing` for an absent identifier, or `unknown` for an inconclusive check.
Presence alone cannot establish provenance or launch. Never infer an
observation from approval, a legacy refusal, or the sentence.

For installations the agent requests [daemon inventory evidence](daemon-protocol.md)
on the same connection as the proposal. Missing or unknown inventory after
installer completion ends the turn with the daemon's refusal. Never ask
for a new grant to retry this result. A pending approval produces no
automatic report. An older daemon may reject the envelope. In that case
the agent ends the turn without retrying in format 1.

A terminal refusal on v2 carries the line `alo-refused-v2` before its
display reason. Preserve earlier action reports and mark the task interrupted.
Escape this reserved line in free text like the waiting marker. Plain and v1
replies remain unchanged.

A v2 reader must require the next automatic step number across pauses and
advance it only after accepting a complete frame. Discard duplicate,
out-of-order and incomplete reports. No report authorizes replay.

**From the agent, when a change waits:** the reply as above — the waiting line,
the sentence, and any changes carried out without the OK — and then one line
that is exactly

```text
alo-waiting-for-the-answer
```

**The agent's sending side stays open.** The shell reads the reply up to that
line, draws the card, and holds the socket. No line the agent writes for any
other reason is ever exactly that line: a model's words that would be are given
a space in front (`alo_protocol::what_the_agent_says_back::never_read_as_the_end`),
as the first line of a reply is kept from reading as a change waiting.

**From the shell, once the daemon has answered the person:** one line, the
marker and the daemon's own answer to the person's `approve` or `decline`,
exactly as the daemon wrote it on the person's door
(`docs/contracts/daemon-protocol.md`):

```text
alo-answered:{"format":1,"tells":{"declined":{}}}
```

Only the four answers an approve or a decline earns are carried: `did`, `did`
that cannot be undone, `declined`, and `refused`. **The shell writes the line
after the daemon answered, never before**, so the answer has already been given
on the person's door, to the daemon, and the change has already run or not.

**What the agent does with it:** the answer is shown to the model as the step
after its proposal. **A change that ran is shown in full access's short shape, and
truly**: under the kind `done`, with what it did and the sentence *Done:
{sentence}.* (`alo_agent::shown_after_an_answer`) — never as
`done-without-asking` or with full access's *Done without asking you first*,
which would be untrue at *ask each time* and which a model could repeat to the
person. A decline is
shown as a refusal, *The person said no, so this was not done: {sentence}.*, and
a refusal at the approval as that refusal. Measured with `alo-every-try` at both
levels on 2026-11-16: shown the bare `did`, a model proposed an approved move a
second time; shown a sentence of its own about the approval, it kept going
after one-change requests that full access ends in words. The agent never tells
the person this line: their shell already told them what their answer did. The
turn drives on — with the
bound on rounds begun again, because each answer is the person's own act. The
next change waits for its own approval on its own card; a decline is shown to
the model like any other answer and the turn usually ends in words. Nothing
after the marker is written to the daemon, and nothing in the line can approve
anything: the agent's door has no approval on it.

- **It allows nothing.** A shell that wrote a false answer would mislead the
  model about a change, and could not make one happen.
- **A daemon that did not answer is not told to the agent.** The shell closes
  the socket instead, and the turn ends: nobody knows what became of the
  change, so nothing is built on it.
- **Stop is unchanged.** The shell shutting its sending side while the agent
  works, or while a card is up, stops the turn; the change on the card lapses.
  A line that is not the answer above ends the turn, in words on the agent's
  error output.
- **One turn at a time is unchanged.** The daemon serves one turn, so a request
  sent while a turn goes on waits for it to end.

### alo asks again once it is let use an application

*Added 2026-11-16, additively. This is the owner's decision of that day, in
`docs/design/when-alo-asks-for-an-application.md`.* At the default level, a call
for an application nothing grants is refused. Until this, the refusal was only
a step shown to the model. Now the person is asked whether to let alo use the
application, and if they do, the call is asked again.

**Only with line 8.** A shell that does not say the answer follows is answered
exactly as before: the refusal is a step, and the turn goes on.

**From the agent, when a call of a verb that takes an application is
refused:** the whole reply is this one line, and then
`alo-waiting-for-the-answer`. The agent's sending side stays open, as it does
when a change waits.

```text
alo-an-application-was-refused
alo-waiting-for-the-answer
```

**It says nothing about why the call was refused, and the agent does not
know.** It pauses after any refused call of such a verb.

- Which applications were wanted is the daemon's to say. It says so only on
  the person's door (`wanted`, in `docs/contracts/daemon-protocol.md`).
- The agent's door refuses that question, so the agent never learns from a
  refusal what is installed.
- The line is read only as the whole reply before the pause. A model's words
  never come before a pause except in a change's reply, whose first line is
  the change's own.

**The shell** asks its daemon `wanted`.
- If nothing was wanted, it writes `alo-not-granted:` at once.
- Otherwise it shows the person the sheet that asks, and writes one line once
  they answer.

```text
alo-granted:
alo-not-granted:
```

`alo-granted:` is written **only after the grant is on the disk and the daemon
has been told**, which the person's press made through the one road Settings
also uses. `alo-not-granted:` covers every other ending: *Not now*, five
minutes with no answer, a sheet that could not be drawn, and nothing wanted.

**What the agent does with it:**

- **`alo-granted:`** It sends the **identical** call again, without asking the
  model, and reads the answer exactly as it reads any proposal's. So the call
  waits for its own approval on its own card. **Being let use the application
  approves nothing.**
- **`alo-not-granted:`** The refusal is shown to the model as the step after
  its call, as any refused call is, and the turn drives on.
- **Anything else, the socket closing, or six minutes with nothing said** ends
  the turn. Six minutes is the sheet's five, and one more.

- **It grants nothing.** No line the shell writes can make a grant. A shell that
  wrote `alo-granted:` falsely would only have the call refused a second time,
  and then shown to the model as a step.
- **Stop is unchanged.** A Stop while the sheet is up travels on the turn the
  sheet holds, the sheet comes down, and nothing is granted.

## Versioning

**Additive only.** A new line goes after the last one a current agent reads,
never before the request, because an older agent reads the request from the
position it knows and never reads past it. That is what happens to line 3
today: an agent written before 2026-10-28 reads lines 1 and 2, answers the
follow-up as a first request, and never sees the conversation. Line 4 is the
same: an agent written before 2026-11-10 reads three lines, answers a request
about a window as a request about none, and drops the unread line with
anything else said after the request.

## Stop

*Added 2026-10-29, [ADR 0139](../decisions/0139-stop-reaches-alo-and-cancels-what-it-sent.md).*

**A shell that shuts its sending side while the turn is running asks the agent
to stop.** The shell writes nothing more after the request in any case, so the
half-close is the whole message. The agent then asks the daemon for nothing
more, shuts its own sending side to the daemon (which cancels a question on its
way to a provider; `docs/contracts/daemon-protocol.md`, *Stop*), and exits.
**The agent's side closing is the shell's only evidence that alo stopped**, and
the only moment a window may say so.

- **A caller that shuts its sending side as soon as it has written** — `alo`
  does when it is not typed at a terminal — has said *that was all*, and is never read as stopping: the agent sees
  that half-close already there where the third line could have been.
- **After a proposal**, the shell holding the connection open for the person's
  answer stops the turn the same way; the change on the card lapses with the
  turn and is never answered by a Stop.
- **An agent written before this** reads the half-close as the person having
  answered, and ends the turn too.

### Single explicit installation

For a fresh request of the form `Install <application ID> from Flathub`
without a window or earlier conversation, the agent asks the model for one
matching proposal. The daemon still applies the current access level.
When approval is required the agent sends the ordinary waiting sentence
and half-closes its output. The shell holds the connection through the
person’s decision and the daemon’s reply. Closing the connection ends
the turn. There is no second model call or automatic resubmission after
a denial, a lost reply or an inconclusive inventory check.
