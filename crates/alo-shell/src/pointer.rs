//! Trusted pointer routing and drag lifetime; no agent input interface.

use crate::{InputError, Server, surfaces::Surfaces};
use smithay::{
    backend::{input::ButtonState, renderer::utils::with_renderer_surface_state},
    desktop::{WindowSurfaceType, utils::under_from_surface_tree},
    input::pointer::{
        AxisFrame, ButtonEvent, GesturePinchBeginEvent, GesturePinchEndEvent,
        GesturePinchUpdateEvent, MotionEvent, PointerHandle,
    },
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Physical, Point, SERIAL_COUNTER, Serial},
    wayland::compositor::get_parent,
};

/// Backend bookkeeping complements Smithay's protocol and implicit click grab.
pub(crate) struct Pointer {
    /// Protocol handle on the existing keyboard seat.
    pub(crate) handle: PointerHandle<Surfaces>,
    /// Accepted buttons only; duplicates never reach Smithay's grab state.
    pub(crate) buttons: Vec<u32>,
    /// Last accepted location and timestamp for cancellation.
    pub(crate) location: Point<f64, Logical>,
    /// Timestamp used for synthetic cancellation events, and for alo's own
    /// click (`crate::clicking_in_the_window_in_front`).
    pub(crate) time: u32,
    /// Scroll a canvas pan has not been able to spend yet, in screen pixels.
    ///
    /// See `crate::canvas_pan`: the plane is measured in whole units and a scroll
    /// arrives as a fraction, so a trackpad's tenths are kept here instead of
    /// being truncated away one event at a time.
    pub(crate) unspent_scroll: (f64, f64),
    /// Scroll spent on zooming rather than panning, kept the same way and for
    /// the same reason — see `crate::canvas_wheel_zoom`, which says why the two
    /// remainders are separate.
    pub(crate) unspent_zoom: f64,
    /// Pointer movement spent on a space-drag rather than on a frame.
    ///
    /// Kept for `crate::canvas_pan`'s reason and in its shape: the plane moves in
    /// whole units and a pointer arrives in `f64`, so what is left over waits for
    /// the next movement instead of being dropped.
    pub(crate) unspent_space: (f64, f64),
    /// The canvas, while a person holds it with `⊞` and a press —
    /// `crate::canvas_grab_anywhere`. Here rather than on the server so that
    /// clearing the pointer lets go of it too.
    pub(crate) canvas_held: Option<crate::canvas_grab_anywhere::TheCanvasHeld>,
    /// The zoom a pinch on the plane started from, while one is in progress.
    ///
    /// `GesturePinchUpdateEvent::scale` is measured against the moment the
    /// fingers went down, so this is the other half of that measurement. It is
    /// also what says a pinch is the plane's: see `crate::canvas_pinch`.
    pub(crate) pinch_from: Option<alo_canvas::Zoom>,
    /// Latest matched real release, valid only while its exact recipient keeps focus.
    pub(crate) popup_release: Option<(Serial, WlSurface)>,
}

/// How many lines of a transcript one scroll frame asks for.
///
/// **A notch is 15 of these units**, which is what `crate::canvas_wheel_zoom`
/// names for the same reason: `crate::libinput_scroll` divides v120 by eight,
/// so a notch is fifteen and not a number anybody liked. Three lines to a
/// notch is what every terminal moves and what a hand is used to.
///
/// Truncated rather than rounded, so a fraction of a notch asks for nothing
/// and is left unspent. **Positive is back**: a wheel pushed away from the
/// person goes up into what is remembered, which is the direction every
/// terminal and every document uses, and the axis is positive downwards.
fn the_lines_a_scroll_asks_for(frame: &AxisFrame) -> i32 {
    /// A wheel notch, in the units an [`AxisFrame`] carries here.
    const A_NOTCH: f64 = 15.0;
    /// Lines a notch moves.
    const LINES_A_NOTCH: f64 = 3.0;

    let lines = (-frame.axis.1 / A_NOTCH) * LINES_A_NOTCH;
    if !lines.is_finite() {
        return 0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "`bounded` has already refused anything but a small finite scroll"
    )]
    let whole = lines.trunc() as i32;
    whole
}

impl Server {
    /// Enable pointer capability on the keyboard seat, idempotently.
    ///
    /// Backends must route motion, buttons, axes and leave after enabling this.
    /// This internal API creates no agent verb; cursor presentation is separate.
    pub fn enable_pointer(&mut self) -> Result<(), InputError> {
        if self.surfaces.pointer.is_none() {
            let keyboard = self
                .surfaces
                .keyboard
                .as_mut()
                .ok_or(InputError::Unavailable)?;
            self.surfaces.pointer = Some(Pointer {
                handle: keyboard.seat.add_pointer(),
                buttons: Vec::new(),
                location: (0.0, 0.0).into(),
                time: 0,
                unspent_scroll: (0.0, 0.0),
                unspent_zoom: 0.0,
                unspent_space: (0.0, 0.0),
                canvas_held: None,
                pinch_from: None,
                popup_release: None,
            });
        }
        Ok(())
    }

    /// Hit-test mapped trees in renderer order at logical scale one.
    ///
    /// Toplevels use their compositor placement; popups align their XDG geometries
    /// above their own parent, matching the renderer. Input regions,
    /// buffer dimensions and subsurface stacking/offsets are respected. A held
    /// button retains the original recipient until release, including outside
    /// its bounds. Invalid coordinates leave routing state unchanged.
    /// An accepted XDG move consumes motion and places the owning root; a resize
    /// negotiates dimensions and anchors only acknowledged committed geometry.
    /// Both consume drag buttons until release. Keyboard routing is independent.
    pub fn pointer_motion(&mut self, x: f64, y: f64, time: u32) -> Result<(), InputError> {
        if !bounded(x) || !bounded(y) {
            return Err(InputError::InvalidPointer);
        }
        self.surfaces.prune_pointer_focus();
        // `location` is the screen's, which is what is stored; `on_the_plane` is
        // the same point in a frame's own units, which is what a frame, a drag and
        // a resize are told. Converted once, here, rather than at each reader.
        let location: Point<f64, Logical> = (x, y).into();
        // **A canvas held by `⊞` and a press pans first of all**, wherever the
        // press landed — `crate::canvas_grab_anywhere`. Before Space, because a
        // held canvas is the more specific gesture: a button is down on it.
        if self.pan_the_plane_by_a_held_canvas(location, time) {
            if let Some(pointer) = self.surfaces.pointer.as_mut() {
                pointer.location = location;
                pointer.time = time;
            }
            return Ok(());
        }
        // **Space and drag pans, before anything else is asked.** ADR 0065 names
        // it beside the wheel. It is taken here rather than after the hit test
        // because a drag that panned over empty canvas and scrolled a document
        // the moment it crossed one would change meaning mid-stroke; somebody
        // holding Space has already said what they mean.
        if self.pan_the_plane_by_a_space_drag(location) {
            if let Some(pointer) = self.surfaces.pointer.as_mut() {
                pointer.location = location;
                pointer.time = time;
            }
            return Ok(());
        }
        let on_the_plane = self.surfaces.on_the_plane(location);
        if self.a_drag_moves_the_frame(on_the_plane)?
            || self.surfaces.resize_window_pointer(on_the_plane)?
        {
            if let Some(pointer) = self.surfaces.pointer.as_mut() {
                pointer.location = location;
                pointer.time = time;
            }
            return Ok(());
        }
        let focus = self.pointer_target(location);
        let pointer = self
            .surfaces
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        pointer.location = location;
        pointer.time = time;
        let handle = pointer.handle.clone();
        // Plane units on both sides: the focus origin above came back in them, and
        // Smithay sends a client the difference. A screen position against a plane
        // origin would put the pointer inside the window by the wrong amount at
        // every zoom but life size, which is the one zoom a test forgets.
        handle.motion(
            &mut self.surfaces,
            focus,
            &MotionEvent {
                location: on_the_plane,
                serial: SERIAL_COUNTER.next_serial(),
                time,
            },
        );
        handle.frame(&mut self.surfaces);
        self.surfaces.prune_pointer_release();
        Ok(())
    }

    /// Route a Linux mouse button (BTN_LEFT through BTN_TASK).
    ///
    /// No focus, duplicate presses and unmatched releases return false. Buttons
    /// pressed outside a client never authorize a later release into a client.
    /// During a popup grab, outside presses dismiss the chain and return false;
    /// neither the press nor its later release is redirected to another client.
    /// A matched real release may authorize one popup while its recipient stays
    /// focused. New accepted button events and cancellation invalidate it.
    /// Interactive move/resize buttons are consumed and return false, including the
    /// final release; that release restores hit testing without client delivery.
    pub fn pointer_button(
        &mut self,
        button: u32,
        state: ButtonState,
        time: u32,
    ) -> Result<bool, InputError> {
        if !(0x110..=0x117).contains(&button) {
            return Err(InputError::InvalidPointer);
        }
        self.surfaces.prune_pointer_focus();
        self.surfaces.prune_window_move();
        // **`⊞` and a press take hold of the canvas from anywhere**, a window
        // included, and the window is told nothing — `crate::canvas_grab_anywhere`.
        // Asked before every other gesture because it is the one a person
        // chose by holding a key: a press on a window's band or edge with `⊞`
        // down is a press on the canvas, not on the band.
        if self.a_button_holds_the_canvas(button, state, time) {
            return Ok(false);
        }
        if self.surfaces.window_resize_button(button, state) {
            if !self.surfaces.resizing_pointer()
                && let Some(location) = self.surfaces.pointer.as_ref().map(|p| p.location)
            {
                self.pointer_motion(location.x, location.y, time)?;
            }
            return Ok(false);
        }
        // An offer enters the existing window question field. The drop itself
        // sends no words, grants no access and never doubles as a Place drop.
        if state == ButtonState::Released && self.offer_drag_to_alo(button) {
            self.surfaces.window_move_button(button, state);
            if let Some(at) = self.surfaces.pointer.as_ref().map(|p| p.location) {
                self.pointer_motion(at.x, at.y, time)?;
            }
            return Ok(false);
        }
        // **Letting go in the World drops the frame onto a tile** — task 3's
        // pointer road. Asked before the release is handled, because the drag has
        // to still be held for there to be a frame to drop; after
        // `window_move_button` has cleared it there is nothing to ask about.
        let dropped_onto = if state == ButtonState::Released
            && self.a_drag_is_choosing_a_place()
            && let Some(location) = self.surfaces.pointer.as_ref().map(|p| p.location)
        {
            self.the_camera()
                .plane_of((location.x as i32, location.y as i32))
                .and_then(|point| self.drop_the_frame_into_the_place_at(point))
        } else {
            None
        };
        let _ = dropped_onto;
        if self.surfaces.window_move_button(button, state) {
            if self.surfaces.window_move.is_none()
                && let Some(location) = self.surfaces.pointer.as_ref().map(|p| p.location)
            {
                self.pointer_motion(location.x, location.y, time)?;
            }
            return Ok(false);
        }
        // **The Dock first, because the Dock is on top of everything.** It is
        // furniture lying on the canvas and a frame cannot be in front of it, so
        // a press that lands on the band is the Dock's and must not also reach
        // whatever is behind it — a person aiming at an icon would otherwise move
        // the view as well.
        //
        // Asked here rather than in a later arm for the same reason the resize
        // bands below are asked before the name: *which gesture is the more
        // specific* is a question to answer deliberately rather than leave to the
        // order two hit tests happen to run in.
        //
        // **And a press anywhere else closes the overflow**, which is what a
        // person expects of every list on this machine. So the press is offered
        // to the Dock first and the list is closed if the Dock did not take it,
        // in that order — the other way round would close a list on the very
        // press that opened it.
        if state == ButtonState::Pressed
            && let Some(location) = self
                .surfaces
                .pointer
                .as_ref()
                .map(|pointer| pointer.location)
        {
            let at = (location.x as i32, location.y as i32).into();
            // **The Bar's matches before everything**, while the Dock's field has
            // the keyboard: a press on the list is the list's, a press on the
            // field is the field's, and any other press closes the list and goes
            // on to what it landed on (`crate::a_press_on_the_launcher`).
            if self.a_press_on_the_launcher(at) {
                self.a_press_landed_on_the_furniture();
                return Ok(false);
            }
            // **The record window is not asked here any more**: it was drawn
            // over everything, the Dock included, until it joined the canvas
            // (ADR 0145, stage 4). It is a window under the Dock now, asked
            // with the other windows below.
            if self.the_dock_takes_this_press(at) {
                // **Counted where it was taken**, so *three clicks and nothing
                // happened* can be told from *three clicks and none of them was
                // on anything*. Those need different fixes and a machine that
                // reports only the arrival cannot say which it met — measured
                // on 2026-10-18, when three presses arrived, none was refused,
                // and the Dock did not move.
                // See `crate::what_the_seat_made_of_its_input`.
                self.a_press_landed_on_the_furniture();
                return Ok(false);
            }
            self.the_overflow_closes();
            // **A press on a task window gives it the keyboard, and goes no
            // further.** A task window is the shell's, drawn over the
            // applications, so a press on it was never a press on whatever
            // application is underneath — until 2026-10-26 it fell through to
            // that application, because nothing hit-tested a task window at
            // all. Ordinary focus, settled by the owner the same day: the
            // window a person clicks has the keyboard.
            let on_the_screen =
                Point::<i32, Physical>::from((location.x as i32, location.y as i32));
            // **The kind of window drawn on top here takes the press** — the
            // owner's decision of 2026-10-31, `crate::which_window_is_in_front`.
            // A task window was asked first until then, because it was always
            // drawn first; now an application or the terminal can be in front
            // of it, and a press on what a person sees must not reach a task
            // window behind it.
            // **An open window panel first, whoever's it is**: it is drawn
            // above every window — alo's included — and presses never pass
            // through it (`crate::a_press_in_the_menu`). Until the terminal and
            // the task windows had panels of their own, every panel hung from
            // an application's band and this was asked only further down.
            if self.a_press_in_the_menu(state) {
                return Ok(false);
            }
            let in_front_here = self.the_kind_under(location);
            // **A press on Settings is Settings'** since it joined the canvas
            // (ADR 0145, stage 3): its edge first, then what it is on — a
            // category, a row, an entry — and never the application behind it.
            // **And the record's**, since stage 4: its edge, then Put back, its
            // confirmation and anywhere on it — the window's own.
            if in_front_here == Some(crate::which_window_is_in_front::AKindOfWindow::TheRecord) {
                if let Some(at) = self.where_the_pointer_is_in_logical_pixels()
                    && self.a_press_on_the_band_over_alos(
                        crate::which_window_is_in_front::AKindOfWindow::TheRecord,
                        at,
                    )
                {
                    return Ok(false);
                }
                if self.a_press_on_the_record(on_the_screen) {
                    return Ok(false);
                }
            }
            if in_front_here == Some(crate::which_window_is_in_front::AKindOfWindow::Settings) {
                if let Some(at) = self.where_the_pointer_is_in_logical_pixels()
                    && self.a_press_on_the_band_over_alos(
                        crate::which_window_is_in_front::AKindOfWindow::Settings,
                        at,
                    )
                {
                    return Ok(false);
                }
                if self.a_press_on_settings(on_the_screen) {
                    return Ok(false);
                }
            }
            if in_front_here == Some(crate::which_window_is_in_front::AKindOfWindow::TaskWindows) {
                // **A task window's edge before the window**: it is drawn
                // above the task window, so a press on it is the edge's.
                if let Some(at) = self.where_the_pointer_is_in_logical_pixels()
                    && self.a_press_on_the_band_over_alos(
                        crate::which_window_is_in_front::AKindOfWindow::TaskWindows,
                        at,
                    )
                {
                    return Ok(false);
                }
                // **The one button, when it shows Stop** (ADR 0139), before the
                // window it sits in takes the press for the keyboard.
                if self.a_press_on_a_one_button(on_the_screen) {
                    return Ok(false);
                }
                if let Some(which) = self.the_task_window_under(on_the_screen) {
                    self.the_composer.it_gave_the_keyboard_up();
                    self.this_task_took_the_keyboard(which);
                    return Ok(false);
                }
            }
            // **A press on alo's own terminal brings it in front and gives it
            // the keyboard**, and goes no further: the terminal is the shell's,
            // so a press on it was never a press on an application behind it.
            if in_front_here == Some(crate::which_window_is_in_front::AKindOfWindow::TheTerminal) {
                // **Its edge first**, which carries Close, and then the
                // question closing asks, whose two buttons are drawn on it.
                if let Some(at) = self.where_the_pointer_is_in_logical_pixels()
                    && self.a_press_on_the_band_over_alos(
                        crate::which_window_is_in_front::AKindOfWindow::TheTerminal,
                        at,
                    )
                {
                    return Ok(false);
                }
                if self.a_press_on_the_question(on_the_screen) {
                    return Ok(false);
                }
                self.the_composer.it_gave_the_keyboard_up();
                self.the_keyboard_is_now_in(None);
                self.the_person_went_to(
                    crate::which_window_is_in_front::AKindOfWindow::TheTerminal,
                );
                return Ok(false);
            }
        }
        // **Taking hold of a frame by an edge or a corner**, which is the only way
        // a frame resizes — ADR 0071, and the road that replaces the
        // `xdg_toplevel.resize` this compositor now refuses. Asked before the name
        // for the same reason a corner is asked before an edge: the eight bands
        // surround the frame *and* its name, so a press in one of them was never a
        // press on the name, and reading them first says which gesture is the more
        // specific rather than leaving it to the order two hit tests happen to run
        // in.
        if state == ButtonState::Pressed
            && let Some(location) = self
                .surfaces
                .pointer
                .as_ref()
                .map(|pointer| pointer.location)
            && self.resize_from_the_edge_under(location, button)
        {
            return Ok(false);
        }
        // **A press on a window's external edge**, which carries movement, the
        // title and the controls — §6 of
        // `docs/design/the-external-window-edge.md`.
        //
        // **Asked after the resize bands and before the name**, and both halves
        // of that are deliberate. The eight resize bands surround the frame and
        // its edge, so a press in one of them was never a press on the edge, and
        // the comment above says why the more specific gesture is read first.
        // The name band is the road the edge supersedes — they answer about the
        // same strip of screen, and the edge is the more specific of the two
        // because it has controls on it. Where the edge says the press is not
        // its own, the name band below still answers, so a window whose edge
        // declined to exist is still movable.
        // **The open menu is asked before the edge, because it is in front of
        // it.** It opens eight units below the edge and overlaps the
        // application, so a press inside it was never a press on either. The
        // same rule the bands above follow: the more specific surface answers
        // first, and while a menu is open it is the most specific thing on
        // the screen.
        if state == ButtonState::Pressed && self.a_press_in_the_menu(state) {
            return Ok(false);
        }
        // **alo's band across a window it is working in**, after the menu
        // that may lie over it and before the application under it: Stop is
        // the band's, and a press on the band never reaches the application.
        if state == ButtonState::Pressed && self.a_press_on_alos_band(state) {
            return Ok(false);
        }
        if state == ButtonState::Pressed && self.a_press_on_an_edge(button, state) {
            return Ok(false);
        }
        // **Taking hold of a frame by its name**, which is the only way a frame
        // moves — ADR 0071. The band above a frame is the shell's own and no
        // client was told about this press, so nothing is delivered and this
        // answers `false`, exactly as a consumed drag button does.
        if state == ButtonState::Pressed
            && self.surfaces.window_move.is_none()
            && let Some(location) = self
                .surfaces
                .pointer
                .as_ref()
                .map(|pointer| pointer.location)
            && let Some(frame) = self.the_name_under(location)
            && self.surfaces.start_move_from_the_name(&frame, button)
        {
            return Ok(false);
        }
        if state == ButtonState::Pressed
            && self.surfaces.popup_grab.is_some()
            && self
                .surfaces
                .pointer
                .as_ref()
                .is_some_and(|p| !p.buttons.contains(&button))
            && let Some(location) = self.surfaces.pointer.as_ref().map(|p| p.location)
        {
            // Re-hit the scene even without motion: a menu may have mapped
            // beneath a stationary pointer, or an implicit drag may hide an
            // outside target while another button remains held.
            if self.pointer_target(location).is_none() {
                self.surfaces.dismiss_popup_grab();
                return Ok(false);
            }
            self.pointer_motion(location.x, location.y, time)?;
        }
        // **A press on an application gives it the keyboard**, and the Bar and
        // any task window let go — ordinary focus, settled by the owner on
        // 2026-10-26. Until then a click delivered the press and left the
        // keyboard wherever it was, so a person who had typed into the Bar and
        // then clicked into their editor went on typing into the Bar.
        //
        // **Not during a popup grab**, which owns its own focus and is
        // dismissed above when a press lands outside it. **And not again for a
        // window that already has the keyboard**: activating it twice would
        // tell the application it lost the keyboard and got it back.
        if state == ButtonState::Pressed
            && self.surfaces.popup_grab.is_none()
            && let Some(location) = self.surfaces.pointer.as_ref().map(|p| p.location)
            && let Some(window) = self.the_window_under(location)
        {
            self.the_composer.it_gave_the_keyboard_up();
            // **A window somebody has pressed on is theirs to work in**, so it
            // is never placed again because its application resized it
            // (`crate::a_window_that_grows_is_placed_again`).
            crate::a_window_that_grows_is_placed_again::it_is_settled(&window);
            // **And the applications come in front** of the terminal and any
            // task window (the owner, 2026-10-31), which lets go of a task
            // window's keyboard: the window a person clicks is the one they
            // see and the one they type into.
            self.the_person_went_to(crate::which_window_is_in_front::AKindOfWindow::Applications);
            // **And off the Dock, if F6 had put it there**: the window a
            // person clicks has the keyboard, and a Dock still taking Enter
            // behind it would press a button they are not looking at.
            self.the_keyboard_is_now_in(None);
            let already = self
                .surfaces
                .keyboard
                .as_ref()
                .and_then(|keyboard| keyboard.handle.current_focus());
            // **The keyboard, and not a raise.** `activate_window` would also
            // bring the window to the front, and a raise re-hits the pointer,
            // which sent the application a second motion event in the middle of
            // a click — `native_reader_pointer_host_routing_excludes_covered_
            // input_and_drains_inactive_buttons` counts them and caught it.
            // Whether a click should also stack a window on top is a question
            // about the canvas, and not one this change was asked.
            if already.as_ref() != Some(&window) {
                let _ = self.keyboard_focus(Some(&window));
            }
        }
        let pointer = self
            .surfaces
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        if pointer.handle.current_focus().is_none()
            || pointer.buttons.contains(&button) == (state == ButtonState::Pressed)
        {
            return Ok(false);
        }
        if state == ButtonState::Pressed {
            pointer.buttons.push(button);
        } else {
            pointer.buttons.retain(|held| *held != button);
        }
        pointer.time = time;
        pointer.popup_release = None;
        let recipient = pointer.handle.current_focus();
        let serial = SERIAL_COUNTER.next_serial();
        let handle = pointer.handle.clone();
        handle.button(
            &mut self.surfaces,
            &ButtonEvent {
                button,
                state,
                time,
                serial,
            },
        );
        handle.frame(&mut self.surfaces);
        // Smithay ends the implicit grab on the final release but retains its
        // focus until the next motion. Re-hit now so moving away during a drag
        // cannot leave release authority on that stale recipient.
        let release_target = self.surfaces.pointer.as_ref().is_some_and(|pointer| {
            !pointer.buttons.is_empty()
                || self
                    .pointer_target(pointer.location)
                    .map(|(surface, _)| surface)
                    == recipient
        });
        if state == ButtonState::Released
            && release_target
            && let Some(pointer) = self.surfaces.pointer.as_mut()
        {
            pointer.popup_release = recipient.map(|surface| (serial, surface));
        }
        self.surfaces.prune_pointer_release();
        Ok(true)
    }

    /// Forward one finite scroll frame, preserving source, v120 and stop flags.
    /// Timestamps use the backend's monotonic clock.
    ///
    /// # Over a frame it is the frame's; over the canvas it pans
    ///
    /// The canvas plan's task 5 states the rule, and the hit test already answers
    /// it: with a client focused, this is that application's scroll and nothing
    /// moves the plane; with none, the arrow is on the canvas and the scroll pans
    /// it. See `crate::canvas_pan`. `true` means the scroll did one of those two
    /// things, and a caller that needs to know which asks the camera.
    ///
    /// `false` where a scroll reached nobody: no pointer, a fraction too small to
    /// spend yet — the remainder is kept — or a pan the plane's own edge refused.
    /// This used to be the answer whenever nothing was focused, because then a
    /// scroll over empty canvas did nothing at all.
    ///
    /// **Nothing focused is not quite the same as the arrow being on the canvas.**
    /// It is also true in the moment after the pointer has left the output, and
    /// this crate keeps no separate record of whether a pointer is present — so a
    /// scroll arriving then pans. Named in the plan under task 5 rather than fixed
    /// with a flag invented here.
    pub fn pointer_axis(&mut self, frame: AxisFrame) -> Result<bool, InputError> {
        if !bounded(frame.axis.0) || !bounded(frame.axis.1) {
            return Err(InputError::InvalidPointer);
        }

        // **alo's own terminal takes the wheel while it is taking the keys.**
        // It is not a client, so it has no pointer focus for the hit test
        // below to find — and the rule that already answers for the keyboard
        // answers here: whatever is taking the keys is what a scroll is for.
        // The design says *transcript scrolls; current input stays reachable*,
        // and a terminal that could not be scrolled would be remembering a
        // thousand lines nobody can reach.
        //
        // **A notch that moves nothing is not consumed.** At the oldest
        // remembered line, or at the newest, the scroll falls through to the
        // plane rather than being swallowed — which is why `look_back` answers
        // whether the view moved rather than returning nothing.
        // **A scroll over a task window scrolls its conversation**, and never
        // reaches what is underneath — `crate::a_task_window_scrolls`. Asked
        // first because a task window is drawn over the terminal too.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the pointer is clamped to the output, which is well inside i32"
        )]
        let on_the_screen = self.surfaces.pointer.as_ref().map(|pointer| {
            Point::<i32, Physical>::from((pointer.location.x as i32, pointer.location.y as i32))
        });
        if let Some(on_the_screen) = on_the_screen
            && let Some(moved) = self.a_scroll_over_a_task_window(on_the_screen, &frame)
        {
            return Ok(moved);
        }
        if self.the_terminal_is_taking_the_keys() {
            let lines = the_lines_a_scroll_asks_for(&frame);
            if lines != 0 && self.alos_own_terminal_scrolled(lines) {
                return Ok(true);
            }
        }
        self.surfaces.prune_pointer_focus();
        let pointer = self
            .surfaces
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        // **Over a frame, or over the plane** — task 5's whole rule, and the hit
        // test has already answered it: a focus means the arrow is on a frame and
        // the scroll is that application's, and no focus means the arrow is on the
        // canvas and the scroll moves the canvas. See `crate::canvas_pan`.
        if pointer.handle.current_focus().is_none() {
            pointer.time = frame.time;
            // **Ctrl says which of the two the scroll is**, which is the modifier
            // `docs/design/the-shortcuts-and-the-edges.md` documents for *zoom
            // toward the pointer*. Read from the keyboard rather than carried on
            // the axis event, because a modifier is the keyboard's state and a
            // second copy of it would be a second answer to whether Ctrl is down.
            if self.ctrl_is_held() {
                return Ok(self.zoom_the_plane_by_scroll(&frame));
            }
            // **Over Settings' side column, where it scrolls, the wheel is
            // the column's** (the owner, 2026-11-13: *"The side column
            // scrolls"*) — `crate::settings_side_column_scrolls`. Over one that
            // fits, the canvas pans as before.
            if let Some(on_the_screen) = on_the_screen
                && let Some(moved) = self.a_scroll_over_settings(on_the_screen, &frame)
            {
                return Ok(moved);
            }
            // **Shift turns a mouse wheel sideways**, the design's *pan
            // sideways with a mouse* — `crate::canvas_shift_wheel`. Only here,
            // over empty canvas: over an application the scroll above is that
            // application's, Shift and all.
            let frame = crate::canvas_shift_wheel::as_the_canvas_pans(frame, self.shift_is_held());
            return Ok(self.pan_the_plane_by_scroll(&frame));
        }
        pointer.time = frame.time;
        let handle = pointer.handle.clone();
        handle.axis(&mut self.surfaces, frame);
        handle.frame(&mut self.surfaces);
        Ok(true)
    }

    /// Begin a touchpad pinch, on the plane or on the application under it.
    ///
    /// **Which of the two is decided once, here, and holds for the gesture.** A
    /// pinch that began over the plane finishes on the plane even if a frame
    /// arrives under the fingers, because somebody who started pinching the
    /// canvas is pinching the canvas until they let go — and the opposite, a
    /// gesture that jumped between recipients mid-way, is how an application ends
    /// up with an update whose begin it never saw.
    ///
    /// # Errors
    /// [`InputError::PointerUnavailable`] with no pointer on the seat.
    pub fn pointer_pinch_begin(&mut self, fingers: u32, time: u32) -> Result<bool, InputError> {
        self.surfaces.prune_pointer_focus();
        let pointer = self
            .surfaces
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        pointer.time = time;
        if pointer.handle.current_focus().is_none() {
            // **The person's own setting decides whether a pinch zooms.** It is
            // `alo_desktops::gesture_settings::Preferences::pinch` — *enable
            // two-finger pinch zoom* — and it used to gate only the recogniser,
            // which this road does not go through. A canvas that zoomed anyway
            // would make that setting a lie about the one gesture it names.
            if !self.pinch_zoom_is_wanted() {
                return Ok(false);
            }
            self.begin_a_pinch_on_the_plane();
            return Ok(true);
        }
        let handle = pointer.handle.clone();
        handle.gesture_pinch_begin(
            &mut self.surfaces,
            &GesturePinchBeginEvent {
                serial: SERIAL_COUNTER.next_serial(),
                time,
                fingers,
            },
        );
        Ok(true)
    }

    /// Carry a pinch on, to the plane or to the application.
    ///
    /// Whether anything moved: on the plane, whether the camera did; on an
    /// application, that it was told. **`false` for an update belonging to no
    /// gesture this compositor is spending** — a device that was reset mid-pinch
    /// can send one, and reporting it as delivered would be a claim about a
    /// client that heard nothing.
    ///
    /// # Errors
    /// [`InputError::InvalidPointer`] for a scale or a centre that is not a
    /// number, which a zoom cannot be made of and a client should not be sent.
    pub fn pointer_pinch_update(
        &mut self,
        scale: f64,
        rotation: f64,
        delta: (f64, f64),
        time: u32,
    ) -> Result<bool, InputError> {
        if !scale.is_finite() || !rotation.is_finite() || !bounded(delta.0) || !bounded(delta.1) {
            return Err(InputError::InvalidPointer);
        }
        if self.a_pinch_is_on_the_plane() {
            if let Some(pointer) = self.surfaces.pointer.as_mut() {
                pointer.time = time;
            }
            return Ok(self.pinch_the_plane_to(scale));
        }
        let pointer = self
            .surfaces
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        pointer.time = time;
        // No pinch on the plane and nobody focused: this update belongs to a
        // gesture nothing here is spending, so it reached nobody and says so
        // rather than reporting a delivery it did not make.
        if pointer.handle.current_focus().is_none() {
            return Ok(false);
        }
        let handle = pointer.handle.clone();
        handle.gesture_pinch_update(
            &mut self.surfaces,
            &GesturePinchUpdateEvent {
                time,
                delta: delta.into(),
                scale,
                rotation,
            },
        );
        Ok(true)
    }

    /// End a pinch, whether it finished or libinput cancelled it.
    ///
    /// # Errors
    /// [`InputError::PointerUnavailable`] with no pointer on the seat.
    pub fn pointer_pinch_end(&mut self, cancelled: bool, time: u32) -> Result<bool, InputError> {
        if self.a_pinch_is_on_the_plane() {
            self.end_the_pinch_on_the_plane();
            if let Some(pointer) = self.surfaces.pointer.as_mut() {
                pointer.time = time;
            }
            return Ok(true);
        }
        let pointer = self
            .surfaces
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        pointer.time = time;
        // As above: an end with no pinch of ours and no client to tell.
        if pointer.handle.current_focus().is_none() {
            return Ok(false);
        }
        let handle = pointer.handle.clone();
        handle.gesture_pinch_end(
            &mut self.surfaces,
            &GesturePinchEndEvent {
                serial: SERIAL_COUNTER.next_serial(),
                time,
                cancelled,
            },
        );
        Ok(true)
    }

    /// Cancel held buttons and clear focus on parent leave, deactivation or close.
    /// A subsequent motion is required before another client can receive input.
    /// Native presentation/focus retire and execution cancels even without a pointer;
    /// its matching primary release remains owned by the native transaction.
    pub fn pointer_leave(&mut self) -> Result<(), InputError> {
        self.retire_window_controls();
        self.surfaces.dismiss_popup_grab();
        self.surfaces.clear_pointer()
    }

    /// Scene hits are shared by motion and explicit-grab outside-click policy.
    ///
    /// # Two spaces, and this is the one conversion between them
    ///
    /// `location` arrives in **screen pixels**, which is what a backend reports
    /// and the space the arrow and the window-control strip live in. What comes
    /// back is a surface and that surface's origin in **the plane's own units**,
    /// because that origin is subtracted from a client's pointer position and a
    /// client is never told about the canvas — at 40 % its window is 16 of its
    /// own units wide and about 6 pixels tall on the glass, and only one of those
    /// two numbers means anything inside the application.
    ///
    /// The camera's pan needs no term here: `crate::scene::trees` has already put
    /// it into every origin, and dividing the pointer and the origins by the same
    /// zoom cancels it exactly. So a pan is held in one place and a zoom in one
    /// place, and neither is applied twice.
    pub(crate) fn pointer_target(
        &self,
        location: Point<f64, Logical>,
    ) -> Option<(WlSurface, Point<f64, Logical>)> {
        self.what_is_under(location)
            .map(|(_, surface, origin)| (surface, origin))
            .filter(|(surface, _)| self.surfaces.popup_allows_pointer(surface))
    }

    /// The application window under this point, as its root surface, if a
    /// mapped one is.
    ///
    /// **The same hit test as [`Self::pointer_target`]**, through the one
    /// function both read, so the window a press is delivered to and the window
    /// that is given the keyboard for it can never be two different windows.
    /// A popup's own tree is not a window and answers nothing here.
    pub(crate) fn the_window_under(&self, location: Point<f64, Logical>) -> Option<WlSurface> {
        self.what_is_under(location)
            .map(|(root, _, _)| root)
            .filter(|root| self.surfaces.mapped_toplevel(root).is_some())
    }

    /// The tree a point lands in: its root, the surface under the point, and
    /// that surface's origin in the plane's units.
    fn what_is_under(
        &self,
        location: Point<f64, Logical>,
    ) -> Option<(WlSurface, WlSurface, Point<f64, Logical>)> {
        let on_the_plane = self.surfaces.on_the_plane(location);
        let roots: Vec<_> = self.mapped_surfaces().cloned().collect();
        crate::scene::trees(&roots, &self.popup_surfaces(), self.the_camera())
            .into_iter()
            .find_map(|(root, origin)| {
                let origin = self.surfaces.on_the_plane(origin);
                under_from_surface_tree(
                    &root,
                    on_the_plane - origin,
                    (0, 0),
                    WindowSurfaceType::ALL,
                )
                .map(|(surface, offset)| (root.clone(), surface, origin + offset.to_f64()))
            })
    }
}

impl Surfaces {
    /// A screen point in the units a frame on the plane is measured in.
    ///
    /// **The inverse of the zoom `crate::scene::trees` applied, and nothing
    /// else.** The pan is already in the origins this is compared against, so
    /// adding the camera's own position here would apply it twice.
    ///
    /// This is the seam `docs/autonomy/the-smallest-canvas-worth-showing.md`
    /// task 2 is about. A viewport surface never calls it — the dock and the
    /// status area are laid out from the output's size, a zoom does not resize
    /// them, and a control that converted a pointer would be compensating for a
    /// transform it is not under.
    /// **The zoom of the display this point is on**, since task 7. One zoom
    /// for the session would convert a pointer on the second display by the
    /// first display's camera, which is a pointer landing somewhere nobody
    /// pointed at.
    pub(crate) fn on_the_plane(&self, screen: Point<f64, Logical>) -> Point<f64, Logical> {
        let here = Point::<i32, smithay::utils::Physical>::from((screen.x as i32, screen.y as i32));
        screen.downscale(crate::scene::drawn_at(self.camera_at(here)))
    }
}

/// Wayland fixed-point values have a signed 24-bit integer part.
pub(crate) fn bounded(value: f64) -> bool {
    value.is_finite() && (-8_388_608.0..8_388_608.0).contains(&value)
}

impl Surfaces {
    /// Last validated pointer event, used to re-hit after an explicit scene edit.
    pub(crate) fn pointer_position(&self) -> Option<(Point<f64, Logical>, u32)> {
        self.pointer
            .as_ref()
            .and_then(|p| p.handle.current_focus().map(|_| (p.location, p.time)))
    }

    /// A release cannot authorize a menu after its pointer recipient changes.
    fn prune_pointer_release(&mut self) {
        if let Some(pointer) = self.pointer.as_mut()
            && pointer.popup_release.as_ref().is_some_and(|(_, surface)| {
                pointer.handle.current_focus().as_ref() != Some(surface)
            })
        {
            pointer.popup_release = None;
        }
    }

    /// Clear stale focus even if its root survives a child unmap/destruction.
    pub(crate) fn prune_pointer_focus(&mut self) {
        let focus = self.pointer.as_ref().and_then(|p| p.handle.current_focus());
        if focus.is_some_and(|surface| !self.pointer_surface_mapped(surface)) {
            let _ = self.clear_pointer();
        }
    }

    /// Require buffered ancestors ending in a live mapped root.
    fn pointer_surface_mapped(&self, mut surface: WlSurface) -> bool {
        loop {
            if !surface.is_alive()
                || !with_renderer_surface_state(&surface, |s| s.buffer().is_some()).unwrap_or(false)
            {
                return false;
            }
            match get_parent(&surface) {
                Some(parent) => surface = parent,
                None => {
                    return self.mapped().any(|root| *root == surface)
                        || self.popups.mapped().any(|popup| popup.surface == surface);
                }
            }
        }
    }

    /// Clear the pending grab target before synthesizing button releases.
    pub(crate) fn clear_pointer(&mut self) -> Result<(), InputError> {
        self.window_move = None;
        self.cancel_window_resize();
        // Plane units, like every other motion this crate dispatches. The focus is
        // `None` in both sends below, so no client reads this coordinate — but a
        // location in the other space here would be the one that survived a later
        // change to these two calls. Read before the mutable borrow, because the
        // conversion asks this same `Surfaces` where the camera is.
        let location = self
            .pointer
            .as_ref()
            .map(|pointer| self.on_the_plane(pointer.location))
            .ok_or(InputError::PointerUnavailable)?;
        let pointer = self
            .pointer
            .as_mut()
            .ok_or(InputError::PointerUnavailable)?;
        let handle = pointer.handle.clone();
        let time = pointer.time;
        let buttons = std::mem::take(&mut pointer.buttons);
        pointer.popup_release = None;
        pointer.canvas_held = None;
        // Remove the pending recipient before releasing the implicit grab.
        handle.motion(
            self,
            None,
            &MotionEvent {
                location,
                time,
                serial: SERIAL_COUNTER.next_serial(),
            },
        );
        for button in buttons {
            handle.button(
                self,
                &ButtonEvent {
                    button,
                    state: ButtonState::Released,
                    time,
                    serial: SERIAL_COUNTER.next_serial(),
                },
            );
        }
        handle.unset_grab(self, SERIAL_COUNTER.next_serial(), time);
        handle.motion(
            self,
            None,
            &MotionEvent {
                location,
                time,
                serial: SERIAL_COUNTER.next_serial(),
            },
        );
        handle.frame(self);
        Ok(())
    }
}

#[cfg(test)]
mod the_wheel_a_terminal_takes {
    use smithay::backend::input::{Axis, AxisSource};
    use smithay::input::pointer::AxisFrame;

    use super::the_lines_a_scroll_asks_for;

    /// A scroll frame carrying this much vertical movement.
    fn a_scroll_of(down: f64) -> AxisFrame {
        AxisFrame::new(0)
            .source(AxisSource::Wheel)
            .value(Axis::Vertical, down)
    }

    /// **One notch is three lines**, which is what every terminal moves and
    /// what a hand is used to.
    #[test]
    fn one_notch_asks_for_three_lines() {
        // The axis is positive downwards and scrolling down goes *forward*
        // towards the newest, which is negative here.
        assert_eq!(the_lines_a_scroll_asks_for(&a_scroll_of(15.0)), -3);
        assert_eq!(the_lines_a_scroll_asks_for(&a_scroll_of(-15.0)), 3);
    }

    /// **A wheel pushed away from the person goes back into what is
    /// remembered**, which is the direction every terminal and every document
    /// uses.
    ///
    /// Asserted as a sign rather than a number, because the number is the test
    /// above and the direction is the thing somebody would get backwards.
    #[test]
    fn pushing_the_wheel_away_goes_back_into_what_is_remembered() {
        assert!(
            the_lines_a_scroll_asks_for(&a_scroll_of(-30.0)) > 0,
            "scrolling up moved towards the newest, which is backwards"
        );
        assert!(the_lines_a_scroll_asks_for(&a_scroll_of(30.0)) < 0);
    }

    /// **A fraction of a notch asks for nothing**, so it is left unspent
    /// rather than rounded into a movement the person has not made.
    #[test]
    fn less_than_a_notch_asks_for_nothing() {
        for small in [0.0, 1.0, -1.0, 4.9, -4.9] {
            assert_eq!(
                the_lines_a_scroll_asks_for(&a_scroll_of(small)),
                0,
                "a scroll of {small} asked for a line"
            );
        }
    }

    /// **Nothing that is not a number asks for anything.**
    ///
    /// `bounded` refuses these before this is reached, so this holds the
    /// second line of defence rather than the first — and a `trunc` on a
    /// non-finite number is what it exists to stop.
    #[test]
    fn a_scroll_that_is_not_a_number_asks_for_nothing() {
        for odd in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(the_lines_a_scroll_asks_for(&a_scroll_of(odd)), 0);
        }
    }
}
