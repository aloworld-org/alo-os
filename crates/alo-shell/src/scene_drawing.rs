//! Shared full-output scene painting for nested submission and scanout
//! preparation — **the one painter, on whichever renderer a machine has**.
//!
//! It said *GLES* until 2026-10-11 and the signature meant it. A machine
//! without a card goes down `crate::software_scanout`, which could not call
//! this and so grew a painter of its own — and two painters is how the window
//! edge layer came to be drawn on one road and not the other, correctly
//! tested, for a day. The work is the same work; only the renderer differs,
//! so only the renderer is a parameter.

use crate::a_picture_the_renderer_refuses::{WhereItWasGoing, noted};
use crate::{RenderError, drawing};
use smithay::{
    backend::allocator::Fourcc,
    backend::renderer::{
        Color32F, Frame, ImportAll, ImportMem, Renderer, Texture, utils::draw_render_elements,
    },
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Physical, Rectangle, Transform},
};

/// What is on the plane, and where it is being looked at from.
///
/// One value rather than three arguments because they are one thing: the frames a
/// person's applications are in, and the camera that says where those land on a
/// screen. Separating them invites a caller to pass windows with somebody else's
/// camera, which is a frame drawn where its clicks are not.
///
/// The viewport's own surfaces are **not** here. They arrive as
/// `crate::scene_native::NativeLayers` and are painted above this, from the
/// output's size, which is the whole of task 1's separation.
#[derive(Clone, Copy)]
pub(crate) struct OnThePlane<'a> {
    /// The frames, front to back.
    pub(crate) roots: &'a [WlSurface],
    /// The popups their applications opened.
    pub(crate) popups: &'a [crate::Popup],
    /// Where the plane is being looked at from.
    pub(crate) camera: alo_canvas::Camera,
}

/// Paint without dispatching requests or completing callbacks; callers own submission.
pub(crate) fn paint<R>(
    renderer: &mut R,
    framebuffer: &mut R::Framebuffer<'_>,
    plane: OnThePlane<'_>,
    cursor: &crate::Cursor,
    transform: Transform,
    native: crate::scene_native::NativeLayers<'_>,
) -> Result<drawing::Drawing<R>, RenderError>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + 'static,
{
    let (roots, popups, camera) = (plane.roots, plane.popups, plane.camera);
    let extent = framebuffer.size();
    let size: smithay::utils::Size<i32, smithay::utils::Physical> = (extent.w, extent.h).into();
    if size.w <= 0 || size.h <= 0 {
        return Err(RenderError::EmptySize);
    }
    let damage = Rectangle::from_size(size);
    if let Some(controls) = native.scene {
        controls.validate(size)?;
    }
    // A lock frame bypasses every client import and private native layer.
    if let Some(crate::scene_native::NativeScene::Lock(picture)) = native.scene {
        return crate::lock_texture::paint(renderer, framebuffer, picture, transform);
    }
    if let Some(desktop) = native.desktop {
        desktop.validate(size)?;
    }
    if let Some(record) = native.record {
        record.validate(size)?;
    }
    if let Some(settings) = native.settings {
        settings.validate(size)?;
    }
    if let Some(approval) = native.approval {
        approval.validate(size)?;
    }
    if let Some(status) = native.status {
        status.validate(size)?;
    }
    if let Some(in_use) = native.in_use {
        in_use.validate(size)?;
    }
    if let Some(notifications) = native.notifications {
        notifications.validate(size)?;
    }
    if let Some(capturing) = native.capturing {
        capturing.validate(size)?;
    }
    // **Not against the output**: alo's terminal is a window on the canvas and
    // may sit partly off this display or off it altogether, which the renderer
    // clips (ADR 0145). What is refused is a picture whose pixels do not match
    // the size it says.
    if let Some(terminal) = native.terminal {
        terminal.validate()?;
    }
    // **alo's own pointer**, the arrow or the double arrow over a frame's resize
    // band, drawn at this display's scale (`crate::the_pointer_drawn`). Asked
    // before anything is imported, so a position that is not a number refuses
    // the frame before a client's buffer is touched, as the mask before it did.
    let pointer = crate::the_pointer_drawn::the_pointer(
        cursor,
        native.pointer_at,
        native.pointer_look,
        damage,
    )?;
    let mut drawing = drawing::Drawing {
        elements: Vec::new(),
        surfaces: Vec::new(),
    };
    // Positions are already on the screen — `scene::trees` applied the whole
    // camera — so what is left for the drawing is the *size* of each frame's own
    // units, which is what this scale is and all it is. The clients' trees are
    // drawn at it; the arrow and every native layer below are drawn at `1.0`,
    // because the viewport does not resize when a person zooms.
    let zoom = crate::scene::drawn_at(camera);
    // **Which window each run of elements is**, so each window is painted
    // with its own edge: `crate::each_window_with_its_edge`.
    let mut runs = Vec::new();
    // **A window whose buffer the renderer will not take is that window's
    // problem**: it is left out and noted, and every other window is drawn
    // (`crate::a_picture_the_renderer_refuses`). Until 2026-11-12 the `?` here
    // and on every client draw below ended the display over one window.
    for (surface, location) in crate::scene::trees(roots, popups, camera) {
        match drawing::import_at(
            renderer,
            std::slice::from_ref(&surface),
            damage,
            location.to_physical(1.0),
            zoom,
        ) {
            Ok(mut tree) => {
                drawing.elements.append(&mut tree.elements);
                drawing.surfaces.append(&mut tree.surfaces);
            }
            Err(why) => noted(native.refused, &surface, WhereItWasGoing::OnTheCanvas, why)?,
        }
        crate::each_window_with_its_edge::a_surface_was_imported(
            &mut runs,
            roots,
            &surface,
            drawing.elements.len(),
        );
    }
    let cursor_drawing = if let crate::Cursor::Surface { surface, location } = cursor {
        match drawing::import_at(
            renderer,
            std::slice::from_ref(surface),
            damage,
            location.to_physical(1.0),
            // The pointer is the person's and not the plane's: it does not grow
            // when they zoom in, any more than their hand does.
            1.0,
        ) {
            Ok(imported) => Some((surface, imported)),
            Err(why) => {
                noted(native.refused, surface, WhereItWasGoing::AsThePointer, why)?;
                None
            }
        }
    } else {
        None
    };
    // **Uploaded before the frame opens, because the frame borrows the
    // renderer.** The same order every client surface already goes through —
    // `drawing::import_at` above — and the reason the Dock's rounded surface
    // could not simply be drawn where its flat band was.
    //
    // The textures are held in this `Vec` for as long as the frame is, which is
    // what keeps them alive to be drawn from.
    // **`R::TextureId`, so both roads get it.** This named `GlesTexture` until
    // 2026-10-11, when this painter became the only one — the card's road and
    // the processor's both end here now, and a texture type naming one of the
    // two renderers would compile for that one and refuse the other. `R` is
    // already bound by `ImportMem` for the clients' sake, which is the same
    // trait this needs.
    //
    // It also removes a copy: the pixman road carried thirty-two lines doing
    // exactly this, and a capability written twice is the fault that left the
    // window edge drawn on one road and not the other.
    // **The scene's own raster, uploaded before the frame opens.** A frame
    // borrows the renderer, so nothing can upload inside one — the wall
    // `desktop.washed()` below already answers, and the sign-in screen's
    // rounded ground meets it too.
    let scene_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> = match native
        .scene
        .and_then(crate::scene_native::NativeScene::washed)
    {
        None => None,
        Some(raster) => Some(
            renderer
                .import_memory(
                    &raster.pixels,
                    Fourcc::Abgr8888,
                    (raster.area.size.w, raster.area.size.h).into(),
                    false,
                )
                .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                .map_err(submission)?,
        ),
    };
    let washed: Vec<(R::TextureId, Rectangle<i32, Physical>)> = match native.desktop {
        None => Vec::new(),
        Some(desktop) => desktop
            .washed()
            .map(|raster| {
                renderer
                    .import_memory(
                        &raster.pixels,
                        Fourcc::Abgr8888,
                        (raster.area.size.w, raster.area.size.h).into(),
                        false,
                    )
                    .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                    .map_err(submission)
            })
            .collect::<Result<_, _>>()?,
    };
    // **Every edge's rasters, uploaded with the rest**: the line and shadow
    // round each window, its rounded strip, and its icon.
    let edge_textures = crate::each_window_with_its_edge::uploaded(renderer, native.edges)?;
    let task_edge_textures =
        crate::each_window_with_its_edge::uploaded(renderer, native.task_edges)?;
    let terminal_edge_textures =
        crate::each_window_with_its_edge::uploaded(renderer, native.terminal_edge)?;
    let settings_edge_textures =
        crate::each_window_with_its_edge::uploaded(renderer, native.settings_edge)?;
    let records_edge_textures =
        crate::each_window_with_its_edge::uploaded(renderer, native.records_edge)?;
    // **The terminal, uploaded with the rest** for the same reason: it is one
    // raster — body, cells and strip — since it became a window on the canvas,
    // and the frame below borrows the renderer.
    let terminal_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> = match native
        .terminal
        .map(crate::the_terminal_on_the_plane::TheTerminalOnTheScreen::washed)
    {
        None => None,
        Some(raster) => Some(
            renderer
                .import_memory(
                    &raster.pixels,
                    Fourcc::Abgr8888,
                    (raster.area.size.w, raster.area.size.h).into(),
                    false,
                )
                .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                .map_err(submission)?,
        ),
    };
    // **The record window, uploaded with the rest** since the redesign the
    // owner approved on 2026-11-01 made it one raster, as Settings is.
    let record_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> = match native
        .record
        .and_then(crate::record_raster::RecordPicture::washed)
    {
        None => None,
        Some(raster) => Some(
            renderer
                .import_memory(
                    &raster.pixels,
                    Fourcc::Abgr8888,
                    (raster.area.size.w, raster.area.size.h).into(),
                    false,
                )
                .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                .map_err(submission)?,
        ),
    };
    // **The *Open with* sheet, uploaded with the rest**: one raster, rounded
    // with a shadow, as Settings is.
    let open_with_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> =
        match native.open_with.map(|sheet| &sheet.washed) {
            None => None,
            Some(raster) => Some(
                renderer
                    .import_memory(
                        &raster.pixels,
                        Fourcc::Abgr8888,
                        (raster.area.size.w, raster.area.size.h).into(),
                        false,
                    )
                    .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                    .map_err(submission)?,
            ),
        };
    // **The GitHub sign-in sheet, uploaded the same way**: one raster.
    let github_sheet_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> =
        match native.github_sheet {
            None => None,
            Some(raster) => Some(
                renderer
                    .import_memory(
                        &raster.pixels,
                        Fourcc::Abgr8888,
                        (raster.area.size.w, raster.area.size.h).into(),
                        false,
                    )
                    .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                    .map_err(submission)?,
            ),
        };
    // **The sheet alo asks for an application on, uploaded the same way.**
    let application_sheet_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> =
        match native.application_sheet {
            None => None,
            Some(raster) => Some(
                renderer
                    .import_memory(
                        &raster.pixels,
                        Fourcc::Abgr8888,
                        (raster.area.size.w, raster.area.size.h).into(),
                        false,
                    )
                    .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                    .map_err(submission)?,
            ),
        };
    // **The file chooser, uploaded the same way.**
    let file_chooser_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> =
        match native.file_chooser {
            None => None,
            Some(raster) => Some(
                renderer
                    .import_memory(
                        &raster.pixels,
                        Fourcc::Abgr8888,
                        (raster.area.size.w, raster.area.size.h).into(),
                        false,
                    )
                    .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                    .map_err(submission)?,
            ),
        };
    // **Settings, uploaded with the rest** since the redesign of 2026-10-31
    // made it one raster: a rounded window with a shadow, and rings and
    // switches that are partial coverage.
    let settings_washed: Option<(R::TextureId, Rectangle<i32, Physical>)> = match native
        .settings
        .and_then(crate::settings_raster::SettingsPicture::washed)
    {
        None => None,
        Some(raster) => Some(
            renderer
                .import_memory(
                    &raster.pixels,
                    Fourcc::Abgr8888,
                    (raster.area.size.w, raster.area.size.h).into(),
                    false,
                )
                .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                .map_err(submission)?,
        ),
    };
    // **The egress indicator is not drawn before sign-in** — the owner's
    // decision of 2026-10-31. Law 1 is about the egress an agent causes, and no
    // agent runs on the sign-in or first-start screens, so nothing an agent
    // causes can leave; those screens keep the top-left corner for *Back to lock*
    // and the *alo OS* brand. Refused here, in the one painter, so no road can
    // hand it one by mistake.
    let before_sign_in = matches!(
        native.scene,
        Some(crate::scene_native::NativeScene::SignIn(_))
    );
    let status = native.status.filter(|_| !before_sign_in);
    // **The egress indicator's circle or pills, uploaded with the rest**: since
    // 2026-10-31 they have round ends and a shadow, which are a raster.
    let status_washed: Vec<(R::TextureId, Rectangle<i32, Physical>)> = match status {
        None => Vec::new(),
        Some(status) => status
            .washed()
            .map(|raster| {
                renderer
                    .import_memory(
                        &raster.pixels,
                        Fourcc::Abgr8888,
                        (raster.area.size.w, raster.area.size.h).into(),
                        false,
                    )
                    .map(|texture| (texture, crate::painted::on_the_frame(raster.area)))
                    .map_err(submission)
            })
            .collect::<Result<_, _>>()?,
    };
    // **The pointer, uploaded with the rest** for the same reason: a frame
    // borrows the renderer. Premultiplied, which is how both renderers blend.
    let pointer_texture: Option<(R::TextureId, Rectangle<i32, Physical>)> = match &pointer {
        None => None,
        Some(pointer) => Some(
            renderer
                .import_memory(
                    &pointer.picture.pixels,
                    Fourcc::Abgr8888,
                    (pointer.area.size.w, pointer.area.size.h).into(),
                    false,
                )
                .map(|texture| (texture, pointer.area))
                .map_err(submission)?,
        ),
    };
    // **Each window put aside, imported for its miniature** before the frame
    // opens, as every client is (`crate::a_window_in_miniature`). Kept apart
    // from `drawing.surfaces` on purpose: those are the surfaces told they
    // were shown and sent a frame, and a window drawn forty-four pixels wide
    // in the panel is not shown — how often it is asked to draw is
    // `crate::put_aside_windows_draw_again`'s.
    let mut miniatures = Vec::with_capacity(native.miniatures.len());
    for miniature in native.miniatures {
        let Some(bounds) = miniature
            .clip
            .iter()
            .copied()
            .reduce(|one, other| one.merge(other))
        else {
            continue;
        };
        match drawing::import_at(
            renderer,
            std::slice::from_ref(&miniature.surface),
            bounds,
            miniature.origin,
            miniature.scale,
        ) {
            Ok(imported) => miniatures.push((
                &miniature.surface,
                imported.elements,
                miniature.scale,
                &miniature.clip,
            )),
            Err(why) => noted(
                native.refused,
                &miniature.surface,
                WhereItWasGoing::InTheMiniature,
                why,
            )?,
        }
    }
    let mut frame = renderer
        .render(framebuffer, size, transform)
        .map_err(submission)?;
    // **The plane's own surface, which ADR 0075 says *is* the desktop.**
    //
    // This cleared to opaque black until 2026-10-08, under a comment calling it
    // *neutral clear, not the shell's pending token-based visual design*. The
    // design was not pending — `alo_appearance::Background` ships
    // `Token::Cream`, `Wearing` warms it with that screen's night light and
    // `ScreenBackground` draws it fitted to that screen's room. **All of it was
    // built and reached by nothing**, so every picture a person has seen of this
    // desktop was black, and the owner said in as many words that it is not the
    // design.
    //
    // **Black stays where there is no desktop.** The sign-in screen, the
    // recovery screen and the approval surface each clear behind their own
    // artwork and `booting.rs` settles that the greeter is drawn light at the
    // ordinary scale; a surface colour belongs to a person's session and nobody
    // has opened one at a greeter. So the colour arrives with the desktop or
    // not at all.
    let behind_everything = native.desktop.map_or_else(
        || Color32F::new(0.0, 0.0, 0.0, 1.0),
        |desktop| {
            let surface = desktop.surface;
            Color32F::new(
                f32::from(surface.red()) / 255.0,
                f32::from(surface.green()) / 255.0,
                f32::from(surface.blue()) / 255.0,
                1.0,
            )
        },
    );
    frame
        .clear(behind_everything, &[damage])
        .map_err(submission)?;
    if let Some(desktop) = native.desktop {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "dot contrast is bounded to 0 through 48"
        )]
        let opacity = ((1.75 - crate::scene::drawn_at(camera)).clamp(0., 1.) * 48.).round() as u8;
        if opacity > 0 {
            let surface = desktop.surface;
            let sign = if surface.green() > 127 { -1. } else { 1. };
            let channel = |v: u8| (f32::from(v) + sign * f32::from(opacity)).clamp(0., 255.) / 255.;
            let color = Color32F::new(
                channel(surface.red()),
                channel(surface.green()),
                channel(surface.blue()),
                1.,
            );
            frame
                .draw_solid(damage, &crate::canvas_views::dots(damage, camera), color)
                .map_err(submission)?;
        }
    }
    // **The three kinds of window, bottom to top, in the order the person put
    // them in** — the owner's decision of 2026-10-31: *the window you go to
    // comes in front* (`crate::which_window_is_in_front`). Until then they
    // were always applications, then the terminal, then the task windows, so a
    // person who went from a task window to the terminal typed into a window
    // the task window still covered. A press and the keyboard read the same
    // order, so what is drawn on top is what a press reaches and what the keys
    // go to.
    //
    // **The task windows are painted here in front or behind**, under the Dock
    // either way, through the camera: they are windows on the canvas since ADR
    // 0145. While in front they were painted with the desktop, above the Dock,
    // until then.
    for kind in native.in_front.bottom_to_top() {
        match kind {
            crate::which_window_is_in_front::AKindOfWindow::Applications => {
                // **Each window from the back, with its own edge**: what goes
                // under it, the window, then what goes over it — so the window
                // in front covers the edge behind it
                // (`crate::each_window_with_its_edge`).
                for run in runs.iter().rev() {
                    let its = crate::each_window_with_its_edge::the_edges_of(
                        Some(&run.window),
                        native.edges,
                        &edge_textures,
                    );
                    for (_, textures) in its {
                        crate::each_window_with_its_edge::wash_all(&mut frame, &textures.behind)?;
                    }
                    if let Some(elements) = drawing.elements.get(run.elements.clone())
                        && let Err(why) =
                            draw_render_elements(&mut frame, zoom, elements, &[damage])
                    {
                        noted(
                            native.refused,
                            &run.window,
                            WhereItWasGoing::OnTheCanvas,
                            submission(why),
                        )?;
                    }
                    let its = crate::each_window_with_its_edge::the_edges_of(
                        Some(&run.window),
                        native.edges,
                        &edge_textures,
                    );
                    for (edge, textures) in its {
                        crate::each_window_with_its_edge::wash_all(&mut frame, &textures.over)?;
                        edge.paint(&mut frame)?;
                    }
                }
                // **Anything imported after the last window**, which the
                // walk above cannot name: drawn as every element was before.
                let named = runs.last().map_or(0, |run| run.elements.end);
                // Each surface's elements are beside it in `drawing.surfaces`,
                // so a refusal here is noted against the first of them.
                if let Some(rest) = drawing.elements.get(named..)
                    && let Err(why) = draw_render_elements(&mut frame, zoom, rest, &[damage])
                {
                    match drawing.surfaces.get(named) {
                        Some(surface) => {
                            noted(
                                native.refused,
                                surface,
                                WhereItWasGoing::OnTheCanvas,
                                submission(why),
                            )?;
                        }
                        None if native.refused.is_none() => return Err(submission(why)),
                        None => eprintln!(
                            "alo-shell: the renderer refused to draw a picture ({why}), and the \
                             rest of the desktop is drawn"
                        ),
                    }
                }
                if let Some(controls) = native.scene {
                    controls.paint(&mut frame, scene_washed.as_ref())?;
                }
                // **Every open window's edge, above the window it frames.**
                //
                // After `draw_render_elements`, because an edge drawn under its
                // own client is an edge nobody sees; before the desktop, for
                // the reason the next block gives.
                //
                // **This path did not paint them at all until 2026-10-11.** The
                // edges became a layer in #613 and only the software painter
                // was taught to draw that layer; this file named `edges` zero
                // times. Since this is the function the card's road ends in —
                // `direct_target` through `offscreen::render_native_scanout` —
                // a machine with a graphics card drew no window edge whatever,
                // while the pixman path drew them correctly and every test
                // passed.
                //
                // **Only an edge whose window was not among the runs** is drawn
                // here now; every other was drawn with its window above.
                for (edge, textures) in crate::each_window_with_its_edge::the_edges_of_no_run(
                    &runs,
                    native.edges,
                    &edge_textures,
                ) {
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.behind)?;
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.over)?;
                    edge.paint(&mut frame)?;
                }
            }
            // **alo's own terminal: a window among windows**, so it is painted
            // where a client's window is — under the Dock and every surface of
            // alo's own. The record, Settings, the question, the egress
            // indicator, what is in use, a notification and the capture tools
            // each sit above whatever a client maps, and a terminal has no
            // claim to that.
            //
            // **It was painted after Settings until 2026-10-28**, and nobody
            // could tell: the real display never handed this function a
            // terminal until #974. The first walk that did showed Settings, and
            // then the card a person approves a change on, covered by a
            // terminal opened earlier.
            crate::which_window_is_in_front::AKindOfWindow::TheTerminal => {
                if let Some(terminal) = native.terminal {
                    terminal.paint(&mut frame, terminal_washed.as_ref())?;
                }
                // **Its edge with it**, above its body, so a window in front
                // of the terminal covers its edge too.
                for (edge, textures) in native.terminal_edge.iter().zip(&terminal_edge_textures) {
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.behind)?;
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.over)?;
                    edge.paint(&mut frame)?;
                }
            }
            // **Settings, a window among windows** since ADR 0145's third
            // stage: under the Dock, in the order the person put the windows
            // in, with its edge over it.
            crate::which_window_is_in_front::AKindOfWindow::Settings => {
                if let Some(settings_on_the_canvas) = native
                    .settings
                    .filter(|settings| !settings.is_empty() && settings.is_on_the_canvas())
                {
                    settings_on_the_canvas.paint(&mut frame, settings_washed.as_ref())?;
                }
                for (edge, textures) in native.settings_edge.iter().zip(&settings_edge_textures) {
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.behind)?;
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.over)?;
                    edge.paint(&mut frame)?;
                }
            }
            // **The record window, a window among windows** since ADR 0145's
            // fourth stage, with its edge over it.
            crate::which_window_is_in_front::AKindOfWindow::TheRecord => {
                if let Some(the_record_on_the_canvas) = native
                    .record
                    .filter(|record| !record.is_empty() && record.is_on_the_canvas())
                {
                    the_record_on_the_canvas.paint(&mut frame, record_washed.as_ref())?;
                }
                for (edge, textures) in native.records_edge.iter().zip(&records_edge_textures) {
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.behind)?;
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.over)?;
                    edge.paint(&mut frame)?;
                }
            }
            crate::which_window_is_in_front::AKindOfWindow::TaskWindows => {
                if let Some(desktop) = native.desktop {
                    desktop.paint_the_tasks(&mut frame, &washed, camera)?;
                }
                for (task_edge, textures) in native.task_edges.iter().zip(&task_edge_textures) {
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.behind)?;
                    crate::each_window_with_its_edge::wash_all(&mut frame, &textures.over)?;
                    task_edge.paint(&mut frame)?;
                }
            }
        }
    }
    // **A window panel above every window**, whichever window it belongs to:
    // the panel is in front of everything while it is open, and presses never
    // pass through it (`crate::a_press_in_the_menu`), so what is drawn on top
    // must be what a press reaches. Below the Dock, as every window is.
    for (edge, textures) in native.edges.iter().zip(&edge_textures) {
        crate::each_window_with_its_edge::wash_all(&mut frame, &textures.on_top)?;
        edge.paint_on_top(&mut frame)?;
    }
    // **And the panel of alo's terminal or a task window**, which hangs from
    // its band as an application's does (`crate::alos_windows_panel`).
    for (edge, textures) in native
        .terminal_edge
        .iter()
        .zip(&terminal_edge_textures)
        .chain(native.task_edges.iter().zip(&task_edge_textures))
    {
        crate::each_window_with_its_edge::wash_all(&mut frame, &textures.on_top)?;
        edge.paint_on_top(&mut frame)?;
    }
    // Above every client and control: the dock is furniture no window covers,
    // a task window included; below the record, the question and the
    // indicator.
    if let Some(desktop) = native.desktop {
        desktop.paint(&mut frame, &washed)?;
    }
    // **The windows put aside, small, on their cards in the panel** — over the
    // card the desktop just painted and clipped round its badge, so the badge
    // stays on top (`crate::a_window_in_miniature`).
    //
    // **A miniature the renderer refuses is noted, not raised**: the server
    // shows that window's square by its application's mark from the next
    // frame on (`crate::a_picture_the_renderer_refuses`). This `?` is what
    // ended the desktop when Firefox was put aside on 2026-11-12.
    for (surface, elements, scale, clip) in &miniatures {
        if let Err(why) = draw_render_elements(&mut frame, *scale, elements, clip) {
            noted(
                native.refused,
                surface,
                WhereItWasGoing::InTheMiniature,
                submission(why),
            )?;
        }
    }
    // **And each square whose miniature was refused**, its application's mark
    // on a blank card, over the card the desktop painted for its picture.
    crate::painted::paint(&mut frame, &[], native.miniatures_by_their_mark)?;
    // **And the name of the one pointed at**, beside its square, over them.
    crate::painted::paint(&mut frame, &[], native.name_in_the_panel)?;
    // **A window travelling to the put-aside panel**, as an outline above the
    // desktop it is heading into (`crate::a_window_travels_aside`).
    crate::painted::paint(&mut frame, native.travelling_aside, &[])?;
    // **The record fixed to the display**, which only the nested lane still
    // draws: above every client and control; below the question and the
    // indicator. The record on the canvas was drawn among the windows above.
    if let Some(fixed_record) = native
        .record
        .filter(|record| !record.is_empty() && !record.is_on_the_canvas())
    {
        fixed_record.paint(&mut frame, record_washed.as_ref())?;
    }
    // **Settings fixed to the display**, which only the nested lane still
    // draws: above every client, the desktop and the record; below the
    // question and the indicator. Settings on the canvas was drawn among the
    // windows above.
    if let Some(fixed_settings) = native
        .settings
        .filter(|settings| !settings.is_empty() && !settings.is_on_the_canvas())
    {
        fixed_settings.paint(&mut frame, settings_washed.as_ref())?;
    }
    // Above every client and control, so no window covers the sentence a
    // person is asked to approve; below the indicator, so the question never
    // covers what is leaving.
    if let Some(approval) = native.approval.filter(|approval| !approval.is_empty()) {
        approval.paint(&mut frame)?;
    }
    // **The GitHub sign-in sheet**, in the question's place, below the *Open
    // with* sheet: a portal waiting on the person comes first.
    if let Some((texture, area)) = &github_sheet_washed {
        crate::painted::wash(&mut frame, texture, *area)?;
    }
    // **The sheet alo asks for an application on**, in the question's place,
    // above the GitHub sheet and below *Open with*.
    if let Some((texture, area)) = &application_sheet_washed {
        crate::painted::wash(&mut frame, texture, *area)?;
    }
    // **The *Open with* sheet**, in the question's place and for its reason.
    if let Some((texture, area)) = &open_with_washed {
        crate::painted::wash(&mut frame, texture, *area)?;
    }
    // **The file chooser**, in the question's place and for its reason.
    if let Some((texture, area)) = &file_chooser_washed {
        crate::painted::wash(&mut frame, texture, *area)?;
    }
    // Above every client and control, below the cursor: nothing a client maps
    // covers a line of what is leaving this machine.
    if let Some(status) = status.filter(|status| !status.is_empty()) {
        status.paint(&mut frame, &status_washed)?;
    }
    // Beside it, and as high: nothing covers the line that says the camera is
    // on either.
    if let Some(in_use) = native.in_use.filter(|in_use| !in_use.is_empty()) {
        in_use.paint(&mut frame)?;
    }
    // At the other end of the dock, and as high: a window a client maps does
    // not cover a message that arrived either.
    if let Some(cards) = native.notifications.filter(|cards| !cards.is_empty()) {
        cards.paint(&mut frame)?;
    }
    // Above every one of them: a notification arriving while somebody is
    // choosing what to capture must not land on top of the thing they are
    // drawing a box around.
    if let Some(capturing) = native.capturing.filter(|tools| !tools.is_empty()) {
        capturing.paint(&mut frame)?;
    }
    if let Some((surface, cursor_drawing)) = &cursor_drawing
        && let Err(why) = draw_render_elements(&mut frame, 1.0, &cursor_drawing.elements, &[damage])
    {
        noted(
            native.refused,
            surface,
            WhereItWasGoing::AsThePointer,
            submission(why),
        )?;
    }
    // Drawn last so alo's pointer stays above every client tree and every layer
    // of the shell's own. It owns no Wayland identity or callbacks.
    if let Some((texture, area)) = &pointer_texture {
        crate::painted::wash(&mut frame, texture, *area)?;
    }
    let _sync = frame.finish().map_err(submission)?;
    if let Some((_, mut cursor_drawing)) = cursor_drawing {
        cursor_drawing.surfaces.append(&mut drawing.surfaces);
        drawing.surfaces = cursor_drawing.surfaces;
    }
    Ok(drawing)
}

/// Retain upstream diagnostics from each drawing stage.
fn submission(error: impl std::fmt::Display) -> RenderError {
    RenderError::Submission(error.to_string())
}

#[cfg(test)]
#[path = "scene_drawing_tests.rs"]
mod tests;
