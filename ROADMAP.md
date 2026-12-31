# alo OS — ROADMAP.md

**Execution resumed 2026-09-07.** The full v0.01 release is now pursued by the
repository-owned Rust development loop (`tools/dev-loop`).

## Early access target for 7 January 2027

**Decision pending.** Start with an invitation-only pilot on one documented
x86-64 KVM configuration. Participants boot alo OS in a disposable Fedora
VM with synthetic files and no host folders attached. Keep their existing OS
and disks untouched. Use one qualified local model with no paid fallback.
The test runner alone does not establish that a participant can set this up.

### What a participant should be able to do

From a clean first boot, choose language, privacy and model settings, then
use the dock and Ask alo while keeping the application in view. Test the
window controls, progress and Stop in each supported app. Require a useful
final reply in the desktop for each of these five journeys.

1. Open a folder in Dolphin, describe its visible files and close the window.
2. Open a local document in Papers and identify the visible page.
3. Open a local test page in Firefox and report its visible heading.
4. Open a selected picture in Loupe and read the window after it opens.
5. Open a selected note in Text Editor, approve an exact edit and save it.
   Compare the saved bytes independently with the requested text.

### Decision schedule

- **28–31 December.** Focus on delivering replies after successful reads,
  matching the selected file and app, and opening before reading. Keep all
  33 application checks, existing deadlines and failures visible.
- **1–3 January.** Freeze one candidate and document the host requirements,
  image integrity check, first boot, recovery, removal and feedback process.
  Verify scoped approval, denial, revocation, Stop and recovery without
  replay. Check the activity log and test update integrity and rollback.
- **4–6 January.** Repeat all five journeys on fresh guests with the installed
  agent and production daemon. Verify a clean setup by someone outside the
  build team. Record the build, outcomes, timings, skips and known issues.
  Review security, privacy, licensing and support with the responsible people.
- **7 January.** The owner reviews the evidence and decides whether to invite
  the first cohort. Hold access if any promised journey lacks proof, replies
  go missing, or a safety issue remains. A verified demo can be prepared
  separately if the pilot is blocked. No automatic publication or outreach.

### Baseline and deferred scope

The [27 December local model Walk](https://github.com/aloworld-org/alo-os/actions/runs/52133096398)
on `0a73300` recorded 23 passes, four failures, six unreached and zero
skips among 33 application checks. The production code matches `0c0127f`.
There were no agent panics, but five replies failed delivery. This run used
scripted full access. None of the five pilot journeys is certified by it.

The [28 December Fedora KVM Walk](https://github.com/aloworld-org/alo-os/actions/runs/52282700876)
tested the same source tree as `90c133c` with local Qwen 7B, synthetic files
and scripted full access. All 33 application checks passed, with no skips or
unreached checks. The agent logged seven answers in words and no delivery
errors. Each of the five window reads followed an open and occurred once.
The screenshots do not establish a useful final desktop reply for each task.

### Pilot evidence on 30 December

The [dedicated Fedora KVM Walk](https://github.com/aloworld-org/alo-os/actions/runs/52741838030)
tested `b607adc`, the same source tree as main `2d0ecb4`. The installed agent
and production daemon used local Qwen 7B and synthetic files. All 104 checks
passed, including the 33 application checks under scripted full access.
None were skipped or unreached. The [standard Walk](https://github.com/aloworld-org/alo-os/actions/runs/52754519548)
passed 270 checks and skipped those 33.

All eight task replies appeared on the desktop. The five window reads each
followed an opening and occurred once. Frame numbers refer to the dedicated
Walk. The archive task also identified `note.txt` inside `box.tar.gz` (27).

| Journey | Desktop evidence | Remaining pilot check |
|---|---|---|
| Dolphin | Listed all five files (21) and confirmed closure (39). | Verify scoped closure and window controls on the candidate. |
| Papers | Opened `brief.pdf` and answered page 1 (33). | Confirm the page reply with scoped access on the candidate. |
| Firefox | Opened `guide.html` and answered “Cedar garden” (36), the heading on the page. | Check the same heading with scoped access on the candidate. |
| Loupe | Identified `picture.png` and viewer controls (24). Dolphin also opened the picture in Loupe (30). | Verify the selected picture and controls with scoped access. |
| Text Editor | Reported requesting a save (18). An independent guest digest matched all 29 requested bytes without a trailing newline. | Verify the active file at write time, require separate approval for the exact edit and independently check the scoped save. |

**Stop and recovery.** In a separate Dolphin task, Stop revoked the task
grant. The observer reported no active request after 34 seconds. Recovery
showed no replay or new approval for 15 seconds. A new task asked again and
denial gave no access. Keep the existing checks and deadlines.

**Scoped editing remains blocked.** The [focused Text Editor Walk](https://github.com/aloworld-org/alo-os/actions/runs/52779791393)
passed 65 checks with no skips or unreached checks. The agent opened the
approved note, refused an unverifiable edit and recovered the draft without
replay. After that request ended, a test observer rejected an unfocused field
and matched the synthetic marker field after a scripted window switch.
All files stayed unchanged. Focus and process identity alone cannot prove
the active file. Stop during a scoped write remains untested.

### Dolphin launch and Stop on 31 December

The [dedicated Fedora KVM Walk](https://github.com/aloworld-org/alo-os/actions/runs/52955647238)
used the same source tree as main `09b9b87` with local Qwen2.5 7B Instruct.
All 104 checks passed with no skips or unreached checks. The 33 application
checks used scripted full access. The [standard Walk](https://github.com/aloworld-org/alo-os/actions/runs/52966871507)
on that commit passed 270 checks and skipped those 33.

The eight replies appeared in frames 18, 21, 24, 27, 30, 33, 36 and 39.
Each of the five window reads followed an open in the same app and occurred
once. Firefox’s accessibility read returned no text. The desktop reply still
gave the correct heading, “Cedar garden”. The independent guest digest
matched all 29 requested bytes in `note.txt` under full access.

In a separate task, the script approved only the Dolphin launch (44–46).
Ask alo showed “Sent the request to open the app.” while following up (47).
Stop revoked the grant. The observer found no active request after eight
seconds. The task stayed stopped (50) with the original request restored
as a draft (52). No action or approval replayed during the 15-second check.
A new request needed fresh permission (54) and denial gave no access (55).
That task ended before a window read.

### Dolphin description after Stop and denial on 31 December

The [fresh Fedora KVM Walk](https://github.com/aloworld-org/alo-os/actions/runs/52994133258)
on main `1331734` passed all 115 checks with none skipped or unreached.
The installed agent and daemon used local Qwen 7B. The 33 application
checks ran under scripted full access, including an independent match
for the 29 bytes saved in Text Editor.

With Ask each time enabled, Stop revoked the first Dolphin grant. Recovery
showed no replay for 15 seconds. Denying the next task gave no access.
A third task requested fresh permission. The script selected **This task**
for Dolphin (frame 57) and **Allow once** for launch (58). The daemon
recorded one launch followed by one window read. Ask alo listed all five
synthetic files (59). No further action or approval appeared for 15 seconds.

[This task](docs/design/when-alo-asks-for-an-application.md) limits the
grant’s lifetime. Other tasks can use Dolphin until the granting window
closes or the task stops. This run did not test concurrent tasks or
closing Dolphin with scoped access.

### Text Editor recovery on 31 December

The [standard Fedora Walk](https://github.com/aloworld-org/alo-os/actions/runs/52925223951)
on main `e7457e8` passed 270 checks and skipped the 33 application checks.
The [focused Fedora KVM Walk](https://github.com/aloworld-org/alo-os/actions/runs/52926583670)
tested `8fe15d0` with local Qwen2.5 7B Instruct. It passed all 65 checks
with none skipped or unreached. Neither run repeated the full application suite.

After scripted approval, Text Editor opened `note.txt` (frame 28). Ask alo
explained that it could not verify the document and refused to edit it.
F5 restored the draft (30). The added words “Check first.” survived a second
F5 (31–32). No request replay or new approval appeared during the next
15 seconds. Both synthetic notes retained their bytes and metadata.

After the request ended, a read-only observer matched only the active note
as the test switched between two same-name tabs and back. It rejected a
swapped file descriptor, an invalid launch ID and simulated loss of authority
before and during the properties scan. The observer used a fixture launch ID
and an open English Document Properties panel.

**Scoped save remains unverified.** The daemon still needs to bind the
launcher identity and live grant to the active document, obtain separate
approval for the exact edit and protect the target through the write.
Test real revocation and Stop during editing, recovery without replay and
an independent byte comparison before accepting this journey.

Keep invitations on hold pending the five candidate journeys, controls,
onboarding, update and rollback evidence. Track independent human setup,
host hardware, security and privacy review, licensing, support and the
owner's invitation decision separately.

Keep broader hardware and dual boot, additional models, Store expansion,
wider installation sources, advanced canvas features and general multi-app
orchestration on the full roadmap. Keep testing them and address any shared
safety failures before the pilot. Preserve the public launch criteria and
all 16 workstreams below. Public distribution requires a separate decision.

## Launch workstreams

P0 items block public launch. P1 items improve the launch experience. P2
items can follow launch. Numbers identify workstreams, not execution order.
Use the earlier user journeys below as baseline requirements. Record
evidence against a named build and distinguish component tests, VM tests
and physical hardware results. A merged change alone cannot certify a journey.

| ID | Priority | Workstream | What to verify |
| --- | --- | --- | --- |
| 1 | P0 | System stability and architecture | Resolve accessibility timeouts and VSCodium failures. Exercise crash recovery, concurrency and cancellation. Require five consecutive green desktop Walk runs. |
| 2 | P0 | Installation and first boot | On supported test hardware verify Windows and data preservation, encryption, key and password recovery, boot, networking and interrupted setup. |
| 3 | P0 | First-time user experience | Test account setup, language, privacy, local model choice, skippable onboarding and the first task with new users. |
| 4 | P1 | Desktop, canvas and dock | Exercise three zoom levels, gestures, keyboard, fixed dock, attachments, layout restoration, multiple displays, scaling and themes. |
| 5 | P0 | Universal application window controllers | Test integrated headers, mascot, Stop, snapping and compact controls across supported Wayland and XWayland windows, dialogs and fullscreen. |
| 6 | P0 | Ask alo side panel | Keep the app visible through follow-ups, attachments, clarification, inline approval, progress, Stop, verification and undo. Test resizing, scrolling and workspace handoff. |
| 7 | P0 | Universal application integration | Discover capabilities across installation sources via native APIs, D-Bus, accessibility, scoped CLI and plugins. Validate targets, refresh after updates and explain limitations. |
| 8 | P0 | Install applications from anywhere | Design a separate user-authorized path for general Flathub, Flatpak bundles, AppImage and compatible Linux binaries. Check provenance, compatibility, sandboxing, registration, updates and removal. Preserve bootc and existing controls. Isolated RPM, Debian, containers and web apps are P1. Windows compatibility is P2. |
| 9 | P1 | alo Store | Test search, publisher and permission information, installation progress, updates, removal and evidence-backed compatibility labels including external apps. |
| 10 | P0 | Live AI agent and inference | Exercise the production daemon, local model startup, latency, streaming, planning, tool selection, offline use and unavailable models. Prevent silent provider switching. |
| 11 | P0 | Trust, memory and verified execution | Test the queue, approval, revocation, Stop, scoped memory, private history, deletion, restart recovery without replay, independent evidence and undo. |
| 12 | P0 | Launch application certification | Verify advertised workflows for Firefox, Dolphin, LibreOffice, Kate, Calculator, Thunderbird, Papers, GIMP, VSCodium and Obsidian. Include installation, controls, denial, recovery and removal. |
| 13 | P0 | Essential OS functionality | Test daily use without AI including connectivity, peripherals, power, displays, input, accessibility, files, media, settings, session controls and backup restoration. |
| 14 | P0 | Security, privacy and system updates | Review daemon privileges, isolation, data retention, network traffic, prompt injection, licensing and vulnerability handling. Validate update integrity, interruption and rollback. Require independent security review. |
| 15 | P0 | Testing, distribution and go-to-market | Maintain incremental builds, fresh Fedora VM and hardware tests, visual regressions and stability benchmarks. Prepare onboarding, documentation, support, legal review, pilot feedback and a release decision. |
| 16 | P0 | Multi-application orchestration | Complete one goal across multiple real applications with scoped handoffs, independent verification, approvals, cancellation and safe recovery. |

### P0 acceptance for multi-application orchestration

Start with a user-selected document. Read a permitted value in one app,
calculate a result in another and save a summary in an editor. Check the
saved file independently against the requested result. Use synthetic data.

1. Break the goal into dependent steps. Discover available capabilities and
   bind each step to the intended application, window and document.
2. Keep one task and progress view across windows on the canvas. Transfer
   only authorized data. Pause for missing grants or consequential changes.
3. Check each handoff and the final goal. Replan safely when an app fails.
   Distinguish approval, execution and verification in task history.
4. Test refusal, revocation, changed targets, duplicate replies, Stop and
   restart mid-task. Retain minimal state, reconcile without replay, offer
   safe partial rollback and disclose any remaining effects.
5. Demonstrate the full journey on a fresh Fedora VM with the live agent
   and production daemon. Preserve test evidence and list unsupported steps.

### Fedora VM evidence, 26 December 2026

**Workstreams 11 and 16.** The [expenses Walk](https://github.com/aloworld-org/alo-os/actions/runs/51945595585)
on test build `8e856ef` passed all 56 checks with no skips. The installed
agent and production daemon ran a deterministic task with synthetic data.
The `alo-expenses` window asked once for the task and kept individual
actions in Activity. The fixture scripted keyboard input and task grants
for custom Calculator and Geany Flatpaks.

- Five Calculator actions preceded a pause for Geany permission. After
  the grant, the agent saved once in Geany without repeating the calculation.
  An independent file check and terminal readback confirmed a subtotal of
  240.00, tax of 36.00 and total of 276.00.
- In a separate trial, Stop during the permission pause left the destination
  empty. The fixture confirmed removal of task grants after both trials.

Still to prove are reading the selected document through a separate app,
the general Ask alo flow with local inference, ordinary app installations,
interactive grant selection and recovery after a process restart.

**Workstreams 1, 5 and 12.** The [desktop Walk](https://github.com/aloworld-org/alo-os/actions/runs/51944374199)
on `main` at `eb96e6c` passed the window control sections and both
VSCodium journeys (26 bytes at full access and 29 after approval).
Papers opened, but the screen stayed unchanged for 60 seconds after
the first close attempt. The second close and grant revocation checks
never ran. With 266 passes, one failure, 33 skips and two checks unreached,
this run cannot count toward five consecutive green desktop Walks.

### Launch review targets

Require zero known critical bugs or security findings, unauthorized actions,
duplicate effects and false success reports in acceptance tests. Target at
least 95% of predefined application journeys passing, 100% success on the
supported installation and update/rollback matrix, 24 hours of stability
and at least 90% independent onboarding in a 10–20 person pilot. Document
failures and untested cases separately. Public release requires an explicit
human decision.

## The launch list

The following journeys record the original scope from October 2026.
Their implementation notes describe the state at the time of writing.

- **It installs from a release page onto a PC**, without erasing what was there.
  *Three releases exist and `alo-installer` is thirty-eight source files. What
  nobody knows is whether anyone has installed from a release page onto a PC —
  which is a different claim from the installer compiling. Finding out is the
  first task, not the last.*
- **It boots and a person signs in.** *The greeter exists. The handover of the
  graphics card from the greeter to the desktop is a named race —
  `alo-desktop.service` says its ordering is intent rather than a guarantee, and
  is owed a measurement on a machine.*
- **A forgotten password never loses a person's data.** *The owner ruled this on
  2026-10-13, so it is a launch item rather than a screen for later. **Half of it
  is already true and the other half is a wall rather than a loss.** The disk is
  safe: ADR 0054 has the root filesystem encrypted and the person writing down a
  recovery key **and typing it back before the install finishes**, with
  `alo_encrypting::WrittenDown` as the only proof that happened — a type, so
  enrolment cannot claim completion without it. What is missing is any way to
  change the account password: `alo_accounts::Accounts` offers `none`,
  `created`, `signs_in`, `how_many`, `numbers` and `name_of`, and nothing that
  sets a new one. The password is an Argon2id hash and not a key, so nothing is
  destroyed — a person stands at their own sign-in screen with every byte intact
  on a disk that opens, and cannot get in. **The way back adds no reach**: whoever
  holds the recovery key can already read the whole root filesystem by opening
  the disk, so letting them set a new password grants nothing they did not have.
  Measured by the desktop lane.*
- **A desktop appears, with a Dock holding what this machine has.** *Landed
  2026-10-12: before the unit existed, a booted machine signed a person in and
  showed them nothing. The Dock's discovery has never run anywhere that could
  answer anything but failed.*
- **One application starts and draws.** *The ask exists and has never been done
  on real hardware — it needs a session bus and a D-Bus-activatable
  application, and the gate machine has neither.*
- **A person asks the agent in plain words, and the agent does it.** *A local
  model answers today and nothing leaves the machine — measured at the
  interface, `tx+0` across three asks with a control.*
  *This item named four missing things: the road between a person's words and
  that, the sentence a change is proposed with, the one approval, and the
  Settings row where a person chooses how code runs. **Three of the four are
  built.** The sentence it opened with — "the composer is drawn and takes no
  typing; nothing joins it to the agent" — was true when written and is false
  now.*
  *Built:*
  - *the **road**. `alo-shell`'s `what_a_person_asked_goes_to_the_agent` hands
    each request to a thread of its own, which writes one line to the socket
    [ADR 0109](docs/decisions/0109-a-persons-words-reach-the-agent-through-a-socket-systemd-opens-as-the-agent.md)
    decided on and systemd opens as the **agent's own user** — the thing
    neither the shell nor the daemon may do, because the shell runs as the
    person and `alo-agentd` refuses to run as root. Enter in the Dock's
    composer had recorded a request and opened a task window for some time
    before this, and nothing sent it anywhere, so a person could ask and watch
    a window open with nothing behind it;*
  - *the **sentence**, in `alo-approving`: a change waits on a sentence that is
    about something, so a path nothing is at is refused **before** a person
    reads a sentence naming it;*
  - *the **one approval**, which `alo-approving` and `alo-turn` have held with
    tests since before this item was written — one approval causes exactly one
    execution, and every execution and every refusal leaves a record.*
  ***What is still missing is the fourth, and it is a sharper gap than "not
  built yet".*** *The three levels exist and are enforced:
  `alo_capability::HowCodeRuns` names `InASealedBox`, `AskingEachTime` and
  `AtFullTrust`, and `alo-running` refuses what a run was not given, with the
  record and the refusal both tested. **What does not exist is anywhere to keep
  the person's answer.** `HowCodeRuns` carries only `const fn` accessors —
  nothing reads it from a person's settings and nothing writes it there — the
  settings store holds no key for it, and no surface in `alo-shell` or
  `alo-desktop` names it. So the mechanism is complete, the enforcement is
  tested, and **the choice law 2 and
  [ADR 0064](docs/decisions/0064-the-person-chooses-how-code-runs-and-every-protection-they-may-change.md)
  are both about cannot be made by anybody.** `alo-try` pinning
  `InASealedBox` is **not** that gap and should not be read as one: a person
  who typed `try` asked for a sealed box for that one command whatever their
  default says, which is what the word is for.*
  ***And none of it has run on a machine.*** *Every proof above is a test on a
  development machine. The one link with no test at all is systemd starting
  `alo-asking@.service`: the image tests read the unit's own text and assert
  what it says, which is a check that would pass while the socket never
  accepted a connection.*
  *Measured by hand on 2026-10-22, against a control each time. **None of these
  four measurements runs on a build** — they are a reading of the tree on one
  day, and the next person to touch this item should take them again.*

- **A person installs an application, and the agent can work with it.** *The
  installing is built and has run. `alo-software` is twenty-nine source
  files holding the places, the organisation's rule, the signature check and
  the refusals in a person's own words, and `alo-shipping.service` installs the
  seven applications `crates/alo-software/shipped.toml` names at first boot
  (ADR 0073). **And it has now run**: a machine booted from `06c1444f` on
  2026-10-13 installed all seven, confirmed by `flatpak list` on the running
  machine and by the unit's own line — *7 of this machine's applications
  arrived, 0 still owed*. Read on a booted machine by the desktop lane. *This
  read **nothing has booted the image, so no application has ever arrived on a
  machine this way** when it was written earlier the same day, which was true
  then and false by the evening; the first report of the boot said the unit had
  been skipped, and that was withdrawn — a search for `Started alo-…` cannot
  find a `Type=oneshot` unit, which logs **Finished**.* The agent's half was separately missing and is
  being built now: `install_application` is an enumerated verb — declared,
  worded, undoable, and published in `docs/contracts/agent-verbs.md` for third
  parties to build against — and until 2026-10-13 it was offered to nobody.
  `alo_turn::Machine` had one constructor, `carrying_out_file_verbs`, and those
  six file verbs were the whole list an agent on a real machine could ask
  from. **What is still owed is the part this item's own `done` rule names**:
  the applications that arrived are the seven this release ships, installed by a
  unit at first boot. **Nobody has yet asked the agent to install one**, on a
  machine, and then opened it.*

  *And **working with** one is now built, later the same day, in three parts:
  the compositor serves a door only the person's uid may open (ADR 0108), a
  turn carries an act to it, and the daemon knocks. **Three verbs, not the four
  `docs/features.md` promises**: `open_application`, `focus_application` and
  `close_application` have a road and `arrange_application` does not, so it is
  **not declared** and an agent is never shown it. The reason is recorded in
  ADR 0108 and it is not laziness — the compositor's single-window half was
  removed on 2026-09-26 so that there would be exactly one layout decider, and
  what replaced it divides between two windows, so the chord that put one
  window on half a display has no answer any more. Giving `arrange` a road is a
  decision, not an addition.*

  *And **the three acts have now moved a real window**, which this item said on
  2026-10-13 they never had. `crates/alo-shell/examples/the_door_moves_a_real_window.rs`
  starts alo OS's own compositor, hands its socket to `weston-terminal` — a
  program nobody here wrote — reads back **the identifier that program set for
  itself**, and asks the door to open, focus and close it. Three runs on
  2026-10-14, each answering `acted` to all three acts, each ending with the
  window gone:*

  ```text
  the program calls itself org.freedesktop.weston.wayland-terminal
    open  org.freedesktop.weston.wayland-terminal → acted
    focus org.freedesktop.weston.wayland-terminal → acted
    close org.freedesktop.weston.wayland-terminal → acted
    the window is gone
  ```

  *What it is **not**: a certified machine — a nested compositor under a
  headless parent — and not a turn, because the fixture writes the lines itself
  with no grant, no approval and no record. `alo-turn`'s tests hold that half.
  And `open` here can only bring something **already running** forward: starting
  an application goes through the bus, and this is not a session with one. **So
  what this item still owes is the hardware**, not the road.*

  *The identifier is worth one line of its own, because it is an accident that
  proves something. `org.freedesktop.weston.wayland-terminal` came off the
  program, and on 2026-10-13 `Application::identified` was nearly tightened to
  the D-Bus bus-name format, which would have refused the single-word names
  ordinary software uses. `docs/quirks.md` records why that was backed out; this
  is the first run where a real program's own name had to survive it.*

**And two things stay true at every step, because neither restricts anybody:**
the record of what happened, and the egress indicator telling the truth while
it happens.

### What *done* means for each of them

[ADR
0104](docs/decisions/0104-any-pc-that-works-is-done-and-no-gpu-is-required.md):
it works on a PC we can put our hands on, the report **names that PC**, and says
what was observed rather than that it worked. No certified model, no graphics
card. What was not exercised is named.

**For the sixth, that rule has a sharp edge worth writing down.** An
installation reaches a place on the network, so it is the one item on this list
that *cannot* be shown with a fixture: a test tool that records what it was
asked to install proves the road, and proves nothing about whether an
application arrives. **Done is an application a person can then open**, named,
on a PC we can put our hands on, from a place that really served it — and a
report that says *the install verb was carried out* without saying which
application opened afterwards has measured the road and called it the journey.
This is `CLAUDE.md`'s own warning in its fifth set of clothes: `test -x` on a
converter stood in for the converter starting, and a tool that answers `Ok(())`
stands in for an application existing.

### What is deliberately not here

The Dock's icon menu, the composer's find-and-open half, persistence of
window arrangements, the panel and status area taking keyboard focus, anything
about an organisation. All real, all written down in `docs/features.md`, none of
it between a person and a machine they can use.

**And, within the sixth item: updating and removing.** `docs/features.md`
promises all three in one line — *install applications … update and remove
them* — and `alo-software` has `crates/alo-software/src/updating.rs` and
`crates/alo-software/src/removing.rs` built beside
`crates/alo-software/src/installing.rs`. Neither is declared as a verb and
neither is on this list.
Installing is what stands between a person and software they do not have;
removing something they chose to install does not. Naming the split here is the
point, because *install, update and remove* is one line in the features
document and it would otherwise read as one item somebody quietly did a third
of.

## Where we are

**Read this first.** Everything below is *what* gets built. This is *when*, and
which of it is happening now.

`docs/autonomy/DELIVERY.md` orders v0.01 into eight phases. They are the order
the work actually happens in, and **the machine is the last of them** — every
capability is built and tested on an ordinary development machine first, and the
physical checks are gathered into one phase at the end rather than done a piece
at a time.

**The eight phases, their state, and what closes each one, are in**
**[The board](#the-board--one-phase-at-a-time)** under v0.01. They are not
repeated here: two tables of the same phases drifting apart is the fault that
board was written to end.

**Phase 8 is the only one that cannot be done here.** It needs the two certified
machines `docs/hardware.md` names — an ordinary business laptop first, then a GPU
workstation — and no amount of work in the other seven substitutes for it.

### What that means for the ticks below, and what it does not change

**Law 3 is untouched.** *Done means the machine still works — on real hardware.*
Gathering the physical checks into one phase changes **when** they happen, never
whether they are required. Nothing here lets an item be called done without them,
and a later edit that quietly does would be undoing the point of this file.

So the two boxes stay exactly as they are:

- **The code** ticks when that half is whole — the full path, tested, no stubs.
  It is the half this repository can finish, and it is worth being able to see.
- **On the machine** ticks only on a certified machine. **Every one of those
  lines is phase 8's work list**, gathered by that phase rather than scattered
  into eight separate trips to a laptop.
- **The parent stays empty until both are done.** Half a capability is not a
  capability.

A page of ticked *code* boxes therefore means the work is ready for phase 8. It
does not mean v0.01 is done, it must never be read that way, and the exit gate is
what stops it being read that way.

**What is new is only that you can see it.** The physical work was twenty *On the
machine* lines spread through two thousand, with nothing saying they are one job,
done once, at the end.

### Why this file used to open with a hundred lines of notes

It accumulated a reconciliation entry every time a contributor's report was
integrated, each one true and each one pushed the roadmap's own first sentence
further down the page. They are still here — *Reconciliation log*, at the end —
because they record what was and was not verified, and that is exactly the sort
of thing somebody deletes and then wishes they had not. They are simply no
longer the first thing a person reads when they open the plan.

The only order things get built in. Items are checked when they meet the
definition of done in `CLAUDE.md` law 3 — the full path, on real hardware — and
a release is done only when its **exit gate** is fully checked.

**A tick means done, not written.** Where something is built and tested but has
not yet met law 3 on real hardware, the item says so in its own words rather
than being ticked optimistically. A roadmap whose ticks are aspirations is worse
than no roadmap, because somebody plans around it.

Every item here appears in `docs/features.md` with a tier. If it is not there,
it is not built.

## And every promise there appears here

That rule only runs one way, and the missing direction cost something. **Only
`docs/features.md` is a list of what was promised.** This file and the queue are
lists of what somebody already knew was hard, which is not the same thing — the
build loop found **six v0.01 promises with no item and no line**, one at a time,
over seven iterations, and twice believed it had found the last of them.

So the rule runs both ways now: **every promise in `docs/features.md` at a given
release has a line here, or is named on the line that carries it.** A promise
with nowhere to be is a promise nobody is going to keep, and the ★ ones — the
things no other system offers — turned out to be the likeliest to go missing,
because they read as description rather than as work.

When an iteration cannot find the line a promise belongs to, that is the finding.
It goes in `STATE.md` and the line gets written, before the work does.

Filesystem report integrated 2026-09-07:
`docs/autonomy/updates/hard-linked-files-are-not-read.md`. Unix agent reads and
archives now refuse multiply named regular files using the open handle. The
contributor measured that the kernel permits the granted hard-link name while
refusing the private name; six alo-files tests independently pass here on Ubuntu.
Contributor full Linux gates and mutation evidence are retained as reported, not
claimed rerun. Windows exposure and untested macOS/physical acceptance remain.
The separate kernel rename gap (6d) is closed in the integrated report below.
No hardware or release box changes.

Kernel rename report integrated 2026-09-07:
`docs/autonomy/updates/kernel-enforcement-for-file-renames.md`. The second BPF
LSM hook validates source and destination and the loader requires both hooks.
Reviewed source and tests; six real-kernel tests, approved agentd move, read
regression and full Linux/BPF gates are contributor-reported evidence, not rerun
here. Remaining unhooked mutation operations, hard-link identity and conservative
exchange limits are retained; Windows/macOS are unaffected, physical acceptance
and supervisor gates remain owed. No roadmap capability box changes.

Kernel deletion/link report integrated 2026-09-07:
`docs/autonomy/updates/kernel-protection-for-deletion-and-links.md`. Four hooks
and six pins now cover open/rename/unlink/link; source/tests reviewed. Contributor
reports seven loaded-kernel tests, per-hook leftover-pin refusal, full teardown,
existing open/rename/agentd integration and full Linux/BPF gates passing. These
are retained contributor evidence, not rerun in the desktop iteration. Genuine
mid-attach failure was not induced. Symlink/directory/create/attribute hooks,
already-open descriptors and non-filesystem enforcement remain unimplemented;
pre-existing hard links still rely on alo-files refusal. No physical/release box
changes; supervisor independent gates remain owed.

Network/security reports reconciled 2026-09-07:
`docs/autonomy/updates/network-egress-enforcement-policy.md` and
`docs/autonomy/updates/network-egress-gap-reproduced.md`. Provider/region policy
stays in userspace; kernel enforcement will require a visible departure for a
bound turn. The contributor's loaded-kernel test refuses an ungranted file but
allows loopback connection, proving the socket gap is still open. Their Linux/
BPF gates are retained reported evidence, not rerun here; Windows was not run.
No enforcement or hardware box changes. Contributor tooling evidence is reconciled
in STATE from `docs/autonomy/updates/kernel-supervisor-runs-gates-through-wsl.md`; publication
and physical evidence must not be inferred from a successful local gate/commit.

## Three states, because two are not enough

Almost every item below is one capability spanning two halves: a crate that
decides, and a screen or daemon that shows and runs it. The crates are being
built first, deliberately — they need no compositor and no certified machine.
So an item is routinely *half done* for months, and a box that can only be empty
or ticked has no way to say that.

It said the wrong thing instead. For eight commits this file did not move while
eight crates and several hundred tests landed, and the two commits before that
moved it only by **adding** unticked lines. Read literally, it reported that
nothing had happened. That is a reporting failure, not a dishonest tick, but
somebody planning from it is misled either way.

So a part-done line **carries two boxes of its own**, and the parent line keeps
its empty one:

```
- [ ] Egress indicator, and no telemetry
  - [x] The code.        alo-egress — what counts as leaving, and …
  - [ ] On the machine.  the indicator itself, which is a compositor surface …
```

- The parent `- [ ]` stays empty until **both** halves are done. Half a
  capability is not a capability, and nobody planning around this file may read
  a ticked half as delivery.
- **The code** is ticked when that half is whole and gated — built, tested, no
  stubs. It is the half this repository can finish today, and every crate below
  was finished on an ordinary laptop.
- **On the machine** is ticked only under law 3: the certified machine, and the
  compositor once it exists. Nothing in this repository can tick it, and no loop
  may. *Not a GPU* — no machine half below needs one except the GPU line itself,
  which is acceleration rather than an entry price.

**Why this shape rather than one box.** The rule "a tick means done on real
hardware" is right and is not being weakened — but with one box per line it made
this file report **one done item out of eighty** while thirteen crates and
1,128 passing tests sat underneath it — twenty-one crates and 1,563 now. That is not honesty; it is a different
inaccuracy, and somebody reading it would conclude nothing had been built. Two
boxes tell the truth twice: what is finished, and what is still owed to a
machine nobody has yet plugged in.

**A code box is a claim, so its clause names the crate.** A clause that cannot
name one is decoration, and decoration here is how a roadmap starts lying
slowly.

---

Owner clarification reconciled 2026-09-08: model ownership does not establish
processing location or privacy. Existing local, paired, provider and no-agent
choices and release tiers stand; ADR 0021 remains proposed. Documentation-only
report: `docs/autonomy/updates/owner-model-choice-direction.md`; no runtime
verification or completion tick follows from that report.

## Two numbers that look alike

**`v0.5` is a milestone. `0.0.5` is an image.** They are one character apart,
they mean entirely different things, and on 2026-09-26 the owner and the loop
spent an evening each meaning a different one. That is a naming fault rather
than anybody's mistake, and it is fixed here in words rather than by renaming
anything published.

| | What it is | How many | Who declares it done |
|---|---|---|---|
| **Milestone** `v0.01`, `v0.5`, `v1` | a phase of the product, with an exit gate of promises | three, ever | the exit gate, fully checked |
| **Image** `0.0.1` … `0.0.5` | a built, pushed, signed artifact an installer pulls | one every day or two | the owner's signature over its digest |

**Release 0.0.5 was signed on 2026-09-21 and is finished.** Milestone v0.5 is
not, and the two facts are unrelated: an image is finished the moment it is
signed, and a milestone is finished when everything it promised is shown to
work. Five images have shipped inside one unfinished milestone.

### The rule, from here

- **An image is never written as a bare number.** Write *image 0.0.6* or
  *release 0.0.6*, never *0.0.6* alone, and give its date where a reader might
  care: *image 0.0.6 (2026-09-28)*.
- **A milestone always carries its `v` and never a second zero** — `v0.5`,
  never `v0.0.5`. A sentence with `v0.0.5` in it is wrong whichever was meant.
- **`Roadmap:` trailers name milestones**, so they are `v0.5` and `v1`.
- Nothing published is renamed. The registry tags, the digests and the
  signatures stand; `image/pinned.toml` keeps its record of all five.
- **A check reads these rules now.**
  `crates/alo-citing/tests/every_version_this_repository_writes.rs` holds every
  markdown file in the repository to them, so a sentence that breaks one fails
  the gate instead of waiting for somebody to notice. It reads paragraphs
  rather than lines, because a sentence wraps; it leaves fenced blocks alone,
  because a registry listing its own tags is a transcript and not our prose;
  and it says nothing about a crate's `v0.0.1` or about another program's
  version, neither of which is an image. The three documents it cannot govern
  are exempted by name, each with its reason, in the test itself.

## v0.01 — it boots and the agent acts


The point is to prove one sentence on real hardware: *an action a person would
take by hand can be proposed by an agent, approved in one click, and afterwards
explained — and the model that proposed it ran on the customer's own machine.*

**Two certified machines, and the ordinary one matters more** (ADR 0007,
`docs/hardware.md`): a business laptop with no discrete graphics and 16 GB of
memory, running its agents on the CPU, and a GPU workstation for alo OS AI. The
laptop is the machine that decides whether this project has a market — the
Windows 10 fleet it exists to catch has almost no discrete GPUs in it. **A
graphics card is acceleration, never an entry price**, and nothing in v0.01
requires one.

No installer, no fleet management, no compatibility list.

**Order, and why the ticks below are contiguous.** v0.01 divides on exactly one
question — *does this need a screen?* — and the answer sorts it perfectly:

- **Twelve capabilities need no screen. All twelve have their code finished.**
- **Eight need the compositor or the certified machine. Compositor protocol
  work has started; none of these capabilities has passed physical acceptance.**

There is no third group and nothing in between. The two bands used to be
interleaved in this list, so a completely consistent rule read as items being
skipped over at random; they are separated now, and the list is in the order the
work actually happened.

The AI stack leads the first band for the reason it always did: no kernel work,
no image pipeline, no certified hardware, and it is useful to `alo-workplace`
the day it lands.

### The board — one phase at a time

**If you read nothing else, read this.** v0.01 is made of **29 promises**, and
the work happens in **eight phases, in order** — a phase finishes before the
next one starts. The table says which phase the work is in now, how many
promises close each one, and how far each has got.

**Why nothing says *done* yet.** Every promise has two halves: **the code**,
which can be finished on any developer's machine, and **on the machine**,
which means a person sat at an ordinary laptop and watched it work. A promise
is only *done* when both halves are. The second half belongs entirely to phase
8, and phase 8 has not started, so **nothing is marked done and nothing can be**
until then. That is the design, not a setback. The column that moves week to
week is *code written*.

| | Phase | State | Promises | Code written | Proved on a laptop |
|---|---|---|---|---|---|
| 1 | Getting the workshop ready | done | — | — | — |
| 2 | Drawing windows on a screen | in progress | 1 | not counted yet (1) | 0 of 1 |
| 3 | Making windows usable — the canvas | started, inside phase 2's work | 12 | 2 of 12, 10 not counted yet | 0 of 12 |
| 4 | Signing in | not started | 1 | not counted yet (1) | 0 of 1 |
| 5 | Choosing which AI answers | code written, screens owed | 7 | all 7 | 0 of 7 |
| 6 | Asking alo to do something | code written, screens owed | 6 | 4 of 6, 2 not counted yet | 0 of 6 |
| 7 | Packing it into something that boots | builds and boots in a VM | 2 | 1 of 2, 1 not counted yet | 0 of 2 |
| 8 | Proving it on a real laptop | not started — needs a machine | — | — | 0 of 29 |

**Two columns look worse than the work is, and both are about this file rather than about alo OS.**

*Proved on a laptop* is zero everywhere because phase 8 has not begun. It is
not a measure of whether anything runs; it is a measure of whether anybody has
yet sat down at a certified laptop and watched it. Nobody has.

*Not counted yet* means this file never wrote down how far those promises got.
Fifteen of the twenty-nine have no halves at all, so there is no honest number
to print — the canvas is most of them, and its code is built, tested and gated.
**The gap is in the bookkeeping, not in the building.** Filling it in is the
next repair to this document and it is deliberately not guessed here: a tick
claims a half is finished, and counting files that mention a crate would prove
only that somebody started. A wrong tick is worse than an admitted gap.

### Phase 1 — Getting the workshop ready

*Linux and graphical development gate, in `docs/autonomy/DELIVERY.md`.*

Before anything can be built, the build and test machinery has to work. This is that.

**State:** done. No promise of its own sits here.

**Finished when:** Linux tests, clippy, rustdoc and the pinned BPF target all pass.

### Phase 2 — Drawing windows on a screen

*Native compositor and input, in `docs/autonomy/DELIVERY.md`.*

alo OS draws its own windows rather than borrowing another system's. This is the part that puts a window on a screen and lets a keyboard and mouse reach it. Nothing a person sees can work until it does.

**State:** in progress. **1 promises close this phase**, 0 with their code written and 1 not yet recorded either way.

**Finished when:** A real application opens in a window of ours, takes keyboard and pointer input, and closes cleanly.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`the-session-and-the-displays-plan.md`](docs/autonomy/the-session-and-the-displays-plan.md) | the third PC | displays, scaling and what a session owns |
| [`the-shell-plan.md`](docs/autonomy/the-shell-plan.md) | the development PC | the shell itself: surfaces, input, the draw |


- [ ] **Compositor**: Wayland via Smithay, one display, keyboard and pointer
  - Client maximize/restore requests (2026-09-08): XDG requests share trusted
    transactions, pre-map intent is declined without premature configuration,
    unchanged/refused requests receive responses and only Maximize is advertised.
    Four real-client tests and five full-frame GLES boundaries pass. Verification
    is recorded in `docs/autonomy/updates/client-window-maximize-requests.md`.
    Next: minimization/restoration, then client minimize policy and tiling;
    this does not complete rendered controls or the compositor release gate.
  - Native window placement (2026-09-08): bounded mapped-root geometry origins
    feed drawing, input and popup output constraints, with committed-geometry and
    unmap semantics. Evidence: `docs/autonomy/updates/native-window-placement.md`.
    Corrected independent full-frame GLES expectations pass with a stationary
    second window, all-edge clipping and restoration. Interactive dragging/resizing,
    remaining operations, rendered controls and direct desktop entry remain.
    Publication gates are recorded in the task report. No feature/release tick.
  - Cooperative window sizing (2026-09-08): trusted mapped-root logical-size
    requests validate dimensions and committed client limits, suppress duplicate
    configures and preserve committed buffers and input until client response.
    Real-client negotiation/refusal and GLES evidence is recorded in
    `docs/autonomy/updates/cooperative-window-sizing.md`. Size-request primitive
    complete; interactive resize, placement, rendered controls and full native
    desktop entry remain unfinished. No feature or release gate is ticked.
  - Session-integrated direct input (2026-09-08): a new direct entry method creates
    SeatInput through the same libseat connection inside the active display scope.
    Idle/render dispatch uses latched authority polling; input suspension/reset
    and flush precede output retirement. Three new tests include real empty-seat
    libinput/calloop and descriptor EOF. Linux shell 221 tests and three doctests,
    affected Windows/Linux checks, Linux rustdoc/examples and WSLg regression
    (115 surfaces) pass. Report:
    `docs/autonomy/updates/session-integrated-direct-input.md`. Standalone safe
    GLES construction, real DRM/populated-seat acquisition, recovery and physical
    records remain owed. Full supervisor gates pending; compositor unchecked.
  - Libinput seat-event routing (2026-09-08): keyboard, relative/absolute pointer,
    button and modern scroll translation; first-press/last-release device counts
    and conservative whole-seat removal/reset cleanup. Nine new tests include
    client-wire refusal, popup/drag cleanup and real empty-seat reset delivery.
    Linux shell 218 tests and three doctests, affected Windows/Linux checks,
    Linux rustdoc/examples and WSLg regression (115 surfaces) pass. Report:
    `docs/autonomy/updates/libinput-seat-event-routing.md`. Next: live DirectSession
    polling/frame-loop wiring. Populated input acquisition/hotplug, safe standalone
    GLES, real DRM/seat, recovery and physical acceptance remain owed. Supervisor
    full publication gates pending; compositor and release remain unchecked.
  - Seat-checked libinput context lifetime (2026-09-08): udev assignment through
    SessionInput, seat checks before dispatch/delivery and terminal suspension
    before reset on failure. Eight new tests include real empty-seat integration
    and descriptor EOF/error retention. Linux shell 209 tests and three doctests,
    affected Windows/Linux fmt/clippy/tests, Linux rustdoc/examples and WSLg
    regression (115 surfaces) pass. Report:
    `docs/autonomy/updates/seat-checked-libinput-context-lifetime.md`. Event
    translation, device-removal cleanup and live DirectSession/frame-loop wiring
    remain next. Safe standalone GLES, real DRM/seat and physical acceptance
    remain owed; full supervisor publication gates pending, compositor unchecked.
  - Session-owned input descriptors (2026-09-08): restricted libinput opens/closes
    use the seat manager, refuse inactivity and latch acquisition/cleanup failures.
    Six new tests include real libinput refusal and Unix descriptor EOF evidence.
    Linux shell 201 tests and three doctests, affected Windows/Linux checks,
    warnings-denied Linux rustdoc/examples and WSLg regression (115 surfaces) pass.
    Report: `docs/autonomy/updates/session-owned-input-descriptors.md`. Context
    ownership, event dispatch, pause/device-removal cleanup and live DirectSession
    wiring remain next. Safe standalone GLES and real DRM/seat/physical acceptance
    remain owed; independent supervisor gates pending, compositor unchecked.
  - Direct keyboard and input retirement (2026-09-08): activity-checked evdev
    routing, pause focus/grab cleanup and both input capabilities cleared before
    direct-loop output retirement. Five new tests pass, including real client
    releases/modifiers/serial refusal and stop/pause cleanup before failed disable.
    Linux shell: 195 tests and three doctests; affected Windows/Linux checks,
    Linux rustdoc/examples and WSLg regression (115 surfaces) pass. Report:
    `docs/autonomy/updates/direct-keyboard-input-retirement.md`. Libinput acquisition,
    open/dispatch/device-removal handling and live session wiring remain next.
    Safe standalone GLES initialization and real DRM/seat/physical acceptance
    remain owed; full independent supervisor gates pending, compositor unchecked.
  - Bounded direct-pointer routing (2026-09-08): relative and normalized absolute
    motion map to scale-one output coordinates, with edge clamping, unchanged
    state on refusal and pause drag cleanup. Five focused tests pass; Linux shell
    190 tests plus three doctests, affected Windows/Linux clippy/fmt/tests, Linux
    rustdoc/examples and WSLg regression (115 surfaces) pass. Report:
    `docs/autonomy/updates/bounded-direct-pointer-routing.md`. Live libinput and
    keyboard pause wiring remain next. Standalone GLES construction currently
    requires unsafe Smithay APIs forbidden by workspace policy; no gate exception
    or engine patch was made. Safe construction, direct session wiring and real
    DRM/seat/physical acceptance remain owed. Compositor and release unchecked;
    full independent publication gates remain with the supervisor.
  - Session-driven direct frame loop (2026-09-08): fresh atomic discovery and
    the GLES target now run within the active descriptor scope. Polling surrounds
    pacing, idle dispatch remains active, and stop/failure retires and drops before
    close. Post-commit cleanup failure stops immediately; retirement flushes queued
    output events without more client dispatch. Four focused tests pass; Linux
    shell 185 tests plus three doctests, affected Windows/Linux fmt/clippy/tests,
    Linux rustdoc/examples and WSLg offscreen/nested checks pass (115 surfaces).
    Report: `docs/autonomy/updates/session-driven-direct-frame-loop.md`.
    Next: native GLES initialization, direct input and boot/session wiring.
    Caller still supplies the current renderer; real DRM/seat, recovery and
    physical acceptance remain owed. Supervisor full gates remain independent.
  - Scoped session pause polling (2026-09-08): `with_active_device` lends a device
    and nonblocking poll across a rendering lifetime. Pause/activate batches stay
    interrupted; descriptor close follows caller retirement/drop, including unwind.
    Six new calloop/real-descriptor happy/refusal tests and a compile-fail escape
    check pass. Linux shell: 181 tests and three doctests; affected clippy/rustdoc,
    Windows checks and WSLg offscreen/nested regressions pass (115 client surfaces).
    Report: `docs/autonomy/updates/scoped-session-pause-polling.md`.
    Next: connect direct renderer/input and server retirement to this scope.
    Upstream libseat acknowledgement ordering, physical DRM/GPU acceptance and
    full supervisor publication gates remain owed; no compositor/release tick.
  - Explicit output retirement (2026-09-08, recovered): target retirement and server
    withdrawal preserve callbacks, reject further direct submission and retain
    inert global bindings to avoid disconnecting delayed binders. Initial real
    wire test passed; owner-authorized recovery uses connector 4, distinct from
    CRTC 2 and plane 3, with an independently configured exact transport oracle.
    Eight focused tests pass, including aliased-route refusal, wrong-target
    refusal, delayed bind and no repeated disable. WSLg offscreen and nested
    regressions pass. Report: `docs/autonomy/updates/explicit-output-retirement.md`.
    Full Windows/Linux workspace, Linux rustdoc and pinned BPF gates pass.
    Automatic seat pause, direct renderer/input and physical records remain
    owed. Explicit retirement is code-ready; compositor and release are not complete.
  - Truthful output metadata (2026-09-07): backend identity, kernel connector
    millimetres and timing-derived millihertz replace shared nested placeholders.
    Validation and frozen identity refuse before submission; output globals/modes
    publish after successful frames. Three new tests and expanded direct protocol
    checks; 174 Linux shell checks, affected fmt/clippy/tests and rustdoc pass.
    WSLg nested wire-metadata/popup/cursor regression passes (115 client surfaces).
    Owner-authorized recovery (2026-09-08) fixes the offscreen client's initial
    output-global bind handshake without relaxing membership/callback assertions;
    normal offscreen passes twice, invalid EGL refuses as expected.
    Report: `docs/autonomy/updates/truthful-output-metadata.md`. Only afterwards:
    output retirement on session pause and direct renderer/input/session wiring.
    Full Windows/Linux workspace, Linux rustdoc and pinned BPF gates pass after
    recovery. Physical records remain owed; no compositor tick.
  - Compositor-owned default cursor (2026-09-07): positioned arrow snapshots,
    shared nested/offscreen GLES rendering, tip hotspot, clipping and hidden/
    client fallback. Four new tests; 171 Linux shell checks, affected Windows/
    Linux fmt/clippy/tests, Linux rustdoc/examples and WSLg golden pixels/refusal/
    nested regression (115 client surfaces) pass. Report:
    `docs/autonomy/updates/compositor-owned-default-cursor.md`. Next: truthful
    output metadata, then pause/direct input/session wiring. Direct scanout,
    asynchronous transport, GPU context-loss and physical acceptance remain owed;
    supervisor full publication gates pending. Compositor/release unchecked.
  - Synchronous direct frame target (2026-09-07): GLES preparation plus initial
    activation/replacement now implement FrameTarget. Committed identities alone
    publish callbacks/membership; cleanup failure halts further rendering and
    shutdown retains prior and disable errors. Five new tests and 167 Linux shell
    checks pass; affected Windows/Linux fmt/clippy/tests, Linux rustdoc/examples
    and WSLg public-target refusal/nested regression (125 client surfaces) pass.
    `docs/autonomy/updates/synchronous-direct-frame-target.md`. Successful DRM is
    injected. Default cursor, truthful direct-output metadata, pause/direct input/
    session wiring, asynchronous transport and physical acceptance remain owed.
    Supervisor full publication gates pending; compositor and release unchecked.
  - Synchronous scene replacement (2026-09-07): frozen-route allocation/upload/
    blocking commit preserves old ownership on refusal, retires it only after
    success and reports post-commit cleanup separately. Five new tests, including
    real Wayland resource identities, and 162 Linux shell checks pass; affected
    Windows/Linux fmt/clippy, Linux rustdoc/examples and WSLg regression pass
    (135 client surfaces). `docs/autonomy/updates/synchronous-scene-replacement.md`.
    Successful DRM is injected. Direct FrameTarget/callback scheduling, default
    cursor, pause/input/session wiring, asynchronous transport and physical
    acceptance remain; supervisor full gates remain owed. Compositor unchecked.
  - Prepared scene activation (2026-09-07): consuming full-mode validation,
    upload and blocking TEST_ONLY/enable retain identities with active ownership.
    Four new tests; 157 Linux shell checks, affected Windows/Linux fmt/clippy/tests,
    Linux rustdoc/examples and WSLg scene/nested checks pass (134 client surfaces).
    Evidence: `docs/autonomy/updates/prepared-scene-activation.md`. Successful
    DRM is fault-injected; actual non-DRM ioctl refusal preserves callbacks.
    Continuous direct FrameTarget, default cursor, replacement/retirement,
    pause/input/session wiring and physical acceptance remain. Supervisor full
    publication gates remain owed; compositor and release stay unchecked.
  - Offscreen scene rendering (2026-09-07): shared window/popup/cursor painter
    produces owned XRGB pixels and drawn identities without submission callbacks.
    Extent and real truncated-SHM refusal, all 1,056 scene pixels, clipping,
    stacking, callback timing and disconnect checked. 153 Linux shell checks,
    affected Windows/Linux fmt/clippy/tests, Linux rustdoc/examples pass; WSLg
    nested regression submits 137 client surfaces. Evidence:
    `docs/autonomy/updates/offscreen-scene-rendering.md`. Successful submission
    is fixture-only; direct FrameTarget/upload/scanout integration, default cursor,
    cookie transport, retirement, pause/input/session wiring and physical evidence
    remain. GPU context-loss/draw/readback fault evidence remains owed. Supervisor
    full publication gates pending; compositor and release remain unchecked.
  - GLES scanout readback (2026-09-07): full-target safe export, checked signed
    byte-count bounds, mapping metadata/length refusal, explicit row orientation
    and RGBA-to-XRGB conversion into immutable upload sources. Six new tests;
    151 Linux shell checks, affected Windows/Linux fmt/clippy/tests, Linux rustdoc
    and examples pass. WSLg verifies six exact offscreen pixels in each of two
    orientations; invalid EGL refuses; nested regression submits 130 client
    surfaces. Evidence: `docs/autonomy/updates/gles-scanout-readback.md`.
    Conversion/upload/enable/disable lifetime test uses fake DRM transport.
    Scene-to-offscreen rendering, direct presentation, safe cookie transport,
    retirement, pause/input/session integration and physical acceptance remain;
    compositor unchecked and supervisor full publication gates still owed.
  - Unbound scanout frame upload (2026-09-07): validated full-size XRGB CPU frames,
    independent strides, padding/tail clearing and consuming refusal with all
    cleanup errors retained. Six new tests; 145 Linux shell checks, affected
    Windows/Linux fmt/clippy/tests, Linux rustdoc/examples and WSLg regression
    (128 client surfaces) pass. Evidence:
    `docs/autonomy/updates/unbound-scanout-frame-upload.md`. Fault-injected
    allocation/upload/enable/disable integration is not successful DRM evidence.
    Renderer readback/conversion, cookie-bearing transport, buffer retirement,
    pause ordering, direct input, production entry and physical acceptance remain.
    Compositor unchecked; full supervisor publication gates still owed.
  - Session-scoped flip completion gate (2026-09-07): process-unique cookies,
    one pending submission and exactly-once cookie/CRTC matching, integrated with
    bounded event reads. Eight new happy/refusal tests; 139 Linux shell checks,
    affected Windows/Linux fmt/clippy/tests, Linux rustdoc/examples and WSLg
    regression (135 client surfaces) pass. Evidence:
    `docs/autonomy/updates/session-scoped-flip-completion.md`. This owns identity,
    not buffers. Safe cookie-bearing kernel transport, pending-buffer retirement,
    rendering, pause ordering, direct input and production entry remain open.
    No successful DRM flip or physical evidence; full supervisor gates still owed.
  - Cookie-preserving page-flip event reading (2026-09-07): bounded native ABI
    decoding and nonblocking borrowed-fd reads preserve full user_data and CRTC
    identity, refuse corrupt batches and retain kernel errno. This prerequisite
    avoids pinned drm-rs dropping the cookie, without changing upstream engines.
    Evidence: `docs/autonomy/updates/page-flip-event-reading.md`. Atomic cookie
    submission, pending-commit matching and buffer retirement remain unfinished;
    no successful DRM flip or physical acceptance is claimed. Supervisor full
    publication gates remain owed; compositor stays unchecked.
    Ten new tests pass (131 Linux shell checks total); affected Windows/Linux
    fmt/clippy/tests, Linux rustdoc/examples and WSLg regression (133 client-surface
    submissions) pass. Real descriptor integration uses synthetic DRM event bytes.
  - Blocking scanout ownership (2026-09-07): initialized resources transfer to
    an active owner after TEST_ONLY and synchronous enable. Synchronous disable
    precedes destruction; disable refusal quarantines handles until session-device
    retirement. Evidence: `docs/autonomy/updates/blocking-scanout-ownership.md`.
    Nonblocking page-flip retirement, rendered frames, pause ordering, direct input,
    production entry and successful DRM/physical checks remain owed. This is one
    ownership component; compositor and release remain unchecked.
    Six new unit tests plus an active-lifetime doctest pass (121 Linux shell
    checks). Affected Windows/Linux fmt/clippy/tests, Linux rustdoc/examples,
    real atomic enable/disable ENOTTY/fd survival, seat/usage refusal and WSLg
    125-surface regression pass. Supervisor full publication gates remain owed.
  - Scanout-buffer initialization (2026-09-07): full mapped allocation cleared
    to black and unmapped before framebuffer registration, including row padding
    and allocation tail. Mapping refusal unwinds buffer ownership and retains
    cleanup errors. Five new tests pass; 114 Linux shell checks including doctest.
    Evidence: `docs/autonomy/updates/scanout-buffer-initialization.md`.
    Successful DRM mapping/unmapping, active commit/page-flip retirement, renderer
    pause ordering, direct input and production entry remain owed. The pinned
    mapping destructor's unmap panic boundary is documented in quirks. All physical
    acceptance and full supervisor publication gates remain; compositor unchecked.
  - Atomic configuration validation (2026-09-07): immutable full-mode request,
    TEST_ONLY | ALLOW_MODESET and explicit cleanup on acceptance/refusal. Six new
    tests pass (109 Linux shell checks including doctest); Windows/Linux affected
    fmt/clippy/tests, Linux rustdoc/examples and WSLg 115-surface regression pass.
    Real atomic ioctl ENOTTY/fd survival and absent-card/usage refusals verified.
    Evidence: `docs/autonomy/updates/atomic-display-configuration-validation.md`.
    Successful DRM validation needs a DRM-equipped login/VM. Scanout/page flips,
    renderer pause ordering, direct input, production entry and all physical
    acceptance remain; full supervisor publication gates still owed.
  - Direct-display resource ownership (2026-09-07): borrowed-device full-mode
    XRGB8888 buffer/framebuffer and exact mode-blob lifetime, partial-allocation
    unwind and complete cleanup-error reporting. Eight new unit tests plus a
    lifetime doctest pass (103 Linux shell checks total). Windows/Linux affected
    fmt/clippy/tests, Linux rustdoc/examples and WSLg 115-surface regression pass;
    real CREATE_DUMB ENOTTY and absent-card ENOENT refusals verified. Evidence:
    `docs/autonomy/updates/direct-display-resource-ownership.md`. Successful DRM
    allocation, atomic TEST_ONLY, scanout/page flips, renderer pause ordering,
    direct input and all physical acceptance remain owed. No compositor tick;
    supervisor full publication gates pending.
  - Atomic display property discovery (2026-09-07): per-descriptor atomic and
    universal-plane negotiation, deterministic primary-plane selection and
    standard property schema checks. Framebuffer/blob ownership, kernel TEST_ONLY,
    scanout/page flips, direct input and renderer pause ordering remain unfinished.
    Evidence: `docs/autonomy/updates/atomic-display-property-discovery.md`.
    WSL has no DRM card; successful kernel discovery and all physical acceptance
    remain unmeasured. Eight new tests pass (94 Linux shell tests); Windows/Linux
    affected fmt/clippy/tests and Linux rustdoc/examples pass. Real ENOTTY/ENOENT
    refusals and WSLg 115-surface regression pass. Supervisor full publication
    gates remain owed. No compositor or release checkbox changes.
  - Direct-display session lifetime (2026-09-07): libseat device acquisition,
    pause retirement, lazy reacquisition and terminal failure handling implemented
    as a discovery-stage component. Nine new tests pass (86 Linux shell tests),
    including calloop handoff and actual descriptor EOF checks. Unavailable-seat
    diagnostic refuses ENOENT; WSLg submits 115 client surfaces. Exact commands:
    `docs/autonomy/updates/direct-display-session-lifetime.md`. Successful DRM
    acquisition and physical pause/resume remain unmeasured. Atomic modesetting,
    renderer lifecycle, scanout/page flips, direct input and production session
    still owed. Pinned Smithay has internal libseat panic/disable-order limits;
    see docs/quirks.md. Supervisor full gates remain owed; box unchanged.
  - Direct-display resource discovery (2026-09-07): read-only session-descriptor
    queries choose one usable internal panel or stable external port, a compatible
    CRTC and an exact advertised progressive mode. Seven new tests pass (77 Linux
    shell tests total); real non-DRM ioctl and absent-card diagnostics refuse.
    WSLg regression submits 115 client surfaces. Exact checks and limits:
    `docs/autonomy/updates/direct-display-resource-discovery.md`. WSL lacks
    `/dev/dri`; successful DRM queries and physical scanout are not measured.
    Next: session device ownership and pause/resume, then atomic modesetting,
    page flips and direct input. Parent leave/session UI and all physical
    acceptance remain; supervisor independent gates still owed. Box unchanged.
  - Reactive popup placement (2026-09-07): opted-in mapped menus reconstrain on
    output/committed parent changes, preserving configure/commit ordering and
    avoiding duplicate geometry events. Five new socket tests pass (70 Linux
    shell tests total); WSLg reactive popup/cursor submission passes. Exact checks
    and development corrections: `docs/autonomy/updates/native-popup-reactive-placement.md`.
    Parent leave, direct display/input, session and physical acceptance remain;
    compositor unchecked and supervisor full publication gates still owed.
  - Popup output constraints (2026-09-07): initial and explicit placement honor
    client flip/slide/resize flags against the single output, translated through
    committed parent window geometry. Four new socket tests pass (65 Linux shell
    tests total); WSLg constrained popup/cursor submission passes. Exact checks:
    `docs/autonomy/updates/native-popup-output-constraints.md`. Reactive placement,
    parent leave, direct display/input, session and physical acceptance remain.
    No compositor box changes; supervisor full publication gates remain owed.
  - Development prerequisite: `alo-graphics-check` pins Smithay 0.7.0 and
    compiles nested and direct-display dependencies. On 2026-09-07 it submitted
    a 320x200 GLES frame through WSLg and refused an unavailable EGL vendor.
    Ubuntu setup and exact verification are in `docs/autonomy/GRAPHICS.md`.
    This is delivery item 32's build fixture, not a compositor implementation.
  - Protocol component (2026-09-07): `alo-shell` owns a private Wayland socket
    and real XDG toplevel configure/buffer lifetimes. Eleven Linux integration
    tests cover map/unmap/remap, buffer release, client/server teardown, isolated
    refusal and socket ownership. A captured protocol trace verifies fd-backed
    SHM transfer and fresh configure serials after unmap; see
    `docs/autonomy/COMPOSITOR.md`.
  - Nested rendering component (2026-09-07): `Nested` and `Server::render`
    submit real SHM surface trees through GLES, advertise one resizable output
    and complete callbacks only after submission succeeds. Fifteen Linux tests
    pass, including failed-submission callback retention and output lifecycle.
    The WSLg fixture verifies root/child callbacks, offscreen-child withholding,
    unmap/remap, isolated refusal and disconnect; invalid EGL and missing display
    refuse startup. Focused checks and exact evidence are in `COMPOSITOR.md`.
    This remains backend code, not a usable desktop. Pointer routing,
    popups, direct display and physical keyboard/pointer/display evidence remain
    owed, along with the supervisor's independent full publication gates.
  - Keyboard component (2026-09-07): an explicitly configured XKB keyboard seat,
    mapped-root focus and nested parent key routing. Real clients verify keymap,
    repeat, modifier/key delivery and isolation, held-key cleanup on focus loss,
    unmap/destruction/disconnect, and stale/foreign focus refusal. Invalid layouts
    remove the failed display's socket. Item 33 remains
    incomplete. Exact focused checks and remaining machine evidence are recorded
    in `docs/autonomy/COMPOSITOR.md`.
  - Pointer core component (2026-09-07): optional pointer capability, mapped
    surface-tree/input-region hit testing, motion/buttons/scroll and implicit
    drag isolation. Four additional real-client tests cover child coordinates,
    refusal and leave/unmap/destruction/disconnect cancellation; 24 Linux tests
    pass. Wire trace and WSLg rendering regression passed. Nested pointer events,
    cursor presentation, popups and direct display remain unfinished; focused
    checks do not replace supervisor full gates or physical acceptance.

  - Nested pointer bridge (2026-09-07): `pump_seat` routes parent physical motion,
    evdev buttons and wheel/pixel scroll while active. Deactivation/close cancel
    drags; reactivation requires fresh motion. Four new tests bring Linux coverage
    to 28; real-client wire trace and WSLg seat/rendering regression pass.
    Smithay 0.7 drops parent cursor-leave events: leave notifications and client
    cursor presentation remain next, followed by popups and direct display.
    Full supervisor gates and physical input/display acceptance remain owed.

  - Client cursor component (2026-09-07): focused-client cursor surfaces render
    above windows with hotspot positioning, hidden requests and lifecycle cleanup.
    Three new real-client tests bring Linux coverage to 31; stale/unfocused requests,
    conflicting roles and failed submission are covered. WSLg submits a real cursor
    buffer, clips extreme hotspots and verifies callbacks/unmap; ordinary rendering
    regression also passes. Exact focused checks are in `COMPOSITOR.md`.
    Parent-leave notifications, popups, direct display, full supervisor gates and
    physical acceptance remain owed. Item 33 and this feature stay unchecked.

  - Popup protocol component (2026-09-07): opt-in popup protocol lifecycle tracking
    now provides configured-buffer snapshots, mapped-parent validation and terminal
    dismissal. Five new real-client tests pass (36 Linux shell tests total).
    WSLg verifies protocol coexistence with GLES and withheld callbacks for an
    unrendered popup; this is not popup presentation. See
    `docs/autonomy/updates/native-popup-protocol-lifetimes.md` for exact checks.
    Next: popup-aware rendering/input; nested chains, grabs, repositioning/output
    constraints, parent-leave backend support, direct display and physical acceptance
    remain unfinished. No feature box moves; supervisor full gates remain owed.

  - Popup presentation component (2026-09-07): the opt-in nested backend now draws
    non-grabbing popup trees and routes pointer input with shared XDG geometry
    placement and parent-relative stacking. Unsupported targets and failed swaps
    retain callbacks; dismissal/parent loss cancel implicit drags. Four new socket
    tests pass (40 Linux shell tests total). WSLg submits popup buffers and checks
    offscreen clipping, callback/output membership and dismissal. Exact commands
    and limits: `docs/autonomy/updates/native-popup-presentation.md`.
    Nested popup chains, grabs, output constraints/repositioning, parent-leave
    notifications, direct display and physical acceptance remain. The compositor
    stays unchecked; full independent publication gates belong to the supervisor.

  - Nested popup chains component (2026-09-07): mapped popup parents, accumulated
    geometry and descendant-first stacking/cleanup are implemented. Three new
    real-client tests pass (43 Linux shell tests); WSLg nested popup/cursor
    submission and callbacks pass. `docs/autonomy/updates/native-popup-chains.md`
    records checks and limits. Explicit grabs, repositioning/output constraints,
    parent leave, direct display and physical acceptance remain unfinished.
    No compositor box changes; supervisor publication gates remain pending.

  - Explicit popup repositioning (2026-09-07): validated positioners receive
    ordered token/configure responses; acknowledged commits update the shared
    render/input geometry and descendants. Three new real-client tests pass
    (61 Linux shell tests total); WSLg repositioned popup/child and cursor
    submission pass. Exact checks: `docs/autonomy/updates/native-popup-repositioning.md`.
    Output constraints/reactive placement, parent leave, direct display/input,
    session and physical acceptance remain. Compositor unchecked; full supervisor
    publication gates still owed.

  - Pointer-release popup initiation (2026-09-07): a matched real release
    authorizes one parent menu, with subsurface ownership and submenu inheritance.
    New button events, pointer recipient/lifetime loss and consumption invalidate
    it. Synthetic releases and final drag releases outside the recipient refuse.
    Three new socket tests pass (58 Linux shell tests total); WSLg pointer-release,
    pointer-press and keyboard-release checks pass. Exact checks and limits:
    `docs/autonomy/updates/native-popup-pointer-release-initiation.md`.
    Repositioning/output constraints, parent leave, direct display/input, session
    and physical acceptance remain unfinished; compositor stays unchecked and
    full independent supervisor publication gates remain owed.

  - Keyboard-release popup initiation (2026-09-07): the latest matched real key
    release authorizes one root grab on its focused parent; supersession,
    focus/lifetime loss and consumption invalidate it. Synthetic releases refuse.
    Three new socket tests pass (55 Linux shell tests); WSLg release initiation,
    key-press and pointer-grab regressions pass. Exact checks and limitations:
    `docs/autonomy/updates/native-popup-keyboard-release-initiation.md`.
    Pointer-release initiation, repositioning/output constraints, parent leave,
    direct display/input, session and physical acceptance remain unfinished.
    No compositor box changes; supervisor full publication gates remain owed.

  - Keyboard-triggered popup grabs (2026-09-07): latest held parent key press
    authorizes one root grab; submenus inherit the active chain serial. Release,
    supersession, focus/lifetime loss and consumption prevent stale reuse. Three
    new socket tests pass (52 Linux shell tests); WSLg keyboard-grab submission
    and pointer-grab regression pass. Exact focused checks and limits:
    `docs/autonomy/updates/native-popup-keyboard-grabs.md`. Release-triggered
    initiation, repositioning/output constraints, parent leave, direct display,
    session integration and physical acceptance remain. Compositor stays unchecked.

  - Pointer-triggered popup grabs (2026-09-07): active parent press/seat validation,
    topmost keyboard routing, owner-client pointer isolation, nested focus return
    and consumed outside clicks. Six new socket tests pass (49 Linux shell tests),
    including stale/foreign/late requests, serial replay, invalid parent/order,
    stationary hits and held-button cleanup. WSLg submitted a grabbed popup and
    verified callbacks, input and dismissal; popup/cursor regression also passed.
    Exact focused Windows/Linux checks and limits:
    `docs/autonomy/updates/native-popup-pointer-grabs.md`.
    Keyboard/release-triggered initiation, repositioning/output constraints, parent
    leave, direct display/input and physical acceptance remain. No feature box
    changes; supervisor full publication gates remain owed.

### Phase 3 — Making windows usable — the canvas

*Window management, the canvas, dock and shortcuts, in `docs/autonomy/DELIVERY.md`.*

Phase 2 puts a window on the screen; this is everything a person then *does* with it — move it, resize it, put it aside, get it back. alo's canvas lives here too: instead of separate desktops, one endless surface with Places on it.

**State:** started, inside phase 2's work. **12 promises close this phase**, 2 with their code written and 10 not yet recorded either way.

**Finished when:** Windows open, move, resize, tile, are put aside and come back; the Dock and shortcuts work; and a Place still holds what was left in it.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`hands-on-the-desktop-plan.md`](docs/autonomy/hands-on-the-desktop-plan.md) | the development PC | pointer, keyboard and the desktop's own controls |
| [`putting-a-window-aside.md`](docs/autonomy/putting-a-window-aside.md) | the development PC | the minimised-window panel, and getting a window back |
| [`the-canvas-and-its-places.md`](docs/autonomy/the-canvas-and-its-places.md) | the Mac and the development PC | Places, the World, and moving between them |
| [`the-window-controls-plan.md`](docs/autonomy/the-window-controls-plan.md) | this PC (`alo-os-shell` checkout) | a window's band, its three controls and its window panel — the owner's specification of 2026-11-09 |
| [`the-smallest-canvas-worth-showing.md`](docs/autonomy/the-smallest-canvas-worth-showing.md) | the Mac | the least canvas worth putting on a screen |


- [ ] **The alo Dock** — a fixed band along the bottom edge, above the canvas,
      that shows what you can open and brings what is already open into focus
  - [x] **The code.**
        `alo-dock` — the layout model: how thick the band is, how far it runs,
        and when a name gives way to an icon. *Labels give way to icons where
        the short edge demands it* is arithmetic rather than a designer's eye,
        and the threshold is held to EN 301 549's 200% on the smallest screen
        alo OS lays out for
  - [ ] **On the machine.**
        the compositor that draws it, and with it everything about the dock
        that is a picture rather than a measurement — the icons, what a click
        does, and the hover and screen-reader name the *gave way* sentence
        promises is still there

  **This box was *The dock on any edge* — bottom, left, right or top, the
  person's choice, built for both orientations rather than one rotated — and
  its code box was ticked.** [ADR
  0076](docs/decisions/0076-the-dock-is-fixed-to-the-bottom-edge-and-answers-one-question.md)
  withdrew that promise and fixed the Dock to the bottom edge. The tick is
  removed and the code it claimed is removed in the same change, which is the
  order that record requires and the owner approved: what must not happen is
  the code going and the tick staying, because then the roadmap claims
  something that is not there.

- [ ] Keyboard shortcuts a person can change
  - Scheduling clarified 2026-09-08: finish underlying window operations before
    integrating phase 3 shortcuts. Physical acceptance remains phase 8, following
    phase 7 VM image checks. Documentation-only report
    `docs/autonomy/updates/deferred-desktop-and-hardware-acceptance.md` reconciled;
    no requirement is completed or moved to a later release.
  - Configurable window command dispatch (2026-09-08): current bindings drive
    native next/previous window and focused-root cooperative close, with conflict,
    unbound, unsupported-action and missing-target handling. Five real-client
    tests and configured GLES readback are recorded in
    `docs/autonomy/updates/configurable-window-command-dispatch.md`. This is the
    action bridge only: layout matching, consumed press/release isolation,
    nested/direct input wiring and settings UI/persistence remain owed. Full
    supervisor gates and physical acceptance remain; feature stays unchecked.
  - [x] **The code.**
        `alo-shortcuts` — the shortcuts, rebindable, nothing quietly taking
        one away, and every row and key of the panel said in the language
        the person reads
  - [ ] **On the machine.**
        a shell to press them in

- [ ] ★ **A Place is a thing, and the canvas owns what one is** — the fifth
      meaning of a word already spent four times, and the only one entitled to it:
      a Place is the endless surface, not a directory, not a screen division and
      not a spot on the Dock. Every window and every application carries which
      Place it is on, because a patch alone is ambiguous — `(4200, 0)` exists on
      every surface

- [ ] ★ **The World** — zoom out past a Place and every Place is seen at once;
      zoom into one and it fills the screen. **The same gesture as moving across a
      Place**, so there is no second way to navigate

- [ ] ★ **A frame moves between Places** — dragged out to the World and dropped
      into another, and the work goes with it, **by pointer through the World or by
      keyboard with *Move to Place***, so neither road is the only road

- [ ] ★ **A restore travels; it does not relocate** — restoring a minimised window
      returns it to **the Place it was already on** and takes the view there.
      **Nothing is relocated by a restore.** Its own box because the two were
      conflated while this band was being written: *cross-Place restoration* and *a
      frame dragged into another Place* read as one sentence and are two acts — one
      changes where a window lives, the other changes where the person is looking

- [ ] ★ **Every Place is where it was left** — position, size, camera and the
      panel's own state, per Place rather than per session. Extends the v0.5
      task that restores one canvas

- [ ] ★ **The fixed controls, and a window that can always be got back** — Dock,
      status area and the expanded minimized-window panel are a **set**, and a
      frame keeps a usable part of its name outside every one of them. Recovery is
      rechecked when the display, the scale, the Dock's position or the panel's
      state changes, and a recovery that moves a frame shows the move and records
      where it was

- [ ] **The minimized-window panel, per Place** — which Place a put-aside window
      belongs to, restoring across Places, the collapse choice remembered per
      Place, and grouping by Place **without hiding individual windows behind an
      application icon**

- [ ] **The colours come from a source this repository can read** — and that is
      not CSS. **There is no CSS in alo OS and there will not be**: this
      repository is Rust, and the shell is native (ADR 0002). The problem is
      only that alo's palette currently *lives* in
      `alo-workplace/web/src/ds/tokens.css`, 327 lines calling themselves "the
      single source of visual truth", which a Rust compositor cannot read.
      The work is to move that source into something language-neutral — TOML,
      alongside the fifteen manifests already here — and **generate** from it:
      Rust constants for this shell, and the custom properties the workspace's
      web client still needs, because that client is a web application and its
      stylesheet is a fact about it rather than about this operating system.
      The point is to end CSS's authority over the palette, not to import it.
      *Found missing by an audit of the ADRs: a consequence of ADR 0002 with no
      line here and no entry in `docs/features.md`*

- [ ] Launcher and window management: move, resize, snap, tile
  - Native control focus traversal (2026-09-10): trusted forward/backward and
    endpoint selection follows live visual order, retaining disabled-name access
    and refusing stale/clipped/competing targets. Selection identity cancels
    pending F1 even on single-control wrap. Four new private-client tests and
    WSLg traversal-to-reader submissions pass. Full affected tests pass after
    measured fallback-fixture request repair; all assertions and per-request
    deadlines retained. Evidence: `docs/autonomy/updates/native-control-focus-traversal.md`.
    Navigation-key ownership/dispatch, cursor selection and direct integration
    remain; no feature/release box promoted. Supervisor gates pending.
  - Native full-name keyboard activation (2026-09-10, ready for integration): F1
    opens the explicitly native-focused name once on release. Continuous focus
    identity, cancellation and owned-release draining preserve client typing.
    Ordered nested session pumping retains the reader for frame/navigation use.
    Four private-client tests and two WSLg gesture-to-reader submissions pass;
    controls and reader graphical acceptance pass in recovery, deadlines unchanged.
    Protocol tracing locates a parent callback wait; the earlier 17-second cause
    remains unresolved. Independent supervisor gates pending. Native focus navigation, cursor
    selection and direct integration remain; no feature/release box promoted.
    `docs/autonomy/updates/native-full-name-keyboard-activation.md`.
  - Automatic native name fallback (2026-09-10): live selected names prefer complete
    expanded labels and automatically submit a paged reader on capacity exhaustion.
    Invalid preparation and failed/omitted-root submissions retire authority.
    The returned reader remains bound to the live strip and existing navigation.
    Evidence: `docs/autonomy/updates/automatic-native-name-fallback.md`.
    Automatic fallback component complete; activation gesture, native cursor and
    direct integration remain. No feature/release box promoted; supervisor gates
    pending.
  - Live native reader selection (2026-09-10): explicit opening follows the live
    strip's native focus or fresh hover, including disabled names; all pages'
    complete chrome/hit geometry must fit before return. Four private-client
    tests cover selection, typing and refusal, including page-ten overflow.
    Affected tests/clippy/rustdoc and WSLg selection-to-submission checks pass;
    initial graphical deadline failure and measured upstream swap delays remain
    recorded without a root-cause claim. Evidence:
    `docs/autonomy/updates/live-native-reader-selection.md`. Explicit opening
    component complete; activation gesture/automatic full-name fallback, native
    cursor and direct integration remain. No feature/release checkbox promoted;
    independent supervisor gates pending.
  - Nested reader event routing (2026-09-10): ordered parent activation, reader
    PageUp/PageDown/Escape, motion/buttons/axes now use publication coordination;
    actual parent position and cancelled releases survive native interception,
    removal and errors. Backend frames use the same feedback owner. Four new
    private-client tests and WSLg backend-owned submissions/pump calls pass.
    Evidence: `docs/autonomy/updates/nested-reader-event-routing.md`. Native
    reader selection/cursor and direct integration remain; full-name access and
    feature/release boxes unchecked. Independent supervisor gates pending.
  - Publication-bound reader input coordination (2026-09-10): a backend-owned
    coordinator gates both devices on continuously submitted identity/geometry,
    cancels cross-device competition, requires a fresh frame after deactivation,
    and drains releases after loss/removal/refusal. Four new real-client tests and
    12 coordinated WSLg submissions pass; original graphical deadline failures
    and measured upstream submission delays remain recorded without a root-cause
    claim. Evidence: `docs/autonomy/updates/publication-bound-reader-input.md`.
    Reusable coordination complete; nested event-pump attachment/key mapping,
    native reader selection/cursor and direct integration remain. Independent
    supervisor gates pending; full-name access and feature/release boxes unchecked.
  - Transactional native reader frames (2026-09-10): fresh complete page/chrome/
    feedback and strip share one desktop submission. Exact reader/page-visit hits
    publish only after success including the target root; failures retire authority
    and preserve callbacks. Identical refreshes preserve presses; geometry changes
    disarm them. Four real-client tests and WSLg reader submission evidence:
    `docs/autonomy/updates/transactional-native-reader-frames.md`.
    Composition/publication component complete; coordinated backend key/pointer
    activation, native reader selection/navigation and direct integration remain.
    Independent supervisor gates pending; no feature or release tick.
  - Native reader hit geometry and feedback (2026-09-10): exact fractional hits
    cover only opaque page/wording/gutter areas. Output/strip/page mismatch,
    collisions and inconsistent/disabled feedback refuse. Underline/outline
    states preserve every text pixel and existing scheme tokens. Three new unit
    tests and one real-client test cover geometry, navigation, retirement and
    ordinary typing; affected checks and complete GLES readback are recorded in
    `docs/autonomy/updates/native-reader-hit-geometry-and-feedback.md`.
    This completes geometry and feedback composition. Transactional reader
    submission/publication/retirement and coordinated backend activation remain
    next; full-name access/window management stay unchecked. Independent
    supervisor publication gates remain pending.
  - Mapping-bound reader pointer transactions (2026-09-09): primary release acts
    once on the exact reader/page visit/command. Leaving, competing buttons,
    cancellation and replacement disarm; disabled/content/non-primary presses
    consume, client grabs refuse acquisition, and inactive releases drain.
    Validated semantic hover/pressed feedback is available. Five private-client
    tests include host motion/scroll/button routing and ordinary typing. Affected
    Linux/Windows checks pass; exact commands and limits in
    `docs/autonomy/updates/mapping-bound-reader-pointer-transactions.md`.
    Hit geometry, feedback painting, transactional reader composition/publication
    and coordinated backend key/pointer activation remain unfinished. Independent
    supervisor gates pending; no feature tick.
  - Mapping-bound reader key transactions (2026-09-09): exact reader/page-visit
    presses execute once on release; cancellation drains ownership, repeats and
    replacement refuse, and ordinary client keys remain intact. Four new private
    client tests; Linux 165 unit/228 lifecycle/three socket/four doctests and
    affected clippy/rustdoc/Windows/format checks pass. Backend activation after
    reader publication, pointer ownership, feedback and transactional reader
    composition remain unfinished. Supervisor gates pending; no feature tick.
    `docs/autonomy/updates/mapping-bound-reader-key-transactions.md`.
  - Bounded reader chrome rendering (2026-09-09): four complete wording rows
    retain translation/source marking and text scale; overlap, mismatched output,
    invalid wording, missing glyphs and lost text/ink refuse atomically. Three new
    unit tests and one private-client test; Linux 165 unit/224 lifecycle/three
    socket/four doctests, affected Linux/Windows checks and rustdoc pass. WSLg:
    72 complete 307,200-pixel page-and-chrome frames and nested control regression
    pass. Input ownership, interaction feedback and transactional reader
    composition/publication/retirement remain next, then native navigation/cursor
    selection and direct integration. No feature tick; full supervisor gates
    pending. `docs/autonomy/updates/bounded-native-reader-chrome-rendering.md`.
  - Externalized reader navigation model (2026-09-09): complete position and
    previous/next/dismiss wording retains per-string provenance; vocabulary
    collisions, missing wording and invalid positions refuse. Live semantic
    navigation validates lifetime before boundary refusal, without wrapping or
    window dispatch. Three new private-client/vocabulary tests; Linux 162 unit,
    223 lifecycle, three socket and four doctests pass, affected Linux/Windows
    checks and existing 72 GLES page frames/nested controls pass. Chrome layout,
    raster, input ownership and reader transaction remain next; then native
    navigation/cursor selection and direct integration. No feature tick; full
    supervisor gates pending. `docs/autonomy/updates/externalized-native-reader-navigation.md`.
  - Paged native control label rendering (2026-09-09): immutable whole-line pages
    preserve full translation/source provenance and text scale. Foreign/clipped
    placement, lost ink and excessive page allocation refuse atomically; a page
    cannot masquerade as a complete scene label. Linux 162 unit/216 lifecycle/
    three socket/four doctests, affected Linux/Windows clippy/tests/fmt, Linux rustdoc,
    72 new and 72 existing full GLES frames and nested control transactions pass.
    Live mapping-bound reader navigation, page position wording, input ownership
    and submission/retirement remain next, then native navigation/cursor selection
    and direct integration. Full supervisor publication gates pending; no feature
    checkbox changes. `docs/autonomy/updates/paged-native-control-label-rendering.md`.
  - Adaptive native labels (2026-09-09), **graphical recovery verified**: fitting boxes
    stay; clipped names expand below/above controls at unchanged text scale and
    retain translation/source fallback. Exhausted space refuses. Linux 159 unit,
    216 lifecycle, three socket/three doctests and affected clippy/tests pass;
    examples compile. The earlier unexplained EGL timeout is preserved in the
    report; traced and normal nested runs now pass. Two explicit pre-submission
    scene stages preserve all pixel/callback assertions and deadlines; all 30
    offscreen stages pass. Full Windows/Linux/rustdoc/BPF and graphical gates
    passed on the combined tree. Paged names on
    smaller outputs remain next; no feature tick.
    `docs/autonomy/updates/repairing-an-unfinished-desktop-task.md`.
  - Transactional native label composition (2026-09-09): fresh hover/live native
    focus labels now submit with the strip; only success publishes opaque pointer
    exclusion. Covered clicks/scroll cannot reach clients, owned releases drain
    after removal/failure/leave and client grabs/typing remain intact. Five new
    real-client tests, affected tests/clippy/rustdoc/fmt, actual light/dark nested
    EGL labels/dismissals/refusal recovery and all 28 offscreen stages pass.
    Alternate full-text access, navigation/cursor selection and direct integration
    remain. No feature tick; independent supervisor gates pending. Evidence:
    `docs/autonomy/updates/transactional-native-label-composition.md`.
  - Transactional native control submission (2026-09-09): fresh explicit strips
    now share backend submission and callback publication, with authority retired
    on validation/submission failure, omitted targets and ordinary-frame removal.
    Three new real-client tests, six nested EGL strip submissions, two removals
    and two refusal/recovery sequences pass. All 28 offscreen stages pass. Initial
    nested deadline failure and evidence limits are retained in the report.
    Labels with overlay input policy are next, followed by full-text access,
    navigation/cursor selection and direct integration. No feature tick; full
    supervisor gates pending. `docs/autonomy/updates/transactional-native-control-submission.md`.
  - Native control scene composition (2026-09-09): nested submission and offscreen
    preparation share client/popup, strip, complete label, cursor ordering. Stale
    viewports, clipped labels and labels covering controls refuse before import.
    One new geometry test and twelve complete real-client GLES frames pass, with
    surface identity preservation, removal and refusal recovery. Affected checks
    and rustdoc pass; independent supervisor gates pending. Host presentation
    transactions, overlay input policy, alternate full-text access, navigation/
    native cursor selection and direct integration remain. No feature tick.
    Evidence: `docs/autonomy/updates/native-control-scene-composition.md`.
  - Nested native control event routing (2026-09-09): the seat pump now uses the
    published presentation and actual parent position through native grabs.
    Out-and-back motion and deactivation cancel execution; cancelled releases
    drain while inactive or before fresh motion. Client typing/buttons/scroll
    remain available. Four real-client tests, eight new complete GLES label
    frames and live minimization pass, alongside affected Linux/Windows checks
    and rustdoc. Composition, overlay policy, full clipped-name access, native
    navigation/cursor integration and direct integration remain unfinished.
    No feature tick; independent supervisor gates pending. Evidence/limits:
    `docs/autonomy/updates/nested-native-control-event-routing.md`.
  - Mapping-bound native control presentation (2026-09-09): server-owned explicit
    painted target, visibility identity, geometry/intent and native label focus
    now share a lifecycle. Replacement, invalid candidates, hide/remap, pointer
    deactivation and seat reset retire focus and disarm held execution without
    losing release ownership. Same-frame refresh preserves valid gestures. Five
    real-client tests and ten complete GLES lifetime frames pass; affected Linux
    and Windows checks, rustdoc and graphical regressions pass. Nested composition/
    event pumping, native navigation, overlay hit policy and full clipped-text
    access remain next, then direct integration. No feature tick or installed
    controls claim; independent supervisor gates pending. Exact evidence/limits:
    `docs/autonomy/updates/mapping-bound-native-control-presentation.md`.
  - Live native control label presentation (2026-09-09): read-only current hover
    or explicitly supplied native focus selection, disabled name access, bounded
    below/above/clamped placement and dismissal on absent/hidden/foreign targets
    or held/competing input. Three new real-client tests include prepared text,
    small/invalid outputs and ordinary typing isolation. Linux 156 unit/198 lifecycle/
    three socket/three doctests, affected clippy/examples/rustdoc/fmt and Windows
    affected checks pass. WSLg adds fourteen complete 5,760-pixel hide/reveal frames;
    28 nested stages, 72 label frames and 896 control frames pass. Production
    nested/direct composition, native focus dispatch and full clipped-text access
    remain integration work. No usable-controls or feature tick; independent
    supervisor gates pending. `docs/autonomy/updates/live-native-control-label-presentation.md`.
  - Native control label rendering (2026-09-09): externalized `Action::said` names,
    retained translation/fallback provenance, bundled Inter, advanced shaping,
    bounded wrapping/clipping and the existing 75..300% text scale. Disabled
    controls retain readable names. Font, glyph, vocabulary, length and geometry
    refusals are explicit. Live label placement/selection/dismissal, overlay input
    ownership and nested/direct production composition remain integration work;
    no window-management or release box is promoted. Component evidence and exact
    verification: `docs/autonomy/updates/native-control-label-rendering.md`.
    Four new tests; Linux 156 unit/195 lifecycle/three socket/three doctests and
    affected clippy, examples, rustdoc pass; Windows affected checks pass. WSLg
    passes 72 complete label frames, 896 control frames and 28 offscreen stages.
    Initial bearing-clipping defect and indexing lints corrected. Supervisor
    independent publication gates remain pending.
  - Native control pointer feedback (2026-09-09): immutable hover/armed-press
    presentation shares live mapping, hit and availability checks. Disabled,
    cancelled, foreign and stale gestures remain idle; client input is preserved.
    Two unit/three real-client tests added. Linux affected clippy, 152 unit/195
    lifecycle/three socket tests and three doctests, rustdoc/examples and fmt
    pass; Windows affected clippy/tests/fmt pass (zero Linux-only tests).
    WSLg passes 896 complete painter frames and 28 offscreen stages, including
    eight new live feedback frames and the existing twelve snapshot frames.
    Initial example dead-code lint corrected without exemptions. Native labels
    and production nested/direct composition follow; no usable-control or feature
    completion. Full supervisor gates pending. Evidence and machine limits:
    `docs/autonomy/updates/native-control-pointer-feedback.md`.
  - Native control pointer routing (2026-09-09): one trusted entry point consumes
    native primary gestures and motion, with ordinary client fallback. Current
    painted target replacement/removal cancels even at unchanged geometry.
    Four new real-client tests; Linux affected clippy, 150 unit/192 lifecycle/
    three socket tests and three doctests, rustdoc/examples and fmt pass.
    Windows affected clippy/tests/fmt pass (zero Linux-only tests). WSLg passes
    all 28 offscreen stages and 128 full painter frames; routed cancellation,
    minimize and restore retain complete 6,400-pixel scene assertions. No on-screen
    or direct-input evidence claimed. Labels/feedback and production nested/direct
    composition remain next; no feature tick. Full supervisor gates pending.
    `docs/autonomy/updates/native-control-pointer-routing.md`.
  - Native control motion cancellation (2026-09-09): out-and-back gestures,
    relayout and transient intent changes cannot rearm a press. Pointer leave and
    seat reset cancel even when pointer cleanup refuses, retaining release
    ownership. Four new real-client tests; Linux affected clippy, 150 unit/188
    lifecycle/three socket tests and three doctests, rustdoc/examples, Windows
    affected checks and both fmt checks pass. WSLg passes 28 offscreen stages,
    one new full 6,400-pixel cancellation frame and 128 painter regression frames.
    Primary event interception, labels/feedback and production composition remain;
    this completes cancellation only. Full supervisor gates pending; no feature
    tick. `docs/autonomy/updates/native-control-motion-cancellation.md`.
  - Mapping-bound control transactions (2026-09-09): disabled-hit ownership,
    duplicate isolation, explicit cancellation and exactly-once live release
    validation are code-ready. Unmap/remap and hide/reveal retire authority;
    existing client grabs refuse without theft. Seven new real-client tests;
    final Linux clippy, 150 unit/184 lifecycle/three socket tests and three
    doctests, rustdoc/examples, Windows affected checks and both fmt checks pass.
    WSLg's 28 offscreen stages include two additional full 6,400-pixel scene
    checks through native minimization/restoration; 128-frame painter passes.
    One new fixture assertion corrected to existing popup consumed-key behavior.
    Production event routing, motion/leave/reset handling, labels, feedback and
    nested/direct scene integration remain. Full supervisor gates pending;
    no feature tick. `docs/autonomy/updates/mapping-bound-window-control-transactions.md`.
  - Live window control snapshots (2026-09-09): explicit visible roots derive
    availability from the same read-only planner as execution. Latest requested
    mode selects maximize/restore; output, geometry, limits and busy refusals
    remain authoritative. Six new real-client tests, affected Linux clippy,
    150 unit/177 lifecycle/three socket tests plus three doctests, rustdoc/examples,
    Windows affected checks and Windows/Linux fmt pass. WSLg passes all 28
    offscreen stages, including 12 snapshot-derived full 5,760-pixel frames;
    the existing 128-frame painter regression also passes. Snapshots are frozen
    presentation data, not mapping-lifetime input authority. Next: mapping-bound
    press/release ownership, live revalidation/cancellation, native labels and
    production composition. Full supervisor gates pending; no feature tick.
    Evidence: `docs/autonomy/updates/live-window-control-snapshots.md`.
  - Native window control view (2026-09-08): immutable minimise/maximise-or-restore/
    close layout shares clipped paint/hit rectangles; disabled hits remain owned
    and carry a non-color mark. Light/dark appearance tokens and existing action
    labels avoid a second palette or vocabulary. Six new tests, Linux affected
    clippy, 150 unit/171 lifecycle/three socket tests plus three doctests,
    rustdoc/examples, Windows affected checks and both fmt checks pass. WSLg
    validates 128 full 5,760-pixel frames against independent glyph masks.
    Next: live target snapshots and availability, native label presentation,
    pointer ownership/cancellation and stale-target/typing/graphical interaction.
    This is the completed view component, not usable controls; no feature tick.
    Full supervisor gates pending. Evidence and limits:
    `docs/autonomy/updates/native-window-control-strip-painting.md`.
  - Focused layout command dispatch (2026-09-08): an additive native API resolves
    configured minimise, maximise/restore and left/right snap using actual keyboard
    ownership and latest requested mode. The original close/cycle API and exhaustive
    errors remain compatible. Seven new real-client tests, Linux affected clippy,
    144 unit/171 lifecycle/three socket tests plus three doctests, rustdoc/examples,
    Windows affected checks and both formatting checks pass. WSLg passes all 28
    offscreen stages, including configured minimise/snap full-frame boundaries,
    and the 115-surface nested regression. Full supervisor gates remain pending.
    Next: rendered native controls and pointer press/release dispatch with localized
    labels, refusal/disabled states and input isolation. Raw key/settings integration
    remains unfinished. Exact evidence and limits:
    `docs/autonomy/updates/focused-window-layout-command-dispatch.md`.
    No window-management or release checkbox is promoted.
  - Trusted tiling/restoration (2026-09-08), verified after authorized recovery:
    shared normal/maximized/tiled memory, latest acknowledged-commit placement,
    output/limit suspension and lifecycle isolation are tested. Nine transaction
    cases, missing-event and maximize compatibility regressions, 164 lifecycle
    tests, Windows/Linux workspace gates, rustdoc and pinned BPF checks pass.
    All 28 offscreen stages pass, including six full 6,400-pixel tile/restore
    boundaries; the nested regression passes 115 submitted client surfaces.
    Next: rendered native controls and operation dispatch. Evidence/limits:
    `docs/autonomy/updates/trusted-window-tiling-and-restoration.md`.
    No window-management or release checkbox is promoted.
  - Bounded tiling geometry (2026-09-08): immutable left/right half-output plans
    use successfully submitted extents, committed client limits and bounded
    actual-size outside-edge anchoring. Three unit/four real-client tests, Linux
    affected clippy, 300 tests plus three doctests, rustdoc/examples and WSLg
    offscreen/nested regressions pass. Both plans preserve all 6,400 GLES pixels.
    Evidence: `docs/autonomy/updates/bounded-window-tiling-geometry.md`.
    Supervisor gates passed and published as `08a1b62`. Trusted transactions are
    verified above; native controls remain. Planning and transactions do not
    complete window management or the release.
  - Client minimize requests (2026-09-08): verified after owner-authorized recovery.
    Mapped requests share native visibility policy; pre-map intent and duplicates
    are inert. Exact order-independent capabilities are checked on map/remap.
    Both new real-client tests, 149 lifecycle tests, Windows/Linux workspace
    gates, Linux rustdoc, BPF checks and all 22 offscreen stages pass, including
    hidden/restored full-frame pixels. Next: tiling, then native controls.
    Report: `docs/autonomy/updates/client-window-minimize-requests.md`.

  - Trusted minimization/restoration (2026-09-08): buffered mapping and visibility
    are separate; hiding retires input/popups/move/resize, preserves maximize
    geometry and withholds callbacks. Restoration does not steal focus; cycling
    retains hidden ring positions. Six real-client tests, affected Linux tests,
    clippy/rustdoc/examples and four full 6,400-pixel WSLg GLES frames pass;
    nested regression passes 115 submitted surfaces. Exact commands and limits:
    `docs/autonomy/updates/trusted-window-minimization-and-restoration.md`.
    Supervisor gates passed and published as `7e5e456`. Client minimize policy
    is verified above; tiling and native controls remain.
    This completes the trusted component, not window management or the release.
  - Trusted maximise/restore transactions (2026-09-08): normal geometry survives
    output changes and rapid toggles; only the newest acknowledged committed
    response places the actual buffer. Failed output submission/retirement and
    competing operations refuse without changing state; unmap forgets it.
    Seven real-client tests, affected Linux clippy/tests/rustdoc/examples/fmt,
    Windows affected checks and five complete WSLg GLES frames pass. Full
    supervisor publication gates remain pending. Exact commands and limits:
    `docs/autonomy/updates/trusted-window-maximize-and-restore.md`. Next: client
    XDG maximize/unmaximize policy, including pre-map handling, then remaining
    minimise/tile operations and controls. Transaction component complete;
    maximise feature, window management and release remain unchecked.
  - Interactive resize transactions (2026-09-08): shared XDG press authority,
    current-limit clamping, resizing configures and committed-response anchoring
    now connect all eight edges to native input. Last release retains the anchor
    through the final response; leave/unmap/disconnect retire ownership. Evidence
    and exact checks: `docs/autonomy/updates/interactive-resize-transactions.md`.
    Full supervisor publication gates remain pending. Next: trusted maximise
    and restore with remembered normal geometry, output-bound sizing and actual
    commit placement; then remaining minimise/tile operations and native controls.
    Window management and the release remain unchecked.
  - Constrained edge resize geometry (2026-09-08): immutable mapped-root
    snapshots use committed scene bounds/limits; all eight edges clamp moving
    dimensions and anchor using the actual client size. Three unit and four
    real-client tests, affected Linux clippy/tests/rustdoc/examples and WSLg
    all-edge 6,400-pixel preservation checks pass. Windows affected checks pass
    but run no Linux runtime cases. Exact commands and limits:
    `docs/autonomy/updates/constrained-edge-resize-geometry.md`. Next: XDG resize
    press authority, configure/ack/commit state and cancellation. Geometry is
    complete; interactive resize and window management remain unfinished.
    Full independent supervisor gates remain pending.
  - Interactive window movement (2026-09-08): XDG requests require the current
    seat's held press on the exact mapped root or its subsurface tree. Drag input
    is consumed; release, leave, unmap and disconnect cancel ownership. Six
    real-client tests and positive/negative full-frame GLES checks are the
    component acceptance; exact executed results are in
    `docs/autonomy/updates/interactive-window-movement.md`. Interactive resize,
    remaining operations and rendered shell controls remain; no feature tick.
  - Native placement implementation shares drawing/input/popup origins; graphical
    fixture validation is unfinished. Interactive move/resize follows that gate;
    no usable window-management completion claim.
  - Native window activation (2026-09-08): trusted selection focuses and raises
    mapped same-display roots. XDG activation follows actual keyboard ownership,
    including popup focus, explicit clearing and lifecycle cleanup. Four socket
    tests cover state, held keys, grabs, refusal, remap and parent restoration.
    Native switching controls/shortcuts and adapter wiring remain next; window
    management and release unchecked. Exact checks and machine limits:
    `docs/autonomy/updates/native-window-activation.md`.
  - Native window raising (2026-09-08): explicit mapped-root stacking feeds
    rendering and hit testing, preserving other roots, popup subtrees and grabs.
    Foreign, stale, unmapped and popup targets refuse. Activation is now available
    above; native switching controls remain next, window management unchecked.
    Checks and limits: `docs/autonomy/updates/native-window-raising.md`.
  - Native window close requests (2026-09-08): trusted per-window XDG close
    delivery preserves application choice and refuses stale, foreign, unmapped
    and non-toplevel targets. Real socket tests cover isolation, continued input/
    rendering and voluntary destruction. Native close controls/shortcuts and
    application-adapter integration remain; no window-management or release tick.
    Evidence: `docs/autonomy/updates/native-window-close-requests.md`.

- [ ] Copy, cut and paste across applications; switching between windows
  - Stable native window cycling (2026-09-08): trusted forward/backward selection
    traverses a mapped-root ring independent of raising, anchored on actual
    keyboard/popup ownership. Four socket tests cover three-client wrap/reverse,
    refusal, unmap/disconnect/remap and held-key isolation. Configurable shortcut
    dispatch, rendered controls, application grouping and clipboard remain owed.
    Component checks and graphics evidence are recorded in
    `docs/autonomy/updates/stable-native-window-cycling.md`. Full independent
    supervisor gates and physical evidence remain owed; no release checkbox changes.

**The owner put the full canvas experience into this release.** Not a minimal
Place and not a deferred panel: *the canvas owns Place identity; all applications
and windows participate in it*, and completion requires **cross-Place movement and
restoration, per-Place persistence, World navigation, fixed controls, and window
recovery**.

`docs/features.md` moved first, because `CLAUDE.md` binds building to that file
and not to this one. Six promises changed tier — five from `[v1]` and **one from
`[v1.1]`**, *a frame can be dragged out of one Place and into another*, which the
owner named as required — and **one promise was written that had never existed**:
the World. `docs/decisions/0065` has defined `World → Place → Object` since it was
written and no line in `features.md` ever carried the World, so a decision record
described a level of the interface the only list of what gets built had never
heard of.

**What is already built, and it is a real head start.** The v0.5 canvas plan
closed on 2026-09-30 with ten tasks: the plane and camera, hit testing at any
zoom, dragging, resizing, pan on three roads, zoom and *Show all*, the canvas as a
list for a screen reader, arrangement restored across a session, and a walk that
draws it. **All of that is one Place.** What this band adds is the level above it.

**What does not exist at all**, measured 2026-09-30 rather than assumed:

- **No canvas `Place` type anywhere in this repository.** The word is already
  spent four times — `alo-agentd` (a socket's directory), `alo-looking` (where a
  machine asks about an update), `alo-dividing` (a half or a quarter of a screen),
  and `alo-dock`'s `APlace` (where an icon sits on the bar) — and **none of them
  is the endless surface**. `alo_dock::Window` carries a patch and a
  `HowItSits` and nothing else, so a window genuinely does not know which surface
  it is on.
- **No World.** No type, no navigation, no promise until today.
- **No cross-Place anything**, because there is nothing to cross between.

**The plan is `docs/autonomy/the-canvas-and-its-places.md`**, written as connected
stages rather than a list, because every one of these rests on the first.

**The owner ruled on cross-Place movement on 2026-09-30, and it settled a
conflation rather than a tier.** Asked whether *cross-Place movement* meant a frame
changing which Place it lives on or only the view travelling to a window's Place,
they answered **both, in v0.01** — dragging a window through the World into another
Place **or** *Move to Place* by keyboard — **and that restoring a minimised window
returns it to its existing Place without relocating it.** The two are separate boxes
above for that reason.

**Three promises were deliberately not moved**, and saying which is the point of
this paragraph rather than an aside. *Tidy this canvas*, *Every screen is a view
onto the canvas* and *A panel out of view costs nothing* stayed at `[v1]`: the owner
named five things completion requires and none of them is these.

**All three of those sentences are now out of date, and one was always wrong.**
*Every screen is a view onto the canvas* and *A panel out of view costs nothing*
moved into v0.5 on 2026-10-03 with three others, by
`docs/decisions/0084-seven-promises-move-from-v1-into-v0-5.md`. And *Tidy this
canvas* has been `[v0.01]` in `docs/features.md` since before this paragraph was
written — it never stayed at `[v1]`, and `CLAUDE.md` makes that file the one
with tiers. **Moving them
would have been the lane widening its own scope under cover of an instruction**,
which is the opposite of what was asked.

**And one is left at `[v1.1]` and reported rather than decided.** *A Place remembers
time* — drag the ribbon and the canvas is as it was on Tuesday — is the only canvas
promise still above this release. The owner's words were *the complete agreed canvas
experience belongs in v0.01; do not defer parts of it to v1.1*, and this lane cannot
tell whether time travel is part of the agreed experience or a separate capability
that happens to be about a canvas: it is not among the five completion requirements,
and it rests on the snapshots **undo** takes rather than on Places at all. **So it is
named here rather than moved or left silently.** If it belongs in v0.01 it is one
line to move and the owner's to say.

**And one tier is wrong in the other direction.** *Every canvas also answers as a
list* is `[v1]` and **was built at v0.5** — task 7 of the closed canvas plan, with
tests. It is recorded here rather than quietly re-tiered, because a promise built
below its own tier is a different fault from one built above it and neither is
this lane's to settle alone.

### Complete canvas

*Every agreed canvas capability, in one milestone, by the owner's ruling of
2026-10-04 — [ADR 0086](docs/decisions/0086-the-complete-canvas-is-one-current-milestone.md).*

**Why these are here rather than carrying a milestone marker of their own.**
`crates/alo-reconciling/src/tier.rs` hard-codes four markers and three headings,
so a promise labelled `[Complete canvas]` is a promise **no gate counts** — a
barrier nothing enforces, which is weaker than the tier it would replace. The
milestone's name lives here, where a person reads it; its promises carry
`[v0.01]`, where the reconciler reads them.

**State:** six promises, **none complete**. Five moved from `[v0.5]` and one is
new. The capabilities the ruling names that were *already* in this release are not
repeated here — they sit in phase 2 and phase 3 with the rest of the windowing
work, and the ruling's own ADR lists them.

**Finished when:** every one of these works **through the production path** and
meets its acceptance criteria. By the ruling's own words, *a model, unused
function, Figma state or isolated test is progress — not completion*, which this
repository has had to learn eight times in two days: a rule with no caller, a
mover called only by tests, a field a constant could replace without seventeen
tests noticing, and two crates forming an island nothing depends on.

**Order and dependencies are unchanged.** The plans below carry them, and the
ruling says work may be sequenced — only excluded-by-tier is gone.

| Plan | Lane | What of this milestone it carries |
|---|---|---|
| [`the-canvas-and-its-places.md`](docs/autonomy/the-canvas-and-its-places.md) | the Mac, with the development PC on the panel | Places, the World, movement between Places, the fixed controls, the top controls |
| [`the-smallest-canvas-worth-showing.md`](docs/autonomy/the-smallest-canvas-worth-showing.md) | the Mac | one Place complete, the list form, persistence, the Dock's edges |
| [`putting-a-window-aside.md`](docs/autonomy/putting-a-window-aside.md) | the development PC | the minimised panel, and a panel out of view costing nothing |
| [`more-than-one-display-plan.md`](docs/autonomy/more-than-one-display-plan.md) | the Mac, after access-and-language and models | the compositor substrate *every screen is a view onto the canvas* turned out to need — discovery, globals, presentation, frames, layout, popups, then a camera per viewport |
| [`the-dock-more-apps-and-the-minimised-panel.md`](docs/autonomy/the-dock-more-apps-and-the-minimised-panel.md) | the Mac | the Dock, *More apps* and the minimised-window panel as three distinct connected surfaces — membership, clicking, the window picker, the overview, dismissal and the keyboard, and a press reaching inside the two surfaces |
| [`the-terminal-in-full-plan.md`](docs/autonomy/the-terminal-in-full-plan.md) | the Mac | every promise `docs/features.md` makes about alo OS's own terminal, eleven of them starred — the five answers to *why is it waiting* reaching a person, rich results, finding a command by what it did, scoping one command, explaining one before it runs, and a session somebody can replay; three of its ten tasks wait on a bracket or the kernel box |

- [ ] ★ **A Place remembers time** — drag the ribbon and the canvas is as it was
      on Tuesday, from the snapshots undo already takes. **Was `[v1.1]`**, the
      only canvas promise above this release
- [ ] **Every screen is a view onto the canvas** — two displays are two viewports
      at their own zoom, not two desktops
- [ ] **A panel out of view costs nothing** — a still picture until it is
      reached, so a Place holding forty frames stays usable
- [ ] **Every canvas also answers as a list** — its panels in order, by keyboard
      and to a screen reader. **Already built**: task 7 of
      `docs/autonomy/the-smallest-canvas-worth-showing.md`, *Done, 2026-09-29,
      all three thirds*, with six tests. It was `[v1]` and built at v0.5, so this
      one is a correction rather than a widening
- [ ] ★ **Give it to alo** — anything selected can be done by hand or handed
      over, and a whole goal can be handed over. **This overrides the carve-out**
      that kept its tier when *alo working in a window you put aside* went to
      `[v0.01]`; the owner chose to move it anyway

- [ ] **When the machine moves a window, the person is told** — a frame the
      machine had to move, because a fixed control came to cover its name, says
      what moved and **where it was**, so a person can put it back. New on
      2026-10-04: the ruling names *recovery notices* and no promise carried them
  - [ ] **The code.**
        The record exists — `alo_shell::Recovery::BroughtBack` carries where the
        frame was, and the recheck that produces it has had a caller since #403.
        What is missing is the telling: `alo_notifying::arriving::from_alo_os` has
        **no production caller anywhere in the tree**, so this would be alo OS's
        first notification of its own, with its words externalised in every
        shipped language from the first commit
  - [ ] **On the machine.**
        A person watches a Dock grow over a frame, sees the frame move, and reads
        why — on a machine, not in a fixture

### Phase 4 — Signing in

*Accounts and session entry, in `docs/autonomy/DELIVERY.md`.*

An account on the machine, the sign-in screen, and the session that starts when somebody signs in.

**State:** not started. **1 promises close this phase**, 0 with their code written and 1 not yet recorded either way.

**Finished when:** A person signs in to a local account, the session starts correctly, and signing out shuts it down.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`accounts-and-session-entry-plan.md`](docs/autonomy/accounts-and-session-entry-plan.md) | the development PC | the account, the sign-in surface, the session |


- [ ] **Sign-in**: alo identity, and a local account that needs no tenant

### Phase 5 — Choosing which AI answers

*Model and provider choice, and grants, in `docs/autonomy/DELIVERY.md`.*

Which model answers you, whether it runs on your own machine or somewhere else, and which folders it is allowed to touch. **The code for all seven of these is written; what is missing is the screens to do it from.**

**State:** code written, screens owed. **7 promises close this phase**, 7 with their code written.

**Finished when:** A person picks a model or a provider, grants a folder, and takes the grant back again — all from a screen, without editing a file.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`models-a-person-adapts-and-subscribes-to-plan.md`](docs/autonomy/models-a-person-adapts-and-subscribes-to-plan.md) | the Mac | a person's own models and subscriptions |
| [`providers-and-models-plan.md`](docs/autonomy/providers-and-models-plan.md) | the development PC | which model answers, and from where |
| [`the-models-measured-plan.md`](docs/autonomy/the-models-measured-plan.md) | the Mac | what each model can actually do, measured |
| [`where-a-persons-settings-are-kept-plan.md`](docs/autonomy/where-a-persons-settings-are-kept-plan.md) | the development PC | where a person's choices are kept |


- [ ] **Model stack**: catalogue, pull, serve, unload, remove — over the pinned
      runtime (ADR 0006)
  - [x] **The code.**
        `alo-models` — the catalogue with its licence gate, `ModelRuntime`,
        and the Ollama adapter, the one file allowed to name it. Since item
        18a the *serve* in this line is real rather than a heading:
        `ModelRuntime::answers` puts a question to a model and the adapter
        carries it over the runtime's own chat API, so the trait manages
        models **and** uses one. 96 tests, several of them against a real
        socket rather than a mock
  - [ ] **On the machine.**
        Since 2026-09-13 it **has** been run against the real pinned runtime —
        Ollama 0.34.0 on the Mac lane's Apple M3 — and the first request alo OS
        sent it was refused: the `modelfile` field a brought file was handed
        over with is gone from that version's create API, and the road is now
        the one the runtime accepts, walked end to end with a 4.7 GB file
        (`docs/autonomy/updates/the-pinned-runtime-and-what-alo-os-sends-it.md`). A Mac is not
        the certified machine and this box stays open; but *never run against a
        real Ollama* stopped being true, and the fixture it exposed as a guess
        is fixed. *This line was ticked outright until the two boxes existed,
        while its own last sentence said law 3's "on real hardware" was owed —
        a tick and its own footnote contradicting each other, which is exactly
        what the parent box is now not allowed to do*

- [ ] ★ **It runs on the machine you already own** — no graphics card required.
      The catalogue carries models that work on a CPU, and says honestly which
      ones are comfortable there and which are merely possible
  - [x] **The code.**
        `alo-models`' catalogue — `OnCpu` as a stated property of each model
        rather than a footnote, `runnable_on_cpu(ram_gb)` and
        `runnable_with_vram`, so the answer to *what can this machine
        actually run* is asked of the machine rather than assumed. Since
        item 23 *what runs here* and *what gets the agent* are two methods
        rather than one: `default_for_cpu` is gone, because ADR 0007's own
        correction is that **"default" was the wrong word**, and the
        recommendation lives on the line below
  - [ ] **On the machine.**
        the setup screen that asks it on somebody's behalf, and a real
        measurement — *comfortable* is a judgement in a table until a model
        has run on a machine without a GPU

- [ ] ★ **The catalogue says whether a model can drive the verbs**, not only
      whether it will run — measured by us, never claimed by the publisher
      (ADR 0007, as corrected). And a machine is only offered agent work it can
      actually do: where nothing clears the bar, the honest answers are the ones
      ADR 0008 already provides, offered as a choice and never substituted
  - [x] **The code.**
        `alo-driving`, a new crate — the fixed set of ten requests, one per
        verb alo OS ships, each scored through `alo_protocol::FromAnAgent`
        and `alo_capability::Verbs::call`, which is the daemon's own door and
        the same validation a real turn does rather than a second reader
        written for a test. A run that skipped an exercise is refused, and the
        bar is nine attempts in ten. And `alo-models`, where the grade lives
        and is read: `Driving` as a stated property every entry must answer —
        `NotMeasured` is an answer and is `Region::Unknown` one file over —
        `Catalogue::agent_for_cpu`, and `NoAgentHere`, whose only road to a
        sentence hands back **three** lines so a machine cannot show somebody
        the refusal without every answer they still have. Since item 25a the
        middle one is weights they already have — the answer that needs no
        other machine and no account, added as a line of its own because
        ADR 0008's question is *where* and this one is *which model*, and
        ordered outward from the machine rather than by which is better.
        Since item 23a the method can also be **run**:
        `alo-driving`'s `against_a_model_on_this_machine` puts the fixed set
        to a real runtime through `alo-asking`'s local door, warms the model
        first so the exercise that loads the weights is not graded for the
        disk, and stops rather than scoring when a runtime fails — a model
        blamed for a machine is the one way a grade is worse than no grade.
        **Every entry a machine with 8 GB can hold now has a measured grade**,
        on two machines: five small ones on the development PC (items 23a and
        23c, `rarely` five times) and, since 2026-09-13, every 7B-class entry
        the Mac lane's Apple M3 can load — Qwen 2.5 7B, Mistral 7B, Llama 3.1
        8B, plus Qwen3 4B and 8B added for their tool-call training — each
        graded both asked freely and held to the protocol's envelope
        (ADR 0032), with machine, runtime, digest and counts beside it. The
        four entries over 8 GB say *too large for the measuring machine* rather
        than nothing. **None clears the bar.** The closest is Qwen 2.5 7B at
        four bits in the envelope, 35 of 40 against a bar of 36; five bits did
        worse. So the catalogue gives no local model the agent, and says so in
        one sentence a person reads. `the-models-measured-plan.md`
  - [ ] **On the machine.**
        **Seven of the twelve entries have still never been run against**,
        because a measurement needs those weights on a disk and every one of
        the seven wants ten gigabytes of memory or more against the six the
        measuring box has; they say `not-measured`, and a grade is a data
        change rather than a release. The five that have been measured were
        measured on a development box, which is the right machine for the
        question they answer and the wrong one for the rest of the entry —
        `min_ram_gb` and `on_cpu` are what a model costs on the machine it
        runs on, and the certified one is where those are found. Plus the
        setup screen that shows the refusal and its three alternatives
        without choosing between them

- [ ] ★ **Or use an API instead** (ADR 0008) — an answer may come from this
      machine, from a machine on your network, or from a provider you named, and
      the choice is the person's. **An organisation bounds that choice and never
      makes it** (ADR 0016): two settings, two owners, two files, and a choice
      outside the bound refused in words rather than quietly replaced
  - [x] **The code.**
        `alo-models`' `InferenceSource` — this machine, a paired machine, a
        hosted provider with its region — and `SourcePolicy`, which can hold
        an answer in the building, on the machine, or inside a named region,
        and refuses in the policy's own words rather than silently routing
        elsewhere. **And `alo-asking`, which actually puts the question**: a
        provider is asked over https, the egress is on the indicator before
        the socket opens, the rule in force at that moment decides, and the
        answer comes back carrying where it came from. Since item 18a **all
        three of the ADR's places that this repository can reach are
        reachable**: `to_this_machine` puts the same question to the model
        alo OS ships, with no indicator, no departure and no rule to ask,
        because nothing on that path goes anywhere. Since item 18b a third
        door, `to_a_service_on_this_machine`, reaches an OpenAI-compatible
        service somebody runs here themselves — vLLM, llama.cpp's server,
        LM Studio — which is this machine and not a provider, and which
        **cannot be pointed anywhere else**: the door with no indicator on it
        takes a value that exists only for an address `alo-models` calls this
        machine. Three doors that divide on law 1 rather than on what speaks
        at the far end, and each refuses a permission another one is behind.
        Since item 19a **a turn is what reaches those doors**: `alo-turn`
        takes the place a person chose and the thing that answers there,
        routes to whichever of the three it is, holds the machine's one
        indicator while it happens, and writes what left — or what a rule
        stopped from leaving — before the answer reaches anybody. Since item
        22 **a provider whose account has run out says that and not
        something else**: `alo-answering`'s `RanOut` is the one failure here
        that is not a fault, and `alo-asking` reads the name inside a `403`
        or a `429` against a closed list to tell it apart from a refused key
        and from being asked to slow down — while opening no door a failure
        for any other reason would not, because *never a silent fallback*
        runs hardest in the direction where somebody's money is at the other
        end. 86 tests in `alo-asking`, most of them against a stub on a real
        socket or a stub of the runtime trait, and 57 in `alo-answering`
        behind them
  - [ ] **On the machine.**
        a provider somebody pays for, answering a real question with a real
        key, and a real model runtime answering one on this machine — neither
        has been run against the real thing. A question to **a machine on
        your network** is the third place and has no path in this repository
        at all: both doors refuse a permission naming one, in words that say
        so and offer neither of the other two instead

- [ ] **Agents point at the local model by default**, configured rather than coded
      — and, since the default is only a sovereignty guarantee if it does not
      quietly un-point itself, **★ never a silent fallback** (ADR 0008) is
      carried on this line too, having none of its own
  - [x] **The code.**
        `alo-models` — where an answer may come from, and the policy that
        keeps it in the building, on the machine, or in a region, both now
        said in the language the person reads rather than in English — and
        `alo-answering`, which is what happens when the place a person chose
        cannot answer: the failure named with the place it happened, the
        line saying nothing was sent and nothing will be, and asking
        somewhere else as one sentence a person approves for exactly one
        question rather than a setting anybody can leave on. Since item 18a
        **★ never a silent fallback runs both ways in code and not only in
        the ADR**: the local door is where *a local model that fails becomes
        an API call* would have been written as a convenience, and what it
        does instead is hand back the same failure, whose only way onward is
        an offer somebody answered. Since item 19a the same is true one
        level up, where a fallback would actually have been written: a turn
        that meets a failure **hands it back and stops**, and the only road
        from one to a second attempt is an offer a person took, which comes
        in at the same door and is shown and recorded like any other
        question. A test asks it as the thing it is — the place that failed
        was asked once, the place that was offered was asked nothing at all.
        Since item 21h **there is a place the pointing is configured from**:
        `alo-choosing` holds what a person chose — which model, and which of
        this machine's two lists it came from — in a file of their own under
        their home directory, and `Chosen::asking` is the one place that
        choice meets the rule an organisation set. *Configured rather than
        coded* is true of the setting now: there is no default and no
        `Default`, a machine nobody has configured has chosen nothing and
        says so, and a choice the organisation's bound forbids is refused in
        the rule's own words rather than swapped for a permitted one. Since
        item 21k **a choice resolves into something that can answer**: the two
        facts nothing on a machine stated are stated. `alo-models` finds the
        runtime — **found, never configured** (ADR 0019), at an address the
        adapter alone knows, with no key in any contract and no override for
        an operator to point elsewhere — and `alo-choosing` holds the weights
        somebody brought on the person's own list, so a choice from either of
        this machine's two lists resolves into the entry it names. Settings
        that could say *my questions are answered by weights that are not on
        my list* are refused where they are made. 71 tests, seven of them
        against a real file on a real disk. Since item 21n **the daemon
        walks it**: `alo-agentd` reads the person's own settings out of its
        own environment — it runs as them, one per login, which ADR 0019
        records as a condition rather than an assumption — finds the runtime
        once at the first question of each turn, and puts the question to
        what they chose. A turn that asks nothing opens no file and probes
        nothing, a model picked in Settings answers the next turn, and the
        three ways it can go wrong are three sentences rather than one: pick
        something, the runtime is not reachable, or your settings file says
        this and here is its path
  - [ ] **On the machine.**
        something that points, which is `alo-agentd`. *Something that asks*
        is no longer owed here at all: `alo-asking` puts a question to a
        hosted provider **and** to the model on this machine, and hands back
        a failure whose only door onward is an offer a person answered — so
        the fallback is carried by the code that would have had to contain
        it, in both directions. What is left of the machine half is the
        daemon that points at the local model, and a real runtime answering
        a real question, which needs Ollama installed. Since item 21d the
        daemon exists and holds a turn, and a question put to it is refused
        in words — *nothing on this machine has been chosen to answer
        questions* — because nothing yet reads what the person chose. Since
        item 21e a machine describes itself — two logins, two lengths of time
        and where the record goes — and which model or provider answers is not
        yet among the things it says. Since item 21f the process exists and runs
        all of that, so what is left is only the setting: `alo-asking`,
        `alo-models` and `alo-answering` are loaded into the machine's
        vocabulary and unused. Since item 21h **the setting exists and the
        daemon does not read it yet**: a person's choice has a file, a shape
        and eight refusals. Since item 21k **the road from that choice to
        something that answers is built and the daemon has not walked it
        yet**: a runtime is found by its adapter, weights somebody brought
        are on the person's own list, and both of the facts that were missing
        are stated. Since item 21n **the daemon reads the setting and puts
        the question**, so *nothing on this machine has been chosen to answer
        questions* is now what an unconfigured machine says rather than what
        every machine says. What is left here is what this loop cannot do: a
        real runtime with real weights, on a certified machine, answering a
        real question put through the socket — no test in this repository has
        ever had Ollama at the other end

- [ ] **Add your own provider in Settings** — name, address, key to the keyring;
      the region stated rather than guessed; https required off this machine
  - Provider configuration reconciliation (2026-09-08): format 2 settings now
    persist the person's provider list and selected model; format 1 compatibility
    and no local fallback are tested. Contributor-reported six choosing/two daemon
    tests and workspace/BPF gates: `docs/autonomy/updates/three-model-choices-in-the-backend.md`.
    Credential store and native controls remain delivery phase 5 work; providers
    requiring a key refuse, Alo has no endpoint, paired machines stay unreachable.
    Raw parse-error Debug may retain pasted credentials despite safe UI messages;
    follow-up remains open with Claude. ADR 0021 remains proposed; no release tick.
  - [x] **The code.**
        `alo-models` — the provider, the key held as a keyring handle and
        never in the record, testing it before it is saved, and every
        refusal about any of the three readable in the reader's own language.
        Since item 18b **"https required off this machine" is true rather
        than approximately true**: `address.rs` reads the host out of the
        address and matches it whole, so `localhost.attacker.example` and
        `127.0.0.1@attacker.example` are somewhere else — they were this
        machine to a prefix check, which meant an unencrypted connection
        carrying a key, and an answer that claimed never to have left
  - [ ] **On the machine.**
        the Settings panel to type it into

- [ ] **AI can be declined entirely** — setup's fourth choice, and a system that
      is complete without it (ADR 0009)
  - **Corrected 2026-10-06 — a correction to this work, not a deferral.** The
    four at first start are settled in order and wording: *on this computer*, *a
    machine on your network*, *my provider*, *no AI* — equal in size, typography
    and weight, with alo's own service **inside** *my provider* and not a choice
    of its own (ADR 0014 §4), and **nothing pre-selected on arrival**, Continue
    visible and disabled saying *Choose one option to continue* (ADR 0025).
    `docs/features.md`'s 2026-09-08 clarification named a different three — with
    alo's service as one of them, and the paired machine explicitly *not* a
    fourth primary source category — and is superseded there in place.
    `crates/alo-setting-up`'s `THE_FOUR` already held the settled shape, and
    `SettingUp::selected` already distinguishes unset from the explicit *no AI*,
    so **the correction lands on the documents and the surface, not on that
    crate**. The corrected design is section `383:26066`, inventoried in
    `docs/design/figma-snapshot/ROOTS.md` and specified in
    `docs/design/the-first-start.md`; the committed snapshot is **behind the
    file** for every screen in this flow and its re-export is owed.
  - [x] **The code.**
        `alo-capability`'s `Agent` — the fourth answer as a value, and the
        half of ADR 0009 that would have been quietly got wrong. It is not a
        flag beside the grants; it is what holds them, so a machine where
        the person declined has no list at all rather than an empty one,
        nothing can be granted on it because there is no list to grant onto,
        and turning the agent off ends every grant on the machine — the
        folder picked in March and the document an invocation handed over
        five minutes ago alike — with the immediacy a single revoke has
        always had. Turning it on again brings back an agent and not the
        folders, which is the difference between *grants end* and *grants
        are suspended*, and the choice is written down so changing your mind
        is a setting rather than a reinstall. The record and the egress
        indicator are untouched, because neither is an AI feature: a machine
        with no agent still writes down its own errands, and `alo-record`'s
        `Only::ByAnAgent` is how somebody asks whether anything in their
        record has an agent's name on it at all
  - [ ] **On the machine.**
        everything about it that is a screen — setup's fourth choice as a
        question with the same weight as the other three, the hotkey doing
        nothing, the overlay not existing, and Grants, Models and providers
        being absent from Settings rather than greyed out. All of that is
        the compositor's and the settings panel's, and neither exists

### Phase 6 — Asking alo to do something

*Agent interaction and applications, in `docs/autonomy/DELIVERY.md`.*

Press one key, ask for something, see exactly what it proposes, approve it, and afterwards ask what it did. Also the light that shows when anything leaves the machine.

**State:** code written, screens owed. **6 promises close this phase**, 4 with their code written and 2 not yet recorded either way.

**Finished when:** One key opens the overlay anywhere, a change is proposed and approved, it happens, and the record afterwards says what happened.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`applications-and-what-they-expect-plan.md`](docs/autonomy/applications-and-what-they-expect-plan.md) | the Mac | what a real application expects of a desktop |
| [`applications-people-already-use.md`](docs/autonomy/applications-people-already-use.md) | the development PC | a terminal, a browser, and the portals they need |
| [`demo-two-alo-inside-applications-plan.md`](docs/autonomy/demo-two-alo-inside-applications-plan.md) | this PC (`alo-os-shell` checkout) | Demo 2: alo working inside a granted application, and publishing from the shipped code editor — approved by the owner on 2026-11-10 |
| [`kernel-enforcement-plan.md`](docs/autonomy/kernel-enforcement-plan.md) | the development PC | what the kernel refuses, so a grant means something |
| [`software-and-the-web-plan.md`](docs/autonomy/software-and-the-web-plan.md) | the third PC | installing software, and opening the web |
| [`the-executable-plan.md`](docs/autonomy/the-executable-plan.md) | every machine, per task | the agent overlay, approvals, and the record |


- [ ] ★ **Where the answer came from is said where the answer appears** — "on
      this machine", "on the studio workstation", "by a provider you added" —
      beside the answer, not buried in a setting
  - [x] **The code.**
        `alo-models` — every source can say itself (`shown`, `said`) in the
        language the reader reads, so provenance is a translated sentence
        rather than English a shell would have to reword — and `alo-asking`'s
        `Answer`, which **cannot be made without one**: the only constructor
        takes the source, so a shell holding an answer is holding the
        sentence about where it came from
  - [ ] **On the machine.**
        the surface that shows it beside an answer, which is the overlay,
        and therefore the compositor. **This was the one on this list most
        easily lost** — a sentence that must appear every time, with nothing
        forcing it to. The type now forces it as far as a type can: showing
        an answer without its provenance is a thing somebody has to decide to
        do rather than a thing they can forget

- [ ] **Egress indicator**, and no telemetry
  - Kernel coverage audit reconciled 2026-09-08: publication checks now fail
    closed through the shared kernel verify/publish path. Reproduced loopback
    proxy, unconnected datagram and established-socket gaps remain, not fixes.
    The production-reachable proxy gap still needs a decision; no enforcement or
    machine checkbox moves. See `docs/autonomy/updates/publication-hardening-and-egress-coverage.md`.
  - [x] **The code.**
        `alo-egress` — what counts as leaving, and the line said about it
        while it happens, now in the language the person reads rather than
        in English; the policy still decides before a socket opens and
        without needing a vocabulary to do it. Since item 16 the second half
        of this line has code too: egress with **no agent behind it** is a
        closed list of three reasons alo OS reaches the network — signing
        somebody in, fetching a model, checking for an update — with no
        member for measuring anything and no way to add one that is not an
        edit to a public enum. They go on the **same** indicator as an
        agent's egress, so *nothing has left this machine* stays one thing
        to look at, and the promise beside the list is a sentence a person
        reads in their own language rather than one this repository
        publishes. Since item 16a law 1's *and afterwards in a record*
        covers that second half as well: `alo-record` writes an errand down
        as `Happened::LeftOnItsOwn`, made only from the `Underway` the
        indicator showed, and it is the one entry in the record with **no
        agent field** — because nobody granted this machine permission to
        sign somebody in, and a name in that column would be an authority
        the record invented. *What left this machine* and *what did it do on
        its own* are two queries over one list, and
        `docs/contracts/record-file.md` now says what a new kind of entry
        means for a reader that predates it
  - [ ] **On the machine.**
        the indicator itself, which is a compositor surface; the daemon code
        that actually signs somebody in, fetches a model or checks for an
        update, none of which exists yet; and the enforcement at the network
        boundary, without which all of this describes only the code that
        asked. **Partial enforcement published and reconciled 2026-09-07:**
        Claude's `socket_connect` hook checks non-loopback IPv4/IPv6 address/port
        entries per turn, including next-connect withdrawal. Seven loaded-kernel
        cases and Linux workspace/BPF gates are contributor-reported evidence,
        not rerun by this desktop worker. Production wiring, UDP sendto,
        established/inherited sockets, loopback proxies and physical acceptance
        remain open; the enforcement requirement and machine box stay unchecked.
        Report: `docs/autonomy/updates/network-egress-enforcement.md`.
        **Security follow-ups reconciled 2026-09-08:** reports
        `docs/autonomy/updates/network-boundary-decisions-proposed.md` and
        `docs/autonomy/updates/one-kernel-two-checkouts.md` correct the relay door
        to Answers::Service (the provider door refuses ThisMachine), and serialize
        kernel tests across checkouts with a bounded abstract-socket lock. Five
        process tests, four unit tests and full gates are contributor-reported,
        not rerun here. ADR 0021 is still proposed; its revised C1 recommendation
        is not approval or implementation. Loopback-proxy, inherited-descriptor/
        socket and use-time gaps remain; no enforcement or machine box closes.
        **Production-path audit reconciled 2026-09-07:**
        `docs/autonomy/updates/end-to-end-network-enforcement.md` traces and tests
        that file verbs enter Bounding but provider requests do not. Destination
        enforcement therefore does not cover ordinary provider calls. Claude's
        boundary/destination-lifetime decision was subsequently approved in
        `docs/autonomy/updates/network-request-boundary-approval.md`, reconciled
        2026-09-07. Claude owns the scoped ADR and implementation, with explicit
        DNS and request-limited connections. Approval is not runtime evidence;
        reported Linux workspace/BPF gates are not rerun here. Enforcement stays
        unfinished, including retries, redirects, UDP, inherited sockets and proxies.

- [ ] **`alo-agentd`**: grants, file verbs, application verbs, context on invocation
  - [x] **The code.**
        `alo-capability` (the verbs, the grants, the approvals, every
        refusal of theirs said in the language the person reads, and — since
        9g — the sentence a person approves, carried as what names it and
        the values that fill it rather than as words in whichever language
        the verb was declared in), `alo-files` (the six file verbs, declared
        from the words a translator is handed) and `alo-applications` (all
        four application verbs — open, focus, ask-to-close and arrange — the
        list of what is installed they are checked against, and the rule
        that an ungranted application refuses identically whether or not it
        is here). Since 11a an argument that offers a choice offers a name a
        model sends beside a word a person reads, so an option cannot reach
        an approval sentence as untranslated English, and a sentence holding
        a word nobody has translated says the line is not translated. Since
        item 12 `alo-context` is what an agent is given when it is invoked:
        the window in front, the selection and the open document, with only
        the document making a grant — over that file, for that turn,
        revocable and visible in the same list as a folder somebody picked —
        so being told what is on a screen is finally distinct from being
        allowed to touch it. Since item 19 there is `alo-turn`, which is the
        four of them joined into one order that cannot be taken out of
        sequence: an invocation makes the turn, a name and typed values are
        made into a call **here** rather than accepted from a caller, a read
        answers inside the turn and a change waits for one approval, the
        grants are asked again at the moment it runs, and the machine offers
        exactly the verbs it can carry out. Since item 21a there is
        `alo-protocol`, which is what somebody else's code is allowed to say
        to all of that: six requests and no seventh, none of them able to
        carry a command, and two doors rather than one — so the side that
        proposes a change cannot be the side that approves it. What is not on
        the wire is as much of it as what is: no moment, no context, no turn
        and no place a question goes, because each of those would be a caller
        helping itself to something the machine is supposed to know. Since
        item 21b the same crate is what the daemon may say **back**: what a
        read found and what a change did, a change waiting with the sentence
        it waits on rather than only its number, a model's answer with where
        it came from beside it and no shape that carries one without the
        other, and every refusal in the workspace as the sentence whoever
        made it worded — each carrying whether anybody translated it, which
        is the one thing text alone would have lost at the last boundary
        before a person reads it. The answers divide by side as the requests
        do, so a daemon cannot put the person's own list onto an agent's
        connection. Since item 21c there is `alo-agentd`, which is the door
        those two lists arrive at: a Unix socket at a path this project's
        contract fixes, in a directory only the person and the agent's group
        can enter, and a side chosen from what the kernel says about the
        caller rather than from anything a caller says about itself. A
        machine on which the person and the agent are one login gets no
        socket at all, because on that machine both doors would be one —
        which is what turns 21a's division from a promise the code makes
        into one the operating system makes. It is the first crate here that
        is Linux rather than portable. Since item 21d it also holds the turn:
        one machine, two connections and one turn, answered as readiness in a
        single thread with no lock anywhere near the capability model — a turn
        is an agent's connection and ends with it, an approval arrives on the
        person's while it is open, and a second agent is refused in words
        rather than let into a grant another invocation made. A message that
        is not a request is answered and the caller stays; a line this machine
        will not read is answered and then closed; and a machine that could
        not write down what it did stops serving rather than going on without
        evidence. Since item 21e it reads what the machine is rather than
        being handed it: one file, whose shape and path are a contract because
        whoever installs or manages a machine writes it, holding the two
        logins, the agent's name as its grants know it, the two lengths of
        time and where the record goes and for how long. Nothing in it has a
        default, so a key left out is a machine that does not start rather
        than one running under a number nobody chose; a length of time longer
        than a day is refused rather than shortened, because an approval is
        never a session; and the file is checked before it is parsed — not a
        link, owned by root or by the person, writable by nobody else, and all
        of it asked of the open file rather than of the name, because the file
        that names which login is the agent is the file somebody would rewrite
        to become one. Since item 20 it is also the thing that removes what
        the machine no longer keeps: a machine an organisation set a retention
        rule on wakes once an hour to shorten its record, and a machine that
        keeps everything — which is what one ships with — sleeps in a single
        call until somebody says something, exactly as it did before there was
        a timer. It happens between turns and never inside one, which is not a
        rule anybody has to remember: while a turn is under way it holds the
        machine, so there is nothing there to ask. And since item 21f it is a
        **process** rather than a library nothing runs: a `main` that refuses to
        be root at all, loads the one vocabulary the whole machine says
        everything out of and its own three strings on top, opens the record
        before it opens the socket, and arranges for `SIGTERM` to stop it the
        way anything else does — one byte on a descriptor, from a handler that
        allocates nothing. It has been started, talked to and stopped as a real
        process with two real logins, which is what nothing above this sentence
        could previously claim. Since item 21j the agent's door is somewhere the
        agent could reach: running it as two real logins found that a `0750`
        directory inside `logind`'s `0700` session directory is a locked room
        inside a locked building, so ADR 0017 moved the socket to
        `/run/alo/<uid>/agentd.sock` — a root the image makes and the daemon
        refuses to invent, a per-person directory made for one session and taken
        away with the socket when it ends, and every check `place.rs` already
        made carried over unchanged. Since item 30 the daemon has been started
        by a real `systemd` from the image's own unit, which is what found that
        the per-person directory could not be the daemon's after all: `/run/alo`
        is root's, so the thing that starts the service makes the door and the
        service checks it. It runs there — the agent's login refused a folder
        nobody granted, in the grants' own words; the person's door answered;
        anybody else turned away; the refusal in the record; `SIGTERM` and the
        summary line — on a development box under systemd, which is not a boot.
        And since item 6b the file verbs no longer open anything **by name** on
        Linux: a path resolved and checked against the grants is opened in one
        call that refuses a symbolic link at every component of it, so a folder
        on the way cannot be exchanged for a link between the check and the
        open, and a move is one call that refuses or moves rather than a
        question followed by an act. Neither falls back — a kernel or a
        filesystem that cannot promise it refuses the work in its own words. The
        walk this was first written as had to be thrown away, and what threw it
        away was the boundary above: opening `/` and each folder under it is
        opening things the call never named, and a bounded turn was refused its
        own granted file. Since item 6c a move is held to the same promise: a
        rename cannot resolve its whole path in one call, so it **holds** its
        two folders instead — reached by a path with no link in it and then kept
        as handles — and neither the folder a file leaves nor the one it arrives
        in can be exchanged underneath the call. That was allowed to be built
        because it was measured rather than assumed: an `O_PATH` handle is
        invisible to the boundary *and confers no reading*, checked against a
        running kernel with the programme loaded, so nothing a turn may reach
        got wider and no ADR had to move. A granted move now runs inside a real
        boundary in `alo-agentd`'s own test, which is the guard that caught 6b's
        first design. Measuring also found missing rename enforcement (6d), now
        closed by the second BPF hook checking the source and destination parent.
        Claude's `docs/autonomy/updates/kernel-enforcement-for-file-renames.md`
        reports six kernel tests and the approved-move regression passing; those
        checks are retained as contributor evidence, not rerun by this iteration.
  - [ ] **On the machine.**
        the door being reached — the path moved in code and no connection from a
        second login has been made since, and it cannot be until an image exists
        with `/run/alo` in its `tmpfiles.d` (queue 28, ADR 0017,
        `docs/quirks.md`); which model or provider answers a
        question, which needs somewhere for a person's own choice to live
        (queue 21h); the acting half of the application
        verbs, which is Wayland and D-Bus and is the whole of what makes any
        of these move a window; and the half of the context that **reads** a
        screen, which is Wayland and AT-SPI and is where *with no invocation,
        no context calls at all* becomes something anybody can test

- [ ] Every execution recorded with its origin, approval and grant
  - [x] **The code.**
        `alo-record` — the record, including refusals, which are written
        down in the same words the person was shown rather than in a second
        rendering of their own; since 9g that covers what *ran* as well as
        what did not, so the sentence in the record is the sentence somebody
        approved — and `alo-keeping`, which puts it on a disk so it outlives
        the session: one line per thing that happened, synced as it happens,
        a retention rule that cannot be set to keep nothing, and a shortened
        record that says so permanently in the first line so an absence is
        never read as an innocence. Since 16a it also holds the one thing on
        the machine that no execution, approval or grant is behind — what
        alo OS did on its own — and holds it without naming anybody for it.
        Since item 19 *recorded* is structural rather than remembered:
        `alo-turn` cannot be made without somewhere to keep its record, every
        door writes its entry before it answers anybody, and a turn that could
        not write one stops doing anything at all. Since item 20 the timer is
        there too: `alo-agentd` shortens the record between turns, once an
        hour, and only on a machine somebody set a retention rule on — the
        first one at start-up, because a machine switched off for six months
        comes back with six months of a rule to catch up on. A shortening the
        machine refuses is counted and survived rather than stopping the
        service, because nothing is removed in one: that is a machine keeping
        **more** than its rule, which is the opposite failure from one that
        cannot write
  - [ ] **On the machine.**
        a certified machine showing a record surviving a restart and a
        shortening. The path, the retention and the timer are all code now, and
        since item 21f a real process really opens the record at the path its
        description named and writes the first line into it — what is left is
        that nothing has yet been started by systemd, and no shortening has
        fired on a machine nobody was watching

- [ ] **The agent overlay**: one key, from anywhere

- [ ] The workspace client runs as an application on the shell

### Phase 7 — Packing it into something that boots

*Desktop image, in `docs/autonomy/DELIVERY.md`.*

All of the above built into a single disk image that starts up on its own.

**State:** builds and boots in a VM. **2 promises close this phase**, 1 with their code written and 1 not yet recorded either way.

**Finished when:** The image boots, the background service is running, and a real local model request goes through approval, execution and its record.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`the-broker-and-the-disk-plan.md`](docs/autonomy/the-broker-and-the-disk-plan.md) | the third PC | the broker, and what is written to disk |
| [`the-installer-plan.md`](docs/autonomy/the-installer-plan.md) | the third PC | the image, and installing it |
| [`the-machine-keeps-itself-plan.md`](docs/autonomy/the-machine-keeps-itself-plan.md) | the third PC | updates, recovery, and a machine that keeps itself |


- [ ] ★ **The GPU works on first boot, where there is one** — drivers and runtime
      pinned together, no driver installation, no CUDA archaeology.
      **Acceleration, not an entry price** (`docs/features.md`): alo OS runs on
      the machine somebody already owns, and this line is what happens when that
      machine turns out to have a card in it. **It does not gate v0.01.** The
      exit gate below never mentions a GPU and must pass on a machine with none —
      if it ever cannot, the promise this release is built on has been broken and
      the fault is here rather than in the gate

- [ ] **Image**: a **bootable container** (`bootc`) on a rented Fedora-derived
      base (ADR 0011), booting on the certified machine, firmware to sign-in.
      The base is rented deliberately: everything that makes alo OS *alo* is in
      layers we already own, and building our own base would buy no capability
      that is not already free
  - [x] **The code.** `image/` — a `bootc` image on the Fedora-derived base,
        pinned by digest and unpatched. It compiles `alo-agentd` and
        `alo-boundaryd` in a builder stage and installs them; it ships the two
        `systemd` units in the order ADR 0018 requires, ADR 0017's `/run/alo`
        entry and the folder the record goes in, the two logins the machine has,
        and a machine description. `crates/alo-image` is the gate on it —
        fourteen promises from ADRs 0001, 0004, 0015, 0017 and 0018 read back out
        of those files, each with a twin that breaks one line and is caught,
        because a build cannot see a description naming a login the image never
        creates. **This line was the one holding the other seventeen**, and
        building it measured two things nobody had: the base's kernel really does
        start the BPF LSM (`docs/hardware.md`), and the login number every
        example in this repository used belongs to `systemd-resolve` there
        (`docs/quirks.md`). Booting it measured a third, which is item 30: the
        agent service could not make either of the two places it needs — a
        control group for a turn, and the person's own door — because it holds
        no authority at all and nothing had been asked to make them for it. Its
        unit now says `Delegate=` and `RuntimeDirectory=`, three more promises
        are read back out of these files, and the daemon has been run from them
        under a real `systemd`
  - [ ] **On the machine.** That it boots, and that the daemon is running when it
        comes up — a virtual machine answers most of it and the certified machine
        answers the rest. **An image that builds is not an image that boots**, so
        a green build never ticks this, and the build that produced this image
        did not. Two of `docs/hardware.md`'s five kernel checks are still
        unanswered for the same reason: they are questions about a kernel that is
        running

**The GPU line is in this band but is not a requirement of it.** No graphics
card is needed anywhere in v0.01 — the whole product rests on running on the
machine somebody already owns, and the exit gate below neither mentions a GPU
nor may depend on one. That line is here only because *acceleration where a card
exists* still has to be verified on hardware.

### Phase 8 — Proving it on a real laptop

*Release coverage and physical acceptance, in `docs/autonomy/DELIVERY.md`.*

Everything above is built and tested on development machines. This is where it is run on an ordinary laptop somebody owns. It is the only phase allowed to tick the *on the machine* half of any promise, which is why that column is zero everywhere — not because nothing runs.

**State:** not started — needs a machine. No promise of its own sits here.

**Finished when:** Every v0.01 promise has named evidence, and the physical checks in `docs/hardware.md` are recorded.

**The plans that close it.** A lane works from a plan, never from
this page; these are the documents the work happens in, and each one
carries its own tasks, their state and what each depends on.

| Plan | Lane | What it covers |
|---|---|---|
| [`the-machine-measured-plan.md`](docs/autonomy/the-machine-measured-plan.md) | the development PC | the certified machine, measured |



**Exit gate.** On the certified machine, from a cold boot: sign in, press the
key, ask an agent to do something to a file in a granted folder, approve the
sentence, see it happen, and afterwards ask what it did and get an answer from
the record — with the egress indicator having stayed dark throughout.

---

### Plans that serve a later release

These carry tasks and lanes like the others, and none of them closes a
v0.01 phase. They are listed so that every plan in the repository appears
exactly once on this page — a plan with nobody looking for it is how work
goes missing.

| Plan | Lane | What it covers |
|---|---|---|
| [`access-and-language-plan.md`](docs/autonomy/access-and-language-plan.md) | the Mac | accessibility and language — v0.5 |
| [`capture-and-the-room-plan.md`](docs/autonomy/capture-and-the-room-plan.md) | the Mac | screen capture and the meeting room — v0.5 |
| [`devices-and-media-plan.md`](docs/autonomy/devices-and-media-plan.md) | the Mac | sound, cameras and devices — v0.5 |
| [`documents-and-paper-plan.md`](docs/autonomy/documents-and-paper-plan.md) | the development PC | documents, printing and paper — v0.5 |
| [`the-local-network-plan.md`](docs/autonomy/the-local-network-plan.md) | the development PC | machines finding each other — v0.5 |
| [`the-alo-ui-kit-plan.md`](docs/autonomy/the-alo-ui-kit-plan.md) | this PC (`alo-os-shell` checkout), its coordinator lane | the alo UI kit alo's own applications are drawn with, alo Mails first — decided by the owner on 2026-11-11 |

## v0.5 — a person can work on it all day

Everything that turns a demonstration into a machine somebody uses on a Tuesday.

**This gate is 96 boxes: 32 promises, and every one of them carries the two
boxes the section above describes.** It read *8 of 49* on 2026-09-26 before it was
reconciled promise by promise, and it reads **27 of 96** after — 32 promises where
four had been split, and two promises `docs/features.md` makes that had no box here
at all: *Night light and display colour* and *The dock's size, and per display*. The
first of those had finished code and nothing to tick it in.

**And it is a check now rather than a reading.** `docs/autonomy/evidence-a-person-can-work-on-it-all-day.md`
is the other half of the definition for this release — 92 entries for 92 promises —
and `crates/alo-reconciling/src/the_gate.rs` holds this document to it, to the
plans, and to itself. Five of its checks are armed in the gate, each named after
the thing that specified it; the two that cannot be are named in *The gate, read*
at the bottom of this file, with the numbers that say why.

**A gate that grows while the work is counted was under-describing the work.** It is
not getting further away. Most of the growth is the same promises with the
code-and-machine distinction finally drawn, which is the distinction this gate exists
for — and a single box had been letting *it compiles* be read as *it works* on
twenty-seven of them. The reconciliation log below records, group by group, what
ticked, what did not, and what nobody had counted.

Two were reached early because v0.01 work ran through
them or beside it — *Making it yours* (`alo-appearance`) and *Run a model we
never catalogued* (`alo-models`). Three were built between 2026-09-13 and
2026-09-14 under ADR 0028, while v0.01 waited on a machine: *The plain way to do
what the agent does*, *"Where is that file?"*, and *"Why is it slow?" and "what
is filling my disk?"* — by `docs/autonomy/the-machine-measured-plan.md`,
with a report per task in `docs/autonomy/updates/`. *Zero inference egress over a
working day* was built beside them by
`docs/autonomy/the-local-network-plan.md`. *Machines find each other* is
most of the way and says below exactly what is not, and *The grant enforced by
the kernel* is proved and not yet in front of a turn. **No on-the-machine box in
this section is ticked**, and none can be until the certified machine exists.

**Two of those lines are no longer here**, and this paragraph said they were
until 2026-09-26. *Language* (`alo-strings`) and *One GPU box serves the office*
moved to v1 with the cut (#162), and the paragraph naming them was not part of
what moved. The reconciliation log below records what that cut left behind, which
was worse than a stale sentence.

Unlike v0.01, this list is **not** ordered by what was built. It is a plan, and
it is grouped by subject so it can be read; when work begins here it will be
sorted the same way v0.01 now is.

- [ ] Lock screen, suspend and resume
  - [x] **The code.**
        `alo-locking` — what a locked session is, what the lock screen may
        show and what survives it; `alo-sleeping` — suspend, resume, the lid,
        and what may keep a machine awake, asking the base for real
        (`TheMachinesLogind::sleep` calls logind's `Suspend` over the system
        bus, and an agent cannot take a hold); `alo-leaving` — log out,
        switch user, and reopen what was open. One walk carries a person from
        locking to resuming at another desk and holds the sequence they meet
        to a table read out of its own report, and a second does the morning
        the desk changed. Tasks 1, 2, 5, 7, 8, 11, 12, 13 and 14 of
        `docs/autonomy/the-session-and-the-displays-plan.md`, finished
        14 of 14, with a report each in `docs/autonomy/updates/`
  - [ ] **On the machine.**
        **no lid has ever closed.** Every suspend, resume and lid event in
        this repository is a stand-in recording what alo OS would ask of the
        base; the plan says so itself, and a lid that has never closed on
        certified hardware is code and nothing more. Owed to the certified
        machine
- [ ] Multi-monitor, scaling, hotplug
  - [x] **The code.**
        `alo-displays` — which screens these are over the whole set so two
        identical monitors are told apart, where each goes, how large each
        draws with what the machine can actually draw applied last, and an
        arrangement remembered per **set** of screens so docking at the
        office restores the office's layout. Hotplug both ways
        (`plugged_in`, `unplugged`) with what was open on a screen that went
        following it and coming back; a resume asks the whole question again
        from what is reported, because a machine that was asleep saw no cable
        move; and an arrangement that no longer fits is set aside rather than
        forced on. Tasks 3, 10, 11, 12, 13 and 14 of the same plan
  - [ ] **On the machine.**
        no screen has been plugged into anything. The arrangement is decided
        here and applied by the compositor, which is `alo-shell`'s and is
        owed to the certified machine and a second screen
- [ ] Night light and display colour
      *This line was missing entirely until the reconciliation of 2026-09-26
      went looking — a `[v0.5]` promise in `docs/features.md` with nowhere to
      be, and the first one found whose code was already finished. The gate
      could not have been ticked for it because it had no box*
  - [x] **The code.**
        `alo-displays` — a `NightLight` is *when* and *how warm*, kept apart
        because a person changes them for different reasons; a schedule or
        the sun, worked out on the machine from a latitude and longitude
        rather than asked of anybody; and the two answers a polar circle
        forces — the sun does not set today, the sun does not rise today —
        said rather than papered over. Task 4 of the same plan;
        `docs/autonomy/updates/night-light-and-display-colour.md`
  - [ ] **On the machine.**
        a screen whose colour actually changes, which is the compositor's and
        is owed to the certified machine
- [ ] **The dock's size, and whether it hides when a window needs the room**
      *One of the two `[v0.5]` promises this gate carried as a single box until
      2026-09-27. Split here because one of them was paid and the other was not,
      and a box that groups two promises cannot say that*
  - [x] **The code.**
        **The size is there, the hiding is there, and as of 2026-09-30 so is
        the thing that observes a window.** `crates/alo-dock/src/layout.rs`
        lays the dock out on a screen at a text scale: the names give way to
        icons where there is no room and say so, and **the dock never takes
        more than its share** on any edge at any size, held by its own tests.
        `crates/alo-dock/src/hiding.rs` holds the choice and the answer —
        `Hiding` (the person's two, `Never` by default), `TheRoom` (`Free` or
        `AWindowNeedsIt`), `Showing`, and the decision between them, exhaustive
        over both against both. `crates/alo-shell` offers the choice: two rows
        in the settings window, the sentence a person reads, and tests that
        changing it changes the dock.
        **The caller is `crates/alo-shell/src/dock_room.rs`**, nine tests, and
        it is wired to real windows rather than to a shape: `Server::window_areas`
        reads the mapped windows — a minimised one is excluded, because a window
        a person put aside is not one needing the room — and
        `crates/alo-shell/src/direct_desktop.rs` is the one place holding both a
        server and a frame, so that is where they meet. `DesktopPicture::dock` is
        an `Option`, so a painter cannot draw a dock that gave way by forgetting
        to check a flag: there is no `solids` to reach for.
        **What *a window needs the room* means was decided before the caller was
        written**, in `docs/design/when-the-dock-gives-way.md`: four readings
        were available and three of them oscillate, because they are computed
        from a geometry the dock's own visibility changes — a predicate that
        cannot tell *a window needs the room* from *a window needs the room
        because the dock hid*. So the work area does not depend on the person's
        setting, and a test asserts the two desktop panels get the identical
        room whether the dock is showing or hidden, which is what leaves the
        cycle no edge. Any mapped window overlapping the band counts, not only
        the focused one; touching is not overlapping, or a maximised window
        would hide the dock permanently on every machine
        *This box read "**the size is there and the hiding is not**", and said
        `layout.rs` "says so in writing at the place that work would go".
        Neither was true: `layout.rs` says the opposite at that place — that
        hiding is `crate::hiding` and deliberately not in a layout, because a
        layout that hid itself would have to know about windows. Corrected
        2026-09-30 by the lane that owns the crate, after reading it.*
        `crates/alo-dock` belongs to
        `docs/autonomy/where-a-persons-settings-are-kept-plan.md`, whose
        seven tasks are done, so this has no task anywhere
  - [ ] **On the machine.**
        owed to the certified machine, and to a person dragging a window over
        the band and watching the dock give way
        *This half read that the caller was owed before it. The caller landed
        2026-09-30, so what remains is only the display: every screen in this
        repository is arithmetic and a test, and no eye has seen this happen*
- **Per display, so the dock can sit along the bottom of the laptop and down
      the side of the external screen** — **WITHDRAWN by
      [ADR 0076](docs/decisions/0076-the-dock-is-fixed-to-the-bottom-edge-and-answers-one-question.md).**
      *`docs/features.md:76` records it: the `[v0.01]` promise that a person
      decides where the dock goes was withdrawn, **and its `[v0.5]` descendant,
      this one**. The Dock is fixed to the bottom edge. Nobody had chosen an
      edge, because nothing has booted the image; the cost was to a contract,
      not to a person.*
      *This box stood open for three days after that, so it read as work
      somebody should do — and its code box was ticked, citing
      `alo_dock::Dock::edge_on`, **which no longer exists**: measured
      2026-09-30, `grep -rn edge_on crates/` finds nothing but an unrelated test
      name. **A withdrawn promise, asked for as open, with a deleted function
      cited as evidence it was half done.** Corrected 2026-09-30 by the lane
      that removed the function.*
      *What follows is kept rather than deleted. It is the record of something
      built and then withdrawn, and a box emptied without trace teaches nothing
      about why it stood.*
      *What was built before the withdrawal, kept as a record and carrying no
      boxes, because a withdrawn promise is not work anybody is owed:*
      `alo_dock::Dock::edge_on` made **a display singled out an exception to the
      edge**, the shape `alo-appearance` already used to make a display an
      exception to a background, in that crate's order — the exception, the edge
      chosen for everywhere, then the edge the release ships.
      `alo_displays::Wearing::of` asked it once per screen with the same name it
      asks for that screen's background, so two identical screens were two names
      and an edge chosen for one did not reach the other. `dock.toml` gained the
      key additively. The shell needed nothing:
      `alo-shell/src/screens_raster.rs` already drew each screen's dock on the
      edge that screen's `Wearing` gave it. Two tests held the promise in its own
      words, and `docs/autonomy/updates/the-dock-per-display.md` is the report.
      *On the machine it was never demonstrated: no display has ever been plugged
      into anything this repository runs on.*
      *And that description read **not built, and the crate says so itself**
      until 2026-09-27, quoting `dock.rs`'s own **One dock, one edge** — a
      sentence that was true when written and false when quoted. So this one
      promise has now been described wrongly three times in three different
      directions: not built when it was, open when it was withdrawn, and unbuilt
      when it had been built and then taken away.*
- [ ] Recovery and rollback screen
  - [x] **The code.**
        `alo-keeping-up` — going back to the build the machine ran before, the
        decisions such a screen draws, and what a person is told on the way; the
        broker's `RollBack` carries it out and `alo-changing-updates` is what they
        read when it answers. Tasks 2 and 3 of
        `docs/autonomy/the-machine-keeps-itself-plan.md` —
        `docs/autonomy/updates/back-to-yesterdays-machine.md`,
        `docs/autonomy/updates/the-recovery-and-rollback-screen.md`
  - [ ] **On the machine.**
        the screen itself, drawn when the workspace is not reachable — the
        shell's, and owed a machine that has actually failed to start
- [ ] **Settings, as one place**: network, display, sound, printers, storage,
      keyboard, accounts, privacy, updates
  - [x] **The code.**
        **All nine areas are decided, each in its own crate**: network
        (`alo-changing-network`), display (`alo-displays`), sound (`alo-sound`),
        printers (`alo-changing-printers`), storage (`alo-changing-drives`),
        keyboard (`alo-keyboards`), accounts (`alo-accounts`), privacy — the
        grants a person can see and revoke — (`alo-granted`), and updates
        (`alo-changing-updates`). Each holds what a person reads and what they may
        change, with its own words and a translator's note on each.
        `docs/autonomy/where-a-persons-settings-are-kept-plan.md`, 7 of 7,
        and ADR 0038 gives each file to the crate that declares its shape
  - [ ] **On the machine.**
        the certified machine. **The one place is drawn** —
        `alo-shell/src/settings_*.rs` and `nested_settings.rs`, task 6 of
        `the-shell-plan.md`, with every section reaching its own crate — and
        it is rasterised on the nested compositor and measured by tests on real
        files. What is owed is a machine to open it on.
        *This box said **the one place does not exist** on 2026-09-26, which was
        **wrong**: it was drawn on 2026-09-16. The claim was made without opening
        `the-shell-plan.md` — a plan of seventeen tasks, sixteen done, that
        draws almost every surface this gate calls owed*
- [ ] ★ **Run a model we never catalogued** — point alo OS at weights you
      already have and it runs them; the catalogue recommends and does not
      gate. What you bring is yours, including its licence, and a model too
      large for this machine's memory is said so plainly once and then run
      anyway. *This line was missing entirely until iteration 34 went looking
      for it — three v0.5 promises in `docs/features.md` with nowhere to be,
      which is the seventh time that has happened and the reason the rule at
      the top of this file runs both ways*
  - [x] **The code.**
        `alo-models` — `Weights`, a set somebody brought, beside `Model`
        rather than inside it: **no licence field at all**, because one
        saying *unknown* is read downstream as an answer and a machine
        showing it would be implying alo OS went and looked. `Cost`, which
        warns and has nothing to refuse with — two answers rather than
        three, measured against what the weights take on disk, because that
        is the floor the machine actually knows and a middle band would be
        us inventing a threshold about somebody else's hardware. And
        `Brought`, the list beside the catalogue, whose only filter is the
        measurement — the one thing still held back, because it is whether
        an agent turn works rather than what somebody is allowed to run.
        The cost cannot be shown without the line saying whose licence
        these are: `Weights::lines` is the only road to either. Since item
        25a the refusal on the line above **says this list exists**: a
        machine whose catalogue offers nothing for the agent names weights
        somebody already has, first among the answers, because it is the one
        that needs no other machine and the one alo OS never advertised
  - [ ] **On the machine.**
        the Settings panel that lists what the runtime already holds and
        lets somebody take one of them, and the choice between a catalogued
        model and one they brought — which is the same unbuilt setting the
        line below waits on. Nothing here has been pointed at real weights
        on a real machine

      as a provider like any other, with a test that proves it: our address is
      not privileged in `alo-egress`, and a policy refusing hosted inference
      refuses ours. The account and the billing live outside this repository;
      what the machine knows is an address, a key in the keyring, a region,
      and whether the last request was accepted
- [ ] **Making it yours**: the surface's own material and colour, per display;
      light and dark; an accent from the four designed hues, deep teal
      reserved (ADR 0010 as amended by ADR 0067); text scaling
      *Three parts of this promise were **deleted rather than completed** on
      2026-09-29, and it read as though they were owed until then: the
      background from a **file** or a **folder**, the **lock-screen image**, and
      the **wallpapers shipped in the image**. [ADR
      0075](docs/decisions/0075-alo-os-has-no-wallpaper-the-canvass-own-surface-is-the-desktop.md),
      accepted 2026-09-28 by the owner, decides that alo OS ships no wallpaper
      and that the canvas plane's own surface is the desktop — so what a person
      chooses is that surface's material, not a picture behind it. The promise is
      smaller, not unmet, and the record is the reason.*
  - [x] **The code.**
        `alo-appearance` — background per display, light and dark, text
        scaling, and the accent set as working code, with every word of it
        readable in the reader's own language rather than in English.
        Measured 2026-09-30, clause by clause: **per display** is
        `Changes::set_background_on` and `Appearance::background_on`, which
        falls through to the general choice when a display has no exception of
        its own, with `put_display_back` to stop singling one out and a
        `displays()` iterator over the exceptions — held by tests naming
        `eDP-1` and `DP-1`. **Light and dark** is `Scheme`, and every accent
        carries a value for each ground because `Accent::on` takes the scheme.
        **Text scaling** is `TextScale`, with a range and a checked percent
        constructor. **The accent set** is `Accent::ALL`. **In the reader's
        language** is `words.rs`, 693 lines of it
        *This half was unticked from 2026-09-26 with the reason **four accents
        where the promise says five**, and two of the three things that reason
        rested on were untrue when checked. It said the doc comment on
        `Accent::ALL` **still says all five**: it does not, and has not — it
        says *All four* and then, in bold, *Four rather than five, and there is
        no empty slot waiting for a fifth*, with the contrast reason. It said
        **the ADR requires five**: [ADR
        0067](docs/decisions/0067-the-agents-colour-is-deep-teal-and-the-colour-it-vacates-is-given-back.md)
        says the opposite in terms, amended 2026-09-27 — the owner was offered
        a deeper terracotta for light grounds and **declined to invent one**,
        so four ship and no slot waits for a fifth, because an accent must
        reach 4.5:1 on both grounds and terracotta on cream measures 2.87:1.
        What was genuinely stale was `docs/features.md:47`, which still
        promised five and cited only the amended decision; corrected in the
        same change. The box also carried the sentence **"The token was removed
        and no accent was never added"**, a double negative that states the
        reverse of what it means. Four hues that all read is the set, not four
        fifths of one — so the code met the promise, and the promise was
        mis-stated*
  - [ ] **On the machine.**
        the Settings panel, and the mark and word that must appear wherever the
        agent's colour does
        *This half asked for **the wallpapers themselves** until 2026-09-30.
        There are none: [ADR
        0075](docs/decisions/0075-alo-os-has-no-wallpaper-the-canvass-own-surface-is-the-desktop.md)
        decides alo OS ships no wallpaper and the canvas plane's own surface is
        the desktop, which the promise above this box already records. An
        on-the-machine half cannot be owed a thing a record deleted*
- [ ] **The ordinary desktop**: notifications, status area, file manager, trash,
      archives, USB storage, file associations, a text editor, an image viewer,
      a terminal
  - [x] **The code.**
        **Every clause is decided, and nothing installs the applications yet.**
        Notifications and do-not-disturb are `alo-notifying`; file associations
        and which application opens what are `alo-applications` and
        `alo-portals`' open-with; archives are recognised by
        `alo-applications`' media types; USB storage is `alo-drives` over the
        rented disk service with the broker's `MountDrive` and `EjectDrive`, and
        *a drive is only ever mounted or ejected* is its test; trash is one of
        `alo-by-hand`'s plain ways to do what the agent does. The status area is
        the shell's and is drawn. The desktop itself **is drawn** — the dock, the
        status area, and the windows for what is running and what is filling the
        disk — by `alo-shell`, its plan's tasks 5, 7 and 15, and every step of it
        is now read back off the frames it drew on a nested parent
        (`docs/autonomy/updates/this-machine-runs-a-nested-compositor-and-two-faults-were-hiding-behind-that.md`).
        **The four applications are decided and pinned**, each an upstream one
        named by the identifier its source knows it by and the version it was
        decided at: a file manager (`org.kde.dolphin` 26.04.3, which is also the
        trash), archives (`org.kde.ark`), a text editor
        (`org.gnome.TextEditor` 50.1), an image viewer (`org.gnome.Loupe` 50.0)
        and a terminal (`app.devsuite.Ptyxis` 50.1, a person's and never an
        agent's — ADR 0043). `crates/alo-software/shipped.toml`, task 2 of
        `software-and-the-web-plan.md`, held by
        `crates/alo-software/tests/what_a_fresh_machine_has.rs`, with why each was
        chosen in `docs/autonomy/updates/what-a-fresh-machine-has.md`
        *This half read **four of the applications do not exist** and **it is owed
        a decision, whether alo OS writes them or pins upstream ones** until
        2026-09-27. That decision was taken on **2026-09-15**, twelve days before
        the sentence was written. This box said task 11 — the same class of error
        as the four refusals below: a negative claim from searching `crates/` and
        `image/` rather than opening the crate that holds the answer*
  - [ ] **On the machine.**
        **the applications installed, and the desktop in front of somebody.**
        Nothing in `image/` or the installer installs `shipped.toml`'s list yet —
        the installer plan is to name them to the image from that file rather than
        copy the list — so a fresh machine does not have them; and the desktop is
        owed a person to be in front of
- [ ] **The plain way to do what the agent does** (ADR 0009) — searching your own
      files by name, kind, date and contents; a window showing what is running
      and what it is using; what is filling the disk. Each is the non-agent
      answer to a ★ line elsewhere in this file, and all three were missing until
      the rule was applied to `docs/features.md`. **No surface is left out
      because an agent can do it instead**
  - [x] **The code.**
        All three answers exist and none needs an agent: `alo-finding` searches
        by name, kind (read from the bytes), date and contents from an index on
        the machine; `alo-measuring` reads what is running from `/proc` with
        every number named for the file it came from, and what is filling a
        folder as a tree of sizes true to the byte. Each is reachable by a
        caller with no agent and no grant — held by a test, because a person
        searching their own files is not asking anybody — and the same three
        are read verbs an agent asks under a grant.
        `the-machine-measured-plan.md` tasks 1–5;
        `docs/autonomy/updates/the-three-measurements-are-verbs-and-not-the-only-road.md`
  - [ ] **On the machine.**
        the file manager's search box and the two windows are the desktop
        lane's, and nothing here has run on a certified machine
- [ ] **Capture**: screenshots, annotation, screen recording with audio, screen
      sharing — and an indicator whenever screen, camera or microphone is in use
  - [x] **The code.**
        `alo-capturing` — a picture of the whole screen, one window or a chosen
        region; `marking.rs` for annotating it without opening anything else;
        recording with audio; and sharing the screen in a call. `alo-in-use` is
        the indicator's other half: **whatever is using the screen, the camera or
        the microphone, including ours** — law 1's instinct applied to the room
        rather than to egress. `capture-and-the-room-plan.md`, 7 of 7, with
        a report each
  - [ ] **On the machine.**
        a real camera and a real microphone, which this machine has neither of,
        and the indicator drawn by the compositor
- [ ] ★ **Divide the screen**: halves and quarters by drag or keyboard, splits
      that hold while you work and are remembered, per display
  - [x] **The code.**
        `alo-dividing` — halves and quarters, the split held while a person
        works rather than a one-off placement, and **remembered per display**, so
        returning to a pair of windows restores the arrangement instead of the
        last position of each. `hands-on-the-desktop-plan.md`, 7 of 7;
        `docs/autonomy/updates/a-split-remembered-per-display.md`,
        `docs/autonomy/updates/the-division-and-the-desktops-a-session-holds.md`
  - [ ] **On the machine.**
        the drag itself — taking a half by throwing a window at an edge is the
        compositor's, and is owed to it and to a second screen
- [ ] **Input**: drag and drop, context menus, gestures, virtual desktops,
      keyboard layouts with dead keys and a compose key, input methods
  - [x] **The code.** Virtual desktops
        are `alo-desktops`, switched from the keyboard without taking a chord
        away from `alo-shortcuts`; keyboard layouts, **dead keys**, the **compose
        key** and **input methods** are `alo-keyboards`.
        And **touchpad gestures are built**: task 5 of
        `hands-on-the-desktop-plan.md` with its refusal coverage in
        `alo-desktops`, drawn by `alo-shell/src/desktop_swipes.rs` under its own
        plan's task 10 — scroll, zoom and swipe between workspaces. Drag and drop
        and context menus are `alo-shell`'s too, its plan's task 10 and
        `docs/autonomy/updates/drag-and-drop-and-context-menus.md`.
        *This half was refused on 2026-09-26 and the refusal was **wrong**. It
        read `chords.rs` — keyboard chords for switching desktops — and concluded
        from one file that nothing reads a gesture, without grepping for *swipe*
        or opening `alo-shell` at all. The name standing in for the thing, which is
        the error this gate keeps finding, made by the reader this time*
  - [ ] **On the machine.**
        drag and drop between applications, context menus, and a touchpad to
        make a gesture on
- [ ] **Software**: install sandboxed applications, update and remove them; the
      XDG portal backend against our own shell; one grant list covering agents
      and applications alike; secret storage; session management; corporate
      proxy support
  - [x] **The code.**
        **All six.** Installing, updating and
        removing an application, and what a fresh machine has so it is not
        helpless, are `alo-software`; the **one grant list** is
        `alo-capability`, which ADR 0040 gave a closed list of facilities and a
        grantee that is an agent *or* an application, with application grants
        that outlive declining the agent; secret storage is `alo-secrets`;
        session management — log out, switch user, lock, reopen what was open —
        is `alo-leaving`; and corporate proxy support is `alo-proxy`, machine-wide
        and honoured, read from the machine's own settings, including one that
        asks who you are. `software-and-the-web-plan.md` 14 of 14 and
        `applications-and-what-they-expect-plan.md` 12 of 12, with a report
        each.
        And the portal backend itself: `alo_portals::serving::Backend::serve_on`
        owns `org.freedesktop.portal.Desktop` on a session bus and serves only
        what was decided — task 5 of the applications plan,
        `docs/autonomy/updates/the-portal-backend-on-the-session-bus.md` — with the dialogs a
        person sees drawn by `alo-shell` (its plan's tasks 5, 6 and 14).
        *This half was refused on 2026-09-26 and the refusal was **wrong**. It
        said no backend existed, on a search for `org.freedesktop.impl.portal.*`
        that never looked for `org.freedesktop.portal.*`, never opened
        `alo-portals/src/serving.rs`, and never read the applications plan's task
        5. The correction, and what caused it, is in the log below*
  - [ ] **On the machine.**
        the portal backend running against our own compositor, with the file
        chooser and the other dialogs a person actually sees, and an application
        installed sandboxed on the certified machine
- [ ] ★ The agent answers in the language it was asked in
  - [x] **The code.**
        `alo-instructing` — which of the 24 languages a request is written in,
        decided **on this machine**, and the answer instructed in that one. The
        language is the *question's* and not the shell's: a person whose machine
        is in English may ask in German, and answering them in English would be
        the machine deciding which language they think in. Task 5 of
        `docs/autonomy/access-and-language-plan.md`, 7 of 7
  - [ ] **On the machine.**
        a model answering, on the certified machine, in a language it was asked
        in — owed to the machine rather than to any decision
- [ ] **Access**: screen reader, magnifier, high contrast, keyboard-only
      operation of everything
  - [x] **The code.**
        `alo-access` — **the AT-SPI tree the agent uses is the one a screen
        reader uses**, which is the promise `docs/features.md` makes and the
        reason this is not extra work; high contrast; the magnifier as a setting
        that is kept; and keyboard-only operation walked end to end with the
        screen off. `access-and-language-plan.md`, 7 of 7 —
        `docs/autonomy/updates/the-tree-a-screen-reader-reads.md`,
        `docs/autonomy/updates/the-screen-reader-and-the-tree-it-reads.md`,
        `docs/autonomy/updates/the-walk-with-the-screen-off.md`
  - [ ] **On the machine.**
        a screen reader speaking, a magnifier magnifying, and somebody operating
        the machine without seeing it — all owed to the compositor and the
        certified machine
- [ ] Accessibility: EN 301 549 conformance on the shell
  - [x] **The code.**
        `crates/alo-conforming` holds **46 clauses of EN 301 549 V3.2.1
        (2021-03)** — clause 5, and clause 11 including the criteria a reader
        knows from WCAG as they reach a native shell — each measured against the
        shell rather than asserted about it. Task 4 of the access-and-language
        plan; `docs/autonomy/updates/en-301-549-clause-by-clause.md`. v1 carries the
        **published** report, which is a document and a signature rather than
        code.
        *This half was refused on 2026-09-26 as **not assessed**, and that was
        **wrong**: the assessment exists, clause by clause, in a crate whose name
        says so. The refusal was written without searching for the standard's
        number*
  - [ ] **On the machine.**
        the assessment itself, on the certified machine, against the shell as it
        ships
- [ ] `.docx`, `.xlsx`, `.pptx` open
  - [x] **The code.**
        `alo-converting` — the three formats opened through a pinned
        LibreOffice, what each loses named rather than glossed, the older
        `.doc`, `.xls` and `.ppt` beside them, OpenDocument in all three kinds,
        and a machine with no engine that **says so instead of failing**. The
        iWork exclusion is measured against a real Keynote and a real Pages file
        rather than asserted. Tasks 2, 6, 7, 8, 9 and 10 of
        `docs/autonomy/documents-and-paper-plan.md`, with a report each
  - [ ] **On the machine.**
        the certified machine, with the engine the image pins rather than the one
        a developer installed — `docs/quirks.md` records that the same conversion
        names one substituted font on one machine and two on another, which is
        exactly why this half is owed
- [ ] A web browser for the open web
  - [x] **The code.**
        **The policy is built and the browser is pinned.** `alo-software` holds
        what a web address is, checked at the boundary — `http` and `https` only,
        a name-and-password in one refused with its own sentence — which
        application opens them (the person's choice, then the one `Shipped` names
        for `Role::WebBrowser`, then nothing, and never a person's own
        application), and an application's request judged in the open-with
        portal. Task 3 of `software-and-the-web-plan.md`, with
        `crates/alo-software/tests/the_web_browser.rs`.
        The promise says *a pinned upstream one, since our own engine is not
        scheduled*, and the pin is `crates/alo-software/shipped.toml`:
        `org.mozilla.firefox` 156.0 from Flathub, MPL-2.0, chosen for engine
        diversity and a published enterprise policy that turns telemetry off.
        *This half read **no browser is pinned** until 2026-09-27. Firefox has been
        pinned since 2026-09-15. The claim came from searching `image/` — where it
        is true that nothing installs it — and reporting that as the pin being
        absent, which is a different thing and is the machine half below*
  - [ ] **On the machine.**
        **installed, and then open.** The installing half is **done**, and the
        opening half is not.
        *This half read **`image/Containerfile` installs no browser: the fresh
        machine's applications are to be named to the image from `shipped.toml`
        by the installer plan, and that has not been done** until 2026-10-12.
        Both clauses had stopped being true. `shipped.toml` is compiled into
        `alo-shipping` with `include_str!` — the Containerfile says so at line
        332 — and `alo-shipping.service` runs it on a fresh machine, so the
        applications are named to the image from that file and not from the
        installer plan. #628 made the unit actually fire on 2026-10-11, and all
        seven including Firefox were watched arriving on a booted disk. **The
        claim was read by the alo browser team as evidence that no browser is on
        a fresh alo OS machine, which is the sort of cost a stale roadmap has.**
        It was true when written: until #628 every machine written with `bootc
        install to-disk` shipped with none of its applications, because
        `ConditionFirstBoot=yes` could never be satisfied on an ostree
        deployment — so the sentence was wrong about the mechanism and right
        about the outcome, for three releases*
        What is still owed is the second half and only the second half: the
        browser **open** on the certified machine, opening an address handed to
        it by another application. The decision for that is made — the
        handover is `org.freedesktop.portal.OpenURI`, judged by
        `alo_software::opening_the_web` — and nothing calls it: `opened` has no
        caller outside its own crate, because the acting half needs a running
        session
- [ ] **System verbs** through the privileged broker
  - [x] **The code.**
        `alo-broker` — a **closed, typed list of thirteen** and nothing else:
        add, remove and default a printer; join, forget and proxy a network and
        turn the radio off; apply a staged update and roll back; mount and eject
        a removable drive; restart into Windows once and set which system starts
        by default. Each takes an identity something else reported rather than a
        string somebody composed, the broker itself holds no capability (ADR
        0053 puts the carrying out behind a unit it starts), and the surfaces a
        person reads when each answers are `alo-changing-printers`,
        `-network`, `-drives` and `-updates`. One walk carries a person from a
        new printer to a recovered disk. Tasks 1 to 8 of
        `docs/autonomy/the-broker-and-the-disk-plan.md`, with a report each
  - [ ] **On the machine.**
        task 9 of that plan — *the three promises only a chip can keep* —
        is **blocked on a certified machine existing**, and the door, the units
        and every verb above are owed a machine to be carried out on
- [ ] **Atomic updates with rollback** — largely **inherited** rather than
      built, since a bootc image rolls back with one command (ADR 0011). What
      is ours is the policy around it, and *undo what the agent did*, which is
      the one agent capability the base rather than our code provides
  - [x] **The code.**
        What is ours of it: `alo-keeping-up` on what an update **is** and what it
        may never do, an update applied and the same machine afterwards, going
        back to the one before; the broker's `ApplyStagedUpdate` and `RollBack`
        with a unit carrying each out (ADR 0053), so the broker itself holds no
        capability; and `alo-looking` for finding out there is one, asked and
        shown rather than watched. Tasks 1, 2, 3, 6 and 8 of the keeps-itself plan
        and task 8 of the broker plan, with a report each
  - [ ] **On the machine.**
        the atomicity itself is `bootc`'s and is **inherited rather than built**,
        so what is owed here is a real staged update applied and rolled back on
        the certified machine — the one thing no amount of code here substitutes
        for
- [ ] **Installer** — download, click, reboot (ADR 0023). **On the critical
      path since 2026-09-14** (ADR 0033): the certified laptop is installed
      this way and no other, so every on-the-machine box in v0.01 waits on
      it. `docs/autonomy/the-installer-plan.md`, six tasks: the image
      published from GitHub and signed; the boot environment that installs,
      tested in a VM; the installer program with typed consent and a tested
      bail-out; alongside Windows and back again; a GitHub Release; and the
      laptop, firmware to the daemon
      *The plan is twenty tasks now rather than six, and the count below is read
      from it rather than from this sentence*
  - [ ] **The code.**
        **Fifteen of twenty, and the five that are left are not all waiting on a
        machine.** Built: the image published and signed, the boot environment
        that installs and is tested in a VM, the installer program with typed
        consent and a tested bail-out, a GitHub Release, the disk that boots
        afterwards, and `alo-agentd` running on the installed disk.
        Not built, and each for its own reason — **task 7, *Replace Windows, the
        road with no way back*, is `ready` and unstarted**, and it is code;
        **task 20, *a download that stops arriving ends the install*, is finished
        and held off `main`** until task 4 lands, so the gate cannot count it and
        should not; task 4 is in progress and no longer scheduled on hardware here;
        tasks 6 and 19 are scheduled on other machines. A promise on the critical
        path for every on-the-machine box in v0.01 has **one unstarted code task
        and one finished one that nothing can see**
  - [ ] **On the machine.**
        the laptop, firmware to the daemon — task 6, which the owner walks, and
        the first physical install
- [ ] ★ **"Where is that file?"** — local retrieval over granted paths, nothing uploaded
  - [x] **The code.**
        `alo-finding` — an index a person owns, in a file under their own
        directory, that answers by name, kind, date and contents from the index
        alone and never by walking again; brought up to date by its folder's
        name reading only what changed; one search over every indexed folder,
        each answer saying which folder and how old, and listing what it did
        **not** search beside what it found so an empty answer is *nothing
        matched* and never *nothing was looked at*; timed at ten thousand
        files. Contents are never sent anywhere — a test reads the crate's
        shipped source for a socket. The agent's road is the `find` verb,
        a read under a grant over the folder whose index is searched, and the
        person's road needs neither. The one known limit is **closed**: a folder
        larger than the walker's bound is walked on from every folder one walk
        left unentered, under the same bound each time, until nothing is left —
        task 11, done 2026-09-14,
        `docs/autonomy/updates/an-index-made-whole-for-a-folder-larger-than-one-walk.md`. The
        one folder no walk can finish is one holding more than the bound at a
        single level, and the sentence above the index says so rather than
        *stopped after 20000 things*.
        `the-machine-measured-plan.md` tasks 3–11
        *This box said task 11 was **open** until 2026-09-27, thirteen days after
        it was done. Found by the check that reads a box against the plan it
        names, not by reading*
  - [ ] **On the machine.**
        never on a certified machine, and the surface that shows an answer is
        the desktop lane's
- [ ] ★ **"Why is it slow?"** and **"what is filling my disk?"**
  - [x] **The code.**
        `alo-measuring` — every process with its memory, its share of the
        processor since last asked, its bytes read, written, sent and
        received, each number read from the kernel and named for the `/proc`
        file it came from so a person can check it; asked twice it is a rate
        over the interval the caller passed in; a process that ended between
        readings is gone rather than zero. And a folder as a tree of sizes,
        each node the sum of its children plus its own files to the byte, a
        hard link counted once, a symlink never followed, an unreadable folder
        a node that says so, the root stopping at every mount. Nothing here
        signals, stops or deletes anything: it measures, and the person's next
        act is theirs. `the-machine-measured-plan.md` tasks 1, 2 and 5;
        `docs/autonomy/updates/what-is-running-is-read-from-the-kernel.md`,
        `docs/autonomy/updates/what-is-filling-the-disk-is-a-tree-of-sizes.md`
  - [ ] **On the machine.**
        the window is the desktop lane's; measured under WSL, never on a
        certified machine
- [ ] ★ **Printers, solved** — found, set up, and fixed when they stop
  - [x] **The code.**
        `alo-printing` — a printer found over IPP, set up here, and **what is
        wrong said in a sentence a person can act on** rather than a status code;
        and `alo-changing-printers` for what they read when the broker's three
        printer verbs answer. Task 3 of
        `docs/autonomy/documents-and-paper-plan.md` and task 2 of the broker
        plan, with a report each — `docs/autonomy/updates/printers-found-set-up-and-said-what-is-wrong.md`,
        `docs/autonomy/updates/printers-through-the-broker.md`
  - [ ] **On the machine.**
        **a real printer, and there has not been one.** Every printer in this
        repository is a recorded IPP conversation; law 3's *an OS that boots but
        cannot print is not a released OS* is owed exactly here, and one printer
        that works is the shape of it rather than a list of models
- [ ] ★ **"I can't open this file"** — converted, or plainly explained
  - [x] **The code.**
        `alo-opening` — what this machine can do with a file decided from what
        the file **is** rather than from its name (`zip`, `compound`, `iso_media`
        and text sniffing behind one door), and the refusal worded for a person:
        what it is, what this machine can and cannot do with it, and what they
        might do next. Tasks 1 and 4 of the documents plan, and task 5's walk
        through every sentence the plan makes —
        `docs/autonomy/updates/what-this-machine-can-do-with-a-file.md`,
        `docs/autonomy/updates/i-cannot-open-this-file-said-properly.md`,
        `docs/autonomy/updates/every-sentence-about-documents-and-paper-and-the-walk-through-them.md`
  - [ ] **On the machine.**
        a person's own file, on the certified machine, opened or explained
- [ ] ★ **The grant enforced by the kernel** (ADR 0013) — Landlock, seccomp and an
      eBPF programme on the turn's cgroup, so a verb outside its grant fails at
      the syscall rather than being refused by our own code, and the record
      becomes what the kernel watched rather than what the daemon reported.
      Linux's own extension points from userspace: no kernel written, none
      patched. **Ordered behind `alo-agentd` and the turn** — there is nothing
      to enforce until a turn exists, and this is written down now so the turn
      is built with a boundary rather than retrofitted into one
  - [ ] The code. **Proved, and not yet in front of a turn — which is why this
        stays empty.** Three crates as of 2026-09-04: `alo-bounding-kernel` is
        the BPF LSM programme on `file_open`, written in Rust through `aya` with
        the places one turn may reach per cgroup; `alo-bounding` loads it, reads
        the running kernel's own type information to find out where that kernel
        keeps its fields, and holds the map; `alo-bounding-map` is the seventy-two
        bytes both halves read the same way. Gated on both hosts and for the BPF
        target. **The tests
        that show a kernel refusing a file now run and pass**, on
        `6.18.33.2-microsoft-standard-WSL2`: a turn granted a folder opens a file
        inside it, the same turn reaching for a private key beside it is refused
        `EACCES` by the kernel, the turn ends and the key opens, and a process
        that is not a turn is untouched throughout. `docs/autonomy/QUEUE.md` item
        26 is ticked. **Item 26a is ticked too, and it answered the question with
        law 2 in it**: nothing is started to fill the cgroup, because a system
        that starts a program to do an agent's work is a system with a program to
        choose. One thread of the service goes in, by writing a byte into
        `cgroup.threads`, and comes back out through a descriptor opened before
        it went in — measured on the same kernel, with a sibling thread of the
        same process opening the file the working thread is being refused.
        **Item 26b is ticked, and it answered which grant becomes the bound**:
        the places *this execution* named, not everywhere the turn's grants
        reach, which is the narrower of the two candidates and is least
        privilege. An entry now holds up to four places and a count, the walk
        asks all of them at each step, and it is measured — a turn bounded to two
        folders opens a file in each while the private key beside them is still
        refused, and a folder the execution did not name is outside the bound
        even when the turn was granted it. **Item 26c is ticked, and it answered
        which places one execution reaches**: the paths a call named, resolved,
        plus the folder above anything it would create — so a rename, a move and
        an archive can be bounded at all, and the archive that does not exist yet
        is never itself a place. The widest of the six needs two of the four an
        entry holds, and the six are now held to that by a test in the crate that
        has the list rather than by an argument in a crate that cannot see them.
        The one case where the boundary is wider than the grant — a rename under
        a grant over a single file needs the folder that file sits in — is
        written down rather than designed away, and the grants stay the deciding
        answer. **Item 26d is ticked, and it is the one that put the mechanism in
        front of a turn**: `alo-turn` now takes a boundary the way it takes a
        record — one interface, no constructor without one, and no
        implementation in any library here except the daemon's real one — and
        `alo-agentd` holds it, imposes it before it binds its socket, and gives
        it back when it stops. The order a turn keeps is resolve, reach, bound,
        do, come out, write: the resolving is outside the boundary because a
        thread cannot look up what it may not yet open, and **the record is
        outside it** because a thread bounded across its own evidence would be
        refused the writing of it. A turn that cannot be bounded does not run,
        nothing is written down about it because nothing happened, and the person
        is told in their own language; a thread that cannot be brought back out
        is a service that stops. Measured through the daemon on
        `6.18.33.2-microsoft-standard-WSL2`: a real turn reads a file and writes
        an archive inside a boundary a real kernel is holding.
        **Item 27 is ticked, and it is the discipline rather than the
        mechanism.** ADR 0015's one dangerous property is that a programme on the
        security hooks is called for every open on the machine by construction,
        so the same thing that stops an agent reaching a private key could be a
        record of somebody's whole day, and only the discipline differs. *The LSM
        decides and forgets* is now counted rather than asserted: ordinary
        programs — this process, its other threads and a second process, none of
        them a turn — open five hundred files under the loaded programme, and
        afterwards it still has two maps and they are the two the daemon fills,
        the map of turns holds nothing, the spare slots of the other are still
        zero, and this kernel's trace buffer has not been written a line. The
        same is asserted at the moment the programme does its whole job and
        refuses an open inside a turn, which is the instant it would have
        something worth recording. Every measurement was checked against a
        programme that broke it: a third map is caught by name, and a
        `bpf_printk` on the hook by the count.
        **Item 26e is ticked, and it is the one that made this runnable on a
        machine anybody can boot.** 26d had left the daemon refusing to start
        wherever it could not get `CAP_BPF` — ADR 0015 implemented faithfully,
        and not yet a machine. ADR 0018 answers it the way ADR 0001 §2 already
        prescribed for privileged work: a fourth crate, `alo-boundaryd`, runs
        once at boot as root, loads the one programme there is, pins it, and
        finishes. It takes no path, no name and no argument that selects what to
        load, so it has no verb to get wrong. `alo-agentd` gains **no
        capabilities at all** and opens one pinned map by path — writing a grant
        is now permission on a file rather than authority over a kernel — and the
        map of field offsets is deliberately not given to it, so a daemon can
        bind a turn and cannot change how the kernel reads a file. **alo OS now
        has one privileged component where it had none**, which is a real loss
        stated rather than buried; what makes it the right trade is that the
        alternative was giving kernel-wide observation to the largest and most
        network-exposed process in the system. Measured on
        `6.18.33.2-microsoft-standard-WSL2`: the loader lets go of every
        descriptor it held and the kernel still refuses an open outside a bound.
        **What is left of this half is the second sentence of this line** — *the
        record becomes what the kernel watched rather than what the daemon
        reported* — which nothing has yet done, and until then the record is
        still the daemon's account of itself with a kernel underneath it
  - [ ] On the machine. The certified machine, and a kernel requirement that is
        a **configuration** and not a patch — now **five** checks rather than
        one, each invisible to the one before it: `CONFIG_BPF_LSM=y`, `bpf`
        among the security modules that actually start, a kernel whose
        RCU-tasks grace periods complete so a programme can be attached at all,
        `CONFIG_DEBUG_INFO_BTF=y` so the kernel will say where its own fields
        are, and since ADR 0018 a `bpf` filesystem mounted at `/sys/fs/bpf` for
        the boundary to be pinned in. `docs/hardware.md` says how to ask all
        five; the middle two are the ones machines fail. It also needs the two
        units in the right order — `alo-boundaryd` before `alo-agentd` — which is
        the image's, and is queue item 28. The machine that proved the mechanism
        is a development one, and this half is about the certified machine
- [ ] ★ **Undo what the agent did**
  - [ ] **The code.**
        **Decided, built around, and honestly answering *not yet on this
        machine*.** ADR 0045 settles what undoing rewinds to, with six accepted
        terms and a seventh amendment; `alo-keeping-up` holds the window
        (`HowFarBack`), what can and cannot be undone and why in words a person
        reads, and the record entry an undo writes; `alo-letting-go` holds the two
        privileged units that remove what an undo would have put back and the one
        act a person approves to forget it; `alo-changing-undo` is the pane they
        read it in. Tasks 4, 13, 14 and 15 of the keeps-itself plan, with a report
        each.
        **What is not there is the bracket.** `alo-keeping-up/src/undoing.rs`
        says it plainly: *on a machine, every one of these three answers not yet
        on this machine*. Nothing snapshots a folder before a turn changes it.
        **The filesystem is no longer the reason, and this entry said it was
        until 2026-09-29.** ADR 0045's sixth term put the filesystem at install
        and installer task 11 landed it on 2026-09-21:
        `alo_image::THE_ONLY_FILESYSTEM` is `btrfs`,
        `crates/alo-installing/src/writing.rs` installs with
        `--filesystem btrfs`, and
        `crates/alo-image/tests/one_filesystem_and_it_can_hold_an_undo.rs` makes a
        second filesystem on the road to a person's disk a failing test.
        **What now stands in the way is what booting that machine measured**, and
        it is three things in three other lanes. A person's home lands in
        `/var/home`, which is an ordinary directory and **not a subvolume**, so
        there is nothing for a snapshot to be of — making each home a subvolume is
        the accounts lane's. Nothing brackets a turn. And removing a snapshot
        needs `CAP_SYS_ADMIN`, because `bootc install` sets no
        `user_subvol_rm_allowed` and we add no mount option of our own — a cost
        ADR 0045 did not anticipate, and one its expiry window, its
        oldest-go-first under disk pressure and its *forgetting is one act* all
        now need a privileged remover for.
        `docs/autonomy/updates/undo-what-the-agent-did-waits-on-a-snapshot-road.md`
        is the finding that opened the question and
        `docs/autonomy/updates/a-disk-that-can-hold-an-undo.md` the run that
        closed its first half. A machine already installed on ext4 is not
        converted and does not claim an undo. Every verb refuses honestly rather
        than pretending, which is the right behaviour and is not the promise
  - [ ] **On the machine.**
        a machine installed on a filesystem that can hold a snapshot, and a
        person putting something back
- [ ] Updates that never interrupt
  - [x] **The code.**
        `alo-keeping-up`'s `never.rs` — the three things applying an update may
        never do, as a closed list rather than a habit: **restart the machine**,
        **close an application**, **interrupt the person**. Each is refused with
        its own sentence, and an update that is ready waits for the next restart
        the person chooses. Tasks 1 and 2 of the keeps-itself plan —
        `docs/autonomy/updates/what-an-update-is-and-may-never-do.md`,
        `docs/autonomy/updates/an-update-applied-and-the-same-machine-afterwards.md`
  - [ ] **On the machine.**
        a working day on the certified machine with an update staged through it,
        which is the only way *never interrupted* is a measurement rather than a
        list of refusals
- [ ] **Machines find each other** on a local network, with pairing
  - [x] **The code.** `alo-nearby` — a machine
        advertises presence and nothing else over DNS-SD, with an identity that
        is a file rather than a serial so a reinstall is a new machine; pairing
        is made only by two people confirming on their own machines and is
        enumerated, expiring and revoked in one action; a pairing leaves each
        side a key and every message carries a proof made with it, checked
        against the pairing at the moment it arrives (ADR 0031); a proposal
        crosses the wire to the machine discovery measured and both people see
        the same code; the daemon binds the port presence advertises. And the
        person's door proposes, confirms and revokes a pairing, which outlives a
        restart in `/var/lib/alo/pairings.toml` —
        `alo-protocol/src/pairing.rs` (the four requests and four answers),
        `alo-agentd/src/pairing.rs` (the door, against the one lock),
        `alo-nearby/src/keeping.rs` and `alo-remembering/src/pairings.rs`,
        2,365 lines between them. Tasks 1, 2, 6, 7, 9, 10 and 12 of
        `the-local-network-plan.md`, finished 37 of 37, with a report each
        — `docs/autonomy/updates/the-persons-door-pairs-and-a-pairing-outlives-a-restart.md`
        for the last.
        *This half read **Most of it, and not whole** until 2026-09-26, naming
        task 12 as open. **That task was done on 2026-09-14** — twelve days of
        finished work recorded here as missing, and named by task number so it
        read as authoritative. A stale gate misleads in both directions*
  - [ ] **On the machine.**
        two physical machines on one office network, which nothing here has
        had; every test puts both sides on one host
- [ ] **Zero inference egress over a working day**, measured and published —
      *with a local model*, which is the claim `docs/features.md` makes and the
      only one that is true. A machine using the office GPU box or a hosted
      provider has non-zero inference egress by design, shown on the indicator,
      and the published test says which machine it measured
  - [x] **The code.**
        `alo-asking`'s `a_day_that_never_left.rs` measures the day on one
        machine, and task 5 of `the-local-network-plan.md` measures it
        across two with **no route off the local network** — the unreachability
        enforced in the test rather than assumed, a public address really
        unreachable where it is measured, nothing on the road addressing a
        single packet off-network, and a question bound for the internet told
        once and truthfully. The published test names the machine: the
        development PC under WSL.
        `docs/autonomy/updates/an-office-that-cannot-connect-still-has-working-ai.md`
  - [ ] **On the machine.**
        the day itself, on the certified machine, with a person working it


**Moved here from v1 on 2026-10-03** — see
`docs/decisions/0084-seven-promises-move-from-v1-into-v0-5.md`. Seven are a tier
change; *Devices* is a correction, because `docs/features.md` already carried it
at this tier and this page did not.

**And five canvas promises joined them on 2026-10-03**, by the same decision —
and **left again on 2026-10-04**, when the owner ruled that the complete canvas is
one current milestone ([ADR 0086](docs/decisions/0086-the-complete-canvas-is-one-current-milestone.md)).
They are now in v0.01's **Complete canvas** section. The twenty-four hours they
spent here are kept in this paragraph rather than erased, because a reader
following #439 to this page should find where they went.

- [ ] **Language**: the shell in all 24 official EU languages, with regional
      formats, timezones and a keyboard layout offered alongside each; RTL-ready
      even though no official EU language needs it yet
  - [x] **The code.**
        `alo-strings` — every sentence named, translation checked against
        what the system says, the 24 languages listed each in its own
        language, English unable to hide, and a sentence that counts
        something counted with its reader's own plural rules, read from CLDR
        rather than recalled; and six crates whose own English has moved
        onto it — `alo-files` (every file refusal, the six verbs, and the
        sentence a person approves before a file is renamed, moved or
        archived), `alo-shortcuts` (every row of the shortcuts panel, and
        every key named the way the reader's own keyboard prints it rather
        than the way an English one does), `alo-appearance` (the eleven
        colour names a person picks from, each with the note a translator
        needs where the word does not travel, and every refusal about a
        value they chose), `alo-capability` (every way the capability model
        says no — the grant that could not be made, the argument that did
        not survive the boundary, the change nobody was asked about, and the
        grants themselves, which now refuse with a value that is worded in
        the reader's language wherever it is shown or written down),
        `alo-models` (where an answer is about to come from, which is read
        before somebody decides whether to send a document at all; the rule
        an organisation set and why it refused; and every refusal about a
        provider, a key or the runtime) and `alo-egress` (the line a person
        reads while something is leaving their machine — the visible half of
        law 1 — the place it names, and every refusal the egress policy
        makes) — and, since 9g, **the sentence a person approves is one
        string rather than two renderings of it**: a verb is declared from
        the words a translator is handed, a call carries what names its
        sentence and the values that fill it, and the screen, the approval
        and the record all ask the reader's own vocabulary for the words.
        Since 11a that holds for what goes *into* the sentence as well: an
        option a verb offers is a word somebody translates rather than the
        identifier a model sent, and **a sentence is only as translated as
        its least translated piece**, so a finished sentence with an
        unfinished word in it cannot pass for a translated line. Since
        **15** that rule is true of every sentence this system composes
        rather than only of the one a person approves: the place inside the
        line law 1 shows while something is leaving, the grant inside a
        refusal, the key inside a shortcut, the colour inside a settings
        refusal, and another crate's whole refusal inside `alo-files`' —
        each of them answers for itself, at any depth, so a half-translated
        line says it is half translated wherever the half is. What stayed
        data stayed data: a path, a hostname, a window's identifier, a
        colour somebody typed and the fifty-three keys that print a mark are
        nobody's to translate and never count a line as unfinished.
        Since **21g** there is somewhere for another language to come
        from: `alo-saying` collects every crate's words into **one
        vocabulary for the machine** — not one per program, because a
        translation is checked against the vocabulary it is loaded into
        and a program that declared only its own strings would read a
        translator's correct line for another part of the system as a
        mistake — and loads the translations an image ships with, in
        `docs/contracts/translations.md`. Nothing about a translation can
        stop a machine: one that is missing, half written or from a later
        alo OS leaves it speaking English with what went wrong in the
        service log, because a machine that would not start could not say
        why. And a line that would come out wrong is left out rather than
        costing the language, so a string renamed in a release cannot turn
        somebody's language off in the release that renamed it.
        Since **24** holding the whole list is what makes one more promise
        checkable rather than a habit: **no name of anything alo OS rents
        reaches a person.** Ollama, Flatpak, Wayland, systemd, Podman and
        nine more are none of them things the person who bought the machine
        chose, and a test walks every sentence, every note a translator
        works from and every key against that list. It finds nothing today,
        which is the point — it costs nothing now and catches the first one
        later, on the day somebody mid-refusal writes what the log in front
        of them said
  - [ ] **On the machine.**
        a shell to translate, and every translation — there are still
        none, and now there is a file for the first one to arrive in

- [ ] **Guided fine-tune**, with the dataset never leaving the machine

- [ ] ★ **"Make this machine like my old one"** — configuration as a document, for a person

- [ ] Remaining portals: USB, application-registered shortcuts, remote desktop;
      location services off by default; applications contribute to search

- [ ] Cross-machine agent work, under grants made on the target machine

- [ ] Multi-user on one machine, with per-person grants

- [ ] ★ Ask for appearance changes — "use dark after six" — under the same
      propose-then-approve as anything else; themes as a document for a fleet

- [ ] **Devices**: audio with mid-call switching, Bluetooth, camera, microphone,
      media playback, power management, night light

**Exit gate.** A person works a full day on alo OS — mail, documents, a video
call, printing something, driving one installed application through its agent —
and does not need another machine. An update lands and rolls back cleanly. And
the four questions everybody asks a computer are answerable out loud: where is
that file, why is it slow, what is filling my disk, and undo what the agent just
did.

---

## v1 — an organisation can buy it

### Moved here from v0.5 on 2026-09-26

The owner cut v0.5 to what a developer preview needs. **Nothing was
deleted** — each promise below keeps its words and its boxes, and only its
date moved. They are here because an organisation buying the product will
want them, and a developer trying it will not.

- [ ] **alo's own hosted model, and a subscription to it** (ADR 0014) — built
- [ ] **Printing**
- [ ] **Application adapters**, and the accessibility fallback for applications without one
- [ ] Full-disk encryption
- [ ] **One GPU box serves the office** — shared local inference over a pairing.
      **Still egress, and the indicator still fires** (ADR 0003): the pairing is
      what makes it wanted, not what makes it silent
  - [x] **The code.**
        A question to a paired machine goes through the same door a provider
        does — the departure made before anything is sent, the indicator shown
        it while it happens, the answer naming the machine by the name the
        person gave it — and an unpaired machine offering inference is refused
        however convenient, so it is never a fallback. A verb arriving from a
        paired machine is evaluated against the **receiving** machine's grants,
        shown to the receiving machine's person, recorded there with the origin
        named, and refused even where the asking machine's person granted it
        (ADR 0003's sharpest line, five tests). A verb crossing between two
        machines is proven at the door (ADR 0031), and the daemon answers a
        paired machine's question with this machine's own model and writes
        *answered for another machine* with the origin named. Tasks 3, 4, 8
        and 11 of `the-local-network-plan.md`;
        `docs/autonomy/updates/the-machine-down-the-corridor-is-still-an-egress.md`,
        `docs/autonomy/updates/what-a-remote-agent-may-do-is-what-the-local-person-granted.md`
  - [ ] **On the machine.**
        a machine with a GPU and one without, in one building — owed to two
        machines and the certified one
- [ ] A self-hosted workspace on the network is discovered, not configured

Not only a fifty-seat firm. v1 is the release a security team, a compliance
officer and a procurement department can all say yes to, which is a much wider
bar and is where most of this list comes from. **ADR 0004** settles what a
managed machine means and what its person is told.

- [ ] **Sign in with the organisation's identity provider** (SAML/OIDC)
- [ ] **Smartcard and national eID sign-in**
- [ ] **Disk-encryption key escrow**; remote lock and wipe
- [ ] **Records export to their SIEM**
- [ ] **Update rings**, and an update mirror they host
- [ ] **Private model catalogue** and **signed adapter allowlist**
- [ ] **Agent policy by role**; agent retention policy
- [ ] **Inference accounting**
- [ ] **Egress attestation** — signed, printable, per period
- [ ] A new colleague working on day one
- [ ] Configuration as a document; helpdesk assistance as a session a person ends
- [ ] Certification groundwork: ISO 27001, BSI Grundschutz, ANSSI
- [ ] **Published EN 301 549 accessibility conformance report**
- [ ] Fleet enrollment by discovery — the machine asks, an administrator admits it
- [ ] Fleet policy and signed updates, for alo OS machines
- [ ] Signed images verified before boot; Secure Boot with our key
- [ ] Backup and restore
- [ ] **Adapter SDK published**, with a conformance suite
- [ ] **Third-party security audit** of `alo-agentd` and the broker, published
- [ ] Compatibility list, grown outward from the certified machine
- [ ] Support and SLA definitions

**Exit gate.** An organisation enrols a fleet against its own identity
provider, sets policy by role, receives a staged signed update, recovers a
machine whose owner has left, sees agent actions in its own SIEM, and hands its
auditor an egress attestation — with a published third-party audit and somebody
to call. And a person signing in to one of those machines can say, in ten
seconds, who else has power over it.

---

## Not scheduled

The engine (`alo-engine`) replaces the workspace's rendering incrementally and
has its own roadmap. Not scheduled **here** does not mean not started: it is
`aloworld-org/alo-browser` and it is being built, on that roadmap rather than
this one ([ADR 0002](docs/decisions/0002-the-shell-is-native.md)).

**alo OS Desktop** — the packaging for the Windows 10 fleet at scale — follows
once alo OS AI has customers, and inherits everything built here. It used to be
described as "the non-GPU SKU", which ADR 0007 makes wrong twice over: the CPU
is the *default* of the product being built now, not a stripped variant of it
arriving later, and a card is never what a person pays to get in. What Desktop
adds is breadth — a compatibility list, fleet packaging, machine generations —
and none of that is a different engine, a different agent or a different
promise.

## Reconciliation log

### v0.01 reads one phase at a time, 2026-10-03

The owner could not tell what was being worked on, and the file was the
reason. v0.01 grouped its promises by *does this need a screen*; the work
happens in the eight phases of `docs/autonomy/DELIVERY.md`; and across 1,600
lines a numbered phase was named three times. Two orderings, no map between
them, so *what do I finish to close phase 2* had no answer here.

Every promise is now under the phase that closes it, moved verbatim, with a
board at the top. Nothing was reworded and no box changed state — checked by
asserting each block appears exactly once in the rebuilt file and that the
count is 29 on both sides.

**Two numbers the board now admits rather than hides.** Nothing is whole and
nothing can be: every promise owes an *on the machine* half that only phase 8
may tick, so a reader watching the done column was watching something wired to
stay at zero. And 15 of the 29 carry no halves at all, so for half the release
this file cannot say whether the code is written — the canvas most of all,
whose crates are built and gated. Both are shown as what they are.

**What the two retired band headings said**, kept because the facts in them
outlived the grouping:

> Twelve capabilities. Each has its code finished, tested and gated on an ordinary
> laptop, and each is still owed the half only a machine can give it. **This band
> was not chosen line by line**: it is simply everything in v0.01 that a
> compositor is not required for, which is why it runs unbroken.

> Eight capabilities, with **the compositor protocol core now started**. The
> remaining machine work follows `docs/autonomy/DELIVERY.md`. The
> compositor is the one that matters most here, because sign-in, the overlay, the
> launcher, copy and paste and the workspace client all wait on it; the image is
> its own bring-up and waits on the certified machine.

> They were interleaved with the band above until this ordering was corrected,
> which made a completely consistent rule look like work being taken out of turn.

The GPU sentence from the second band moved to phase 7 with the promise it
describes, and the canvas background moved to phase 3 with the canvas.


### The gate is a check now, and it found six more things by being one, 2026-09-27

The eighth reading of this gate took a day and got four of its own eight refusals
wrong. Reading it a ninth time was never the answer: **every one of the things that
reading found is mechanically detectable**, and a person reading 92 promises is a
rule where a crate that fails the gate is a check.

So `crates/alo-reconciling` gained a second half. It already read every `[v0.01]`
promise against `docs/autonomy/evidence-it-boots-and-the-agent-acts.md`; it now reads this gate against
`docs/features.md`, against the plans, and against itself. Its header says which
finding specified each check, and `docs/autonomy/evidence-a-person-can-work-on-it-all-day.md` is the second
ledger — **92 entries for 92 promises**, one to one.

**What the checks found on the day they were written, none of it by reading:**

- **A box calling a finished task open.** *"Where is that file?"* said *one known
  limit, open as task 11*. Task 11 of `the-machine-measured-plan.md` — an
  index made whole for a folder larger than one walk — was done on 2026-09-14,
  thirteen days earlier. The limit is closed and the box now says so.
- **Two more wrong refusals, making six.** *The ordinary desktop* said **four of
  the applications do not exist** and that the choice between writing them and
  pinning upstream ones was *owed a decision*. *A web browser for the open web*
  said **no browser is pinned**. Both were written by searching `crates/` and
  `image/`. `crates/alo-software/shipped.toml` has pinned all seven since
  **2026-09-15** — Firefox 156.0, Dolphin 26.04.3 with its trash, Ark, GNOME Text
  Editor 50.1, Loupe 50.0, Papers, and Ptyxis 50.1 as a terminal `Shipped::decided`
  refuses to accept unless no agent can be granted it (ADR 0043) — each with a
  licence, a source and the version it was decided at, held by
  `crates/alo-software/tests/what_a_fresh_machine_has.rs` and explained in
  `docs/autonomy/updates/what-a-fresh-machine-has.md`. Two code halves are ticked and what is
  owed moves to the machine half, which is the honest place: nothing installs that
  list yet.
- **Seventy-four tasks whose status word their own body contradicted** — in six
  plans, across two releases and the supervisor's own, 32 of them in
  `the-executable-plan.md`. `SHARED_MAIN.md` had a rule telling every reader to
  route around them. `docs/autonomy/updates/seventy-four-tasks-that-said-ready-above-their-own-done.md`.
- **A conversion reporting a font nobody chose**, and **eight nested fixtures that
  had been failing rather than skipping on the machine that gates** — both found by
  running the gates rather than by reading them, both fixed, both written up.

**And writing the ledger made the same mistake five more times.** Five entries were
first drafted as *Shown by: nothing* — the lock-screen image, the dock's size, a
file manager, USB storage, a text editor and a terminal — and every one was wrong,
written from the crate whose *name* matched rather than the crate that held the
answer: `alo-appearance/src/lock.rs` has decided the lock screen's independence all
along, `alo-dock/src/layout.rs` sizes the dock and says in writing that the hiding
is the v0.5 part, and `alo-drives` reads the rented disk service. Each entry now
carries its own correction, because the pattern is the finding: **a negative claim
made from a search narrower than the claim.** It is the same error as all six
refusals, and it is why this is a crate rather than a ninth reading.

**What the checks are.** Seven, each named after the thing that specified it:
a half under the wrong promise; a promise with no box; a box denying work a plan
says is done; a status word its own section contradicts; a tier that disagrees
with the definition; a refusal a report contradicts; and a count that drifted.
Two of them are deliberately weak signals shown loudly rather than verdicts — the
refusal check cannot know whether a report is about the promise, and does not need
to: it only has to make somebody look before writing *nothing exists*.

**What they do not do** is read a plan's status to decide whether work is done.
That is the one thing this pass established twice and forgot twice. A status is
read only to find a disagreement with something else, and never as the answer.

### #185 left ADR 0067 half-implemented, main is red, and a ticked box was false, 2026-09-26

Found minutes after the reconciliation finished, by running the gates over a
one-file documentation change and reading a failure that had nothing to do with it.

**ADR 0067 decides**, in its own list of what changes: *`Token::Terracotta` stops
being a palette token and becomes **`Accent::Terracotta`**. The palette keeps six
colours.* #185 removed the token. **It never added the accent.**

Three consequences, two of them breaking `main` for every lane:

- **`cargo doc -D warnings` fails.** `alo-appearance/src/words.rs` links
  `[crate::Accent::Terracotta]`, which is correct per the decision and points at an
  item that does not exist. Fixed here as a code span naming what is owed, rather
  than by deleting a reference to something the ADR requires.
- **`alo-conforming` fails its own guard.** Clause 11.1.4.1 of EN 301 549 was met by
  `terracotta_on_cream_cannot_be_the_only_thing_saying_something`, which #185
  renamed to `deep_teal_on_cream_is_readable_and_still_not_a_signal_on_its_own`. The
  clause is still met, by the renamed test, and now says so. **That crate caught a
  name standing for a thing that no longer exists** — the same class as ADR 0068 and
  the same class as this pass's own worst mistake.
- **A ticked box in this gate was false.** *Making it yours* claimed *the accent set
  as working code: five hues*. `Accent::ALL` is `[Self; 4]`, under a doc comment
  that still reads *All five*. `docs/features.md` promises five designed hues and
  ADR 0067 requires five, so the tick is withdrawn until the code meets the promise.
  The gate goes from 25 to 24.

**What this says about the reconciliation is more useful than what it says about
#185.** A gate read by hand on a Saturday is true on Saturday. This box was true
when it was ticked, false within hours, and nothing would have noticed — the change
that falsified it touched neither `ROADMAP.md` nor `docs/features.md`, and passed a
review. Four accents where a promise says five is not a subtle fact; it is simply a
fact nobody was looking at.

The v0.5 ledger and the checks are the answer, and this is now part of their
specification: **a promise's count is a number a crate can hold to the code.** *Five
designed hues* against `Accent::ALL.len()` is one assertion, and it would have failed
in the change that made it false rather than in a gate run two days later that was
about something else.


### Four of the eight refusals were wrong, and why, 2026-09-26

Found within the hour, while listing the reports for the v0.5 ledger. Four
promises this reconciliation refused are built:

| refused as | actually |
|---|---|
| *Software* — "no portal backend service exists" | `alo_portals::serving::Backend::serve_on` owns `org.freedesktop.portal.Desktop` on a session bus. Applications plan task 5, done 2026-09-15 |
| *Input* — "no touch gesture is read" | hands-on plan task 5, done 2026-09-18, with `alo-shell/src/desktop_swipes.rs` under the shell plan's task 10 |
| *EN 301 549* — "not assessed" | `crates/alo-conforming`, **46 clauses of V3.2.1**, access plan task 4, done 2026-09-17 |
| *Settings* — "the one place does not exist" | `alo-shell/src/settings_*.rs` and `nested_settings.rs`, shell plan task 6, drawn 2026-09-16 |

**All four were negative claims, and every one came from a search narrower than
the claim.** *No backend exists* rested on grepping `org.freedesktop.impl.portal.*`
and never `org.freedesktop.portal.*`, in a crate whose `serving.rs` was never
opened. *No gesture is read* rested on reading one file, `chords.rs`, finding
keyboard chords, and never grepping for *swipe*. *Not assessed* was written without
searching for the standard's own number. *Settings is not drawn* was written without
opening `the-shell-plan.md` at all.

**`the-shell-plan.md` is the instrument that was missed: seventeen tasks,
sixteen done, and it draws almost every surface this gate calls owed** — the
sign-in screen, the egress indicator, the sentence a person approves, the record
window, the ordinary desktop, Settings, the status area, the lock screen, a dock on
each display, dividing and gestures, notifications and the in-use indicator, the
accessibility tree, and the recovery screen. A reconciliation that never opened it
was reading the release with one eye shut.

**The sharpest part is that the method was already known to be broken.** This same
pass had established, twice, that plan status lines lag published work — and then
used plan statuses and narrow greps to justify *negative* claims, which is the one
direction where a narrow search is fatal. A positive claim from a narrow search is
merely incomplete; a negative one is false. *Nothing matched my grep* was recorded
as *nothing exists*.

And `docs/autonomy/updates/` is the index that would have caught all four. It was
read for the first time an hour later, for a different purpose, and answered
immediately — a report named `the-portal-backend-on-the-session-bus.md` had been
sitting in it for eleven days.

**What this argues for is the check, not more care.** Four hundred reports and
seventeen plans cannot be held in a reader's head, which is the same argument
`crates/alo-reconciling` already makes about 41 promises. A refusal should have to
name what it searched, and something should be able to disagree with it. The ledger
being built next is where that goes: an entry claiming a promise is wholly owed, in a
repository that holds a report about it, is a disagreement a crate can find.


### Settings and the installer, reconciled — and the gate is read, 2026-09-26

The last two promises, and both are grouped boxes over many things.

**Ticked, code half: *Settings, as one place*.** All nine areas are decided, each
in its own crate — network, display, sound, printers, storage, keyboard, accounts,
privacy (the grants a person can see and revoke), updates. ADR 0038 gives each file
to the crate that declares its shape, and the settings plan is 7 of 7.
**The machine box says the sharper thing:** nine crates are nine models, and the
promise is *not a scattering of dialogues a person has to know*. **The one place
does not exist** — a person cannot open Settings on any machine today. What is
ready is everything it would contain.

**Refused: *Installer*.** Fifteen of twenty tasks are built. The five that remain
are not all waiting on a machine, which is the finding: **task 7, *Replace
Windows, the road with no way back*, is `ready` and unstarted, and it is code**;
and **task 20, *a download that stops arriving ends the install*, is finished and
held off `main`** until task 4 lands, so the gate cannot count it and should not.
A promise on the critical path for every on-the-machine box in v0.01 has one
unstarted code task and one finished one that nothing can see.

### Updates, recovery, the language and undo, reconciled, 2026-09-26

Five promises, none of them split before. **Four ticked, one refused**, and the
refusal is the one this project has been most careful about.

**Ticked, code half:** *Recovery and rollback screen* — going back to the build
before, and the decisions such a screen draws. *Atomic updates with rollback* —
what is ours of it, the atomicity itself being `bootc`'s and inherited. *Updates
that never interrupt* — `alo-keeping-up`'s `never.rs`, the three things applying an
update may never do as a **closed list rather than a habit**: restart the machine,
close an application, interrupt the person, each refused with its own sentence.
*The agent answers in the language it was asked in* — `alo-instructing`, and the
language is the **question's**, not the shell's, because answering a German
question in English is the machine deciding which language somebody thinks in.

**Refused: *Undo what the agent did*.** Everything around it is built and it
cannot happen. ADR 0045 settles what undoing rewinds to over six accepted terms and
an amendment; the window, what can and cannot be undone and why, the record entry an
undo writes, the two privileged units that remove what it kept, the one act a person
approves to forget it, and the pane they read it in are all there — four tasks and
four reports.

**What is missing is the bracket.** `alo-keeping-up/src/undoing.rs` says it in its
own words: *on a machine, every one of these three answers not yet on this machine*.
Nothing snapshots a folder before a turn changes it, because ADR 0045's sixth term
puts the filesystem at install and **installer task 11, `btrfs`, has not landed**.

That refusal is *correct behaviour* — every verb says so honestly rather than
pretending — and it is not the promise. It is worth being exact about the shape,
because this is the most decided, most argued, most thoroughly built thing in the
release that a person still cannot do.

**And a second plan's statuses lag its work, ten tasks deep.**
`the-machine-keeps-itself-plan.md` shows tasks 1 to 6 among ten reading
**ready**, in a plan whose task 15 was finished today and whose task 14 is marked
done. Five of those six have **published reports**:
`what-an-update-is-and-may-never-do.md`,
`an-update-applied-and-the-same-machine-afterwards.md`,
`back-to-yesterdays-machine.md`, `undo-what-the-agent-did.md`,
`finding-out-there-is-an-update.md`. Task 5 alone has none and may genuinely be
open.

With the documents plan's four, that is **two plans and fourteen tasks** whose
status lines are behind their own published evidence. It is the same failure as the
gate's, one level down, and it is why the gate could not be read from the plans: the
plans are not a reliable index of themselves. Neither plan is edited here — they
belong to other lanes — and both are named for those lanes to correct.


### The desktop, capture, input and access, reconciled, 2026-09-26

Six promises, none of them split before. **Three ticked, three refused.**

**Ticked, code half:** *Capture* — screenshots, annotation (`marking.rs`),
recording with audio, sharing a call, and `alo-in-use` for the indicator over
**whatever** is using the screen, camera or microphone including ours. *Divide the
screen* — halves and quarters, held while a person works, remembered per display.
*Access* — the AT-SPI tree the agent uses being the one a screen reader uses,
high contrast, the magnifier as a kept setting, and keyboard-only operation walked
with the screen off. Three complete plans behind them, 7 of 7 each.

**Refused: *The ordinary desktop*.** The decisions are all there — notifications,
file associations, archives recognised, USB storage as the broker's two verbs,
trash as one of `alo-by-hand`'s plain ways. **A file manager, a text editor, an
image viewer and a terminal are none of them anywhere**: no crate is one and
`image/Containerfile` installs none. Four of ten clauses have nothing behind them,
and this line promises applications a person opens rather than only the machinery
under them. What makes it worth saying in the box: *nothing here is owed to a
machine — it is owed a decision*, whether alo OS writes them or pins upstream
ones.

**Refused: *Input*.** Virtual desktops, keyboard layouts, dead keys, the compose
key and input methods are built. **Gestures are not.**
`alo-desktops/src/chords.rs` is switching desktops *from the keyboard* — keyboard
chords, not touch — and nothing here reads a touchpad gesture. Drag and drop and
context menus are the compositor's and sit in the machine half honestly; a gesture
has a decision behind it that would live in a crate, and there is none.

**Refused: *Accessibility: EN 301 549 conformance on the shell*.** The tree, high
contrast and the keyboard-only walk are the work conformance is measured *over*;
nothing has been measured against the standard's clauses. A conformance claim is an
assessment rather than a crate, and the box now says that rather than sitting
blank next to three crates that look like it.

**The rate of refusal is the useful number from this group.** Three subject areas
whose plans are all finished, 7 of 7, and half their gate promises cannot be
ticked — because a plan finishing means its tasks are done, and a promise is met
when every clause of it is. *Capture* names five things and has five; *Input* names
six and has four. Nothing about the plans is wrong; the gate is simply a different
question, and this is what asking it looks like.


### Software, and what opens a file, reconciled, 2026-09-26

Five promises read, four of them never split before. **Three ticked** and **two
refused**, and the two refusals are the point of the group.

**Ticked, code half:** *`.docx`, `.xlsx`, `.pptx` open*; *Printers, solved*;
*"I can't open this file" — converted, or plainly explained*.

**Refused: *Software*.** Five of its six clauses are built — installing, updating
and removing an application; the one grant list, which is `alo-capability` with
ADR 0040's closed facilities and a grantee that is an agent *or* an application;
secret storage; session management; corporate proxy support. **The sixth is not.**
`alo-portals` judges a portal request and says of itself *this crate is that
sentence as a type* — and there is **no backend service at all**: no binary, and
nothing in `crates/` or `image/` implementing `org.freedesktop.impl.portal.*`. An
application on a real machine would have nothing to talk to.

**This is the promise that was assumed done and is not**, and the two halves of
how that happened are both recorded above. The cut left `alo-strings`' ticked box
under this line, so the gate read *Software* as delivered; and nobody had read the
line against its six clauses, so the missing sixth had never been noticed. A
corrupted instrument and an unread one, hiding the same gap from two directions.

**Refused: *A web browser for the open web*.** The policy is built — `alo-software`
on what a web address is, which application opens it, and the open-with judgement —
but the promise is *a pinned upstream one*, and `image/Containerfile` installs no
browser. Pinning one is image work, which is code rather than a machine.

**And a plan's status lines lag its own work, four tasks deep.**
`documents-and-paper-plan.md` shows tasks 1, 3, 4 and 5 as **ready** while
tasks 7 and 10 — which *depend on* them — are done. All four have **published
reports** in `docs/autonomy/updates/`, and `alo-printing`, `alo-opening` and
`alo-converting` are 50 source files between them with no `todo!` and no
`unimplemented!`. The work is done and the plan says otherwise.

The plan belongs to the documents lane, so **its statuses are not edited here** —
the gate is what this reconciliation was asked to fix, and the evidence the gate
needs is the reports and the code, which stand on their own. It is named for that
lane to correct: tasks 1, 3, 4 and 5, each with its report already published.


### The network and the broker, reconciled, 2026-09-26

**Ticked, code half:** *Machines find each other on a local network, with
pairing*, and *System verbs through the privileged broker*, which was never
split and is now.

**The finding here is the opposite of the last group's.** *Machines find each
other* read **"Most of it, and not whole"**, and named what was missing: *the
person's door to propose, confirm and revoke, and a pairing that outlives a
restart — task 12 of `the-local-network-plan.md`, **open***.

That task was **done on 2026-09-14**. Twelve days of finished work recorded in
the exit gate as missing, in a clause precise enough to sound authoritative —
naming the plan, the task number and the two capabilities. Anybody planning
around the gate would have read local-network pairing as unfinished, and there
are 2,365 lines across four files and a published report saying otherwise.

Verified rather than taken from the plan's status line: `alo-protocol`'s four
requests and four answers on the person's door, `alo-agentd`'s door against the
one lock, `alo-nearby`'s pairings as written down, and
`/var/lib/alo/pairings.toml` in `alo-remembering` for the restart.

**A stale gate misleads in both directions**, and this pass has now found one of
each — a tick standing for work that was not there (the cut's `alo-strings` box
under *Software*), and an explicit denial standing over work that was. Neither is
dishonesty; both come from nobody reading the instrument for a fortnight.

**The broker's code half** is tasks 1 to 8 of the broker plan: a closed, typed
list of thirteen verbs, each taking an identity something else reported rather
than a string somebody composed, the broker holding no capability itself, and the
four `alo-changing-*` surfaces a person reads when each answers. Its task 9 —
*the three promises only a chip can keep* — is blocked on a certified machine and
belongs to the machine half, which is where the box now says it is.

**Re-checked rather than trusted:** *Zero inference egress over a working day*
was already ticked. Its box names `alo-asking`'s `a_day_that_never_left.rs` and a
report; both exist, the test carries five cases, and the tick stands.


### The session and the displays, reconciled, 2026-09-26

The first subject group read promise by promise, against the plan that answers
it — `the-session-and-the-displays-plan.md`, finished 14 of 14.

**Ticked, code half:** *Lock screen, suspend and resume*; *Multi-monitor,
scaling, hotplug*; and *Night light and display colour*, which had no box at all
until this reading. Each names its crates and its tasks, and each was checked
rather than inferred from the plan being finished: `TheMachinesLogind::sleep`
really calls logind's `Suspend` over the system bus, `alo-displays` really tells
two identical monitors apart over the whole set, and night light really works the
sun out on the machine from a latitude. No `todo!`, no `unimplemented!` in any of
the five crates.

**Not ticked, and now said in the box rather than left blank:** every machine
half. **No lid has ever closed** and no screen has been plugged into anything;
every suspend, resume and hotplug in this repository is a stand-in recording what
alo OS would ask of the base. The plan says so itself, and it is the distinction
the two boxes exist for.

**Three promises `docs/features.md` makes had no box in this gate.** That is the
eighth, ninth and tenth time — `crates/alo-reconciling`'s own header records six
found one at a time for v0.01, and twice the reading believed it had found the
last.

- *Night light and display colour* — **built**, with a task, a report and some
  1,600 lines across six files, and no box to tick. Work finished and invisible
  in the instrument, which is the opposite failure from an untrue tick and just
  as misleading to somebody planning.
- *The dock's size, and whether it hides when a window needs the room* and *Per
  display, so the dock can sit along the bottom of the laptop and down the side
  of the external screen* — given one box between them at the time of this pass.
  `alo-dock` holds one edge for the machine; the promise needs one per screen.
  *This read **not built** for both. It was already untrue of the first when it
  was written — the box above said in the same document that the size is there
  and held by its own tests — and the two were separated into boxes of their own
  on 2026-09-27. Corrected 2026-09-30: the size is built, and the hiding is
  built except for a caller that computes `TheRoom` from real windows. **A
  document that contradicted itself two thousand lines apart**, which is the
  same fault as `docs/features.md:421` refusing a feature the line three below
  it keeps.*
  *That correction itself said **only the per-display promise is unbuilt**, and
  that was wrong in the way this whole entry is about. The per-display promise
  is not unbuilt — it was **built, and then withdrawn** by ADR 0076, and calling
  it unbuilt asks somebody to build a thing this repository decided not to have.
  Corrected again the same night, twenty minutes later, by the lane that wrote
  it.*

**And the arithmetic that would have caught all three did not exist for v0.5 when
this pass was made.** `crates/alo-reconciling` reads every `[v0.01]` promise out of
`docs/features.md` and fails the gate when the ledger in
`docs/autonomy/evidence-it-boots-and-the-agent-acts.md` disagrees — a promise no entry is about, an entry
about a promise that is gone. Three found in the first group of a by-eye pass is
the expected rate, not bad luck.

*This paragraph ended **there is no `evidence-a-person-can-work-on-it-all-day.md` and nothing reads the 92
`[v0.5]` promises**. True when written; false since. The file is 92 entries for 92
promises and `every_v0_5_promise_is_reconciled_against_evidence_that_runs` gates on
it — as this document says in two other places, where it calls that ledger the
other half of the definition and the check a check rather than a reading. **A
document contradicting itself about whether its own instrument exists**, with the
stale half reading as present tense.*

*It was read as current on 2026-09-30 and repeated in two of this lane's own commit
messages, which is how a stale sentence in a plan becomes a stale claim in a
record: read, believed, repeated. Corrected the same night by the lane that
repeated it. The gap that remains is narrower and real: nothing compares a
withdrawal recorded in `docs/features.md` against an open box here — which is what
`withdrawals_left_open` was written for, after this document asked a lane to build
a promise ADR 0076 had withdrawn.*


### The v0.5 cut left four boxes behind, and two ticks on the wrong promises, 2026-09-26

**Found while reconciling the v0.5 gate**, which is the first time anybody has read
it box by box. The cut to a developer preview (#162) moved nine promises to v1 by
deleting nine parent lines and adding nine new ones there. Two of those nine had
sub-boxes, and a third had a body that ran onto a second line. **Only the parent
lines moved.** What stayed behind, in v0.5, was:

| stranded | what it was | where it then appeared to belong |
|---|---|---|
| 1 line | the tail of **Devices** | *Software* |
| 2 lines, `- [x] The code`, `- [ ] On the machine` | **Language** (`alo-strings`) | *Software* |
| 2 lines, `- [x] The code`, `- [ ] On the machine` | **One GPU box serves the office** | *Machines find each other* |

Markdown does not mind. A reader does. *Software* had **no code box of its own
before the cut and none after it**, and what the gate showed under it was
`alo-strings` ticked — so the list claimed the sandboxed-application work was built.
*Machines find each other* appeared to carry four boxes, one of them a tick
belonging to a promise that is now in v1.

So the gate read **8 of 49**. Four of those boxes were not v0.5's and two of the
eight ticks were not either. It reads **6 of 45** now, and the difference is not
progress in either direction — it is the instrument having been wrong.

The v1 section said *nothing was deleted — each promise below keeps its words and
its boxes*. That was the intention and not what happened: two promises arrived in
v1 stripped of the evidence that their code is finished, so **v1 under-reported at
the same time as v0.5 over-reported**. Both halves are repaired — the blocks are
moved under their parents in v1, with their ticks — and that sentence is now true.

**The lesson is about the shape rather than the mistake.** A promise and its boxes
are one thing in meaning and several separate lines in the file, so moving a promise
by cutting its first line looks complete and is not. Anything that moves a promise
between milestones moves the whole block, and **the count of boxes before and after
is the cheapest check that it did**: 58 before the cut, and it should have been 45
after rather than 49.


Each entry records what a contributor's report claimed and what this file
accepted from it — including, deliberately, what was *not* independently
verified. They are newest first and they are not deleted: a note saying a
claim was unverified is the note somebody most wants a year later.

Native reader state (2026-09-09): whole-name page selection is now bound to one
live strip publication, with stale/foreign/retired readers refusing permanently.
This is a complete reader-state component; externalized position wording, input
navigation and transactional reader composition remain next. No feature tick.
Evidence: `docs/autonomy/updates/mapping-bound-native-name-readers.md`.

Contributor reconciliation (2026-09-09): machine-description format 2 now loads
inference policy and retains owner-based attribution, with invalid rules refusing
startup. This supersedes the earlier production-no-bound limitation below.
`docs/autonomy/updates/an-organisations-rule-off-a-disk.md` reports 134 passing
workspace binaries and targeted mutations without exact commands. Startup's bound
handoff remains inspection-only, person-owned disk evidence depends on runner UID,
and alo-image still reads only unmanaged format 1. No broader policy/release tick.
`docs/autonomy/updates/a-loop-that-chose-an-audit-heading.md` reports six selection
tests: only headings inside Tasks count, and scheduled work is skipped. No ready
backend plan entry is not a release-completion verdict.

`docs/autonomy/DELIVERY.md` orders the Linux, compositor, session, agent and image
work and the final physical acceptance. Each completed step is gated and pushed;
these checkpoints do not reduce release scope or discharge hardware obligations.
The owner's direct-to-main collaboration policy is in
`docs/autonomy/SHARED_MAIN.md`: separate checkouts, pull before each task,
integrate concurrent commits and recheck before pushing.
Concurrent development approved 2026-09-09: desktop and Claude may work in
separate checkouts at once; existing per-test kernel locks serialize shared
kernel fixtures. This supersedes the temporary single-workstream restriction.
A 12 GiB C: preflight reserve still guards new tasks and each gate phase.
Repairable desktop worker/gate failures now enter bounded diagnosis and repair
of the same unfinished task, then full verification again before publication.
Safety/authority handoffs and exhausted recovery preserve work. Details:
`docs/autonomy/updates/repairing-an-unfinished-desktop-task.md`. Backend supervisor
305cab1/6704741 also add live status, C: reserve and an OS-held Windows lock;
these development safeguards do not move release requirements.
Desktop recovery (2026-09-09): restored missing bpffs during a verified idle
handoff and integrated the preserved label-rendering commit with current main.
An owned WSL stdin lease now spans worker/Windows/Linux/publication phases;
no automatic mount, service or WSL restart is introduced. Combined-tree recovery
verification and clean-tree loop restart are tracked in
`docs/autonomy/updates/keeping-ubuntu-active-through-desktop-verification.md`.
Credential reports `connections-come-and-go.md` and
`a-key-over-a-verified-connection.md` under `docs/autonomy/updates/` now establish
fixture connection lifetime/concurrency and authenticated daemon HTTPS under
test trust. Real-session logout remains session-integration work; no release
checkbox moves. Subsequent `what-the-server-saw.md` (5e3a66b) supplies separate
untrusted-issuer/identity rejection with server-side handshake/application-data
instrumentation, a positive control and cross-thread test-trust isolation. This
passed in the complete combined-tree recovery gates. All Windows/Linux workspace,
rustdoc, BPF and label/control/nested graphical checks passed on 5e3a66b plus
the preserved labels and lease fix; normal publication and clean-tree restart
follow. No feature/release checkbox is promoted by that development evidence.
Contributor reconciliation (2026-09-09): policy-before-credential ordering and
explicit organisation/personal attribution are implemented; production supplied
no bound at that checkpoint (superseded by format 2 loading above). Pre-turn
refusal recording is now implemented, with persisted
response/record agreement and write-failure tests; see
`docs/autonomy/updates/recording-a-question-nobody-was-asked.md`. Contributor
mutation evidence has no exact command/results listing; settings/release remain
unchecked. `docs/autonomy/updates/an-administrator-set-that-rule.md`.
Company-managed cleanup belongs to the company administrator. Details:
`docs/autonomy/updates/storage-aware-desktop-loop.md`. Release scope is unchanged.
Recovery verified (2026-09-09): C: had recovered to 82.3 GiB at restart review;
the cause was not measured by this worker. The preserved painter, smaller build
profiles and updated supervisor passed all combined-tree publication gates, the
supervisor's 17 tests and full-frame graphical checks. Normal publication and
clean-tree restart follow; no further cleanup is requested. Historical
cleanup evidence: `docs/autonomy/updates/reclaiming-development-storage.md`.
Current coordination: `docs/autonomy/updates/concurrent-development-with-shared-kernel-tests.md`.
New work uses descriptive task names and individual reports. Only the integration
owner consolidates those reports into this roadmap and the shared progress files;
historical queue identifiers remain secondary cross-references.

Credential continuation reconciled 2026-09-09 from `8096910` and
`docs/autonomy/updates/a-real-keyring-answers.md`: an isolated Secret Service
fixture demonstrates DH retrieval, Missing and schema isolation (also passed in
combined-tree validation here). The later `9109875` and
`docs/autonomy/updates/the-four-refusals-against-a-real-store.md` add real
Locked/Denied evidence and correct Denied classification; its combined re-gate
passed. `c4e20c7` and `docs/autonomy/updates/a-bus-with-nothing-on-it.md` subsequently
add live empty-bus Unavailable evidence and avoid stacked absent-service timeouts;
that combined re-gate passed. The report
`docs/autonomy/updates/the-daemon-asks-for-the-key.md`, reconciled 2026-09-09,
adds production daemon lookup, four distinct refusals and hermetic test defaults.
It corrects the earlier environment assumption: a session keyring was activated
on the build host. The report lists no exact commands/results, so no additional
executed gate is claimed here. End-to-end daemon retrieval, authenticated HTTPS,
lifetime/concurrency and logout remain open. No keyring or provider-completion
checkbox is moved.

Shared credential fixture report reconciled 2026-09-09:
`docs/autonomy/updates/one-keyring-fixture-two-crates.md` moves the isolated
real-store fixture into a dev-only crate and adds dependency/image guards and
kernel-supervisor rename accounting. Contributor reports eight real-keyring and
nine unit tests passing, without exact commands; initial guard mistakes are
recorded in the report. No independent credential/tooling rerun is claimed here.
Production credential architecture is unchanged. Authenticated daemon HTTPS
remains Claude's next task; no feature or release checkbox changes.

### Credential contributor reconciliation, 2026-09-09

`docs/autonomy/updates/the-daemon-fetches-and-connects.md` records real-keyring
end-to-end daemon no-provider/no-fallback checks for four refusals and a connection
to only the chosen provider after key retrieval. The report supplies no exact
commands or numeric test results; these are contributor claims, not independent
checks in the native-label task. Authenticated HTTPS key delivery is unproved,
blocked on the report's trust-anchor decision. No machine-store or extra-root
change is authorized by this reconciliation. Claude retains connection lifetime,
concurrency/logout work; no provider/keyring or release acceptance box moves.

Credential reports reconciled 2026-09-08: ADR 0022 is accepted and amended to
`secret-service` over explicitly addressed `zbus`; the old libsecret dependency
and binding decision blockers are superseded. Synthetic endpoint routing,
no-connect refusal, settings redaction, eight bus/refusal tests, protocol shape
and intended/decoy listener checks are contributor evidence, not rerun here.
Real-store states, authenticated HTTPS through the daemon, connection lifetime,
concurrency and logout remain unverified. Claude reports needing a running Secret
Service fixture. Desktop sign-in/session integration and the image's Secret
Service package/unit remain scheduled in phases 4/7, with configuration in phase
5. Separate-user access still needs real login evidence; a compromised daemon
can retrieve keys. ADR 0017 permits outbound bus access; ADR 0021 remains proposed.
No store/portal tier is moved and no release gate closes. Exact source reports
and superseded claims: `docs/autonomy/updates/interactive-window-movement.md`.

Three-primary-source direction reconciled 2026-09-08 from
`docs/autonomy/updates/three-primary-model-choices.md`: Local models, Your own API
provider and Alo form the main choices; no-agent opt-out remains and paired-machine
placement is undecided. Advanced privacy settings are separate. Documentation-only
diff-check evidence; no runtime verification, enforcement change, release tick or
promotion of Alo hosting's later-release tier. ADR 0021 remains proposed.

Model-choice gap coverage reconciled 2026-09-08:
`docs/autonomy/updates/model-choice-and-what-alo-can-verify.md` records two
production Service-path gap tests and contributor-reported Linux/BPF gates.
The forwarding-service privacy gap remains open. ADR 0021 is still proposed;
its D1/D4 recommendation is not acceptance. A future verifiable restriction
requires runtime supervision regardless of ownership; that mechanism remains
unimplemented. Paired-machine configuration is still unreachable, and no scope,
runtime policy or release checkbox changes follow from this report.

## The gate, read

It read **8 of 49**. It reads **27 of 96**.

Every one of the 32 promises carries both boxes; **27 of them did not before**, and
a single box had been letting *it compiles* be read as *it works*. No
on-the-machine box is ticked and none could be — the first physical install is
Friday.

**What ticked: 27 code halves.** What did not, and why, in the box rather than
blank: *Undo what the agent did* (built all round and waiting on `btrfs` at
install), *The dock's size and whether it hides* (the size is there, the hiding has
no code and `layout.rs` says so where it would go), *Installer* (one unstarted code
task, one held), and *Making it yours*, whose tick was **withdrawn** when
`Accent::ALL` turned out to have four hues against a promise of five.

**And the thirty-second promise is one of the thirty-first split in two.** *The
dock's size, and per display* was one box over two `[v0.5]` lines, which is the
grouping this gate does everywhere and the thing that makes it uncheckable
promise-by-promise. On 2026-09-27 one of the two was paid — the dock sits per
display now — and the other was not, so the box had to become two before either
could be true. That is the argument for each box naming the promises it answers,
made by a box rather than in prose.

**Six were refused and the refusals were wrong.** The portal backend, touchpad
gestures, EN 301 549 and whether Settings is drawn were called missing on
2026-09-26 and all four exist. Two more were found on 2026-09-27 by the checks:
*A web browser* said **no browser is pinned** and *The ordinary desktop* said
**four of the applications do not exist** and that the choice between writing them
and pinning upstream ones was owed — and `crates/alo-software/shipped.toml` has
pinned all seven since **2026-09-15**. Every one of the six was a negative claim
made from a search narrower than the claim. The entries below say what caused it.

**What nobody had counted, and now cannot go uncounted.** The cut left four boxes
and two ticks on the wrong promises. Promises had no box at all. The gate denied
twelve days of finished pairing work by task number, and thirteen days of a
finished index. Seventy-four tasks across six plans read `ready` above their own
`**Done,` marker. **The arithmetic that catches all of that now exists for this
release too**: `docs/autonomy/evidence-a-person-can-work-on-it-all-day.md` is 92 entries for 92 promises, and
`crates/alo-reconciling/src/the_gate.rs` holds the checks, five of them armed
against these documents in the gate.

**And one thing it still cannot check.** Whether a *box* covers a *promise* is a
judgement this gate makes in prose — 31 boxes over 92 promises — and no
word-matching rule answers it: one setting reported 3 promises with no box and
missed real ones, another reported 69 of 92. The answer is for each box to name the
promises it answers, which is a change to this document's shape.
`docs/autonomy/updates/the-gate-is-a-check-now-and-what-it-cannot-check-yet.md` makes the case.

