# Changelog

What changed, in words a person outside this repository can read. Written
while the knowledge is fresh, not reconstructed at release time — newest
first.

A line here describes what somebody can now do, or what stopped being
wrong. "Refactored the grant store" is not a changelog line; "a revoked
grant now takes effect immediately instead of at the next sign-in" is.

---

## Unreleased

- **alo checks that the application you asked for arrived.** After installing an
  application from the catalogue, alo checks its exact identifier in the
  installed list before reporting success. If that check fails, the same
  approval cannot install it again.

- **You can give alo a folder until you take it back.** Settings asks how long
  when you give it one, and the answers are *for an hour*, *for a day*, *for a
  month* and now **until I remove it**. Nobody has to come back every month to
  hand over the same folder again.

  *It is the last of the four rows, not the first, and the ring still lands on
  the shortest.* A grant that never ends is the one somebody forgets, so
  reaching it is a deliberate move rather than the default.

  *And it is the one row on the list that says what it is.* Beside it you read
  **until you remove it** where the other grants show a length of time, because
  this is the one grant that cannot protect you by running out — being easy to
  find is all the protection it has.

  *What was wrong and is fixed in the same change:* a grant with no end **did
  not appear on the list at all**. The machine honoured it, kept it across
  restarts, and showed you nothing to take it back by. It is written up in
  `docs/misreadings/a-none-that-meant-two-opposite-things-hid-a-grant.md`,
  because the mechanism is one anybody could walk into: the question *how much
  longer has this got* answered *nothing* both for a grant that had run out and
  for one that never would.

  *Asked for by the owner:* "I can give an agent full access or remove it but
  there is no time limit … we should add where the user can put so as he does
  not need to come back every one hour or month to change." ADR 0001 is amended
  to match, and *grants expire by default* still stands — the default is a
  length.

- **You can open a terminal.** `Ctrl`+`Alt`+`T` — the chord GNOME, Ubuntu,
  Cinnamon and Xfce all use, so the habit you arrive with works. Press it twice
  and you get two terminals, which is what every other system does.

  *This was promised and unreachable.* A terminal has shipped in the image and
  installed itself at first boot for some time, and **no road led to it**: it is
  not one of the three applications a fresh machine puts on the Dock (Files,
  your browser, Settings); an application that is neither pinned nor open is not
  on the Dock at all; the Dock's *More apps* overview is for things pinned or
  currently open rather than everything installed; and no shortcut opened one —
  **zero**, against eight shortcuts that open something. So the terminal was
  installed on every machine and openable on none.

  *It is a person's road and only a person's. The agent has no verb for it,
  nothing of it is on the list of things an agent may do, and no path leads from
  a model to it.*

- **`Super`+`A` brings up alo.** The key with the Windows logo on it, and `A`.
  It puts the cursor in the Dock's field, so the next thing you type is a
  request.

  *The chord shipped, was bound, was given words and was translated, and
  pressing it did nothing at all.* Not "did the wrong thing" — nothing, exactly
  as if the key were unbound.

  *What is not built yet: alo does not yet appear **over** the window you are
  looking at. The design calls for that, and the field at the bottom edge is
  what exists today.*

- **The Dock's *Show all* now lays every open window out, which is what it is
  for.** Pressing it used to do nothing — worse than nothing: because the
  control gave no answer, the press fell through to the desktop underneath and
  **moved your view**, so somebody aiming at a control got a canvas that jumped.

  *The behaviour was built and working all along, reachable by a keyboard
  shortcut. What was missing was the join between the control you can see and
  the thing it names. It went unnoticed because two different things in this
  system are called "show all", and every search for the name found the one that
  worked.*

  *The **History** control beside it still does nothing, and that is a different
  kind of gap: nothing on the machine records what you did before, so there is
  nothing yet for it to open.*

- **The list of what is built is honest about the Dock's overview again.** The
  feature list said the application grid, its search field, the window picker,
  every keyboard route and `Escape` were **not built**. All five are built and
  reachable. A stale "not built" is how work gets done twice, and this one nearly
  managed it.

- **A developer who opens the terminal can clone and build.** `git`, `gcc`,
  `g++`, `make` and `pkg-config` are in the image, so the first thing somebody
  tries on a new machine — clone a repository and build it — works without
  installing a toolchain first.

  *Said plainly because the history does not say it: this landed inside the
  change whose subject is about choosing a language before sign-in, by
  accident, and that commit's message does not mention a toolchain. Measured
  2026-10-14, before the fix: the image recipe named `git` **nowhere**, and
  `gcc` only inside a build stage that does not reach the finished image.*

  *And now something checks it on every build.* The check that was there asked
  three of the five tools whether their file existed and only asked `git` to
  run; `g++` and `pkg-config` were not named at all, because the packages that
  carry them are spelled differently from the commands a person types. All five
  are now **started** during the build, so a tool whose libraries are missing
  fails the build instead of shipping, and a test holds that check in place.

- **You can ask alo to open an application, bring it to the front, or close
  it.** The four application verbs had been written down, worded, published for
  other people to build against, and offered to nobody: nothing on a running
  machine could carry one out. Three of them now can. *Closing **asks** — the
  application may put up its own "save your changes?" and you answer that;
  nothing is killed. Opening something already running brings it forward rather
  than starting a second copy, and bringing an application to the front brings
  the window you last used, not an arbitrary one.*

  *The fourth, putting a window somewhere on the screen, is **not** offered yet
  and that is deliberate: there is nothing behind it, and a verb you could
  approve with nothing behind it would be an approval that did nothing. It
  arrives when where-a-window-goes has one answer again.*

  *Not yet seen on a real machine: every test of these uses a stand-in for the
  compositor, because the real one needs a display. The three verbs have never
  opened an actual window.*

- **Ask alo to do something and it does it, instead of stopping at the first
  wrong guess.** Until now a request like *rename the March invoice* produced a
  perfectly valid request and nothing else: the machine would work out what to
  do and then stop. Three things were in the way and all three are fixed.

  **You are no longer shown a sentence about a file that is not there.** A model
  asked to rename `march.pdf` would sometimes ask for `March-invoice.pdf`, and
  the sentence you were given to approve named a file nothing was at. The
  machine now checks that every path a change names is really there *before* the
  sentence reaches you — so what you read is about something, and the agent is
  told it guessed while it still has tries left.

  **A refusal now teaches it instead of ending the turn.** Being told *there is
  nothing at that path*, or *nobody granted that folder*, used to end the
  request. It is now one step of several, so the agent corrects itself and
  carries on — bounded, so a model that asks for the same forbidden folder eight
  times gets eight refusals in the record and a turn that ends saying it got
  nowhere.

  **And a mangled answer is treated as a mistake rather than as prose.** An
  answer that was nearly right used to be read as though the agent had replied
  in words and the turn finished. It is now a correctable step.

  *What has not changed: a change still waits for you. Every one of these is
  about the request that reaches your approval, not about anything happening
  without it.*

- **A model answered by a provider is held to the shape its own API accepts.**
  A model running on your own machine is held to a shape by the runtime; one
  answering from a provider was held to nothing, so a malformed answer had to be
  read out of prose. The request now carries the shape, so the provider refuses
  a wrong answer before it reaches us.

- **The keyboard in front of a machine can change while it is running, and a
  machine reads the keyboard it has instead of being told it is British.** The
  layout was fixed in a file written once and the same on every machine ever
  built, so somebody on a French or German keyboard typed their password through
  a British one — and nothing on a running machine could change it. A machine
  now reads `/etc/alo/keyboards.toml` first, every held key is released before
  the layout changes, and the old answer stays only for a machine nobody has set
  up yet. *Tested by what a key produces rather than by a call returning
  successfully: key 16 is `q` on a British keyboard and `a` on a French one, and
  key 44 is `z` on British and `y` on German.*

- **Pressing a window in the Dock reaches that window, and not the one after
  it.** Windows were numbered by their place in a list, so closing one
  renumbered the rest — and a press drawn for the second window could reach the
  third. Each window now keeps a number of its own for as long as it is open.

- **Settings opens on a signed-in desktop, takes the keyboard while it is
  open, and closes when you press Escape.** The window itself was finished
  some time ago and nothing on a running machine ever built one, so every
  sentence it can say was reachable by a test and by nobody else. Pressing the
  shortcut now opens it; the arrows move through it and Enter chooses, and
  while it is open the application behind it hears none of those keys — the
  pointer still reaches that application as it always did. Two things a change
  made in it reach past the window straight away rather than at your next
  sign-in: **a keyboard shortcut you rebind is in force on the next key you
  press**, and **revoking what an agent may reach is told to the service that
  is enforcing it**, instead of being written to a file the running service had
  already read.

- **A window can be put aside even when the application it belongs to has no
  name.** Some programs tell the machine neither what they are called nor what
  the window is called. Until now, minimising one of those was simply refused —
  the window stayed where it was and nothing said why. It is now put aside like
  any other: the panel finds it by its own name and its picture, and the line
  that would say which application it belongs to is left out rather than filled
  in with a guess. Two such windows stay two windows, which is what a made-up
  name would have broken.

- **The dock sits along the bottom of the screen by default, and you can move
  it to the top, the left or the right.** *This replaces an unreleased note that
  said which edge it sits on was no longer a setting.* That note was written on
  29 September and the decision behind it was reversed the next day; nothing of
  either reached anybody. The dock's job is unchanged — it shows what you can
  open, brings what is already open into focus, and stays put while the canvas
  moves. Choosing which edge is work that has not been built yet, and it waits
  on designs for the three edges that have none. Having your dock sit along the
  bottom of the laptop and down the side of the screen on your desk is a
  separate, later thing and is not promised in this release. Evidence:
  `docs/decisions/0076-the-dock-is-fixed-to-the-bottom-edge-and-answers-one-question.md`
  and its amendment of 30 September.

- **You can now ask the dock to give way when a window needs the room.** The
  choice has been written into your settings file since late September, and
  nothing could read it back or offer it to you — a setting that existed
  everywhere except where you would use it. It is the one thing the dock's
  settings section asks now, and it is offered in your own language. A fresh
  machine keeps its dock on the screen, as before.

- **The clock, the battery, the network and the volume are not drawn at the
  moment.** They were laid out at the far end of the dock, and a clock is not
  something you open or bring into focus, so it is not the dock's. They are
  still promised; where they go is being decided rather than guessed, and until
  it is, nothing draws them. **The indicator that says nothing has left this
  machine has not moved**, nor has what tells you your camera or microphone is
  in use: those have a corner of their own, at the far end of the dock and above
  it, and they are drawn exactly where they were.

- **When a converted document names a font it lost, it is a font you chose.**
  Converting a Word document saved before 2007 could report a second font as
  substituted that the document was never set in — the engine's own default,
  named to you as if you had picked it. A date in the document was enough to
  cause it: the separators of its date format were being counted as text. What
  you are told now is only the families your own text is set in.
  Evidence:
  `docs/autonomy/updates/a-date-formats-slashes-were-counted-as-a-font-the-document-used.md`.

- **A machine installed from now on has a disk that can hold an undo.** alo OS
  is installed onto a filesystem that can keep a copy of a folder as it was a
  moment ago, so that *undo what the agent did this afternoon* has somewhere to
  rewind from when it arrives. Nothing about it is visible yet and undo still
  answers *not yet on this machine* — but the filesystem is chosen when a
  machine is installed and **cannot be changed afterwards**, so a machine
  installed before this could only ever get an undo by being reinstalled. An
  update, and a going back to yesterday's machine, leave your home and what the
  machine keeps for you exactly as they were: measured on a real machine rather
  than assumed.
  Evidence: `docs/autonomy/updates/a-disk-that-can-hold-an-undo.md`.

- **The proxy you set is the one your applications install through.** On a
  company network, setting a proxy in Settings now decides the way out for
  installing an application and updating one — not whatever the machine
  happened to be started with. If the proxy is set and cannot be used, the
  install **fails and says so** rather than quietly going out around it: on a
  network where that matters, "this did not work" is something you can fix and
  "this left the building without permission" is not. A machine with no proxy
  set is unaffected, and the indicator still tells you where the install is
  really reaching rather than naming the proxy.
  Evidence: `docs/autonomy/updates/the-proxy-a-person-set-on-the-road-that-installs.md`.

- **A model you download is the model we checked, or you don't get it.** The
  catalogue names the exact file behind each model somebody other than the
  publisher built, and alo OS now asks the machine which file it actually
  received and refuses to install anything else — telling you what was expected
  and what arrived. A tag quietly re-pointed at a different upload used to pass
  in silence. If the check cannot be made at all, that is a refusal too: a check
  that could not run has not passed.
  Evidence: `docs/autonomy/updates/the-pin-an-entry-states.md`.

- **A picture of your screen can now actually be taken.** The road alo OS takes
  its own screenshots along had never produced a picture on any machine: the
  pipeline handed to the rented capture tool was rejected as malformed before a
  frame was ever asked for, and the capture never told the machine's media
  server what kind of stream it was opening, so the server had nothing to match
  it against and refused it with a message about a missing target. Both are
  fixed, and a screenshot comes back as a real picture. A capture still appears
  on the in-use indicator as alo OS itself, and still says nothing about what
  was on the screen or where the picture went.
  Evidence: `docs/quirks.md`, *A video capture that names no kind is refused*.

- **A drawing somebody sent you is now named instead of shrugged at.** Open a
  `.dwg` — the file a plan of a building, a part or a machine is saved as — and
  the machine tells you it is an AutoCAD drawing, and then that nothing here
  opens it or turns it into something that does, so you know to ask for it in
  another format rather than wonder what you were sent. It is read from the
  file's own bytes, never from its name: a drawing called `plan.pdf` is still a
  drawing, and is said to be misnamed. Only the versions that were actually
  released are accepted, so a file that merely starts with the same two letters
  is not claimed to be a drawing at all.
  Evidence: `docs/autonomy/updates/a-drawing-from-a-cad-program.md`.

- **The documents European public bodies actually send you now convert.** An
  OpenDocument text document, spreadsheet or presentation — `.odt`, `.ods`,
  `.odp` — becomes a PDF copy the same way a Word, Excel or PowerPoint file
  does, on your own machine, through the same converter that can reach nothing,
  and the copy still tells you by name what it could not carry: a font your
  machine does not have, a date that will not update again, a picture the
  document only linked to, a comment, a tracked change, and now **a macro that
  was not run**. Nothing is uploaded, and no new software was added to the
  system to do it.
  Evidence: `docs/autonomy/updates/an-opendocument-converted.md`.

- **A morning at your desk reads as one thing.** Splitting two windows, dragging
  the boundary between them, sending one to another desktop, dropping a file on
  an application and typing a name with an umlaut now produce one sequence of
  plain sentences rather than five programs each speaking for itself. Dragging a
  boundary tells you the window holds *part of the screen* rather than reciting
  its size; dragging a file tells you what letting go would do **before** you let
  go; and a letter that takes two keys says nothing after the first rather than
  looking broken. None of these sentences names the software underneath, in any
  language.
  Evidence: `docs/autonomy/updates/the-walk-through-a-working-morning.md`.

- **Your split comes back.** Divide two applications side by side, close them,
  and open them again tomorrow: they return to the division you left them in,
  rather than to wherever each window happened to sit last. A division belongs
  to the screen it was made on, so a laptop and an external monitor divide
  independently, and unplugging a screen keeps its arrangement for when it comes
  back — at whatever size it comes back at. What is written down is which
  applications shared the screen and how it was divided, and **never a window's
  title or a document's name**.
  Evidence: `docs/autonomy/updates/a-split-remembered-per-display.md`.

- **Searching your own files takes half the memory it did.** The words an index
  keeps for each file are now held in one piece rather than one at a time, which
  halves what an open file manager holds for them — measured at 9.5 MB down to
  4.7 MB on a folder of long letters and logs, and that is the conservative
  figure: some three hundred thousand small allocations went with it. Searching
  answers exactly as it did, the index file on disk is unchanged to the byte, and
  an index made before this still opens.
  Evidence: `docs/autonomy/updates/words-held-in-one-piece.md`.

- **Installing alo OS now gets you release 0.0.3.** It is the first release
  whose image carries a media server, so sound and video work on a fresh
  machine rather than reporting that nothing here handles them. The installer
  pulls it by content and checks the owner's signature before writing anything
  to your disk; if the signature does not verify, nothing is written.

- **An ordinary video's sound now plays on a machine with no hardware decoder.**
  The image ships software decoders for everything nobody can charge for — AV1,
  VP9, Opus, Vorbis, FLAC, PCM, and now MP3 and AAC-LC, whose patents have
  expired. H.264 still goes to the machine's own chip or to Cisco's `openh264`;
  HEVC still needs a hardware decoder, and without one the file is refused by
  name rather than played silently. This closes the licensing question ADR 0051
  left open. Decision:
  `docs/decisions/0058-which-software-decoders-the-image-ships.md`. Evidence:
  `docs/autonomy/updates/which-software-decoders-the-image-ships.md`.

- **A document sent from a Mac is recognised for what it is.** A Pages document
  arriving in the mail is now read as *a Pages document* rather than as an
  unnamed archive, from what the file actually holds and never from its name —
  a file called `minutes.docx` that is really a Pages document is still read
  correctly, and said to be misnamed. A Word document, a spreadsheet, a
  presentation and a plain zip are all stored the same way underneath, and each
  is still itself. Where nothing on the machine opens one, a person is told what
  the file is and what would open it, instead of being shown nothing. Measured
  against a real document saved by Pages, published with the repository.
  Evidence: `docs/autonomy/updates/a-document-from-pages.md`.

- **Native control focus can move through all visible control names**, including
  disabled controls, in either direction. Traversal supports full-name opening
  and cancels pending openings when selection changes. Private-client and WSLg
  submission checks pass; navigation-key dispatch remains to be connected.
  An existing fallback test now checks each independent selection within its
  own unchanged fixture deadline, preserving all page and refusal assertions.
  Evidence: `docs/autonomy/updates/native-control-focus-traversal.md`.

- **Native control names can be opened with F1 when the control has native
  focus.** Opening occurs once on release and preserves application typing and
  F1 chords; changed focus or competing input cancels it safely. The nested
  session retains the reader for navigation. Implementation and private-client/
  reader and controls submission checks pass. Recovery tracing located a parent
  callback wait; the earlier intermittent deadline failure remains unexplained.
  Independent publication gates are pending. Evidence:
  `docs/autonomy/updates/native-full-name-keyboard-activation.md`.

- **Long native control names can automatically open a paged reader.** The live
  name presenter keeps a complete expanded label when it fits, otherwise submits
  the full name as navigable pages without reducing text size. Invalid wording,
  insufficient page space and failed submissions refuse safely. Component evidence:
  `docs/autonomy/updates/automatic-native-name-fallback.md`. Activation gestures,
  cursor selection and direct desktop integration remain unfinished.

- **The native shell can open the full name selected on its control strip.**
  An explicit reader request follows native focus or fresh pointer hover,
  including disabled controls, without executing the control or stealing typing.
  Every page's navigation must fit before opening, including longer page numbers.
  Private-client and nested WSLg component evidence is recorded in
  `docs/autonomy/updates/live-native-reader-selection.md`. User activation and
  cursor integration remain unfinished.

- **The nested name reader now receives keyboard and pointer input.** PageUp,
  PageDown and Escape navigate or dismiss the published reader, while ordinary
  typing remains available. Consumed motion retains the real pointer position;
  removal and input failures cancel commands without leaking their releases.
  Reader rendering shares the backend's input feedback. Private-client and WSLg
  component checks pass; reader selection and direct integration remain next.
  Evidence: `docs/autonomy/updates/nested-reader-event-routing.md`.

- **Native reader input now follows the page actually submitted.** A reusable
  host coordinator cancels held navigation when geometry changes, input is lost
  or the other device takes over, while preserving ordinary typing and draining
  cancelled releases. Reactivation requires a fresh reader frame. Real-client
  checks and WSLg host-driven navigation pass; attachment to parent event pumps
  remains next. Evidence: `docs/autonomy/updates/publication-bound-reader-input.md`.

- **Native name reader targets now follow successfully submitted pages.**
  The host composes the complete page, navigation and feedback with the desktop
  before publishing pointer targets. Stale pages, invalid geometry, unsupported
  backends and failed submissions cannot leave active reader targets; pending
  client callbacks survive refusal. Nested submission is implemented; coordinated
  backend input activation remains next. Evidence:
  `docs/autonomy/updates/transactional-native-reader-frames.md`.

- **Native name readers have exact pointer targets and text-preserving feedback.**
  The renderer now composes complete reader pages and navigation with visible
  enabled, hovered and pressed states outside the wording. Invalid placement and
  inconsistent feedback refuse; transparent gaps do not become click targets.
  Transactional reader publication and backend activation remain unfinished.
  Evidence: `docs/autonomy/updates/native-reader-hit-geometry-and-feedback.md`.

- **Reader pointer presses cannot activate a different page or replacement reader.**
  The native host component cancels a click when it leaves its command, suppresses
  competing buttons and drains releases after dismissal. Disabled navigation and
  covered text consume input without acting; ordinary client grabs remain intact.
  Semantic hover/pressed feedback is available for the interaction painter.
  Reader frame publication and backend activation remain unfinished. Evidence:
  `docs/autonomy/updates/mapping-bound-reader-pointer-transactions.md`.

- **Reader navigation key transactions cannot act on a replacement reader.**
  The native host component binds each press to its reader and page, executes
  once on release, and drains cancelled keys without sending them to an app.
  Ordinary typing and client-owned keys retain their existing route. Connecting
  this component to published reader frames remains unfinished. Evidence:
  `docs/autonomy/updates/mapping-bound-reader-key-transactions.md`.

- **Long-name reader navigation can now be rendered without shortening its words.**
  The native preparer fits page position and previous/next/dismiss wording at the
  person's text scale, preserving individual translations and development source
  marks. Overlapping placement, missing words and insufficient space refuse the
  entire preparation. Interactive reader submission remains unfinished. Evidence:
  `docs/autonomy/updates/bounded-native-reader-chrome-rendering.md`.

- **Long window-control names now have translatable page navigation wording.**
  The reader model keeps page position, previous/next and dismissal wording with
  their individual translation provenance. Checked navigation stops at each end
  and refuses stale readers without operating the window. Rendering and input
  integration remain unfinished. Evidence:
  `docs/autonomy/updates/externalized-native-reader-navigation.md`.

- **Paged window-control names now have a reader tied to the displayed window.**
  Page selection preserves complete wording and refuses stale or foreign readers
  after replacement, remapping or retirement. This completes reader state;
  navigable reader UI and frame submission remain unfinished. Evidence:
  `docs/autonomy/updates/mapping-bound-native-name-readers.md`.

- **Machine descriptions can now bound where questions are answered.** Format 2
  carries inference policy, refuses unreadable rules and attributes them to the
  file's owner. The contributor reports file-to-record and mutation checks, with
  134 passing workspace test binaries but no exact command listing. The startup
  handoff expression is not exercised; image policy-reader support remains pending.
  Evidence: `docs/autonomy/updates/an-organisations-rule-off-a-disk.md`.

- **Long window-control names can now be prepared as readable pages.** The
  renderer keeps whole shaped lines, words and text scale, and refuses partial
  or oversized page sets. All 72 new GLES page frames match full readback.
  Live page navigation and desktop presentation remain unfinished; this is the
  rendering component, not completed full-name access. Evidence:
  `docs/autonomy/updates/paged-native-control-label-rendering.md`.

- **Window-control names expand when their preferred box is too
  small.** Full words and text scale are retained, with pointer exclusion across
  the expanded area. Component tests and graphical submission/scene checks pass;
  names that cannot fit still refuse rather than becoming clipped controls.
  Evidence: `docs/autonomy/updates/adaptive-native-control-labels.md` and the
  follow-up `docs/autonomy/updates/repairing-an-unfinished-desktop-task.md`.

- **A provider question refused by policy now leaves a record of that refusal.**
  The daemon uses the same wording in the response and record, and closes the
  turn if recording fails. No question text, credential or endpoint is added.
  The contributor reports persisted agreement and mutation checks without exact
  verification commands/results; production policy loading was unfinished at
  that checkpoint and is now implemented as recorded above.
  Older readers report the new event tag as an unreadable line and refuse record
  shortening. Evidence: `docs/autonomy/updates/recording-a-question-nobody-was-asked.md`.

- **Window-control labels now share desktop submission and block clicks through
  their text.** Fresh labels appear and disappear with their controls, while held
  button releases stay owned even after dismissal or a failed frame. Ordinary
  typing and existing client drags remain available. Five real-client tests and
  nested EGL label submissions pass. Full-text alternatives and remaining usable
  desktop integration are unfinished. Evidence:
  `docs/autonomy/updates/transactional-native-label-composition.md`.

- **Failed desktop frames cannot leave window controls authorized to act.**
  Native strip submission now publishes the exact live target only after success,
  and removes authority on failure or ordinary-frame replacement while consuming
  cancelled releases. Three real-client tests and actual nested EGL submissions
  cover the transaction; labels and usable desktop controls remain unfinished.
  Evidence: `docs/autonomy/updates/transactional-native-control-submission.md`.

- **Policy refusal is checked before retrieving a provider credential.**
  The daemon now distinguishes an organisation's rule from a personal rule when
  wording refusals. This is backend readiness: production has no configured bound,
  and production policy loading remains unfinished. Contributor evidence:
  `docs/autonomy/updates/an-administrator-set-that-rule.md`.

- **Native window controls and labels can now be composed with client windows.**
  The shared nested/offscreen painter keeps both cursor types above native content,
  refuses clipped or obstructing labels and stale output geometry, and removes
  native pixels when omitted from the next frame. Twelve complete GLES frames
  verify composition. Installing interactive controls remains unfinished. Evidence:
  `docs/autonomy/updates/native-control-scene-composition.md`.

- **The nested desktop routes pointer gestures through its published window controls.**
  It keeps the actual pointer position during a native gesture, cancels a drag
  that leaves its control, and consumes cancelled releases across deactivation.
  Ordinary typing, client buttons and scroll retain their routes. Four real-client
  tests and eight complete GLES label frames cover the adapter; composing usable
  desktop controls remains unfinished. Evidence:
  `docs/autonomy/updates/nested-native-control-event-routing.md`.

- **Native control focus cannot survive a retired window presentation.**
  The host API binds a painted strip to its current mapping and geometry. Replacing,
  hiding or remapping the window clears native label focus and cancels held actions
  while still consuming their releases. Unchanged frames keep valid gestures;
  disabled names and normal client typing remain available. Five real-client tests
  and ten new complete GLES frames cover the lifecycle. Desktop composition remains
  unfinished. Evidence: `docs/autonomy/updates/mapping-bound-native-control-presentation.md`.

- **Window-control labels can follow live hover or explicit native focus.**
  The shell presentation API keeps disabled controls' names available, fits label
  boxes inside the output and dismisses them during presses, competing input or
  window removal. Real-client typing stays isolated. Fourteen new complete GLES
  frames verify label hide/restore; production desktop composition remains next.
  Evidence: `docs/autonomy/updates/live-native-control-label-presentation.md`.

- The desktop development loop now keeps Ubuntu active across Windows checks,
  preventing ordinary WSL idle shutdown from discarding its temporary BPF mount
  between verification phases. A missing mount still stops publication; the loop
  never repairs shared state over another worker's tests. Recovery evidence:
  `docs/autonomy/updates/keeping-ubuntu-active-through-desktop-verification.md`.

- Contributor evidence reconciled: a synthetic provider key reaches an owned
  HTTPS server through the daemon with fixture trust and TLS identity checks;
  production roots are unchanged. Independent keyring connections close after
  their handles are dropped, and eight concurrent retrievals succeed. Private-bus
  shutdown is not real-session logout acceptance. Reports:
  `docs/autonomy/updates/a-key-over-a-verified-connection.md` and
  `docs/autonomy/updates/connections-come-and-go.md`.
  Follow-up `docs/autonomy/updates/what-the-server-saw.md` adds untrusted-issuer
  rejection and cross-thread isolation of test trust. Server-side TLS/application
  evidence replaces the insufficient inference from absent plaintext on the wire.

- **Native window-control names can now be rendered as scaled, translated text.**
  The prepared label keeps every word and its translation/fallback provenance,
  wraps long names, reports clipping and refuses unavailable glyphs. Disabled
  controls retain their names. Bundled Inter makes rendering independent of host
  fonts. This completes the text component; live label placement and production
  desktop composition remain integration work.
  `docs/autonomy/updates/native-control-label-rendering.md`.

- Contributor evidence reconciled from
  `docs/autonomy/updates/the-daemon-fetches-and-connects.md`: real-keyring daemon
  refusal and chosen-provider connection tests. Authenticated HTTPS key delivery
  still requires a trust-anchor decision; no usable-provider gate is promoted.

- **Native window controls can now show hover and armed-press feedback.**
  Distinct borders accompany the light/dark token colors; disabled, cancelled
  and stale gestures cannot look armed. Reads preserve client typing and input
  ownership. Real-client and complete-frame graphics checks pass. Native labels
  and production composition remain integration work.
  `docs/autonomy/updates/native-control-pointer-feedback.md`.

- Development evidence reconciled from
  `docs/autonomy/updates/one-keyring-fixture-two-crates.md`: a shared dev-only
  keyring fixture, image/dependency guards and kernel-supervisor rename handling.
  Production credentials are unchanged; this adds no usable-provider claim.

- **Native window controls now have a pointer router that keeps owned clicks
  and drag motion out of client applications.** Replacing or removing a painted
  target cancels its held action without redirecting the release. Ordinary client
  input retains its existing route. This completes the routing component;
  labels, feedback and production composition remain integration work.
  `docs/autonomy/updates/native-control-pointer-routing.md`.

- **Native window-control gestures now cancel when the pointer leaves the
  pressed action or input is lost.** Returning to the button cannot rearm a held
  press, and cancellation keeps its release from becoming a second action.
  This completes motion/lifecycle cancellation; production event interception
  and composed controls remain integration work.
  `docs/autonomy/updates/native-control-motion-cancellation.md`.

- Credential implementation evidence reconciled from
  `docs/autonomy/updates/the-daemon-asks-for-the-key.md`: production daemon lookup
  and distinct refusal wording are wired. Authenticated provider delivery has
  not yet been demonstrated; no new usable-provider completion is claimed.

- **A native window-control press now stays bound to its original window.**
  Release consumes the press once, rechecks the operation and cancels after
  unmap/remap, hide/reveal or explicit cancellation. Disabled controls cannot
  become armed while held, and duplicate presses cannot switch targets.
  Real-client and offscreen scene checks pass. This completes the transaction
  component; production pointer routing and composed controls remain next.
  `docs/autonomy/updates/mapping-bound-window-control-transactions.md`.

- **Native window controls can now show whether the selected window can
  maximise or restore.** Live snapshots use the same checks as the operation,
  follow rapid pending requests, and refuse hidden, unmapped or dead targets
  without selecting another window. Reads preserve client input and send no requests.
  Real-client and full-frame graphics checks pass. Pointer actions and native
  labels remain integration work.
  `docs/autonomy/updates/live-window-control-snapshots.md`.

- **Development work can proceed in both checkouts without overlapping kernel
  fixtures.** The existing test lock serializes shared kernel access; compilation
  and isolated tests may overlap. Each desktop Linux gate now checks the host-disk
  reserve separately and never mounts shared filesystems automatically. Smaller
  development/test debug output retains filename/line backtraces, with less
  debugger detail. `docs/autonomy/updates/concurrent-development-with-shared-kernel-tests.md`.

- **Native window controls now have a tested light and dark painter.** Minimise,
  maximise/restore and close share precise drawing and hit areas, preserve gaps
  and output clipping, and visibly mark disabled actions without relying on color.
  Existing translated action labels remain available to the native host. Full-frame
  graphics checks pass; connecting this view to live windows, label presentation
  and pointer actions remains next. `docs/autonomy/updates/native-window-control-strip-painting.md`.

- **Native window commands now honour configured minimise, maximise and snap
  actions.** They act on keyboard focus, retain original geometry across rapid
  maximise/restore requests, and refuse missing focus or invalid layouts without
  choosing another window. The new command API preserves existing callers.
  Real-client and graphical checks pass; rendered controls and raw key routing
  remain integration work. `docs/autonomy/updates/focused-window-layout-command-dispatch.md`.

- **The shell can tile windows and restore their original geometry.**
  Left/right tiling shares normal-size memory with maximization, waits for the
  application's acknowledged buffer commit, and preserves ordinary typing and
  focus. Invalid sizes and competing operations refuse without moving a window.
  Real-client, full workspace and graphical checks pass; rendered controls remain
  integration work. Existing maximize error handling remains source compatible.
  `docs/autonomy/updates/trusted-window-tiling-and-restoration.md`.

- **Native window tiling now has a tested geometry foundation.** The shell can
  plan either half of the submitted display, handle odd widths without gaps and
  refuse incompatible application size limits without disturbing windows or
  typing. Real-client and complete-frame graphical checks pass. Tile/restore
  transactions and rendered controls remain unfinished. Evidence:
  `docs/autonomy/updates/bounded-window-tiling-geometry.md`.

- **Applications can minimize their own windows without disturbing another.**
  Requests before mapping are ignored, repeated requests are inert, and hidden
  windows cannot reveal themselves by committing another buffer. Native restore
  preserves their geometry without stealing focus. Capability checks accept either
  wire order but refuse missing, extra or duplicate capabilities. Real-client,
  full workspace and graphical checks pass; rendered controls remain integration
  work. Evidence: `docs/autonomy/updates/client-window-minimize-requests.md`.


- **Native shell controls can minimize and restore windows without losing their geometry.**
  Hidden windows stop receiving input and frames; held input and popup ownership
  are retired. Restoring preserves position without stealing focus, and window
  cycling skips hidden windows without forgetting their order. The trusted
  component is tested; client minimize requests and rendered controls remain.
  Evidence: `docs/autonomy/updates/trusted-window-minimization-and-restoration.md`.

- **Development stops before starting more work when host storage is low.**
  The desktop supervisor requires a 12 GiB reserve on C: before tasks and
  top-level gates, refuses unknown readings, and never performs automatic
  cleanup. Builds remain one workstream at a time until explicit handoff.
  Evidence: `docs/autonomy/updates/storage-aware-desktop-loop.md`.

- **Applications can request maximize and restore through the native window protocol.**
  Requests share the shell's validated transactions, preserve normal geometry
  and typing, and receive a response even when refused. Clients are offered only
  the window-management capability currently implemented. Evidence:
  `docs/autonomy/updates/client-window-maximize-requests.md`.

- **Native window controls can maximise and restore a window's normal geometry.**
  The shell waits for the application's acknowledged commit before moving it,
  preserves typing and rejects competing operations. Output changes and rapid
  toggles retain the original normal position. The trusted transaction component
  is tested; rendered controls and client request integration remain unfinished.
  Evidence: `docs/autonomy/updates/trusted-window-maximize-and-restore.md`.

- **Applications can resize a window from a held pointer press.** The shell
  respects current application limits, keeps typing with its existing window,
  and anchors the opposite edge to the size the application actually commits.
  Invalid requests refuse; release and cancellation end pointer ownership.
  Evidence: `docs/autonomy/updates/interactive-resize-transactions.md`.

- **Native resize calculations keep the opposite edge anchored and respect
  application size limits.** All eight edges/corners use committed window
  geometry; invalid targets and excessive values refuse. Calculating a resize
  leaves windows and typing unchanged. This completes the geometry component;
  interactive resize protocol handling remains next. Evidence:
  `docs/autonomy/updates/constrained-edge-resize-geometry.md`.

- **Applications can request a window drag from a held pointer press.** The
  native shell moves that window, keeps typing with its existing recipient, and
  ends the drag on release or cancellation. Forged and reused press serials do
  not move windows. Evidence: `docs/autonomy/updates/interactive-window-movement.md`.

- **Settings-error diagnostics no longer repeat pasted credentials.** Published
  credential reports also establish explicit routing to the person's own bus;
  authenticated providers still refuse pending real-store integration. These are
  contributor-reported checks, not a complete credential-store verification.
  Reconciliation: `docs/autonomy/updates/interactive-window-movement.md`.

- **Native shell controls can place a window and its popups together.** Drawing,
  pointer routing and popup constraints share the position; invalid targets and
  excessive coordinates refuse. Interactive dragging is recorded above.
  Full-frame graphics checks verify that the selected window and its descendants
  move while the other window stays in place, including clipping and restoration.
  Evidence: `docs/autonomy/updates/native-window-placement.md`.

- **A person can choose and persist an API provider they added.** The daemon
  resolves that choice without falling back to a local model. Providers needing
  credentials still refuse until keyring support exists. Contributor evidence:
  `docs/autonomy/updates/three-model-choices-in-the-backend.md`.

- **Native shell controls can now ask a window to change size.** Invalid targets,
  dimensions and sizes outside committed client limits refuse; repeated requests
  do not flood the client. The current window stays usable while the application
  responds. Interactive resize controls remain unfinished. Evidence:
  `docs/autonomy/updates/cooperative-window-sizing.md`.

- **Configured window commands now reach native window switching and close.**
  The compositor honors current rebinding, clearing and conflict rules. Close
  asks the keyboard-focused window once, even when another window is on top;
  unavailable actions refuse explicitly. Raw keyboard interception and settings
  controls remain unfinished. Evidence:
  `docs/autonomy/updates/configurable-window-command-dispatch.md`.

- **Model setup direction now distinguishes three main sources:** Local models,
  Your own API provider and Alo, with no-agent opt-out. Privacy settings remain
  separate; no runtime behavior, enforcement or release tier changed. Reconciled
  documentation evidence: `docs/autonomy/updates/three-primary-model-choices.md`.

- **The compositor can cycle through every mapped window in either direction.**
  Selection keeps a stable order while bringing each window forward, removes
  retired windows and preserves keyboard and popup isolation. Four real-client
  tests cover traversal, lifecycle and refusal. Shortcut bindings and rendered
  switching controls remain unfinished. Evidence:
  `docs/autonomy/updates/stable-native-window-cycling.md`.

- **Selecting a window now gives it keyboard focus and tells applications which
  window is active.** Trusted compositor selection raises the chosen window,
  releases old held keys and preserves same-window popup interaction. Invalid
  targets refuse; clearing focus clears activation. Native switching controls
  and the application adapter remain unfinished. Evidence:
  `docs/autonomy/updates/native-window-activation.md`.

- **The compositor can bring a window and its popups to the front.** Trusted
  shell controls can now change the order used by drawing and pointer routing.
  Invalid targets refuse, and held-button/popup grabs remain isolated. Keyboard
  activation is implemented below the native switching controls, which remain
  unfinished. Report:
  `docs/autonomy/updates/native-window-raising.md`.

- **The native compositor can ask one window to close without discarding work.**
  The trusted shell API sends an XDG close request and lets the application
  decide how to respond. Unmapped, disconnected, foreign and popup targets
  refuse; an ignored request leaves rendering and input working. Native controls,
  shortcuts and the application adapter still need wiring. Report:
  `docs/autonomy/updates/native-window-close-requests.md`.

- **New privacy gap tests distinguish a local service address from local
  processing.** Claude's two production-path tests demonstrate the existing
  misleading provenance and ThisMachineOnly permission for a forwarding service.
  No runtime behavior or privacy policy changed; ADR 0021 remains proposed.
  Reconciled report: `docs/autonomy/updates/model-choice-and-what-alo-can-verify.md`.

- **The direct compositor loop now owns and polls its input context.** Input
  continues during idle iterations and stops on seat pause or failure. Devices
  are suspended and input releases flushed before output retirement, with cleanup
  failures retained separately. Three new tests include real empty-seat libinput,
  calloop pause/activation and descriptor cleanup. Physical DRM/input and standalone
  renderer acceptance remain unfinished. Report:
  `docs/autonomy/updates/session-integrated-direct-input.md`.

- **Model-choice documentation now distinguishes who provides a model from
  where it runs and what privacy is verified.** Existing user-owned runtimes,
  compatible APIs, paired machines and no-agent choices remain; no privacy policy
  or runtime behavior changes. Reconciled documentation-only report:
  `docs/autonomy/updates/owner-model-choice-direction.md`.

- **Direct input now routes keyboard, pointer and scroll events into the native
  desktop's validated input paths.** Multiple devices share first-press/last-release
  behavior; device removal releases held input and cancels drags and popup grabs.
  Nine new tests include real Wayland clients and an empty libinput seat reset.
  Live seat/frame-loop wiring and physical input acceptance remain unfinished.
  Report: `docs/autonomy/updates/libinput-seat-event-routing.md`.

- **Kernel tests in separate checkouts now wait for each other safely.**
  Reconciled Claude's shared-lock report and its process-test evidence; timeout
  refuses without disturbing another holder. The accompanying privacy proposal
  remains unaccepted and closes no security gap. Reports:
  `docs/autonomy/updates/one-kernel-two-checkouts.md` and
  `docs/autonomy/updates/network-boundary-decisions-proposed.md`.

- **The direct-input context now stops dispatching when seat authority is lost.**
  It suspends devices before requesting input reset, refuses reuse after pause or
  failure, and retains cleanup errors. Eight new tests include real libinput
  empty-seat dispatch and pause retirement. Event translation, live seat wiring
  and physical acceptance remain unfinished. Report:
  `docs/autonomy/updates/seat-checked-libinput-context-lifetime.md`.

- **The direct-input device bridge now preserves seat-manager failures.**
  Inactive seats cannot open input devices through the bridge, and failed opens
  or closes prevent further acquisition. Cleanup still reaches the seat manager.
  Six new tests include real libinput refusal and descriptor-close evidence.
  Live input dispatch and physical-device acceptance remain unfinished. Report:
  `docs/autonomy/updates/session-owned-input-descriptors.md`.

- **Stopping the direct compositor now releases held keys and mouse buttons.**
  Pause dismisses grabbed popups and clears focus; reactivation requires fresh
  focus or pointer motion. Direct keyboard routing refuses invalid active keys
  and discards inactive events. Five new tests cover real client delivery and
  cleanup before failed output retirement. Live libinput and physical checks
  remain unfinished. Evidence: `docs/autonomy/updates/direct-keyboard-input-retirement.md`.

- **Direct pointer input can now translate mouse movement into bounded desktop
  coordinates.** Relative and absolute motion share existing client routing;
  malformed input preserves position and drag state, and pause releases held
  buttons. Five new tests, including real Wayland wire checks, pass. Live device
  acquisition, standalone graphics initialization and physical acceptance remain.
  Evidence: `docs/autonomy/updates/bounded-direct-pointer-routing.md`.

- **The direct compositor now stops and retires its output when its session
  pauses or rendering fails.** The session-driven loop checks seat state around
  pacing, keeps polling while idle, and retires/drops its target before closing
  the display descriptor. Rendering, retirement, event-flush and close failures
  remain independently inspectable. Four new tests and WSLg regressions pass;
  native renderer initialization, direct input and physical acceptance remain.
  Evidence: `docs/autonomy/updates/session-driven-direct-frame-loop.md`.

- **The direct compositor can poll for session pause without closing its borrowed
  display descriptor prematurely.** Pause stays latched until the rendering scope
  returns, allowing target retirement first; device-close errors and rendering
  outcomes are preserved separately. Real notification/descriptor tests pass.
  Direct renderer/input integration and physical acceptance remain unfinished.
  Evidence: `docs/autonomy/updates/scoped-session-pause-polling.md`.

- **Inherited-access limits are now documented and reproduced.** A turn shares
  the agent service's already-open handles; the kernel's open-time checks do not
  prevent access through those handles. This audit closes no security gap.
  Evidence: `docs/autonomy/updates/descriptors-opened-before-a-turn.md`.

- **The compositor can withdraw a display after disabling its scanout.**
  Pending callbacks survive retirement and a replacement display gets a fresh
  output lifetime. Failed disable preserves advertised state and stops further
  submission. The corrected replacement fixture passes the real protocol checks.
  Direct session integration and hardware acceptance remain unfinished.
  Evidence: `docs/autonomy/updates/explicit-output-retirement.md`.

- **Direct displays no longer identify themselves as nested windows.** The
  compositor advertises backend output names, known physical dimensions and
  timing-derived refresh rates. Failed frames preserve the advertised mode,
  membership and callbacks; malformed metadata and identity replacement refuse
  before submission. Hardware acceptance and direct session integration remain
  unfinished. The offscreen client completes output binding before checking
  membership; real rendering and refusal checks pass without relaxed assertions.
  Evidence: `docs/autonomy/updates/truthful-output-metadata.md`.

- **The compositor now draws its own ordinary pointer.** The arrow follows the
  pointer over empty desktop and returns after a client cursor is destroyed;
  it clips at output edges and switches cleanly to hidden or client cursors.
  Four new tests and WSLg exact pixel/refusal checks pass. Direct session/input
  integration and physical acceptance remain unfinished. Evidence:
  `docs/autonomy/updates/compositor-owned-default-cursor.md`.

- **Direct-display frames now connect rendering and scanout to client callbacks.**
  The synchronous target publishes only committed scenes, preserves callbacks and
  output membership on refusal, and stops further rendering after cleanup failure.
  Five new tests and WSLg refusal/regression checks pass; successful DRM scanout
  and the complete direct desktop remain unverified. Evidence:
  `docs/autonomy/updates/synchronous-direct-frame-target.md`.

- **Direct-display scenes can now be replaced without releasing the current
  buffer before the replacement succeeds.** Refusals preserve the old scene;
  cleanup errors retain the identity of the scene actually committed and require
  session retirement. Five new tests and WSLg regressions pass. Successful DRM
  commits are fault-injected, not physical scanout evidence. Full direct desktop
  presentation remains unfinished. `docs/autonomy/updates/synchronous-scene-replacement.md`.

- **Prepared desktop scenes now have an owned initial scanout transaction.**
  Mode validation, upload and blocking activation keep drawn identities with
  the active allocation; refusals preserve cleanup errors and client callbacks.
  Linux tests and WSLg refusal checks pass. Successful kernel scanout, continuous
  presentation and physical acceptance remain unverified. Evidence:
  `docs/autonomy/updates/prepared-scene-activation.md`.

- **Real window, popup and cursor scenes can now be prepared for direct-display
  upload without premature frame callbacks.** Shared GLES painting produces
  immutable pixels, preserves clipping/stacking, and refuses malformed extents
  and inaccessible client buffers. WSLg pixel and callback checks pass; direct
  presentation and physical acceptance remain unfinished. Evidence:
  `docs/autonomy/updates/offscreen-scene-rendering.md`.

- **Rendered GLES frames can now become validated direct-display upload sources.**
  Full-frame readback checks layout and size limits, converts colour channels and
  explicit row orientation, and produces immutable XRGB pixels. Real WSLg pixel
  checks and malformed-input tests pass. Direct presentation and physical display
  acceptance remain unfinished. Evidence:
  `docs/autonomy/updates/gles-scanout-readback.md`.

- **Direct-display candidates can now receive a full CPU-rendered frame.**
  Upload validates pixel dimensions and row strides, clears padding, and releases
  the unbound candidate on failure while retaining cleanup errors. Active buffers
  remain unwritable. Renderer wiring, page flips and successful DRM/physical
  evidence remain unfinished. Evidence:
  `docs/autonomy/updates/unbound-scanout-frame-upload.md`.

- **Display completion bookkeeping now rejects stale frame events.** A session
  gate gives each submission a unique cookie, permits one pending flip and accepts
  its matching controller/cookie once. Failed submissions and malformed reads
  cannot authorize retirement. This is a tested prerequisite; cookie-bearing
  kernel submission and buffer ownership remain unfinished. Evidence:
  `docs/autonomy/updates/session-scoped-flip-completion.md`.

- **Direct-display event reads preserve the identity needed to match a frame.**
  The bounded reader keeps the full commit cookie and display controller ID,
  refuses malformed batches and never changes descriptor flags or waits on a
  blocking descriptor. Submission and buffer retirement remain unfinished;
  successful DRM completion and physical acceptance are unmeasured. Evidence:
  `docs/autonomy/updates/page-flip-event-reading.md`.

- **The owner approved the scoped provider-request enforcement work.** Claude
  owns its ADR and implementation, including explicit DNS rules and connections
  limited to the authorized request lifetime. This records authority, not working
  enforcement; the production-path gap remains open. Evidence:
  `docs/autonomy/updates/network-request-boundary-approval.md`.

- **Direct-display resources now have an active scanout owner.** It validates
  the initialized buffer, enables it with a blocking atomic commit and disables
  the output before releasing resources. A failed disable retains kernel handles
  until session-device retirement. Successful DRM scanout and physical acceptance
  remain unmeasured. Evidence: `docs/autonomy/updates/blocking-scanout-ownership.md`.

- **Network enforcement evidence corrected.** A production-path audit confirms
  that provider requests still bypass the kernel destination boundary. No
  enforcement behavior changed; integration remains unfinished. Evidence:
  `docs/autonomy/updates/end-to-end-network-enforcement.md`.

- **Direct-display buffers are cleared before they can become framebuffers.**
  Initialization covers visible pixels, row padding and the allocation tail;
  short mappings and mapping failures refuse registration and release the buffer,
  retaining cleanup errors. Five new tests cover initialization and refusal.
  Successful DRM mapping, active scanout and physical acceptance remain owed.
  Evidence: `docs/autonomy/updates/scanout-buffer-initialization.md`.

- **Direct-display preparation can now ask the kernel to validate a complete
  display configuration without changing the screen.** The frozen full-mode
  request uses owned resources, then releases all of them on acceptance or
  refusal while retaining cleanup errors. Six new tests pass; successful DRM
  validation and physical scanout remain unmeasured on this WSL host.
  Evidence: `docs/autonomy/updates/atomic-display-configuration-validation.md`.

- **Direct-display preparation now owns and cleans up its graphics resources.**
  A full-mode framebuffer and exact timing blob unwind safely on allocation
  refusal, with cleanup failures retained for diagnosis. Eight new unit tests
  and a descriptor-lifetime doctest pass. This prepares kernel configuration
  testing; atomic TEST_ONLY, scanout and physical acceptance remain unfinished.
  Evidence: `docs/autonomy/updates/direct-display-resource-ownership.md`.

- **Direct-display discovery now checks the atomic modesetting interface.**
  It negotiates device capabilities, selects a compatible primary plane and
  refuses missing, ambiguous or unusable standard properties before configuration.
  This is schema discovery; kernel test commits, scanout and hardware acceptance
  remain unfinished. Evidence: `docs/autonomy/updates/atomic-display-property-discovery.md`.

- **Bound agent turns can be restricted to individual network destinations.**
  Claude's published kernel component checks new non-loopback IPv4/IPv6 connects
  against turn-owned address/port entries and applies withdrawal on the next
  connect. Contributor Linux/BPF checks passed. Production destination wiring,
  UDP sendto, inherited/established sockets, loopback proxies and physical
  acceptance remain open; this is not complete egress enforcement. Evidence:
  `docs/autonomy/updates/network-egress-enforcement.md`.

- **The direct-display backend now acquires devices through the login seat.**
  Pausing retires the descriptor; activation requires fresh acquisition. Inactive
  sessions and failed acquisition or cleanup refuse further device access.
  Nine new tests, an unavailable-seat diagnostic and the WSLg regression pass.
  Real DRM acquisition, scanout and physical session switching remain unverified.
  Evidence: `docs/autonomy/updates/direct-display-session-lifetime.md`.

- **The direct-display backend can identify a usable display before attempting
  scanout.** Discovery chooses one connected port, advertised progressive mode
  and compatible display controller from a session descriptor, and preserves
  kernel query failures. Seven new tests pass, including a real non-DRM ioctl
  refusal. WSL has no DRM card; successful device discovery, modesetting and
  hardware acceptance remain unverified. Evidence:
  `docs/autonomy/updates/direct-display-resource-discovery.md`.

- **Menus can adapt when the development desktop or their parent changes.**
  Applications that request reactive placement receive updated geometry; drawing
  and pointer input move together on an acknowledged commit. Unchanged geometry
  sends no duplicate configure, and unsafe placement dismisses only its menu tree.
  Five new socket tests and WSLg reactive popup/cursor submission pass. Production
  desktop and physical acceptance remain unfinished. Evidence:
  `docs/autonomy/updates/native-popup-reactive-placement.md`.

- **Menus can stay within the development desktop's output edges.** Initial
  and explicit placement honor the application's flip, slide and resize choices,
  including nested menus and window shadows. Rendering and input move only on
  acknowledged commits; unsafe arithmetic dismisses the affected popup tree.
  Four new socket tests and WSLg edge-submission checks pass. Automatic reactive
  placement, production desktop and physical acceptance remain unfinished.
  Evidence: `docs/autonomy/updates/native-popup-output-constraints.md`.

- **Applications can reposition menus without closing them in the development
  compositor.** Token/configure replies preserve request order; rendering and
  pointer targeting move together only after the acknowledged surface commit.
  Descendants follow their parent. Unsafe positions dismiss the menu tree and
  stale acknowledgements disconnect only the offending client. Three new socket
  tests and WSLg submission checks pass. Output constraints, the production
  desktop and hardware acceptance remain unfinished. Evidence:
  `docs/autonomy/updates/native-popup-repositioning.md`.

- **The kernel now refuses a bounded turn's deletion or hard-link operation
  outside its named reach.** Valid in-bound archive cleanup and unrelated person
  processes still work. Claude reports seven real-kernel tests and Linux/BPF
  gates passing; mid-attach failure and physical acceptance are not measured.
  Symlink, directory, creation, attribute and already-open-handle gaps remain.
  Evidence: `docs/autonomy/updates/kernel-protection-for-deletion-and-links.md`.

- **Menus can now open on mouse-button release in the development compositor.**
  A matched release authorizes one parent menu, including from a subsurface.
  New button events, pointer focus loss and reuse invalidate it; synthetic
  releases and final releases outside the recipient cannot authorize menus.
  Three new socket tests and WSLg release/press/keyboard checks pass. Production
  desktop and hardware acceptance remain unfinished. Evidence:
  `docs/autonomy/updates/native-popup-pointer-release-initiation.md`.

- **Menus can now open when a person releases a key in the development compositor.**
  The latest matched key release can authorize one popup on its focused parent;
  newer key events, focus loss and reuse refuse. Synthetic cleanup releases do
  not authorize menus. Three new real-client tests and WSLg release, press and
  pointer grab checks pass. Pointer-release opening and the production desktop
  remain unfinished. Exact evidence: `docs/autonomy/updates/native-popup-keyboard-release-initiation.md`.

- **Keyboard-opened menus can now keep focus in the development compositor.**
  A key press delivered to the focused parent authorizes one popup grab; nested
  menus retain the active chain. Released, superseded, foreign and reused serials
  refuse, and focus loss cannot leave authority behind. Three new socket tests
  and a WSLg submission/input fixture pass. Release-triggered opening, remaining
  compositor work and physical acceptance are still unfinished. Exact checks:
  `docs/autonomy/updates/native-popup-keyboard-grabs.md`.
- **The kernel now refuses agent turns moving ungranted files into a granted
  folder or granted files outside their bounds.** Integrated Claude's published
  `docs/autonomy/updates/kernel-enforcement-for-file-renames.md`: both rename
  endpoints are checked, refused moves preserve data, and the loader requires
  both read and rename hooks. Six kernel tests, approved-move integration and
  full Linux/BPF checks are reported by the contributor; this iteration reviewed
  their code and evidence without rerunning shared-kernel tests. Other mutation
  hooks and hard-link identity limits remain; physical acceptance is still owed.

- **Pointer-opened menus can now keep keyboard focus and dismiss on outside
  clicks in the development compositor.** Grabs require the seat's active press
  on the parent; nested menus restore focus to their surviving parent. Stale or
  foreign requests refuse, and dismissal consumes clicks without forwarding them
  to another application. Six new socket tests and a WSLg grabbed-buffer check
  pass. Keyboard/release-triggered opening and the production desktop remain owed.

- **Application menus can now open nested submenus in the development compositor.**
  Child popups follow their ancestors' geometry, receive pointer input above their
  parents, and close child-first when an ancestor disappears. Real-client and WSLg
  checks cover this component; popup grabs and the production desktop remain owed.

- **Unix files with more than one hard-link name are refused for agent reads and
  archives.** The open handle is checked because another name can reach outside
  a granted folder without escaping the kernel's path boundary. Even aliases in
  one folder are refused. This integrates Claude's published filesystem report;
  Windows is still uncovered, and macOS and hardware checks remain unperformed.

- **Nested applications can now display and interact with non-grabbing popups.**
  Popup buffers align with their window geometry, stay above their own parent,
  and receive pointer input using the same placement and stacking as rendering.
  Dismissal cancels held buttons; unsupported or failed rendering keeps callbacks
  pending. Four new real-client tests and WSLg buffer submission cover this
  component. Nested popup chains, grabs, repositioning and the production desktop
  remain unfinished.

- **The native compositor now tracks popup configuration and parent lifetimes.**
  An opt-in backend interface accepts configured popup buffers under mapped
  windows, dismisses them on unmap or parent loss, and prevents revival with an
  old acknowledgement. Five real-client tests cover successful handshakes and
  refusals. Popup drawing and input are still unfinished; the existing nested
  renderer continues dismissing popups unless a protocol fixture opts in.

- Development tasks now use descriptive names and separate reports. One
  integration owner maintains shared progress documents, reducing conflicting
  documentation edits while contributors continue tested pushes to main.

- **Nested applications can display their own mouse cursors.** Cursor buffers
  render above windows at the requested hotspot, and applications can hide them.
  Stale or unfocused requests cannot replace another client's cursor; losing
  focus or destroying the cursor restores the default. Extreme offscreen hotspots
  are clipped safely. Parent-leave support and physical acceptance remain owed.

- **Nested client windows can receive mouse motion, clicks and scrolling.**
  The development backend routes input only while its parent window is active;
  deactivation releases held buttons before a client can receive input again.
  Wheel and pixel scroll units are preserved and invalid values refuse. Client
  cursors and parent-leave notifications remain unfinished; this is not yet a
  production desktop or physical input certification.

- **A file your agent was allowed to read cannot be swapped for one it was
  not.** Until now a path was resolved, checked against your grants, and then
  opened by that name a second time — and anything able to write to a folder on
  the way could put a link there in between, so what was read was whatever the
  link led to. On Linux the whole path is now resolved inside a single call that
  refuses a link at every step of it, so there is no moment in between to make
  the swap in. It is not only the file: replacing a *folder* on the way to it is
  refused too, which is the half a check on the file alone would have missed.

  **Moving a file no longer replaces something that was already there** by a
  hair's breadth of timing. Asking whether the name is taken and moving onto it
  were two acts with a gap between them; on Linux they are now one call that
  either refuses or moves. A folder, a file, or a link that leads nowhere all
  count as the name being taken, and what was there keeps its own contents.

  **And moving a file is now held to the same promise as reading one.** A move
  named two folders — the one the file leaves and the one it arrives in — and
  either could be exchanged for a link after you approved the move, which would
  take a file you never granted or put yours somewhere you never approved.
  Neither is possible now: both folders are held from the moment they are
  checked, so a name swapped underneath afterwards is not followed. Renaming a
  file in place is covered by the same change.

  A machine that cannot promise any of this says so and does not do the work,
  rather than quietly doing it the old way. Windows keeps the behaviour it had,
  and `docs/quirks.md` says what that costs.

- The native shell's pointer core can deliver clicks, movement and scrolling
  to application surfaces. Drags stay with the original application; leaving,
  unmapping or disconnecting cancels held buttons. Invalid input is refused.
  Nested mouse event wiring, cursor drawing and physical acceptance remain open.

- The native shell can now deliver keyboard input to a focused application in
  its nested backend. Focus changes release held keys; unmapped, destroyed and
  foreign windows cannot receive focus. Invalid keyboard layouts refuse startup.
  Pointer input, direct-display operation and physical acceptance remain unfinished.

- The native shell can now render application buffers and their child surfaces
  in a nested Wayland window. Applications see one output and receive frame
  callbacks after successful submission; failed frames retain their callbacks.
  WSLg checks cover offscreen children and client teardown. Input, direct-display
  operation and physical acceptance remain unfinished.

- The native shell now has a Wayland server core that accepts application
  surfaces, requires the configure handshake before mapping buffers, and cleans
  up disconnected clients. Private display sockets refuse existing sessions.
  Rendering and input are still under construction; this is not yet a desktop.

- Two developers can publish completed tasks to main from separate checkouts:
  the development loop pulls incoming work and checks the combined changes
  again before pushing. Conflicts preserve unfinished work for resolution.

- Developers can now check the Linux graphics prerequisites and submit a test
  frame through Wayland with a pinned Smithay build. Missing native packages,
  unavailable sessions and failed graphics initialization return explicit
  failures. Ubuntu setup and WSLg evidence are documented; this does not yet
  provide the desktop compositor or certify a physical display.

- Development can continue through the Linux and desktop work with a local
  Rust supervisor that checks each completed step before committing and pushing
  it. The runner records progress and blockers, and no longer depends on a
  deleted workplace checkout or mistakes an exhausted queue for a finished OS.

- **Ask your agent a question and the model you chose answers it.** Until now
  every question met the same sentence — *nothing on this machine has been
  chosen to answer questions* — whatever you had picked, because nothing in
  alo OS read your settings. It does now: your agent's question goes to the
  model named in your own settings file, answered by the runtime on this
  machine, and what comes back says which model said it.

  **Your file is read once a turn, not once ever and not once a question.** Pick
  a different model in Settings and the next thing you ask uses it; there is no
  restart and no waiting for a cache. Within one stretch of work the answer
  cannot change underneath you, so two questions in one turn go to the same
  place — and if your agent never asks a model anything, alo OS never opens your
  settings file at all.

  **You are told which of three things is wrong, not that "something" is.**
  Having chosen nothing sends you to Settings. Having chosen a model with
  nothing running to run it says the runtime is not reachable, which is a
  different thing to go and fix. A settings file that does not hold is quoted
  back at you with its own path, rather than being read as *you have chosen
  nothing* — which would be false, and would send you to a panel that already
  agrees with you.

  **Nothing left this machine to do any of it.** A question answered here is
  answered here: the indicator stays dark, and the record says the answer was
  given on this machine.

- **You can now list the models you brought yourself in your own settings, and
  alo OS finds the runtime that answers rather than asking anybody where it
  is.** Two things stood between picking a model and getting an answer, and both
  were the same shape: a fact nothing on the machine wrote down anywhere.

  **Where a model runs is not a setting, and it will not become one.** Nothing
  in alo OS carries the address of the thing that runs a model on your machine —
  not the file your administrator writes, not the file you write, not any
  "advanced" field. It is found. The reason is worth the sentence: an address
  somebody could change is a way for whoever manages your computer to point your
  agent at a machine of their choosing, and the light that tells you when
  something leaves would go on saying nothing was leaving because, technically,
  nothing was. If you genuinely want a model somewhere else, that is a provider
  — you add it yourself, you see it in the indicator, and your organisation's
  rule about where questions may go still applies to it.

  **Weights you brought are yours, so they are listed in your file and nowhere
  else.** Point alo OS at a model you already have and it goes in your settings
  beside the choice, with what it cost your disk and what your own measurement
  of it earned — so nothing has to be measured again at every start, and nobody
  else can add an entry to a list of models your agent might run. alo OS still
  states no licence for anything on that list and does not pretend to have
  checked one.

  **And a settings file whose two halves disagree is refused, not guessed at.**
  If it says your questions are answered by weights called `my-finetune` and
  lists none of that name — a name typed twice with one letter different, most
  often — the file is refused whole and the name is quoted back to you. The
  alternative would be a machine deciding which half of your settings you meant.

  What has not changed yet is what a question gets back: the service still says
  *nothing on this machine has been chosen to answer questions*, because it does
  not read your settings yet. The road is built; walking it is the next change.

- **The agent service now stays running on a machine that has booted.** On the
  first alo OS image ever booted it started and was gone thirty milliseconds
  later, leaving no door for an agent to knock on and one line in the system log
  saying why. Both reasons were the same mistake: the service holds no special
  authority at all — deliberately, it is the part of the system your agent talks
  to — so the two things it needs made for it have to be made by the system that
  starts it, and neither was. It now is: the place a turn's work is fenced into,
  and the folder your agent's door goes in.

  It was fixed by standing the same configuration up under a real init and
  watching it fail the same way, then watching it work: the agent asks to list a
  folder and is told, in the words you would read on screen, that nobody granted
  it; your own side of the socket answers; anybody else on the machine is turned
  away at the door; the refusal is written into the record; and stopping the
  service takes the door away with it. **This is not yet a machine that has been
  watched booting into all of that** — that needs hardware — and the file that
  tracks what has been proved on one still says so.

- **Four more of the models alo OS offers have been tried, and none of them
  passed either.** Every model small enough to run on a machine with no
  graphics card has now been put through the same test as Phi-3 Mini: eighty
  attempts at ten ordinary requests — list this folder, rename this file, put
  this window on the left half of the screen. **Three of the eighty were
  instructions your machine would have acted on.** So Llama 3.2 3B, Qwen2.5 3B,
  Gemma 2 2B and SmolLM2 1.7B all now say `rarely` where they used to say "not
  measured".

  That is a worse-sounding catalogue and a more useful one. Five of the twelve
  models are now a measured answer rather than a shrug, and the five are exactly
  the ones you can run without a graphics card — so somebody with an ordinary
  laptop can find out in a moment what used to cost them an hour of downloading.
  The remaining seven need more memory than the machine doing the measuring has;
  they still say "not measured", and that is now the whole of what is left
  unsaid rather than most of it.

  **What your machine offers you has not changed**, and the reason it gives is
  the same sentence with a different number beside it: of the five models it
  would pick between without asking you to read a licence first, two have now
  been measured rather than one, and neither is good enough. The other three of
  the four are models whose commercial use carries conditions, so they were
  never in that shorter list — their grades are on the page where you pick a
  model yourself, which is where they matter. The other answers — a model you
  brought yourself, or somewhere else you have chosen to send the question — are
  still offered rather than substituted for you, and the models are still
  offered for what they are. Losing the agent is not the same as losing the
  model.

- **One of the models alo OS offers has now actually been tried, and it did not
  pass.** The catalogue has always carried a line about whether a model can
  *drive* alo OS — not merely whether it will run on your machine, but whether
  it can reliably produce the kind of precise instruction an agent turn is made
  of. Until this change that line said "not measured" against every model,
  because nobody had ever run the test against a real one; a catalogue full of
  honest shrugs is better than one full of guesses, and it is still not much use
  to anybody.

  Phi-3 Mini has now been put through it: twenty attempts at ten ordinary
  requests — list this folder, rename this file, put this window on the left half
  of the screen. **Your machine would have acted on none of them.** It came
  strikingly close, getting the outer shape of nearly every answer right and the
  innermost part — which file, which folder, which name — wrong almost every
  time. So its entry now says `rarely`, which is a thing somebody can read before
  they spend an hour downloading it.

  What you see if you have that model is a small change and an honest one. A
  machine with no graphics card still offers you no local agent, and the reason
  it gives has changed: it used to say nobody had measured any of these, and it
  now says one was measured and was not good enough. Those are different
  sentences, and only one of them was ever true. The model is still offered for
  what it is — it runs, it answers, and losing the agent is not the same as
  losing the model.

- **There is now an alo OS you can build into a machine.** Until this change
  this repository was twenty-four pieces of an operating system and nothing that
  was one: no image, nothing that starts anything, nothing that had ever been
  asked to come up on its own. From this change one command produces the whole
  thing as a single bootable image — the agent service, the small component that
  puts the boundary into your kernel, the accounts your machine has and the
  places they write.

  It is deliberately the smallest machine that means anything. There is no
  desktop in it, no windows and nothing to sign in at, because those are the
  parts that are not finished; what is in it is the part that is. The two
  services start in the order that matters: **your machine's boundary is in
  place before anything your agent can reach exists**, and it stays in place
  after the thing that put it there has finished and gone.

  **The image builds; nobody has booted it yet.** That is a separate promise and
  it is not being made here — an image that builds is not an image that boots,
  and the roadmap says so beside this line rather than quietly counting one as
  the other.

  Two things fell out of building it that are worth saying plainly. The
  operating system underneath alo OS turns out to already be able to enforce a
  grant in the kernel — something this repository had read in a document and
  never checked. And a login number used as the example everywhere in this
  project turned out to belong to something else on that system, so alo OS's
  agent would quietly have been put in the wrong group; the numbers moved, and
  the build now refuses to produce an image where that could happen again.

- **The part of alo OS that constrains your agent is no longer part of your
  agent.** Putting a boundary into your machine's kernel takes a kind of
  authority no ordinary program has — and until this change the service that
  talks to your agent was the thing that had it. That was the wrong shape. That
  service is the largest piece of alo OS and the one thing on your machine that
  talks to the outside world, so it is the piece most worth breaking into, and it
  was holding the power to watch every file opened on the machine.

  From this change a separate, very small component does that job. It runs once
  while the machine is starting, before anybody has signed in; it takes no
  settings, no file to read and no choice about what to load, because there is
  exactly one thing it can load and it is built into it. Then it finishes. **The
  agent service now holds no special authority at all** — what it can do is write
  one line into one file it has ordinary permission on, which is how it tells the
  kernel what a single piece of your agent's work may reach.

  Two things change that you might notice. **Stopping the agent service no longer
  takes the boundary off the machine**, which is right: your agent's constraints
  should not end because a service running as you was stopped. And **a machine
  whose boundary was never put in place now says so plainly** — the agent service
  refuses to start and names the thing that should have run first, instead of
  reporting that it could not do something privileged.

- **The part of alo OS that watches your agent is now measured for whether it
  watches you.** The boundary an agent's work runs inside is a small programme
  loaded into your machine's kernel, and there is an uncomfortable fact about
  where it sits: the kernel calls it for *every* file opened on the machine, by
  every program, all day. Yours included. The only thing standing between that
  and a record of your whole day is that the programme has nowhere to write
  anything down.

  That was a promise in a comment until now. It is a test on a running kernel
  from this change: ordinary programs — nothing to do with any agent — spend a
  day opening files while the boundary is loaded, and afterwards every place
  something could have been written is checked and found exactly as it was. The
  same check is made at the moment the boundary does its actual job and stops an
  agent reaching a file, because that is the moment there would be something
  worth recording.

  It was also checked the other way round, which is the half that matters: a
  version of the programme that kept a note, and a version that wrote a line to
  the kernel's log, were both built on purpose and the test caught both. A check
  that has never caught anything is not a check.

- **What an agent does to your files now happens inside the kernel's boundary,
  and not because our own code was polite about it.** Everything before this was
  the mechanism on a bench: a boundary that worked, a way to say which places one
  piece of work may reach, and nothing joining them. They are joined now. When
  your agent reads a file or moves one, alo OS works out the places that
  particular request has to open, tells the kernel, puts the work inside, and
  takes the authority away again the moment it is finished.

  **What is deliberately left outside the boundary is the record.** The note of
  what your agent did is written after the work comes back out, because a piece
  of work that was bounded across its own evidence would be refused the right to
  write it — and a machine that acts without writing down what it did is the one
  thing alo OS will not be.

  **A machine that cannot do this will not run an agent at all.** If the kernel
  will not take the boundary, the agent service does not start; if a single
  request cannot be bounded, nothing is attempted, nothing is refused, and you
  are told plainly that the machine — not your agent, and not what you asked for
  — is what needs looking at. There is no setting that turns this off, and there
  is no quiet path where the work happens anyway.

  The sentence you read when that happens is now translated like every other
  sentence in alo OS. It used to live in a part of the system that only exists on
  the machine's own kernel, where nothing could look it up, so a person on a
  machine with a broken boundary could have been shown an internal name instead
  of a sentence.

- **Renaming, moving and archiving a file can now be done inside the kernel's
  boundary at all.** Each of those makes a *new* name somewhere, and a name
  cannot be made in a folder nothing is allowed to open — so alo OS now works
  out, for each of the six things an agent may do to files, exactly which places
  the work has to reach: the ones the request named, plus the folder any new
  name goes in. Nothing more. The archive a request would write is never itself
  part of the boundary, because it does not exist yet and there would be nothing
  to point the kernel at.

  **Where somebody has granted a single file rather than a folder, renaming it
  reaches the folder that file sits in, so the kernel's boundary is wider than
  the grant in that one case.** That is written down rather than glossed over.
  The grant is still what decides: alo OS refuses to make a name nobody granted,
  before anything on the disk is touched. The kernel's boundary is the floor
  under a mistake in our own code, not a second copy of the rule.

  And the six are now held to the boundary's size by a test rather than by an
  argument in a file that cannot see them: a boundary holds four places, the
  widest of the six needs two, and a seventh that needed five would fail the
  build instead of failing on somebody's machine.

- **The kernel's boundary is now drawn around exactly what the agent was asked
  to touch, and no more.** Some of the things an agent can be asked to do name
  two places at once — moving a file names the file *and* the folder it is going
  into — and until now the boundary the kernel enforces could only be drawn
  around one of them, so half of those could never have run.

  It could have been fixed by making the boundary cover everywhere the person had
  granted, and that is not what was done. The boundary is drawn around the places
  **this one piece of work** named, which is narrower: a person who has granted
  their agent four folders and asks it to tidy one of them has a boundary around
  that one, and the other three are as unreachable to a misbehaving agent as
  anything else on the machine.

  Measured on a real kernel rather than reasoned about. An agent's work bounded
  to two folders opens a file in each while a private key beside them is still
  refused — and a folder the person granted, but this piece of work never named,
  is refused too.

- **An agent's work can now be put inside the kernel's boundary without alo OS
  starting anything at all.** The boundary that makes a grant real — the kernel
  refusing a file the agent was never granted, rather than alo OS politely
  declining to open it — was proved a fortnight's worth of work ago against a
  test that ran the agent's work as a *separate program*. That is not how alo OS
  is built, and it must not be: a system that starts a program to do an agent's
  work is a system with a program to choose, and the whole of alo OS's second law
  is that there is no such choice anywhere in it.

  So nothing is started. The work an agent asks for is already running inside the
  agent service — it is one of six file operations on a closed list — and it is
  **that** which now steps into the kernel's boundary and back out again. One
  thread of the service is inside; the rest of the service, including the part
  that writes down what happened and the part that answers the person, stays
  outside. A boundary around the whole service would have put the record of the
  agent's work inside the agent's own grant.

  Measured on a real kernel rather than reasoned about: while the working thread
  is refused a private key it was not granted, another thread of the same service
  opens the same file at the same moment.

- **A person whose agent cannot be bounded is now told so, in their own
  language.** alo OS will not let an agent act on a machine where it cannot hold
  it to what was granted — that was already true, and until now the person got
  silence. There are thirteen ways the machine can be in that state and none of
  them is about what was asked for; the person reads one sentence saying that nothing
  was done, that nothing was refused either, and that whoever set the machine up
  is who has to look at it. The technical reason still goes, in English, to the
  service log where an administrator will find it.

- **Thirteen sentences in the developer documentation had lost their links, and
  now the compiler will not let that happen again.** Somebody reading
  `alo-protocol` or `alo-asking`'s published documentation would find sentences
  saying *see this for why* with nothing to follow: the link pointed at a file
  that is internal to the crate, so rustdoc quietly dropped it and left ordinary
  prose behind. Nothing was ever wrong on screen, which is exactly why nobody
  noticed. Each one now names the file in plain text, so a reader is told where
  the reasoning lives instead of being offered a door that is not there — and
  three of them were sentences whose whole point was that the thing is internal,
  where a link was the documentation contradicting itself. The build now refuses
  the next one rather than warning about it.

- **The agent's door moved to somewhere the agent can actually reach.** The
  daemon's socket was inside the person's session directory, which the login
  manager creates so that only the person may enter it — and alo OS's agent is a
  separate login on purpose, so every connection it made was refused by that
  directory before any of alo OS's own permissions were consulted. The person's
  side worked; the agent's could not have worked on any real machine. It is now
  `/run/alo/<uid>/agentd.sock`, one directory per person, and every rule the old
  path had is unchanged: the person owns it, the agent's group may enter it,
  nobody else can see that it exists.

  **Who makes what is now three answers instead of one.** The image makes
  `/run/alo` at boot and the daemon refuses to create it — a machine missing it
  is told which directory is missing and who makes it, rather than having one
  invented at a mode a service chose. The person's own directory is made when
  their session starts, and it goes with the socket when the daemon stops, so a
  machine nobody is signed in to has no door standing open. Anything else in
  that directory is left where it is.

  This is a **change to a published path**, taken now on purpose: nothing outside
  this repository speaks to `alo-agentd` yet, and after the first release the
  same move would need a version and a migration. `docs/decisions/0017-…` is the
  decision and what was rejected on the way, including running the agent as the
  person — which would have made the problem disappear along with the boundary
  the whole design rests on.

  What this does not yet claim: the door has not been knocked on by a second
  login since it moved, because that needs an image with `/run/alo` in it and
  there is no image yet.

- **A person can now say which model answers their questions, in a file of their
  own.** alo OS reads `~/.config/alo/settings.toml` — the model that answers, and
  the languages they read, and nothing else. It is per-person, because a machine
  may have several people on it and one person's model is not another's, and it
  is deliberately not in `/etc`, where an administrator reading it would be
  reading somebody's preferences on their own computer.
  `docs/contracts/person-settings.md` is the file's shape, and a settings panel
  or a text editor are both ordinary ways to write it.

  **A machine nobody has configured is not an error and gets no default.** No
  file means nothing has been chosen, and a question put to a model is answered
  with exactly that rather than with a guess. A model alo OS picked would be
  alo OS answering a question that is the person's, and it would be the wrong
  answer on the day somebody wondered where their words went.

  **Where an organisation has set a rule, the rule bounds the choice and does
  not replace it.** A machine told to keep questions inside the building refuses
  a choice that would leave it, in words naming what refused and where it would
  have gone — it never quietly answers from somewhere permitted instead. That
  substitution is the comfortable failure: nothing looks broken, and the person
  believes they know where their question went while being wrong about it.

  **A settings file that is there and wrong gives up nothing at all.** A typo in
  the language line does not leave the model setting standing; the file is
  refused whole, in the language the machine is already showing, naming the path
  to open. Half a settings file honoured is the machine choosing the other half.

  What this does not yet do is answer the question: the choice is read and
  checked, and wiring it to a running model is the next piece of work.

- **The kernel refused it.** The promise the entry below could not make is now a
  test that runs: an agent turn granted one folder opened a file inside it, and
  the same turn reaching for a private key beside it was stopped by the Linux
  kernel with the ordinary *permission denied*. Nothing in alo OS made that
  decision — no verb was validated, no policy was asked, no sentence was written;
  a process opened a file and the machine said no. When the turn ended, the same
  key opened, because the authority was gone rather than revoked. A process that
  is not a turn was never affected at any point.

  What stood in the way was ours rather than the machine's, and it is worth
  saying because of the shape of it. The boundary asks the running kernel where
  it keeps its own fields, so that alo OS is never compiled against one kernel
  version and quietly wrong on the next. On Linux 6.18 one of those fields moved
  inside an unnamed group — perfectly ordinary C, and something the kernel had
  always been allowed to do — and the question was being asked in a way that
  could not see into one. The answer that came back was *this kernel does not
  have it*, which was a true statement about the search and a false one about the
  machine, and it would have sent whoever read it to look at their computer. The
  question is now asked the way the language actually works, so it holds for
  fields that move rather than for the one that moved.

- **The kernel-enforced grant is written, and it is not yet proved.** alo OS now
  builds the thing ADR 0015 describes: a small programme that runs *inside* the
  Linux kernel, on the hook every file open goes through, holding one entry per
  agent turn — the folder that turn may reach. While a turn is running, a file
  outside that folder is not declined by our code with a polite sentence; the
  open fails, at the kernel, the way a permission failure has always looked. When
  the turn ends the entry is removed and the authority is gone rather than
  revoked.

  It is written in Rust on both sides, with no C anywhere and no kernel patched,
  and it reads the running kernel's own description of itself to find out where
  that kernel keeps its fields — so it is not compiled against a kernel version
  and a machine that takes a kernel update does not quietly start enforcing the
  wrong thing. If the kernel will not say, or says something the programme does
  not expect, the boundary refuses to load at all rather than loading and being
  wrong.

  **What has not happened is the part that matters, and it is not ticked.** The
  two tests that would show a real kernel refusing a real file have never run:
  the machine this was built on cannot attach a BPF programme at all, for a
  reason in the kernel that predates any of this work, and the attach hangs
  instead of failing. That is now a third requirement in `docs/hardware.md`,
  beside the two that were already there, with the one-line check for it. Nothing
  in this release claims a kernel refused anything.

- **alo OS now says in public what its kernel has to be able to do before it can
  enforce a grant — and how to check, in a way that does not flatter the
  answer.** The promise is that a verb reaching outside what you granted it
  fails at the kernel rather than being declined by our own code, which is the
  difference between an audit log and a guarantee. That needs a kernel with the
  BPF security module both **built in** and **actually started**, and those are
  two different questions: a kernel can have it compiled in and never start it,
  at which point the obvious check says yes and nothing is enforced. So
  `docs/hardware.md` asks the kernel what it is running rather than what it was
  built with, and anyone judging a machine for alo OS can run the same three
  commands and get the same answer we would.

  The first kernel we measured this way fails it, and it is written down beside
  the requirement rather than left out of it.

- **When your machine has no model for the agent, it now tells you about the
  weights you may already have.** That screen used to name two ways out — a
  machine on your network you have paired with, or a provider you add — and both
  of them are somewhere other than where you are sitting. Since weights you
  bring yourself became a thing alo OS runs, there is a third answer that needs
  no other machine, no account and no network, and it was the one answer the
  refusal did not mention.

  There are now three lines, in one order and never fewer: why this machine has
  nothing for the agent, then that this catalogue is what alo OS offers rather
  than everything it can run, then the two places elsewhere. The order is
  outward from your machine — what stays here above what leaves — and it is not
  a recommendation: alo OS names all three and still chooses none of them,
  because quietly picking one is what it exists not to do. Nothing anywhere says
  which you should prefer, and there is no setting that would.

- **You can run a model we never catalogued.** Point alo OS at weights that are
  already on your machine and it keeps them beside the ones we offer, rather
  than only offering ours. The catalogue is a recommendation — it states
  licences and honest costs so you can choose well — and it was quietly the only
  way a model could reach the machine at all, which made a walled garden out of
  a product whose whole claim is that the hardware is yours.

  **What you bring is yours, including its licence.** alo OS states the licence
  of everything it offers and will not download a model whose terms it has not
  stated. It says nothing at all about the licence of weights you brought
  yourself — not "unknown", not a warning, nothing — because a machine that
  printed a licence field beside your model would be implying it went and
  looked. What it says instead is one line: these are yours, and so are the
  terms.

  **And it warns rather than refuses.** A model larger than the memory in your
  machine is said so plainly, once, at the moment you add it — and then run
  anyway if that is what you asked for. There is no size at which alo OS
  declines to try on hardware you own. The one thing it still holds back is
  giving a model your agent turn without a measurement, because a model that
  cannot produce a valid instruction is a bad agent on anybody's machine — and
  you can run that measurement against your own weights and write down what it
  earned.

- **alo OS will not put the name of something it rents in front of you.**
  Your machine runs on parts we chose and you did not — the thing that runs a
  model on it, the thing that packages an application, the thing that starts
  the service — and *the Flatpak could not be installed* asks you to go and
  find out what a Flatpak is before you can work out why your application is
  not there. That was already the practice; it is now a test that runs on
  every change, over every sentence alo OS says, every note a translator works
  from, and every key. It finds nothing today, which is the whole point of
  having it.

  Names that stay: `.zip`, because that is the ending your archive has to have;
  `https`, because that is what your provider's address starts with; and the
  Windows logo on the key between Ctrl and Alt, because that is what is printed
  on your own keyboard. Those describe your things, not ours.

- **The agent service is now something a machine can start.** Everything it is
  made of has been here for a while; what was missing was the process that puts
  it in order. `alo-agentd` now starts, reads what this machine is, loads every
  word alo OS can say, opens the record before it opens its socket, serves, and
  stops when it is asked to — and it has been run that way on a real Linux
  machine with a real person's login and a real agent's, rather than only in
  tests.

  **It refuses to run as root**, whatever any file says, because a service
  holding authority you do not have yourself is the thing every grant in alo OS
  exists to make unnecessary. **It stops cleanly when it is told to**: a stop
  arrives as a signal, ends the turn that was open, gives back the grant that
  turn was holding and takes the socket away, rather than the service being
  killed mid-sentence.

  **A machine with no translations still starts**, says everything in English,
  and writes into the service log exactly what failed to load. So does a machine
  whose record file does not exist yet — it is created, with its first line
  already in it, so a record that is missing can never be read afterwards as a
  day on which nothing happened.

  **What it cannot do yet is say so plainly.** Nothing has been granted on a
  freshly started machine, because nothing can yet grant anything — there is no
  screen to pick a folder in — so every verb an agent asks for is refused, and
  every refusal is written down. And running it for real turned up something no
  test here could see: your session's directory is private to you, so an agent
  that runs as a login of its own cannot reach the socket underneath it at all.
  Where the socket goes instead is being decided rather than patched around, and
  until it is, the agent's side of this service works in tests and not on a
  machine.

- **alo OS can now be translated, and a translation is a file rather than a
  rebuild.** Every sentence the system says has been named and written down for
  a while; what was missing was anywhere for the other language to come from.
  A translation is one file per language in `/usr/share/alo/translations`, it
  ships in the image, and it covers the whole machine rather than one program —
  so *how much of Maltese is done* has one answer instead of one per window.
  `docs/contracts/translations.md` is the file, for whoever writes one.

  **A machine never stops over a translation.** One that is missing, half
  written, or written for a later alo OS leaves your machine speaking English
  and writes what was wrong into the service log — because a machine that
  refused to start could not tell you why, the sentence explaining it being in
  the file that did not load.

  **And a mistake in one line costs that line.** A sentence that would come out
  with a hole where your file's name should be is left out and the rest of your
  language is shown; what is not translated is shown in English and says it is
  English. Without that, a single string renamed in a release would turn your
  language off entirely, on every machine at once, in the release that renamed
  it.

- **A machine you have set a retention rule on now actually keeps it.** If your
  machine is told to keep the record of what your agent did for ninety days, it
  removes what is older than that once an hour while it is running — starting
  the moment the service comes up, so a machine that was switched off for six
  months catches up before its agent does anything. Nothing changes on a machine
  that keeps everything, which is what one ships with: it still sleeps until
  somebody says something rather than waking on a timer for work it does not
  have. A tidy-up your machine could not make is counted and does not stop it
  serving, because nothing is removed in one — that leaves you with more
  evidence than your rule asks for, not less.

- **A machine can now be told what it is, in one file, and it refuses to
  believe a file anybody could have written.** Which login is yours and which is
  the agent's, what your agent is called where its grants name it, how long a
  turn lasts and how long a change waits for your answer, where the record of
  what happened is kept and for how long: all of it in
  `/etc/alo/agentd.toml`, all of it written by you or by whoever manages the
  machine, and none of it decided on your behalf. A key left out is a machine
  that does not start rather than a machine running under a number nobody
  chose.

  **The file names which login is the agent, so whoever can write it can name
  themselves your agent.** That is why alo OS checks the file before it reads
  a word of it: it may not be a symbolic link, it has to belong to you or to
  root, and nobody else may write it. Both checks are made on the file that is
  actually opened rather than on the name, so the description that was checked
  and the description that was read cannot be two different files.

  Two things are refused outright rather than accepted quietly. **A turn or an
  approval longer than a day** — what you approve is a sentence, not a session,
  and a proposal standing for a week would be Monday's yes running on Friday's
  machine; it is refused rather than silently shortened, because a machine
  running under a description nobody wrote is worse than one that says why it
  will not start. And **a description written for a newer alo OS**, which is
  refused as such rather than half-understood.

  If your session has not said where its runtime files go, alo OS does **not**
  guess: no `/tmp`, no directory worked out from your user number. A socket
  your approvals travel over does not go somewhere anybody could have got there
  first.

- **There is something behind the door now: your agent can ask for a change, and
  you can approve it from where you are, while it waits.** This is the first
  time in alo OS that the whole of a turn happens on a running machine rather
  than in a test — your agent connects and asks for something, what it proposes
  comes back to you as one sentence, you say yes or no in your own window, and
  it is done or it is not before the agent hears anything.

  That sounds obvious and it is the hardest thing here, because the two of you
  are on two different connections. A service that finished listening to your
  agent before it looked at you would wait forever: the agent is waiting to be
  told what happened, and the only thing that can tell it is an answer from a
  window nobody is listening to. So it listens to both at once — and it does it
  by sleeping until one of you says something rather than by checking on a
  timer, which means **a machine nobody is asking anything of costs nothing at
  all.** No waking up every few seconds to discover that nothing has happened.

  **A turn is your agent's connection, and it ends when that connection does.**
  A change nobody answered goes away with it rather than standing over into
  whatever you ask next; a grant the turn made goes back at the same moment,
  including when the service stops or the machine runs out of room to write
  things down. Your machine holds one turn at a time, so a second agent
  arriving is told so and turned away rather than let into the first one's
  turn — it is not handed anything that was granted for somebody else's
  question. A second window on your own side gets a sentence too, telling you
  which of the two things in front of you to close.

  **And a machine that cannot write down what it did stops doing things.** If
  the disk holding the record fills up, the service does not carry on obliging
  your agent with no evidence of any of it — it stops, and says which disk to
  make room on. Everything smaller than that is survived and answered: a
  message that is nonsense gets a sentence and the connection stays open, a
  message with no end to it gets a sentence and then goes, and somebody who is
  neither of you is still closed on without a word.

  What is still owed is the file that tells this service what your machine is:
  which folder, which two logins, and which model answers a question. Until
  that exists, asking your agent to put a question to a model is answered
  honestly — *nothing on this machine has been chosen to answer questions* —
  rather than guessed at.

- **Your agent and you now reach the machine through the same door, and it can
  tell the two of you apart — because the operating system does, not because
  either of you says so.** alo OS has always had two lists: what an agent may
  ask for, and what only you may answer. Reads, proposals and questions are the
  agent's; approvals, declines and *what am I being asked* are yours. Until now
  that division was a promise made by the code on this side of the socket, and
  the thing in front of it — the socket itself — did not exist.

  It does now, and the division is the kernel's. Your agent runs as a login of
  its own, you sign in as yours, and when either connects the daemon asks the
  operating system who is really at the other end. There is no field in a
  message that says *I am the agent*, no token that could be copied, and nothing
  a program could put on the wire to be taken for you. **A program that asks to
  approve a change on the agent's connection is refused, and so is one asking to
  read your files on yours.**

  Three things follow, and each of them is a refusal rather than a setting.
  **A machine where you and the agent are the same login does not start the
  service at all** — on such a machine the side proposing a change could approve
  it, and starting anyway with both doors quietly become one is the failure the
  whole design exists to prevent. **Nobody else on the machine can reach the
  socket**: it lives in a directory only you and the agent's group can enter,
  and anybody else who does get to it is closed on without a word. **And the
  daemon will not delete something that is in its way** — a file where its
  socket belongs is left exactly where it is, and it says what to move rather
  than moving it.

  What was still owed when this landed was the service that stays running:
  the door and who is through it, not yet the thing holding a conversation on
  the other side. The line above it is that thing.

- **The catalogue now says whether a model can actually work as your agent, not
  only whether it will run — and it stops recommending ones nobody has
  checked.** Every entry used to answer *how big is it*, *how much memory does
  it need*, *how does it behave without a graphics card* and *what may I legally
  do with it*: everything about running, and nothing about working. But an agent
  turn asks a model for a precise, typed instruction several times over, and
  that is the thing small models are worst at. Sentences they manage; structure
  they lose. A model that answers beautifully on your laptop and cannot produce
  one workable instruction is useless as an agent, and until now your machine
  would have handed it your files.

  So an entry states that too, and **it is a measurement rather than an
  opinion.** Ten fixed requests are put to the model — one for each thing an
  agent on alo OS can do — and each answer goes through exactly the door and the
  checks a real request from a real agent goes through. Nine in ten, and the
  model may be your agent. Fewer, and it may not.

  **Which means your machine currently offers you no local agent, and says so
  plainly.** Nobody has run the measurement against a real model yet, so every
  model in the catalogue says *not measured* — and *not measured* is not treated
  as *probably fine*. Rather than recommending one and hoping, your machine
  tells you no model on it has been measured, that this is not a verdict on
  those models, and that you can use a machine you have paired with on your
  network or a provider you add. It names both and chooses neither: there is no
  path in which it quietly starts sending your questions somewhere else.

  Nothing is taken away. Every model in the catalogue still runs, still
  downloads, still answers questions. What changed is that your machine no
  longer *recommends* one for a job it has never been checked at.

- **Running out of credit now says so, instead of telling you your key is
  wrong.** A provider that answers *payment required*, or that has stopped
  serving an account with nothing left in it, used to reach you as one of two
  unhelpful sentences: *the key for this provider was not accepted*, which sends
  you to check a key that is perfectly correct, or a bare status number. It now
  reads as what it is — the account has run out, nothing will be answered until
  it is paid for, **and nothing else about your machine has changed**.

  It is not treated as an error, because it is not one: an account with nothing
  left in it is an ordinary state of an ordinary account, and the model on your
  own machine goes on answering exactly as before. Your machine says it once,
  where it happened, and then carries on — there is no reminder, no badge and no
  prompt to buy anything, which would be the greyed-out panel alo OS already
  refused wearing a different coat.

  **And it never spends your money somewhere else instead.** A question that
  failed because the money ran out opens exactly the same doors as one that
  failed because nothing was running: a place you approve, once, or nothing. The
  worst reading of *never a silent fallback* would be a machine that quietly
  asked a provider you still had credit with, and there is no code path here
  that could.

  Two things your machine deliberately does not guess. A provider asking you to
  slow down is still a provider asking you to slow down — telling you to pay for
  that would be a bill for nothing — and a key that really was refused still
  reads as a refused key. When the reply does not clearly say the money is gone,
  nothing about it changes.

- **What the service says back is now written down too, and every sentence in it
  says whether anybody translated it.** A read answers with what your machine
  found — what is in a folder, what is in a file, what a search turned up — as a
  shape rather than as prose, so neither your screen nor a model has to parse a
  sentence to know what happened. A change you approved answers with what it
  did. A question answers with the model's words **and where they came from**,
  and there is no shape that carries one without the other.

  **Your screen can now ask what is waiting.** Until now the list of changes an
  agent has put to you existed only inside a turn, so a screen that started,
  restarted or attached late had nothing to draw. It can ask, and what comes
  back is the number *and* the sentence for each one — because a number on its
  own would be a screen asking you to approve *change 7*.

  Every sentence that crosses says where it came from: somebody translated this,
  nobody has translated it yet, or alo OS asked for a string it never declared.
  So English shown in a Latvian session is something your screen can mark rather
  than something nobody finds out about.

  **A file whose name your machine cannot spell is counted, never quietly
  dropped.** A path is not always text, and a format that assumed otherwise
  would have failed on somebody's real filename. So a search that found five
  files and can show four says four *and one it could not name*, and a file that
  really was moved is still reported as moved even when there is no way to spell
  where to. What your screen never has to wonder is whether a list was complete.

  The socket itself and the long-lived process behind it are still to come.

- **Your agent and your screen now speak to alo OS over two separate doors, and
  an agent cannot approve its own change.** Everything a client can say to the
  service that runs verbs is now a closed, written-down list of five requests:
  three an agent makes during a turn — read something it was granted, propose a
  change, ask a model something — and two your screen sends, which are *yes*
  and *no* to one change, by its number.

  They are two lists rather than one, and that is the whole point. A door that
  took both would be a door where the side that proposed a change could also
  answer it, and *one approval, one execution, given by a person* would be true
  of the machinery and false of the socket in front of it. An approval arriving
  from an agent is refused, in the language you read.

  **Nothing a client sends can carry a command.** Not because something checks
  for one, but because there is no field for one to arrive in: a request names a
  verb from the list your machine offers, and gives text or whole numbers. There
  is also no way to say *who* is asking, *when* it is, *which turn* this is, or
  *where* a question should be answered — all four are the machine's to know,
  and a request that named any of them would be a way to help itself to
  something.

  A message this machine cannot read is refused **in the language you read, and
  never in silence**, with a different sentence for each of the seven ways it
  can go wrong — including *this comes from a newer alo OS than yours*, which
  sends you to an update rather than to a bug report. None of those refusals
  quotes the message back at you, because what arrived is text nobody checked.

  The socket itself and the long-lived process are still to come; this is what
  goes in, and the entry above it is what comes back.

- **Your agent can now put a question to a model inside a turn, and what left
  your machine is on the disk before the answer reaches it.** The three ways
  alo OS can have a question answered — a provider you added, the model alo OS
  runs for you, or an OpenAI-compatible service you started yourself — were all
  built and none of them was joined to a turn. They are now, at one door.

  What that gives you is law 1 in the place it is hardest to keep. A question
  that goes to a provider is on the indicator while it goes and in the record
  afterwards — **including one that never came back**, because a machine that
  wrote down only the questions that were answered would report a quieter day
  than it had. A question your organisation's rule will not let leave is
  refused in that rule's own words and written down as a refusal, not as
  something that left. And a question answered on your own machine puts nothing
  on the indicator at all, because there is nothing to put there: it is the
  absence of a departure rather than a counter that reads zero.

  **A failure still asks you before it asks anywhere else.** When the place you
  chose does not answer, alo OS shows you what happened and what else it could
  ask — and asks none of it. Taking one of those offers is something you do,
  and the second attempt is shown and written down exactly like the first. The
  offer outlives the turn, so you can think about it for as long as you like
  without anything of yours staying reachable in the meantime.

  What you asked and what came back are still nowhere: the record keeps that a
  question was asked, by which agent and where it went, and never a word of the
  question or the answer.

- **A whole turn now happens in one place, and what your agent did is on the
  disk before it is told anything.** Until now every step of a turn was built
  and correct on its own and nothing joined them: what your invocation offered,
  what your agent asked for, the sentence you approve, the file that moves and
  the record of it were five pieces with no order between them. There is an
  order now, and none of it can be skipped.

  What that gives you is one promise that used to be a sentence in a document.
  **Nothing is handed back to your agent that has not been written down first** —
  every read, every change and every refusal, whether the answer was yes or no.
  A turn that could not write something down **stops**: nothing more happens
  under it, because a machine that has quietly stopped keeping evidence of what
  its agent does is worse than one that says so.

  Three other things follow. Your agent asks for a verb by name and values, and
  the machine makes the call — there is no way to hand it something already
  decided, which is what *no verb runs an arbitrary command* means when a real
  turn is running. Your machine offers exactly the things it can actually do,
  so you are never told *the machine could not* about something it was never
  able to do. And a change you were asked about and did not answer leaves no
  trace at all: what is written down is what you *said*, never that you stayed
  quiet.

- **An address that only looked like your own machine is no longer trusted as
  one.** alo OS decided whether an address was on your machine by checking how
  it *started*, so `http://localhost.attacker.example`,
  `http://127.0.0.1.attacker.example` and `http://127.0.0.1@attacker.example/`
  all counted as your own computer. Any of the three could be added as a
  provider over an unencrypted connection, with your key attached — and a
  question sent to one would have left your machine **without appearing on the
  indicator**, which is the one thing this system exists to make impossible. The
  address is now read properly: the host is taken out of it and matched whole,
  and the whole of `127.x.x.x` counts rather than only `127.0.0.1`.

  One thing got stricter as a side effect: an address written in the short form
  `http://127.1` is now treated as somewhere else, so alo OS asks you to write it
  out in full. `docs/quirks.md` says why that is the right way round to be wrong.

- **A question can now be answered by an OpenAI-compatible service you run on
  your own machine** — vLLM, llama.cpp's server, LM Studio — and it counts as
  your machine, not as a provider. Nothing leaves, the indicator stays quiet,
  and the answer says *on this machine*, because that is what actually happened.
  alo OS does not manage such a service: it did not install it, and it will not
  pretend to list or download models on your behalf.

  **It will not carry your question to an address that is not your machine.**
  That is a refusal in the type rather than a check somebody has to remember: the
  door with no indicator on it cannot be pointed at a provider, so the one way a
  question could have left unseen does not exist. An address anywhere else is
  sent back to be added as a provider, where you watch it go.

  If your service was started with a key of its own and the key is wrong, you are
  now told that is what happened, rather than being told nothing answered. The
  model alo OS ships is still never given a key and still cannot report one.

- **A question can now be answered by the model on your own machine, and that
  path sends nothing anywhere.** The other half of the change below: alo OS
  could ask a provider you added, and could not ask the model it ships. Now it
  can, through the runtime, and the difference is one you can check rather than
  one we describe.

  **Nothing leaves, and nothing pretends to.** There is no indicator line
  because there is no connection to show — a day of questions answered here
  leaves a record whose *what left this machine* is empty while the day itself
  is still in it. That is the promise about zero inference egress with the half
  of it that is code actually built; the other half is a measurement at the
  network boundary, on a machine, and is still owed.

  **No rule can stop your machine answering its own question.** A machine set by
  its organisation to keep everything on this machine answers exactly as
  normally as one set to permit anything: the strictest rule alo OS has is not a
  rule about you using your own computer.

  **And neither place is ever a substitute for the other.** A model on this
  machine that cannot answer does not quietly become a call to a provider you
  pay for — you are told it failed, told outright that nothing was sent
  anywhere, and asked once, about that one question, whether to try somewhere
  else. It runs the other way too: a question you chose a provider for is not
  answered by the smaller model on your laptop wearing the same face.

  A model that is slow now says so — *the model on this machine did not answer
  in the time alo OS waits* — rather than reporting that nothing was running,
  which on a machine without a graphics card is the ordinary case rather than a
  fault. Nothing here has been run against a real model runtime on any machine.

- **alo OS can now put a question to a model.** Until this change nothing in
  the system did: it knew where an answer may come from, what your
  organisation's rule permits, what to do when the place you chose cannot
  answer, and how to show you what is leaving — and nothing joined those up.
  A question can now go to a provider you added, over https, and come back.

  **You see it go.** The indicator says *@mail is asking a question of Mistral,
  in the EU* while it happens, in your own language, and the line is up before
  the connection opens rather than after. If your machine's rule does not permit
  it, **nothing is sent at all** — not a connection, not a name lookup — and you
  read why in the rule's own words. The rule is asked at the moment the question
  would leave, so one tightened this morning is in force this afternoon.

  **The answer knows where it came from.** *by Mistral, in the EU* travels with
  it, so the sentence beside an answer is one nothing can forget to show: there
  is no way to hold an answer without it.

  **And nothing is ever asked somewhere else on your behalf.** A question that
  fails is a question that failed: you are told what happened, told outright
  that nothing was sent anywhere, and asked — once, about one question — whether
  to try somewhere else. A provider that answers by pointing your machine at a
  different address is refused rather than followed, with your question and your
  key still on this side of it.

  What is not built yet is the same path to a model on your own machine, and
  nothing here has been run against a provider anybody pays for.

- **You can have alo OS with no agent at all, and turning it off takes the
  agent's reach with it that second.** Setup's question about where your AI
  should run has a fourth answer — *not at all* — and it is a setting rather
  than a different edition: you can change your mind either way, whenever you
  like, and nothing is reinstalled.

  Turning the agent off ends **every** grant on the machine in one act. Not
  suspends: ends. The folder you picked in March and the document an invocation
  handed over five minutes ago both stop being reachable on the next question
  asked, and if you turn the agent back on in June what comes back is an agent
  with nothing granted — not June's agent holding March's folders. While it is
  off, nothing can be granted at all, because there is no list for a grant to go
  onto.

  **The record and the "something is leaving this machine" indicator stay.**
  They are not AI features, and somebody who declined an agent may want more
  than average to know what their machine did. So a machine with no agent still
  writes down every errand it ran on its own — signing you in, fetching a model,
  checking for an update — and you can now ask your record the one question that
  claim rests on: *is there anything in here that an agent did at all?*

  And if something does ask on a machine with no agent, it is refused and
  written down, in a sentence that says this machine has no agent rather than
  telling you to go and grant a folder in a panel your machine deliberately does
  not have.

- **What your machine did on its own is now in the record too — and it is the
  one entry with nobody's name on it.** The indicator already showed alo OS
  reaching the network for the three things it does with nobody having asked:
  signing you in, fetching a model, checking for an update. That answered *is
  anything leaving right now*. It did not answer *what left last Tuesday*, which
  is the half of the promise you can actually check, and a promise you can only
  check while you are watching is not much of one.

  Now every one of those errands is written down as it happens, with what it was
  and where it reached, and you can ask the record two questions afterwards:
  what left this machine, and which of it was the machine's own doing. The
  first counts everything that left, because everything that left, left.

  **There is no name on an errand, and that is deliberate.** It would have been
  easy to write *alo OS* into the column that says whose authority something was
  under, and it would have been a lie: nobody granted this machine permission to
  sign you in. So that column is simply empty on those entries — no invented
  identity, nothing for a security tool to file next to your agents, and no
  spelling of any name that answers for them when you ask what one of your
  agents did today.

- **The indicator now shows what alo OS itself does on the network, not only
  what its agents do — and there are three things it does, none of them about
  you.** Until now the light that says *something is leaving this machine*
  answered for agents alone. That is the promise law 1 makes, and it left the
  quieter question unanswered: what does the operating system do when nobody has
  asked it anything? On most systems the answer is telemetry, and you find out
  by reading a settings page.

  Here the answer is a list of three, and it is a closed one: signing you in,
  fetching a model so this machine can answer questions on its own hardware, and
  checking whether there is a newer release. Each of them appears on the same
  indicator, in the same place, in your own language — *alo OS is fetching a
  model from …* — so "nothing has left this machine" stays one thing to look at
  rather than two. Beside the list is the promise itself, and it is a sentence
  you read rather than one we published: **alo OS reaches the network for these
  reasons and no others, and never to say anything about how you use this
  machine.**

  There is no measurement, no diagnostics, no crash reporting and no anonymised
  anything — not switched off, but absent: there is no fourth reason a future
  version could quietly turn on, because adding one means editing a list that
  three tests and a feature-scope rule stand in front of. And your
  organisation's egress policy is deliberately not asked about these: a machine
  set to answer every question on its own hardware has to be able to download
  the model it answers with.

- **A line that is half in a language you do not read now says so, wherever the
  half is.** alo OS builds a lot of its sentences out of smaller ones: *the
  grant over your Invoices folder and everything in it has expired*, *@mail is
  asking a question of alo, in the EU*, *Super+Bild ↑ is already doing
  something else*. Until now only the outer sentence counted, so a line whose
  outer half somebody had translated passed as finished while the clause in the
  middle of it was still English — invisible to the person reading it, and to
  the count of what is left to translate.

  Every one of those clauses now answers for itself, at any depth. A refusal
  naming a place is only as translated as the place; a refusal with another
  part of the system's refusal inside it is only as translated as that one; a
  shortcut is only as translated as the least translated key in it. What has
  **not** changed is what counts as a language: your own paths, hostnames, a
  window's identifier, a colour you typed and the keys that print `Q` or `7`
  are yours and this machine's, not anybody's to translate, and they never mark
  a line as unfinished.

  Nothing you read changes today, because there are still no translations. What
  changes is that the day the first one arrives, half-done work looks half done.

- **When the model you chose cannot answer, alo OS stops and tells you —
  it never quietly asks somebody else instead.** A local model that fails does
  not become an API call. You are told what went wrong and *where* it went
  wrong — "nothing answered on this machine", "nothing was answered by alo, in
  the EU" — and, in the same breath, that nothing was sent anywhere and nothing
  will be unless you say so.

  **Asking somewhere else is something you approve, once.** If your machine has
  another place set up and your organisation permits it, you are offered it in
  a sentence that says where the question would go and what leaving means
  there: it would not leave this machine, or it would leave this machine and
  stay on your network, or it would leave this machine and the building. Saying
  yes is worth exactly one question — never a setting, and never a session. A
  setting you ticked in March cannot be present at a failure in June, which is
  the whole reason there isn't one.

  **And if there is nowhere to offer, you are told which of the two it is.**
  Nobody has set up a second place, or your organisation's rule closed the ones
  you have — and if it is the rule, you read that rule in its own words rather
  than finding an empty dialogue. All of it in your own language, and a line
  that is only half translated says so rather than passing for the language it
  is half in.

- **You choose which edge of the screen your dock sits on — bottom, left, right
  or top — and it is a dock built for that edge rather than the bottom one
  turned sideways.** A dock down the side of the screen puts each application's
  name *beside* its icon and still reads the ordinary way round, because a name
  turned ninety degrees is a name nobody can read at a glance. A dock along the
  bottom or the top puts the name underneath. The clock and the battery sit at
  the far end of the dock as a column when it runs down the screen and as a row
  when it runs across — and the far end of a row is the end you reach last, so
  for somebody reading Arabic or Hebrew it is the left.

  **When there is no room for the names, they give way to icons — and the name
  is still there.** Turn your text up far enough and a dock that had names on it
  becomes a dock of icons, because otherwise it would take a share of your
  screen it has no claim to. Resting on an icon still gives you its name, and a
  screen reader still reads it out; alo OS says so, in your language, in the same
  sentence that tells you what happened. Nothing has been taken away — it has
  moved.

  **Where that line falls is measured rather than judged.** The dock may take
  one part in six of the side of the screen it sits on, a name needs a line of
  text under an icon or five times the text's own size beside one, and the names
  stay for as long as both fit. Those numbers are set by a requirement rather
  than by an eye: text has to reach 200% without losing anything (EN 301 549),
  so on the smallest screen alo OS lays out for, on all four edges, the names
  are still there at 200%. A bigger screen keeps them longer. And the icons
  themselves never shrink below the smallest thing the same standard lets you be
  asked to press.

  Your settings file holds only the edge you picked. A machine nobody has
  touched writes nothing at all, which is what lets a later release move the
  default for everybody who never changed it and nobody who did.

- **What is on your screen when you ask an agent something now reaches it at
  that moment, for that question, and never afterwards.** The window in front of
  you, the text you had selected and the document you had open go with the
  question you asked and nothing else does — there is no verb an agent can use
  to look at your screen, and there is no way for alo OS to build one of these
  without you having pressed the key. When the question is answered, what it was
  given is gone.

  **Only the document you had open lets an agent do anything.** Having a file
  open when you ask is you saying *this one*, so an agent may act on that file —
  that file, not the folder it is in and not the invoices beside it. The window
  you happened to be looking at is different: an agent is *told* it is there and
  can still do nothing to it until you grant it, so asking a question with
  Blender in front of you has never given anything permission to close Blender.
  And text you had selected is text, even when it reads like a filename.

  **You can see what you offered, and take it back.** Each part is shown as its
  own line — and *nothing from your screen was offered* is a line too, rather
  than a blank space you have to interpret. The permission your open document
  creates appears in the same list as a folder you picked yourself, expires when
  the question is finished, and can be revoked in one action like any other.

  **What you were looking at is never written down.** The record keeps what an
  agent *did* and which permission it did it under. It does not keep what was on
  your screen, because a system that wrote that down at every question would
  have built, line by line, exactly the log of your day that this rule exists to
  prevent.

  If you select more than 200,000 characters, only the first part goes with the
  question and alo OS tells you how much was left out — in your own language,
  counted the way your language counts.

- **An agent can now be allowed to move a window to the left half, the right
  half or the whole of the screen — and what you approve reads as a sentence in
  your own language.** *Put org.blender.Blender on the left half of the screen*
  is the whole of what you agree to, and the agent gets exactly that: it is a
  grant over one application, and where a window goes is not something anybody
  grants at all. Two windows put on opposite halves is how you tile a pair of
  them. Quarters are a later release and are not offered, so an agent cannot ask
  for one.

  **The reason it took until now is worth the sentence.** Everywhere an agent
  picks from a list of options — this is the first, and it will not be the last
  — the option had two jobs it could not do at once. Software has to send
  something fixed and unambiguous (`left_half`); you have to read something in
  your own language. Until this release those were one string, so a machine
  reading German would have shown you a German sentence with `left_half` sitting
  in the middle of it. Now they are two: the fixed name is what is sent and what
  the record keeps, and the phrase is what you read and what a translator
  translates.

  **And a half-translated sentence can no longer pass for a finished one.** If
  the sentence has been translated into your language but the arrangement inside
  it has not, alo OS knows the line is not really in your language — so it can
  be marked while the system is being built and counted in what is still owed,
  rather than reaching you as one English phrase in the middle of a sentence
  with nothing anywhere saying so.

- **An agent can now be allowed to open, focus and close an application — and
  closing one asks it rather than taking it away.** These are the first
  capabilities alo OS has that are about applications rather than files, and
  each of them waits for you to approve one sentence: *open
  org.blender.Blender*, *bring it to the front*, *ask it to close*. A grant is
  over one application and covers nothing else, so allowing the agent to close
  your editor is not allowing it to close your browser.

  **"Ask it to close" is exactly what happens.** The application is asked, the
  same as pressing its close button: if it has unsaved work it puts its own
  question up and you answer that. Nothing here takes a window away, because
  approving *close this* is not approving *and throw away the afternoon you
  have not saved* — and unsaved work is the one thing on this list that cannot
  be undone afterwards.

  **Bringing a window to the front waits for approval too.** That may read as
  fussy for something so small, and it is not: a window that can put itself in
  front of the one you are typing into gets your next keystrokes.

  Two things it deliberately cannot do. **There is no way for an agent to ask
  what you have installed or what you have open** — it is told what is in front
  of you at the moment you invoke it, and nothing else, because the list of
  applications on a machine says a great deal about the person using it. And a
  refusal never leaks that either: an application you have not granted is
  refused in the same words whether or not it is installed.

  What you approve names the application the way the system knows it
  (`org.blender.Blender`) with its ordinary name shown beside it, rather than
  the other way round. Two applications can call themselves *Mail*; no two
  share an identifier, and the thing you are agreeing to should not be a name
  chosen by the thing you are agreeing to.

  The fourth verb `docs/features.md` promises — arranging a window — arrived in
  the entry above.

- **The record of what the agent did now survives the machine being turned
  off, and a record that has been shortened says so.** Until now what an agent
  did was kept in memory, which answers *what did it do this afternoon* and
  nothing about last month. It is written to a file as it happens — one line
  per thing that happened, on the disk before the write finishes, so an entry
  is not lost to a machine that loses power a moment later.

  **How long it is kept is one setting, and a machine ships keeping
  everything.** You can say *keep the last 30 days*; you cannot say *keep
  nothing*, and there is no way at all to say *remove that particular
  afternoon*. What ages out is decided by the rule and by the date, so what you
  set is what happens.

  **And a record that has had anything removed from it says so, permanently.**
  This is the point of the whole thing: a machine whose evidence has aged out
  and a machine that did nothing would otherwise be the same short file, and
  somebody asking *what did it do in March* would be told nothing and believe
  it. The record says where it now begins, in the language you read, and no
  later shortening can remove that sentence.

  Two more things it will not do quietly. A line it cannot read is **reported**
  rather than skipped, and a record with one in it is **not shortened at all**
  until somebody has looked at it — tidying the file would tidy away the
  evidence that something was wrong. And a record that is missing is refused
  rather than answered as an empty one, because a deleted record must not read
  as an innocent machine.

  For anybody whose tooling will read these files: the format is written down
  in `docs/contracts/record-file.md` and is a public surface, so it changes
  additively. A record written by a newer alo OS is refused rather than
  appended to.

- **The sentence you approve, the record of it and the refusal that quotes it
  are now one sentence rather than three renderings of it.** *Move
  march.pdf into Archive* is what an agent puts in front of you before it
  touches anything, and until now it was written down in the language the
  capability was declared in — so a machine reading Estonian could show you an
  Estonian sentence, ask you to approve it, and keep an English one in the
  record a security review reads afterwards. Now there is one thing: what names
  the sentence, and the values that go in it. The words are asked for wherever
  somebody reads them, and the screen, the approval and the record all read the
  same thing.

  Two clauses that used to arrive in English inside an otherwise translated
  sentence have gone with it: *what this argument is for*, when an agent asks
  for something without it, and the question quoted back to you when it stood
  too long to answer. Both are looked up with the same vocabulary as the
  sentence around them.

  Nothing about **what may run** changed. A capability is still refused without
  a vocabulary having been loaded, a verb still cannot be declared with a
  sentence that leaves one of its arguments out, and one approval is still worth
  exactly one execution.

  For anybody writing an adapter: a verb is now declared from the same declared
  strings a translator is given, rather than from English that is separately
  translated somewhere else. It is a change to a public surface, and it is what
  makes the guarantee above structural instead of something a test has to hope
  for.

- **The line that says something is leaving your machine is now in your own
  language.** It is the one alo OS is sold on: *@mail is asking a question of
  someone, which has not said where it runs*, read while it is happening rather
  than in a log afterwards. Read in a language you do not speak it is a light
  that blinks, so it moved — whole sentences, one for each of the three things
  an agent can cause, rather than a stem with a place glued onto the end, because
  where the name of a place goes in a sentence is not something a program can
  work out.

  The place inside the line moved with it, and says the same uncomfortable thing
  as the sentence you read beside an answer: a provider that has not said where
  it runs says so in both. A host an agent named — `alo.example` — is shown
  exactly as it was written, because it is somebody's address and not a phrase.
  So are every refusal your organisation's egress policy makes, and every reason
  an address could not be shown at all.

  Nothing about **what may leave** changed, and that is the part worth saying
  plainly: the policy is asked before a connection opens, it is asked without
  words, and a machine that failed to load a translation still refuses exactly
  what it refused before. What was refused is now kept as what it was rather
  than as an English sentence, so the words on your screen and the words in the
  record are one rendering of one refusal.

- **Where your question is about to go is now said in your own language** —
  and so is every reason it will not go there. That is the sentence you read
  beside an answer before you decide whether to paste a contract into the next
  one: *on this machine*, *on the studio workstation, on your network*, *by
  Mistral, in the EU*, or the uncomfortable one, *by someone, which has not
  said where it runs*. Reading the last of those in a language you do not speak
  is the same as not reading it, which is why it moved: it is the only thing on
  the screen telling you the question is about to leave the building.

  When your organisation has set a rule — questions stay in the building, or in
  a named region, or on this machine and nowhere else — the refusal now names
  the rule and the place it stopped, in one language, whichever language you
  read. It is kept as what it was rather than as a sentence, so the words on
  your screen and the words in the record are one rendering. And a machine set
  to keep questions in the building still never reaches out to a provider to
  find out whether its key works: nothing about what is permitted depends on
  which language is loaded, and there is a test that says so.

  Everything else this part of the system says moved with it: the provider you
  were adding and could not, the key you pasted the line around, the model that
  is not installed, the download that stopped. Two of those are worth naming.
  A key never reaches a sentence in any language — neither of the two strings
  about one has a gap for anything to be put into, and a translation that
  invented one is refused. And *there is not enough room for that download* now
  says exactly that: the two numbers sit beside it, for whoever writes a size
  the way your region writes one, rather than inside a sentence that would have
  to count in English.

- **Every way alo OS can tell an agent no can now be read in your own
  language** — which is the half of the system you meet when something does
  *not* happen. A folder you tried to grant and could not, an agent that sent a
  path that could lead somewhere else, a change that was never put to you
  because nothing covered it, a question you answered too late, and the two
  sentences the grants themselves say: *you have not granted this*, and *you
  did grant it and it has run out*. Those two say different things because they
  need different things from you, and both now name the folder and the agent in
  the middle of a sentence that is yours.

  The refusal and what it names are one language. A German machine reads
  *@files wurde /home/anna/Archive nicht gewährt*, with the path and the agent
  left exactly as your machine spells them, rather than a German sentence with
  an English clause inside it. A message that counts something is counted the
  reader's way: *longer than one character* is a different sentence from
  *longer than 255 characters*, and a language with more forms than English has
  is not held to English's two.

  **What is written down is what you were told.** A refusal is now kept as what
  it was until somebody asks it for words, so the sentence on your screen and
  the sentence in the record are one rendering rather than two accounts of one
  moment that nothing keeps equal. Nothing about what is refused changed: a
  machine with no translations loaded refuses exactly what it refused before,
  shows the same English, and says that is what it did.

- The colours you make your machine out of can now be named in your own
  language, and so can everything alo OS says when a value you chose cannot be
  used — a colour that is not written the way a colour is written, a screen whose
  name has a space on the end of it, a background set to change faster than the
  eye can follow, a schedule that turns dark and light at the same minute, a text
  size past either end of what the screen can show. The colour names are the part
  worth saying twice: they are single words, they are what you pick from rather
  than read once, and several of them have no ordinary word in most languages —
  so every one carries a note describing the colour rather than assuming the
  English word travels. German reads *Grünspan* where English borrowed
  *verdigris*, and *Anthrazit* where English named a grey after burnt wood, and
  neither list could have been reached from the other word by word. A refusal and
  the colour inside it are now in one language, so a German machine does not put
  an English colour in the middle of a German sentence. Nothing you have set
  changes: the settings file is written exactly as it was, and a machine with no
  translations loaded refuses exactly what it refused before and shows the same
  English — while saying that is what it did.

- The keyboard shortcuts can now be read in your own language — every row in the
  list, every key named in it, and everything alo OS says when a combination
  cannot be a shortcut. That includes the keys themselves, which is the part
  that would have been wrong on a German machine: the panel now says *Entf*,
  *Pos1*, *Strg* and *Bild ↑* where the keyboard in front of you does, rather
  than Delete, Home, Ctrl and Page Up. The keys that print the same mark
  everywhere — Q, 7, the comma, F1 — are shown as that mark and are deliberately
  not offered for translation, because `Super+Q` means the key marked Q on your
  own keyboard and always did. Nothing you have set changes: the settings file
  is written exactly as it was, a machine with no translations loaded shows the
  same English it showed before, and it says so rather than passing it off as
  your language.

- Everything the file half of alo OS says to you can now be said in your own
  language — and none of it can reach you in English without the system knowing
  it did. That is every refusal a file verb can give you (*there is already
  something at that name*, *this file is too big to read*, *that path really
  leads somewhere you did not grant*), what each of the six file verbs is for,
  what each thing it asks you for means, and **the sentence you approve before a
  file is renamed, moved or archived**. The sentence is the one that matters: a
  translation of it that lost one of the things it names — *move march.pdf*,
  with no word about where to — is refused when the language is loaded, the same
  way a verb whose English sentence left an argument out is refused when it is
  declared. A translator gets a note wherever a sentence cannot be translated
  from its own words, and the message about a file being too big now counts
  bytes properly in every language rather than saying *1 bytes*. Nothing about
  what is allowed changed: a machine with no translations loaded refuses exactly
  what it refused before, and what a refusal told you is what the record of it
  keeps.

- A sentence that counts something is now counted in your own language, and the
  rules for that were read rather than remembered. *1 byte* and *2 bytes* is one
  sentence in English with two shapes; it is three in Polish, five in Irish, and
  Latvian has a word for none of them — so a message like *this file holds 4 000
  000 bytes* is written once, translated once per shape, and shown in the shape
  **your** language uses for **that** number. The shapes come from the Unicode
  common locale data, quoted line by line beside the code that implements it,
  because a plural table written from memory is wrong in a language nobody here
  reads and nothing would ever say so. Three things follow that a translator
  meets rather than a programmer: a file that offers a form your language never
  uses for a whole number is refused, and the refusal names the forms it does
  use; a sentence may spell the number out — *one file* — only where that form
  really is one number, which Croatian's *one* (1, 21, 31, 101) and French's
  (none as well as one) are not; and what a translator is handed is the forms
  **their** language needs, so a half-done one is not mistaken for a finished
  one. A language whose counting rules nobody has added yet can still translate
  every string that does not count, and is told plainly what is missing rather
  than being quietly given English's two shapes.

- A provider you add can be tested before you save it, so a key with a
  character missing is found while you are still looking at the field you typed
  it into — not days later, in the middle of a question, as an answer that
  failed for no stated reason. The answer says which thing went wrong, because
  they send people to different places: *that key was not accepted* is not *this
  provider wants a key and was given none*, and neither is *that address
  answered, but not like a provider this system can use*, which is what you get
  when the address is of the website rather than of the API. A provider that
  works comes back with the models it offers, ready to be saved with it.
  **Testing sends nothing of yours** — no question, no document, no sample
  prompt — and it asks this machine's policy first: on a machine set to keep
  questions in the building, testing a provider outside it does not quietly
  happen anyway, it is refused in the policy's own words before anything is
  sent. The address you typed is the address that is reached: an address that
  redirects somewhere else is refused rather than followed, because a key does
  not travel to a host nobody agreed to. And the key itself is held for the one
  request and nothing else: it is never written down, never rendered in a log or
  an error, and cannot be read back out of the code that sends it.

- Your accent colour is yours, and terracotta is not one of the choices. It
  means alo is present or acting, and an accent somebody could set to terracotta
  would take away the one signal that says the machine is doing something on
  their behalf. Five designed hues are offered instead — verdigris, indigo,
  violet, moss and rose — each with a value for a light background and one for a
  dark, because a colour that reads well on cream is illegible on charcoal. And
  wherever alo appears, its colour arrives with a mark and a word: a signal
  carried by hue alone is no signal at all for the one man in twelve who cannot
  distinguish it.

  **Choosing one is now a thing the system does**, and the accent follows the
  machine: pick rose in the morning and it is still rose at eight in the
  evening, in the value drawn for a dark screen rather than the one that stops
  reading against it. Your choice is stored as the colour's name and not as a
  number, so a release that corrects a value corrects it for everybody who chose
  that colour, and putting the setting back gives you what the machine ships
  with. **Every one of the ten values has been measured** against the grounds it
  is drawn on and clears what EN 301 549 requires of ordinary text — a hue that
  did not would fail the build rather than reach somebody who cannot read it.
  Asking for terracotta by any road — by name in a settings file, or by its hex
  — is refused in a sentence that says why and what to choose instead.

- alo OS can now be translated, and English has stopped being able to hide.
  Every sentence the system says is named, and the answer to *what does this
  say* always carries **whether anybody translated it** — so a screen that is
  still English in a Latvian machine is something the system knows about, can
  list, and marks outright while it is being built, instead of something a
  person in Latvia finds after the release. A translator's file is checked
  against what the system actually says before a word of it is shown: a
  sentence that lost the file name or the size out of it is refused, in words
  addressed to the translator rather than to a programmer, and everything wrong
  with a file comes back at once rather than one mistake at a time. A part-done
  language is welcome — a few hundred strings at a time is how translation
  really happens, and the untranslated rest simply stays English until it is
  not. **You name the languages you read, in your order**, so somebody who
  reads Latvian and Russian meets Russian before English; nothing infers a
  second language on your behalf. All 24 official EU languages are listed, each
  written in its own language rather than in ours, because a list that says
  *Greek* is a list the people it is for cannot read. There are no translations
  yet: what exists is the machinery, and the reason it exists now is that every
  screen written before it would have had to be written twice.

- The machine is yours to look at. Put a picture behind your windows, or a
  folder of them that changes every so often, or a plain colour — and give one
  screen something different if you want, without the other screens changing.
  **A screen you have never set anything on shows what you chose**, so plugging
  in a projector in front of a room puts your picture there rather than ours.
  Light and dark can follow the clock — dark after six, light again at seven —
  and a machine you have not asked will not change its own appearance on the
  first evening. Text goes up to 300%, which is well past the 200% the
  accessibility standard for European public-sector procurement requires. **And
  the lock screen does not show a rotating folder of your photographs to
  whoever walks past**: while your desktop rotates, following it means the
  wallpaper alo OS shipped, unless you say outright that you want your pictures
  there. As with the shortcuts, only what you changed is written down, so a
  later release can ship a better wallpaper or a better schedule without
  reaching over your choices.

- The keyboard shortcuts are yours to change, and changing one never quietly
  takes another away. Ask for a combination something else already uses and you
  are told what has it — `Super+Left is already Put the window on the left half`
  — rather than finding out days later that snapping stopped working. Only what
  you changed is stored, so a later release can improve a default without
  reaching over your choices, and if one of ours ever lands on a combination you
  had already moved something onto, **yours keeps working** and the collision is
  shown in Settings instead of being decided behind your back. Copy, cut and
  paste cannot be taken by a system shortcut at all: they belong to whatever
  you typed them into. A shortcut can also simply be cleared, and it stays
  cleared. What the machine starts with is what these machines have always had —
  `Alt+F4` closes, `Super+Up` maximises, `Super+Left` and `Super+Right` take the
  halves, `Alt+Tab` moves between windows — with `Super+A` for the agent and
  `Super+Space` for the launcher.

- The six file verbs now actually do it. A folder is listed, a file is read, a
  search finds things by name in a folder and the folders inside it, a file is
  renamed or moved, and a folder becomes one archive — a zip, which every
  desktop opens without being told how. Four things are true of all of them.
  **Nothing you did not name is replaced**: a rename or a move onto a name that
  is already taken is refused and says so, rather than quietly writing over
  somebody's file. **A grant covers where a file goes, not only where it comes
  from**: if you granted one document, an agent cannot rename it to something
  you never granted. **Nothing follows a link out of what you granted** — a
  search steps over links, and an archive leaves them where they are and tells
  you how many it left. And **every answer says when it stopped**: a listing, a
  read or a search that reached its limit says there is more, because an answer
  that quietly stopped looking reads exactly like one that found nothing.

- The dock goes where you want it: bottom, left, right or top, chosen in
  Settings. It is built for both orientations rather than being a horizontal bar
  turned on its side — the status area reflows, and where the short edge is
  tight, labels give way to icons. Whichever edge you choose, the clock, the
  battery and the indicator saying what has left this machine sit at the far end
  of it.

- An agent can now be asked to do six things with your files — list a folder,
  read a file, find something by name, rename, move, and make an archive of a
  folder — and each one says in ordinary words what it is for and what it would
  do before it does it. Looking answers straight away; renaming, moving and
  archiving wait for you to approve one sentence, once. **And a folder you
  granted covers where your files really are, not where something points.** A
  file inside a folder you granted that is really a shortcut to somewhere else —
  your keys, another person's folder, a disk you did not grant — is refused, and
  refused as what it is: something your grants do not cover, kept in the record
  beside every other refusal. A path you never granted is refused without your
  machine being looked at on its behalf, so an agent cannot learn whether a file
  exists by being told it is missing. There is no way to ask for a file by
  writing a search expression, and there is no verb that deletes anything.

- You can run alo OS with no AI at all. Setup's fourth choice is simply "not at
  all", with the same weight as the other three and nothing trying to talk you
  out of it — and what is left is the whole system: files, windows, printing,
  settings, updates, applications. The agent's surfaces are absent rather than
  greyed out, because a disabled panel is an advertisement, and turning it on
  later is a setting rather than a reinstall. A system sold on control that
  required the agent would not be a coherent thing to sell.
- The screen divides: drag a window to an edge for half or a corner for a
  quarter, or split what is open from the keyboard. The split holds while you
  work — resizing one side resizes its neighbour instead of overlapping it — and
  a pair you return to comes back arranged as you left it.

- What left your machine is now kept alongside what your agents did, so "what
  left this machine today?" is answerable at the end of a week and not only in
  the second the indicator lit up. Every departure is one entry — who reached
  out, where to, whether it was asking, fetching or sending, and when — **and
  a departure can only be written down from one the indicator actually showed
  you**, so the record cannot claim less than you saw or more. A question
  answered somewhere else is that departure rather than a second note beside it,
  which means the count is the number of things that really left rather than a
  number inflated by writing the same event down twice. And an egress your
  organisation's policy refused is kept as a refusal, with where it was going
  and which setting stopped it: a record that only kept what left could not
  answer the question somebody asks having just set a policy, which is what it
  actually stopped. A question your own machine answers is still kept, and it
  still names nowhere, because it went nowhere.

- Anything an agent sends out of your machine now has to be decided about and
  shown while it happens, and not only when it is a question to a model. The
  indicator is a list you can read rather than a light that is on: who is
  reaching out, where to, and whether it is asking something, fetching something
  or sending something. **A machine can no longer be given permission to reach
  out without that appearing** — permission and the indicator line are the same
  act, so a connection that was allowed but not shown is not a state that
  exists. A question your own machine answers is not a departure at all, so a
  day's work on a local model leaves the indicator quiet, which is what the
  zero-egress claim looks like from the inside. If your organisation has said
  where this machine may reach — inside the building, inside a named region, or
  nowhere — it is now one rule covering everything rather than a rule about
  models and a gap around everything else, and being refused says which setting
  stopped it and where it was going. A machine on your own network counts as
  leaving: it went down the corridor, and "it is only our own network" is
  exactly the assumption this refuses to make. An address is checked before it
  can be displayed, so nothing can be named in a way that makes the indicator
  line read as something other than what is happening.

- What an agent did is now kept, and so is everything it was stopped from
  doing. Each entry says what ran, whose authority it ran under, which approval
  it came from and which grant permitted it — and the grant it names is the one
  you can find in your list and take away, so "what had this folder already been
  used for?" is a question you can ask after revoking it. **The refusals are the
  point**: a folder that was never granted, a grant that had expired, a change
  you declined, and a request that was so malformed it never became a request at
  all are all kept, because a record of successes alone cannot answer what
  anybody actually asks of one. Where an answer came from is recorded too — on
  this machine, on a machine on your network, or by a provider — so "where did
  that go?" is answerable at the end of the week and not only in the second it
  appeared. What you *asked* is never recorded, and there is nowhere in an entry
  for it to go: this keeps a note of what your machine did, not a transcript of
  what you said to it. Asking it something is a question you put to it — what
  did this agent do this afternoon, what was it refused, what left this machine
  — rather than a search through text. Nothing takes an entry back out.

- A change an agent wants to make now waits for you, and one approval buys
  exactly one action. What you approve is the sentence describing what will
  happen, and what runs is what that sentence named — the arguments travel
  inside the approval rather than arriving beside it, so nothing can be
  substituted between your answer and the action. An approval cannot be spent
  twice: the question leaves the list the moment you answer it, and answering it
  again finds nothing there. There is no "remember this", no "allow for ten
  minutes" and no "always allow for this application" — durable permission is a
  grant you made deliberately and can take away in one action. Questions expire
  rather than sitting there collecting an accidental click, and something you
  never granted is refused before you are interrupted by a question about it at
  all, because an approval that leads to "actually, no" teaches people to click
  through. Your grants are checked again at the moment something would happen,
  so revoking a folder after approving something still stops it. And a request
  that only answers a question — listing a folder you granted — still simply
  answers, because making a question wait for approval is how people learn to
  approve without reading.

- What an agent can do is now a list, and a closed one: if something is not on
  it, the agent does not have it, and asking for it comes back saying so rather
  than being attempted. Each entry says what it is for in ordinary words,
  whether it answers a question or changes something, what it takes, and what
  has to be granted before it can run. Arguments are checked before anything
  happens: a path that is not a full path, a name with a folder hidden in it, a
  number outside its range, an option nobody offered — all refused at the door,
  with a message saying what to send instead. There is no argument that can
  carry a command, because there is no kind of argument that accepts free text,
  which is what stops a model that has been talked into something from writing
  what runs. And the sentence you would be approving is written by whoever wrote
  the verb, filled in from the checked arguments and from nothing else — a verb
  whose sentence would leave one of its arguments out cannot be added at all,
  because an approval that does not describe what will happen is not an
  approval.

- What an agent may reach is now decided by the grants you made, and by nothing
  else. A grant covers one folder and what is in it, one file, or one
  application; it names the agent it is for; it can be taken away in one action
  and stops on the next question rather than at the next sign-in; and it ends —
  a grant that never expires is not something this machine can hold, because a
  grant that outlives the reason you made it is exactly how a machine stops
  being yours. There is no grant to the whole machine, however it is spelled. A
  folder you granted covers what is inside it and stops there, so granting
  `Invoices` does not quietly hand over `Invoices2` next to it. And asking about
  a file never grants it: an agent that asks a hundred times is refused a
  hundred times, and every refusal says which it was — the grant expired, or you
  never made one — because those need different things from you. This is the
  rule underneath the file and application verbs rather than a settings panel
  you can open yet; the panel comes with the shell.

- You can add your own model provider in Settings — a name, an address and a
  key. Use Mistral, your own endpoint, or whatever you already pay for. The key
  is stored in the keyring and never written into a settings file, so it cannot
  escape through a backup, a log or a support bundle you email somebody. You say
  where the provider runs; nothing is guessed from its address. And an address
  that is not https is refused rather than warned about, unless it is a service
  on this machine — otherwise your key and your questions would travel in clear.

- Which model provider you use is yours to choose — Mistral, alo, your own
  endpoint, or none. alo OS ships no default that decides for you, and where an
  organisation does have a rule, the region is theirs to name: "the EU",
  "Switzerland", "the United States". Built in Europe and not only for Europe; a
  product that hardcoded its own region would make everybody else a special case
  in their own operating system.

- A model can answer from one of three places, and you are always told which: on
  this machine, on a machine on your network, or behind a provider's API — so a
  laptop too thin to run a model, or an organisation that would rather buy
  inference than operate it, can still use alo OS. Where the answer came from is
  said where the answer appears, not in a settings page, because somebody about
  to paste a contract into a question should know where it is going before they
  paste it. A provider that will not say where it runs is reported as unknown
  rather than assumed to be nearby. And a local model that fails never quietly
  becomes an API call: failing to answer is recoverable, your records leaving
  the building because a download was corrupt is not.

- alo OS runs its agents on the CPU by default. A graphics card makes the same
  system faster and makes fine-tuning practical, but it is acceleration rather
  than an entry price — because the Windows 10 fleet this project exists to
  catch has almost no discrete GPUs in it, and a system those machines cannot
  run agents on is a system they cannot adopt. The catalogue now states what a
  model costs in system memory and how it behaves without a card, and carries
  models small enough to answer comfortably on an ordinary laptop: a
  three-billion-parameter model that answers in seconds is a better agent than a
  nine-billion one that answers in minutes, because a turn makes several calls
  and the waiting multiplies.

- alo OS will speak all 24 official EU languages — Maltese and Irish included,
  not "English plus the big five", because a sovereignty product that skips a
  member state's language is selling sovereignty to some Europeans and not
  others. Each language brings its regional formats, its timezones and a
  keyboard layout offered alongside it, and the agent answers in whichever
  language you asked in.

- A machine can be made yours: set the background from a file, a folder that
  rotates or a plain colour, per display; a lock-screen image of its own; light
  and dark, following the time of day if you want; an accent colour the whole
  shell follows rather than one button; and text scaling, which is an
  accessibility setting as much as a matter of taste. Settings become one place
  rather than a scattering of dialogues you have to know the name of. Later you
  will be able to simply ask — "make the background this photo" — under the same
  propose-then-approve as any other change.

- Models can now be listed, downloaded, removed and taken out of video memory,
  over the runtime alo OS pins. Downloads report progress as they go, because
  these are gigabytes and twenty silent minutes is indistinguishable from a
  hang. Only models the catalogue offers can be fetched, so the licence promise
  holds at the point it would otherwise be bypassed. And what is on disk is kept
  distinct from what is loaded in video memory — different questions, different
  costs, and the pair a person needs to answer "why is nothing else fitting?"

- The first code: alo OS knows which models it offers, and what may legally be
  done with each. Every entry states its licence and answers the commercial
  question outright, and the catalogue refuses to load an entry that claims
  conditions apply without saying which — a model an organisation may not use
  commercially, offered under a tidy licence name, would be worse than not
  offering it at all. European models are listed first. The catalogue is data,
  so adding a model is an edit rather than a release.

- Software can be installed, which the feature list had never said. Applications
  arrive sandboxed from Flathub or a repository the organisation runs, and reach
  the system through the XDG Desktop Portal interfaces every Linux application
  already speaks — so existing software works here without knowing we exist. And
  it is not a second permission system: a portal request is a grant, so there is
  one list of what has been granted to what, agents and applications together,
  revoked the same way. With it comes the plumbing that list implies — a
  keyring, session management, corporate proxy support, and the portals for
  screenshots, capture, camera, printing, clipboard and the rest.
- The ordinary desktop is written down: copy and paste, keyboard shortcuts a
  person can change, screenshots and screen recording, notifications, a file
  manager, Bluetooth, audio that switches mid-call, keyboard layouts with dead
  keys, a screen reader, and a terminal — because law 2 restrains the agent, not
  the machine's owner. None of it is a differentiator and all of it is required;
  a system with a brilliant agent and no working Bluetooth is not a product.
  With one addition that is ours: a visible indicator whenever the screen,
  camera or microphone is in use, by any application including our own.
- The things everybody actually complains about become answerable, because an
  agent can reach the machine: where that file is, in your own words and without
  anything being uploaded; why the machine is slow and what is filling the disk;
  printers that get found, set up and fixed; a file you cannot open, converted
  or plainly explained; updates that never interrupt; a replacement machine made
  like your old one — and, the one nobody else offers, undo everything the agent
  did this afternoon.
- A large organisation can deploy alo OS without abandoning how it already
  works: sign-in against its own identity provider, smartcards and national
  eID, policy by role, a curated model catalogue and signed adapter allowlist,
  agent actions in its own SIEM, staged updates and an internal mirror, key
  escrow so a machine survives its owner leaving, and a signed egress
  attestation to hand an auditor. A machine is personal or it is managed, and a
  managed machine says so at first sign-in — no silent enrollment, no
  administrator watching a screen, no acting in somebody's name.
- Machines on a company network will find each other with no configuration, so
  one GPU workstation can serve every desk and the inference stays in the
  building — working with no internet at all. Discovery is open and trust is
  not: using another machine takes a deliberate pairing on both, and an agent
  reaching across only ever acts under a grant made on the machine it is acting
  upon. Being on the same WiFi confers nothing.
- alo OS has its constitution, its capability model and its contracts. No
  code yet: the decisions that have to hold before anything is reviewable,
  written down first. The load-bearing one is that an agent reaches the
  machine only through enumerated verbs over granted paths, and that no
  verb runs an arbitrary command.
