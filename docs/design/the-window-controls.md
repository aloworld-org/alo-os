# The window controls

**Status: the owner's specification of 2026-11-09, with every figure measured off
the design file.** Recorded before implementation, which is `CLAUDE.md`'s first
standing rule. **Nothing in this note is a claim that any of it is built**; what
is built is said, with its pull request, in *What is built* at the end.

**The design:** file `XbSmsBYix0TrcQ0Qzaup64` — a new file, not
`nDxyF5Ho9oC4RObjVzwBNJ`. Six implementation frames, read live on 2026-11-09 and
committed at
[`figma-snapshot/window-controls-XbSmsBYix0TrcQ0Qzaup64.xml`](figma-snapshot/window-controls-XbSmsBYix0TrcQ0Qzaup64.xml):

| frame | what it shows |
|---|---|
| `11:2` | Resting window — title and application name, no controls |
| `11:24` | Controls revealed, and the window panel open |
| `11:84` | Placement preview — *Left* previewed, nothing committed |
| `11:146` | alo working in this window, with Stop |
| `19:2` | Capture & export, the visible window as an image |
| `19:96` | Capture & export, a full document as a PDF |

The boards *Floating capsule*, *Bare symbols* and *Soft squares* in the same file
are exploration history and **not** the target. The frames are visual states,
not a wired prototype.

**It supersedes** the four-control edge of
[the external window edge](the-external-window-edge.md) — Move, Minimise,
Maximise and Close on a 32-tall strip in a 44-tall region — and the 2026-11-01
round-2 edge's application icon. That note keeps what it says about decoration
ownership, content never moving and the long-title ruling of 2026-10-10, and
says at its head which parts this one replaced.

## The owner's two rulings, 2026-11-09

Asked in a question dialog the same day, because the specification and the
standing promises disagreed:

- **No hide wait.** *"No wait, continuous path (Recommended)."* Controls stay
  while the pointer is in the band, on a control, or travelling into the panel,
  and fade as soon as it truly leaves — **about 160 ms out, about 120 ms in, and
  immediately under reduced motion.** There is no 400 ms wait. The standing
  promise *no reveal or hide delays* (`docs/features.md`, the Dock's reveal) is
  unchanged: a fade is how a change is shown, not a delay before it happens.
- **The old title choice is replaced.** *"Replace it."* The title is always
  visible; Settings offers only **Always show window controls**. The choice
  *Show the title only when I point at it*, promised on 2026-11-01, is
  **withdrawn by the owner** — law 5 lets the owner withdraw what was offered,
  and `docs/features.md` records it with these words.

## The owner's decisions, 2026-11-21

Asked in a question dialog while the root cause of the window controls breaking
again was being found. Quoted as the question and the label the owner chose.
They bind every window, alo's own and every one a person installs (`CLAUDE.md`,
*a rule applies everywhere it is true*).

- *"For other apps' windows (VSCodium, Firefox...), should they also become one
  card?"* — **"One card for all windows"**. The band and the window are one
  card in the 2026-11-09 look, `11:30` of `XbSmsBYix0TrcQ0Qzaup64`: corner
  **16**, one line round it, shadow `0 16 40` at 10 % of `#102a43`, and **no
  seam** between the band and the content.
- *"What should that strip show?"* — **"Show title and app name"**, on every
  window, an application that draws its own header and a task window included.
- A task window's band — **"Request · alo"**: *tidy my invoices · alo*.
- The terminal, Settings and the record, whose title is their name —
  **"Once: \"Settings\""**: *Terminal*, *Settings* and *What alo did* are drawn
  once, never the same word twice.
- The card's bottom corners over an application — **"Round them, like
  macOS"**: the application's own picture is rounded at the card's bottom
  corners, at 16, and the owner accepted losing the few pixels in each corner.
  **This reverses** the reading of 2026-11-01 (`crate::a_window_raised`, *the
  application's own content is never cropped*, so its corners stayed square).
- A window without the keyboard — **"Only the title softens"**: the same card
  and the same shadow for every window; the title of a window without the
  keyboard is drawn in `text/muted`.

**The card's colours are the coordinator's reading, for the owner to
overrule.** `11:30` binds no variables, so its `#d9dfd9` line and `#fdfefc`
ground are literals. They are drawn as the roles the 2026-11-09 reading mapped
them to, `border/default` and `bg/surface`, which changes nothing outside
windows; the owner chose *the 2026-11-09 design*.

These replace two earlier readings:

- **The round-2 look of 2026-11-01** (`557:456`, `554:56`): a strip with
  corners of 10, a different ground, line and shadow for a window without the
  keyboard, and a body line `border/strong`. `crate::window_edge_look` carried
  it until this change.
- **"Only where the shell carries the title"** (`crate::window_edge::edge_of`):
  an application that drew its own header, and a task window, had a band with
  no title on it.

## What the person sees

### The band, at rest (`11:2`)

The title, then the application name in quieter text — **The next chapter ·
Notes**. Both are visible whatever the pointer is doing; an inactive window's
softens and stays readable. With no meaningful title, the application name only,
never the same word twice. **On every window** (the owner, 2026-11-21): an application that draws its own
header and a task window carry them too. A long title is cut with an ellipsis before the area
the controls take, so **revealing the controls never moves the title**, and the
whole title is shown on hover or keyboard focus (the 2026-10-10 ruling, kept).

**No controls are drawn at rest**, and no application icon: `11:2` draws none.

### Revealed (`11:24`)

The monochrome title bar keeps the original marks and hit targets. All three
marks appear directly on white. Hovering over Window actions or Minimise adds
a light grey background. Each background is 32 × 32 with an 8-unit corner
radius, centered in a 44 × 44 target. A separate keyboard focus ring surrounds
the full target. The measurements below preserve the original design colours.

The three controls sit at the trailing end of the band. The layout panel aligns with the last visible control and stays within the display.

1. **Minimise** puts the window aside in the right panel. Restoring it returns
   it to its Place and size.
2. **Window actions** opens the layout panel for Maximise, Restore and tiling.
   Its mark turns white on charcoal while open. Keyboard entry prefers this
   control, so Enter opens the panel. Home moves to the first visible control.
3. **Close** asks the application to close, leaving unsaved work to the
   application. Hover shows a white cross on charcoal.

**There is no full-screen button on the band.** Full screen is in the panel.

**When they appear:** as the pointer enters **anywhere in the band** — on an
inactive window too, **without activating or raising it**. They stay while the
pointer is in the band or on a control, while the panel or anything it opened is
open, and while the keyboard is on them. Pausing on Window actions for 450 ms reveals the panel when
it fits clear of the band. It stays open across the gap and dismisses after
240 ms away. A click on the trigger pins it open. Keyboard interaction takes
over from hover. Dragging never opens the panel. An explicit press still opens
it immediately, including when space is tight. **Always show window controls** in Settings
keeps them shown. A control that cannot be seen cannot be pressed, and the
keyboard never rests on one that cannot be seen.

### The band as a handle

**Dragging the band moves the window** — it is the only free-move handle (ADR
0071, unchanged). Buttons and panel contents never start a drag. **Double-click
maximises**, and double-clicking again restores the size it had. **Right-click
opens the same window panel.** Clicking the title never renames anything.

*This replaces one clause of [the shortcuts and the edges](the-shortcuts-and-the-edges.md)*:
its table gave *double-click its name* to *Fit the selected window in view*.
That pointer road was never built (`canvas_fit_the_window_in_front.rs` says so);
`⊞` + 2 still fits the window in view, and the double-click is now maximise, by
this specification.

### The window panel (`11:24`)

Heading **Window**, then:

- three placement choices drawn as pictures — **Left**, **Maximise** (which
  reads **Restore** while the window is maximised) and **Right**;
- On canvas windows with room for four more rows, choose a **third** or
  **corner** of the work area. **Fit all** adjusts the canvas view to show
  the windows together and leaves their sizes and positions unchanged.
  Full-screen windows and short displays keep the compact panel.
- **Full screen** (reads **Exit full screen** while it is);
- **Move to…** — the person's Places, and displays only when more than one is
  connected;
- **Help with this window** — asks alo, with this window as the context;
- **Capture & export** — opens export choices in the panel's place.

No promotional text and no duplicates: Minimise and Close are on the band and
are not repeated here. **A choice that does not work yet is not drawn** — not
greyed, not shown as coming soon.

**Halves, thirds and corners** preview where the window would go when pointed at or reached
by keyboard (`11:84`: a 2-wide navy outline of the destination with *Left half ·
preview* in its corner). **The preview never moves or resizes the real
window.** Click or Enter commits; Escape or dismissing cancels. Other windows
are not touched. The destination is the display's available work area less what
the shell reserves, and the window's minimum size is respected; if it cannot
fit, the person is told rather than given a smaller half.

**Maximise / Restore** fills the work area and keeps the band and the shell's
areas; Restore returns the size and place it had before. **Full screen** fills
the display and hides the band and the shell's areas; **leaving it restores the
state before** — a maximised window comes back maximised. In full screen a
12-unit zone at the top of the display reveals the title and controls together
as an overlay that does not resize or push anything.

**Move to…** maps onto the existing canvas: each display is a view onto the
canvas, a Place is where windows live, and there is no second model of
workspaces. The current destination is marked. A moved window is never left off
every screen.

**Undo placement**: after a committed placement, a brief accessible **Undo**
that puts **this window** back where and how it was — never another window's
change and never the Place's whole history. Built only with its own per-window
history; *a Place remembers time* is a different, whole-Place series.

### alo working in the window (`11:146`)

*Help with this window* opens an alo request with the window identified;
opening it starts nothing. The existing permission levels apply, including full
access acting without the OK (ADR 0149); nothing already granted is asked again
and nothing is widened silently. **Hidden when AI is switched off.** While alo
works in the window, a teal band across its foot says what it is doing in plain
words, with **Stop** always available. Stop prevents further actions and says
what state things were left in; stopping is not undoing. Navy stays the colour
of the manual controls; teal never decorates an idle entry; colour is never the
only signal.

### Capture & export (`19:2`, `19:96`)

Choosing it replaces the panel's contents; the back arrow returns, keeping what
was chosen.

- **What to include:** *Visible window* (the default — the application's
  content only: no band, no panel, no tooltip, never another window covering
  it), *Select an area…* (the panel steps aside, the person drags a boundary
  inside the window or uses the keyboard, Escape returns), and **Full document /
  Full page only where the application provides it**, labelled for its content
  and never silently replaced by a screenshot. The *Supported* mark is per
  application, never hard-coded.
- **Format:** only those that scope supports — PNG, JPEG, PDF. A PDF of a
  screenshot says so (*PDF here saves a screenshot on a PDF page*); selectable
  text and layout are promised only where the application's own export does
  them.
- **Save to:** the folder shown (Downloads by default), **Change…** opens the
  chooser; an editable file name from the title, its extension following the
  format; invalid names and collisions through the normal save flow; **never
  overwritten silently**.
- **Copy image** (image scopes only) puts it on the clipboard with a brief,
  accessible confirmation. **Save image** / **Save PDF** saves to the folder
  shown without a second chooser, then offers **Open** and **Show in folder**;
  a failure keeps the choices and offers to try again; a slow export shows
  progress and can be cancelled.

## Panel behaviour and accessibility

Anchored to Window actions and kept on the display; on a small window, a large
scale or a short display it scrolls inside rather than being cut off. Presses
inside never reach the application. A click outside dismisses without applying
a preview. Escape closes the deepest layer first. Focus returns to the control
that opened it, starts somewhere safe, and moves with the arrow keys, Enter and
Space, always visibly. A screen reader hears names, roles, and the selected and
expanded states, and a placement preview has a spoken equivalent. Icon-only
controls have tooltips. Contrast holds in the active and inactive looks.

**Client-drawn title bars** keep the repository's ruling of 2026-10-09: the
application's own header stays and nothing is shown twice. **Amended by the
owner on 2026-11-12**: *"The window controls should be on all the installed apps"* and *"No need to add controls if the app has, we can only add the ones that are not there"*. So alo's band adds **Window actions, and
whichever of Minimise and Close the application does not show**. Firefox shows
only Close, so it gets Window actions and Minimise. The GNOME applications and
VSCodium show both, so they get Window actions alone. An application alo cannot
know about gets Window actions alone. How alo knows, without watching, is in
[the external window edge](the-external-window-edge.md#the-owners-amendment-of-2026-11-12).
Its limits are named per application in
[the quirk](../quirks/an-application-that-draws-its-own-header-is-not-asked-which-buttons.md)
rather than hidden.

## Measured, 2026-11-09

All logical units. `get_design_context` on `11:30` (the window), `11:51` (the
panel), `11:90` (the preview) and `11:173` (the working state); no variables
are bound in this file — `get_variable_defs` on `11:24` returns nothing — so
every colour below is a literal, mapped to the nearest of the twelve roles where
the role is what the code already draws with.

### The band

| | figure | node |
|---|---|---|
| band | **54** tall, the window's full width | `11:31` |
| title | x **22**, y **18**; Manrope SemiBold **14**, `#102a43` | `11:32` |
| application name | **24** after the title (x 160 after 114 wide); Regular **11**, `#829096` | `11:33` |
| controls group | **140 × 44** at y **5**, its trailing edge **18** in from the window's | `11:41` |
| each control | **44 × 44**, **4** apart | `11:42`, `11:45`, `11:49` |
| Window actions, revealed | a `#f0f1ed` square filling the 44 target, corner **8**, the mark in navy | `11:164` |
| Window actions, open | navy `#102a43` square, corner **8**, the mark in white | `11:42` |
| Minimise, Close | no square at rest; the mark in navy | `11:45`, `11:49` |
| the marks | stroke **1.4**, round caps and joins: Minimise `M17 22H27`, Close `M17 17L27 27M27 17L17 27`, layout `M23 16V28M16 16H28V28H16V16Z`, all in a 44 box | asset SVGs |
| window card | corner **16**, line 1 `#d9dfd9`, shadow `0 16 40` at 10 % of `#102a43`, surface `#fdfefc` | `11:30` |

**The controls are centred down the band** — `(54 − 44) / 2 = 5` — and counted
from the trailing edge: the last ends 18 in, each 4 after the one before. `1056`
is the specimen's width, not a window's.

### The panel

| | figure | node |
|---|---|---|
| panel | **348** wide (397 tall with every row), corner **16**, line 1 `#e1e4e0`, white, shadow as the window's | `11:51` |
| where | **8** below the band; its leading edge **168** before Window actions' (730 against 898) | `11:51`, `11:42` |
| heading *Window* | (22, 20), SemiBold 14, navy | `11:52` |
| placement choices | three **94 × 94**, **10** apart, from (22, 50); corner 10, `#f5f6f3` | `11:54`–`11:63` |
| inside each | a 46 × 30 outline at (24, 16), line 1 `#a8b4ba`, corner 4; the placement inside, corner 2 — Left 18 × 22 at (4, 4), Maximise 38 × 22, Right at (24, 4); label Medium 12, navy, at y 62 | `11:56`–`11:66` |
| placement colour | `#667d8d` for Left and Right, navy `#102a43` for Maximise as drawn | `11:57`, `11:61` |
| divider | 304 × 1 at y 160, `#e8eae6` | `11:67` |
| Full screen | 304 × 40 at y 172; the expand mark 12 × 12 at (2, 12); label Regular 13 at x 30 | `11:68` |
| Move to… | 304 × 40 at y 216; Regular 13; `›` at x 284 in `#7a878f` | `11:72` |
| divider | at y 267 | `11:75` |
| Help with this window | 304 × 52 at y 284, `#f4f7f5`, corner 9; *alo* SemiBold 15 at x 12, label Regular 13 at x 51 | `11:76` |
| Capture & export | Regular 12 `#647582` at y 356; `›` at x 302 | `11:79`, `11:80` |

### The preview, the working state and export

| | figure | node |
|---|---|---|
| placement preview | line **2**, navy, corner 15; *Left half · preview* Regular 12 `#647582`, 20 in and 30 up from the bottom-left | `11:90` |
| working band | 1016 × 48, 20 in from each side, 20 above the window's foot; `#e8f2ef`, corner 10; text Medium 13 teal `#0f6b72` at (16, 14) | `11:173` |
| Stop | 64 × 30 at (940, 9), white, corner 7; SemiBold 12 teal | `11:175` |
| export panel | 380 wide, its contents 336 from (22, 20); rows 36, formats three of 106.6 × 36, destination and file name 40, actions 132 and 196 × 42 | `19:59`, `19:153` |

### Readings taken, each for the owner to overrule

- **The application name is drawn in `text/muted` (`#596b78`), not `#829096`.**
  `#829096` on the band is about 3.3 : 1, under the 4.5 : 1 that 11-unit text
  needs, and the specification asks for contrast in both looks. It stays
  quieter than the title by size and weight.
- **Literal colours map to the twelve roles** where one is within a step:
  surface `#fdfefc` → `bg/surface`, Window actions' resting square `#f0f1ed` →
  `bg/cool`, lines `#d9dfd9`, `#e1e4e0` and `#e8eae6` →
  `border/default`, the placement tiles `#f5f6f3` → `bg/canvas`, the outline
  `#a8b4ba` and grey placement `#667d8d` → `text/muted`. *Shared tokens, not
  duplicated styling* is the specification's own rule.
- **The navy placement marks the choice in hand.** `11:24` and `11:84` both draw
  Maximise navy and the others grey, while `11:84` previews Left — so navy is not
  the hovered tile there. Read as *the choice the pointer or keyboard is on*,
  navy, and the others grey, because a picture that is navy for no reason a
  person can find is decoration.
- **The full-title road by touch.** The 2026-10-10 ruling put the whole title in
  the window menu so it could be read by touch. The panel has no title block,
  and **this shell receives no touch input at all** (no touch event is handled
  anywhere in `alo-shell`), so *controls visible for touch* and a touch road to
  the full title are both blocked on touch input existing. Named, not
  substituted.
- **Move and Resize rows leave.** The old window menu listed *Move* and
  *Resize*; pressing either did nothing (`carry_out_the_row` matched them to an
  empty arm). They are not in the panel. Moving is the band; resizing is the
  edges and corners (ADR 0071).

### Readings taken while building, each for the owner to overrule

- **The application's name is its desktop entry's `Name`, in the person's
  language** — `Name[fr]` and the rest, read in the order `GenericName` already
  is — from the one map the alo Bar shows, so the Bar and the band never call
  one application two things. A window of `org.gnome.TextEditor` says *Text
  Editor*. The `app_id` is shown only where no installed entry names the
  application, and a window with no title shows the name once, never its
  `app_id` beside it. *(Until the change after #1138 the band showed the
  `app_id`.)*
- **A double-click is two presses within 500 ms and 4 units**, the longest of
  the common desktop defaults; the design names none. It is never the only
  road: the panel's Maximise and `Super+Up` do the same.
- **A panel opened by a key starts on its first choice, Left**; one opened by
  the pointer starts on none. *Safe initial focus* and *keyboard focus never
  invisible* ask for the keyboard to be somewhere visible; Left previews a half
  and moves nothing. Until 2026-11-09 a key opened it on none too, and a boot
  walk that pressed Right once after `Alt+F3` saw Left and reported the arrows
  as doing nothing.
- **Tab is not taken inside the panel**: `crate::window_menu_keys` had already
  declined to decide the whole focus order there. The arrows, Home, End, Enter,
  Space and Escape walk it.
- **No band carries an icon**, alo's own windows (the terminal, the record)
  included, so every band is the one band the frames draw.
- **alo's own windows' bands reveal as every band does** — the terminal,
  Settings, the record and each task window. Until 2026-11-14 each was laid out
  revealed and drawn with its controls shown whatever the pointer did, under
  readings of 2026-10-28 and 2026-11-01 that predate this specification
  (*it carries the only Close this window has*). A booted machine at `3959dd65`
  showed the terminal and the task windows with Minimise and Close drawn while
  the pointer was in the far corner; the owner called that *the old window
  controls*. They are now told where the pointer is by the one rule every band
  is (`crate::the_window_edge_reveals::a_band_is_told`), and obey *Always show
  window controls*. Close stays reachable without the pointer: Alt+F4, and a
  screen reader reaches every control without hovering.
- **The work area includes the top controls' 84-unit band.** The shell
  reserves it whether or not anything is drawn in it (`crate::top_controls_region`),
  so a maximised window starts under it, with its band; a window that took that
  room would be under the top controls once they are drawn.
- **A display too short for a band and a window under it refuses Maximise**
  (`OutputUnavailable`), rather than maximising with the band off the screen.
- **Left and Right are not the division.** `Super+Left` and `Super+Right` ask
  `alo-dividing` to divide the window's share with the next window, which
  moves that one too; the panel's choices are promised to move no other
  window, so they give this window a share of its own, half the work area of
  the display it is on. **The half is still `alo-dividing`'s**: it answers one
  window alone on a side (`alo_dividing::alone_on`) with the cut the chords
  use, so both give the same half, and the odd unit is the right half's —
  there is one layout decider (`tests/one_layout_decider.rs`).
- **A window on a half reads Restore** in the middle picture, as a maximised
  one does: a window in a share cannot be dragged, so Restore is how it goes
  back to the size and place it had.
- **The refusal is said in the preview**, before anything is chosen, because
  choosing closes the panel: pointing at Left on a window too wide for half
  the screen shows *This window needs more room than half the screen* in the
  outline, and choosing it then changes nothing.
- **The preview's words sit on a small `bg/surface` ground**, 6 round, so
  they read over whatever window is under the outline; the frame draws them
  over an empty canvas.
- **Opening a panel does not bring its window forward**; the panel is drawn
  above every window instead, so it is never covered and a press on it never
  reaches what is behind.
- **The band out over full screen has a ground of its own**, drawn over the
  application's top in the band's look and line, with square corners because
  it runs edge to edge; a band at rest has its ground under its window, on the
  card. It **starts after the egress indicator**, which keeps the top-left
  corner over everything (law 1), so the title is never under it. **Choosing
  Full screen by key gives the keys back to the application** rather than to
  Window actions, because Window actions is what the choice hides; `Alt+F3` or
  the top edge brings the band back.
- **Minimise's travel is an outline, 300 ms, eased in and out, to the
  window's own card.** The design says *travelling toward the panel* and
  names no duration, easing or path. The window is hidden at once, as it was,
  so nothing a person can press changes mid-travel (*the-windows-put-aside.md*:
  animations must not change hit targets midway through a pointer move). An
  outline of where it was — the cards' accent, the focus ring's weight — moves
  and shrinks onto the card the panel would draw for it revealed, on the
  panel's edge (left for a right-to-left reader), and is gone when it arrives.
  An outline and not the window's pixels, because the painter has no
  per-window transform. 300 ms and the curve are the view glide's
  (*where-a-new-window-opens.md* rule 4). Under reduced motion nothing travels,
  and turning it on mid-travel ends the travel; a window with no card (no room
  for the panel, a rail too short) is put aside without travelling; a client
  that minimises itself never travels; a window brought back mid-travel stops.
  `crate::a_window_travels_aside`, `crate::where_a_travelling_window_lands`.

### Readings taken building stage 3, each for the owner to overrule

- **The teal edge and alo's mark are drawn although `11:146` draws
  neither.** The frame shows the band across the window's foot and its words;
  `docs/features.md` promises *a thin deep teal edge on the window the agent is
  working in*, and teal never comes without the mark and the word (ADR 0067).
  So the edge goes round the whole card, 2 wide, at the card's corner of 16,
  and the mark stands 16 in where `11:174`'s words began; the words move along
  by the mark's 16 and a gap of 8.
- **The plain-language description is the task's status and the person's own
  words** — *alo is working · summarise this document* — not *alo is
  summarising this document*. A sentence like the frame's would be a model's
  summary of the request, which the shell does not have and would have to ask
  for; the person's words are already theirs and cannot be wrong about what
  they asked.
- **Teal only while alo is acting.** While a change waits for the person's OK
  the band is navy on the panel's quiet ground, with no edge, as the task
  window draws *waiting* — alo is not acting. *Stopping…* stays teal, because
  alo has not gone, and its Stop is greyed so it cannot be pressed twice.
- **Stop's result is reported in the task window**, which says *stopped* only
  once alo has gone and names what was changed before — kept, not undone (ADR
  0139). The band goes at that moment, because the turn it marked has ended.
- **The request opens in the launcher, named for the window.** Help with this
  window opens the launcher with the keyboard in its field, its heading *Help
  with this window* and the line under the field *About this window: The next
  chapter · Notes*. It finds no applications — a request about a window asks
  alo and opens nothing else — and offers to ask only once something is typed.
  Escape, a click away, AI switched off or the window closing let the offer go.
- **The window travels as its title and identifier, read when the person
  presses Enter**, and so does a follow-up typed in that task's window; once
  the window has gone a follow-up is about none. A window that closes before
  Enter asks nothing and keeps the words in the field.
- **Without *Move to…* the divider and Help keep `11:75`'s and `11:76`'s
  distances** below Full screen — 11, then 17 — so the panel is 312 tall with
  Help and 232 without.
- **Hidden while alo may not be asked** — AI set to *Not at all*, *or* nothing
  chosen to answer — because the panel reads the one answer the launcher's
  *Ask alo* row reads, and a row that opened a request nothing could answer
  would be a choice that does not work.
- **Limits, named rather than hidden.** A window too small for the band (under
  252 × 88) wears the edge only, and its Stop is the task window's. A
  window in full screen has no band drawn and so wears neither. A screen reader
  is told *alo is working* and given Stop in the task window, not yet on the
  window itself. A window alo picks by itself, for a request typed in the
  launcher, was not marked until 2026-11-15: see the next section.

### A window alo operates wears a border, ruled by the owner on 2026-11-15

Shown a walk's screenshot of alo typing into VSCodium, where the only sign of
alo was the egress indicator's grey pill half over VSCodium's title, the owner
said *"This is not a premium way to show that alo is working"*, and then ruled:
*"I think if the window is being operated by alo it should just have a border
with one of our brand colors."* So a window alo **operates** — opens a file
in, types into, saves in, for a request typed in the Bar — wears:

- **the teal edge**, deep teal `#0F6B72` (`accent/default`), round the whole
  card at its corner of 16, as stage 3 draws it for an offered window — one
  painter, `crate::alos_band_in_a_window` — but 3 wide at rest and 6 while
  sending (below);
- **alo's mark, small, on the border**, because teal never comes alone
  (*who-is-acting.md*): a tab of the edge's own teal, 28 × 20 with corners of
  6, standing on the outside of the top edge 16 in from its right-hand corner,
  with the mark 14 across in `bg/surface` at its centre. **Outside the window**,
  so it covers none of the application's own controls; where the screen has no
  room above the window it stands under its foot, and where there is none
  there either, inside the foot's right-hand corner.

Readings taken building it, each for the owner to overrule:

- **No band, no words and no Stop on the window.** *Just a border* is read as
  the border being the whole sign: the band would sit across the
  application's own foot — VSCodium's status bar — on a window the person did
  not offer. Stop and the person's words stay in the task window, where they
  always are. An offered window keeps stage 3's band.
- **Waiting for the person is navy, with no edge**, as stage 3 draws it: the
  tab turns navy, because alo is not acting while a change waits for their OK.
- **Which act marks a window.** Opening a file in alo's copy, once its window
  comes in front; typing a text, saving, and asking whether it may type (the
  road typing through the accessibility tree takes) — each only once every
  check that the window is alo's to type into has held. A refused act marks
  nothing. *Asking whether it may type counts as acting*: decided by the
  coordinator on 2026-11-15, as built.
- **Whose turn.** The door alo acts through names no task, and `alo-agentd`
  serves one turn at a time, so the act is the task whose window says *alo is
  working*. **With two tasks working the window is marked anyway**, for the
  one asked most recently — the owner, 2026-11-15, overruling this reading's
  first form (*no window marked*): a window alo types into is never left
  unmarked. The border says alo, which is true whichever task it was.
- **For the turn, and no longer.** The border comes off when that turn ends —
  answered, stopped, or its task window closed — or the window goes. A
  follow-up is a new turn: the window wears alo again only if alo acts in it
  again, unlike an offered window, which every turn of its task is about.
  Decided by the coordinator on 2026-11-15, as built.
- **Near the top of the screen the border is still drawn, round the window
  alone.** A band that would fall off the display is not drawn (a band half
  off the screen is not drawn half), and until 2026-11-16 that refusal took
  alo's presence with it: the walk found VSCodium 30 below the top with its
  band off the screen and no border (run 43805568910;
  `docs/misreadings/a-painter-tested-alone-passed-while-its-caller-drew-nothing.md`).
  Now the band alone is left out, and the border goes round the window, kept to
  the display.
- **While alo's copy sends, the border thickens, and that is the whole
  sign** — ruled by the owner on 2026-11-15. Asked where the notice should
  live, they first answered *"It's should be at the edges of the window"*;
  shown that built as the word *sending* on a tab of the border, they ruled
  *"We remove this and the sending, the border is enough"*, and asked about
  law 1, chose *"Border only, it thickens"*. So:
  - the border is **3 wide at rest and 6 while that window's application is
    sending** — logical, through the display's scale — read from the same
    line the egress indicator holds, so the two can never disagree. No words
    and no colour change: the weight is the sign (*who-is-acting.md*). **3
    rather than stage 3's 2** was the coordinator's call, because over a
    dark window like VSCodium's 2 was too faint; an offered window's band
    keeps 2;
  - **the corner no longer shows alo's copy of an application while that
    application's window wears the border** — drawn this frame, alo acting
    (not waiting on the person, which draws no edge) and the turn not over.
    Every other line stays in the corner exactly as it was: alo's own
    questions to a provider, alo OS's own errands, a person's command, a copy
    whose window wears no border (never marked, off the screen, put aside,
    waiting on the person). `alo_indicator::Drawn::of_both_except_on_borders`
    is the one place the line is left out;
  - **law 1 still holds**: what alo's copy sends is visible at the moment it
    leaves — by the border thickening, or, wherever the border is not drawn,
    by the corner — and the record keeps it, untouched.

  A frame where a window's border was drawn and then goes off the screen is
  the one gap: the corner is told from the borders the frame before drew, so
  for that one frame the copy's line is in neither place. Named rather than
  hidden.

`crate::the_window_alo_acts_in`; the walk *writing in VSCodium* checks the
edge in the screen's own pixels while alo works and gone after
(`crates/alo-walking/src/the_edge_seen.rs`).

### How Help is asked next, ruled by the owner

After #1156 the owner ruled how *Help with this window* should be asked, in
these words:

- **"I think the user should be able to type in here not to open another
  window"** — the panel's row becomes a field, *alo · Ask about this window…*,
  instead of opening the launcher.
- **"Card under the panel, open as task if needed (Recommended)"** — the answer
  comes back as a card under the panel, anchored to the window, and moves into a
  task window only when it has to.
- **"Build the panel's task place first"** — so a turn the person dismisses
  mid-way has somewhere to go that is not nowhere. That place is the design
  `23:2`, approved with **"Approve as drawn"** on 2026-11-11 and recorded in
  [the windows put aside](the-windows-put-aside.md).

**The field is built** (stage 3b below). The row keeps `11:76`'s shape, ground
and two words; **two things are not off a frame**, because the design has not
drawn the field typed in: the prompt is drawn `text/muted` once the keyboard is
in the field, so a prompt cannot be mistaken for typed words, and the caret is a
navy line one unit wide and the words' line (18) tall. Words longer than the row
show the stretch that keeps the caret in view. Keys: letters and Space type at
the caret; Left, Right, Home and End move it; Backspace and Delete erase; Enter
sends; Escape clears the words, then closes the panel; Up and Down leave the
field for the choice above or below, keeping the words while the panel is open.
A reader is told the row is an entry named *Ask about this window…*.

**Not built yet: the answer card.** No frame draws it — its size, where it
anchors, how the working line and Stop sit, how a long answer scrolls, or
*Continue in a task window* — so until one does, or the owner rules it in words,
the request still opens a task window, as it did from the launcher. The task's
place in the panel (the third ruling) is stage 3a below.

## What is built

*Updated with each stage as it lands.* Until a row here names a pull request,
that part is **not built**.

| stage | what | state |
|---|---|---|
| 1a | the band (title and application name always, 54 tall), the three controls revealed on approach with the fade, *Always show window controls*, the panel with Maximise / Restore and Full screen / Exit full screen, right-click and double-click on the band, `Alt+F3` and the keys into the band and panel, expanded and selected states for a reader | #1138 |
| 1b | Maximise keeping the band: the work area of the window's display (through that display's camera, less the Dock's band, the panel's column, the top controls and the indicator), the band at its top; full screen filling that display; a restore on the Place already shown leaves the view where it is while the window is in sight | #1141 |
| 1c | Minimise travelling to the side panel (the outline above); restoring was already returning a window to its Place and its size, and now has a test that drives it from the panel | #1144 |
| 1d | Left and Right with the preview: this window alone on half its display's work area under its band, the `11:84` outline and its words drawn under the panel while either is in hand, the same words for a reader, *This window needs more room than half the screen* where its minimum does not fit | this change |
| 1e | the full-screen top-edge reveal | not built |
| 2 | Move to…, Undo placement | not built |
| 3 | Help with this window, the working state and Stop: the panel's row while alo may be asked; the launcher opened for the window, naming it, asking nothing until sent; the window's title and identifier read at Enter and sent to alo as a hint (`docs/contracts/asking-socket.md`, line 4); the teal edge and the `11:173` band with alo's mark, the person's words and Stop on that window for the turn | #1156, on #1155 |
| 3a | The panel's place for a running task (`23:2`): a task window's Minimise puts it in the right-hand panel, still running, as a 48 × 48 square whose card says which of six states it is in and offers Stop, Review or Open | #1172 |
| 3b | Help asked in the panel's own field: typed in place, sent with the window read at Enter, no launcher | this change |
| 3c | The answer card under the panel, its working line and Stop, Continue in a task window | not built: no frame draws it |
| 4 | Capture & export | not built |
| 5 | Every application's window offers the three; alo adds only the ones an application that draws its own header does not show (the owner, 2026-11-12) | #1189 |
| 5a | alo's own windows — the terminal, Settings, the record and the task windows — draw no controls at rest, through the same reveal as every band; the KVM walk checks the terminal at rest | this change |
| 5b | Window actions on the terminal and the task windows (the owner, 2026-11-14: *"Yes add that"*, *"Yes, it too"*, *"Terminal first"*): the one panel, keyed to any band; Left, Maximise / Restore and Right, previewed, by pointer, by Alt+F3 and the arrows and by Super+Up; the KVM walk maximises the terminal. **Not yet:** Full screen and Help with this window on alo's windows (not drawn until they work), Settings and the record (their pages lay out at one size), a reader's press on a task window's Window actions | this change |

## One header for installed applications (#1485)

Each window has a single owner for its title. When an application draws
its own header, alo leaves the whole client area to the application. This
also applies to newly installed applications with no entry in the button
table. When the application delegates decoration to the shell, alo draws
the full title bar. The existing measured exceptions for client headers
still apply. Native alo windows keep their shared controls.

The controls are visible by default. Turning off **Always show window
controls** restores reveal on approach. Applications using XDG decoration
or the KDE server-decoration protocol can delegate their frame to alo.
This includes GTK 3 windows such as Galculator. A client asking for its own
header keeps it. The attached strip spans the window without repeating
the title. It adds missing controls for known clients. For unknown headers
alo provides Minimise and Window actions and assumes the client owns Close.
This can duplicate Minimise on an unrecognised client.

When an assistant is available, a small waving face in the shell's header
opens a compact composer inside the visible application. Its 44-unit hit
target leaves a drag handle. Alt+F3 and the keyboard menu retain access to
the field. A narrow header can use the layout panel fallback. The shell
checks availability again before collecting the window title and app ID.
Opening the composer sends nothing.

Sending closes the panel. The task stays with the same live surface until
the person opens details or that surface goes away. A reply is available
from the header for four seconds, then the mascot returns. Reopening the
composer shows the first line of the last answer. Select that preview for
the full conversation. Reply ready says only that the agent answered.

Review can show a short, plain daemon question with Deny and Allow once.
The decision must still match the task, daemon number, sentence and panel
position when clicked. Escape dismisses the card. Enter opens the full
review without granting permission. Questions that need additional text,
file disclosures or more space use the full review card.

Wayland supplies no rectangle for unused space inside application headers.
Controls directly in a tab strip or toolbar would require the application
to reserve space. The shell keeps header clicks with the application and
retains the full title for assistive technology.

Firefox also receives a default of 1 for `browser.tabs.inTitlebar` through
its Flatpak system configuration. A profile can override it.
