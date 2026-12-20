//! Shared desktop stacking and XDG buffer origins for drawing and hit testing.

use crate::Popup;
use smithay::{
    backend::renderer::utils::RendererSurfaceStateUserData,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::{TraversalAction, with_states, with_surface_tree_downward},
        shell::xdg::SurfaceCachedState,
    },
};

impl Popup {
    /// Buffer origin at scale one, with the parent buffer at (0,0).
    ///
    /// XDG placement aligns window geometries, excluding client-side shadows.
    /// Read committed geometry on every scene snapshot so geometry changes apply
    /// atomically with the buffer. Floating point prevents client i32 additions
    /// from overflowing before the renderer clips to the output.
    pub fn location(&self) -> Point<f64, Logical> {
        geometry_origin(&self.parent) + self.geometry.loc.to_f64() - geometry_origin(&self.surface)
    }
}

/// The scale a client's pixels are drawn at under this camera.
///
/// **The one place the zoom becomes a float.** `alo-canvas` holds it as integer
/// thousandths deliberately — *nearly the right pixel* in a drawing program is a
/// wrong pixel, and an `f64` gives different answers depending on the order the
/// sums were done — while GLES and Smithay's element geometry both take an `f64`.
/// So the conversion happens once, here, and the four files that need it ask
/// rather than each dividing by its own thousand.
pub(crate) fn drawn_at(camera: alo_canvas::Camera) -> f64 {
    f64::from(camera.zoom().thousandths()) / 1000.0
}

/// Front-to-back trees, descendants above parents and newest siblings first,
/// placed where the canvas's camera puts them.
///
/// **This is the one seam the plane moves at**, and that is why the camera is a
/// parameter here rather than something each caller applies. Three roads read
/// this list — the drawing, the pointer's hit test and popup placement — and the
/// pointer *subtracts* the origin it is given. So panning here moves what is
/// drawn and what can be clicked by the same amount, in the same arithmetic,
/// with nothing to keep in step. A camera applied in the drawing alone would put
/// every window's pixels somewhere its clicks are not.
///
/// The dock, the status area and every other native layer are **not** in this
/// list: they are painted above these trees by `crate::scene_drawing`, from the
/// output's own size. That is the two-layer separation
/// `docs/autonomy/the-smallest-canvas-worth-showing.md` task 1 is about, and the
/// reason nothing in the viewport layer needs to know a camera exists.
///
/// # These are screen pixels, not plane units
///
/// The pan and the zoom are **both** applied, so what comes back is where the
/// surface is on the display. That is forced rather than chosen: Smithay's
/// `Element::geometry(scale)` scales an element's *size* and uses its location
/// exactly as given, so a location in plane units would draw every frame at the
/// right size in the wrong place. Measured — a frame at plane x=683 was drawn at
/// screen x=1707 while zoomed out to 40 %, off a 1366-wide output, and one of the
/// walk's two windows simply vanished.
///
/// A caller that wants plane units divides by [`drawn_at`]; `crate::popup_placement`
/// does exactly that, because a positioner's rectangle is in the parent's own
/// units and those do not change when a person zooms.
pub(crate) fn trees(
    roots: &[WlSurface],
    popups: &[Popup],
    camera: alo_canvas::Camera,
) -> Vec<(WlSurface, Point<f64, Logical>)> {
    let zoom = drawn_at(camera);
    let on_the_screen = |origin: Point<f64, Logical>| {
        Point::from((
            (origin.x - f64::from(camera.at().x)) * zoom,
            (origin.y - f64::from(camera.at().y)) * zoom,
        ))
    };
    let mut trees = Vec::new();
    // Expand depth-first without recursive calls on client-controlled chains.
    let mut pending: Vec<_> = roots
        .iter()
        .rev()
        .map(|root| {
            (
                root.clone(),
                on_the_screen(crate::window_buffer_origin(root)),
                false,
            )
        })
        .collect();
    while let Some((surface, origin, expanded)) = pending.pop() {
        if expanded {
            trees.push((surface, origin));
            continue;
        }
        pending.push((surface.clone(), origin, true));
        for popup in popups.iter().filter(|popup| popup.parent == surface) {
            // The parent's origin is already on the screen; a popup's offset from
            // it is in the parent's units and has to be scaled to join it.
            pending.push((
                popup.surface.clone(),
                origin + popup.location().upscale(zoom),
                false,
            ));
        }
    }
    trees
}

/// Protocol geometry is clamped to the surface tree, as required by XDG shell.
pub(crate) fn geometry_origin(surface: &WlSurface) -> Point<f64, Logical> {
    geometry(surface).loc
}

/// Committed window geometry, including its effective surface-tree bounds.
pub(crate) fn geometry(surface: &WlSurface) -> Rectangle<f64, Logical> {
    let bounds = tree_bounds(surface);
    // Qt can commit the requested tiled buffer without refreshing its old
    // window geometry. Only a matching root view confirms the new extent.
    // Never infer success from a configure or from a child surface.
    if let Some(size) = tiled_buffer_size(surface) {
        return Rectangle::new(Point::default(), size.to_f64());
    }
    with_states(surface, |states| {
        states
            .cached_state
            .get::<SurfaceCachedState>()
            .current()
            .geometry
            .and_then(|geometry| geometry.to_f64().intersection(bounds))
            .unwrap_or(bounds)
    })
}

/// Correct a stale, unoffset client rectangle only for shell-framed tiles.
fn tiled_buffer_size(surface: &WlSurface) -> Option<Size<i32, Logical>> {
    use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel;
    use smithay::wayland::shell::xdg::XdgToplevelSurfaceData;
    with_states(surface, |states| {
        let geometry = states
            .cached_state
            .get::<SurfaceCachedState>()
            .current()
            .geometry?;
        let size = {
            let data = states
                .data_map
                .get::<XdgToplevelSurfaceData>()?
                .lock()
                .ok()?;
            if !data
                .current
                .states
                .contains(xdg_toplevel::State::TiledRight)
            {
                return None;
            }
            data.current.size?
        };
        let view = states
            .data_map
            .get::<RendererSurfaceStateUserData>()?
            .lock()
            .ok()?
            .view()?;
        confirmed_tile(geometry, size, Rectangle::new(view.offset, view.dst))
    })
    .filter(|_| {
        matches!(
            crate::window_edge_who_draws::decorations_of(surface),
            crate::window_edge::Decorations::TheShellDraws
        )
    })
}

/// A submitted tile must match the acknowledged size in both dimensions.
fn confirmed_tile(
    geometry: Rectangle<i32, Logical>,
    requested: Size<i32, Logical>,
    root: Rectangle<i32, Logical>,
) -> Option<Size<i32, Logical>> {
    (geometry.loc == Point::default()
        && geometry.size != requested
        && root == Rectangle::new(Point::default(), requested))
    .then_some(requested)
}

/// Accumulate before integer conversion: a client child can sit at i32::MAX.
fn tree_bounds(surface: &WlSurface) -> Rectangle<f64, Logical> {
    let mut bounds = Rectangle::default();
    with_surface_tree_downward(
        surface,
        Point::<f64, Logical>::default(),
        |_, states, origin| {
            let view = states
                .data_map
                .get::<RendererSurfaceStateUserData>()
                .and_then(|data| data.lock().ok().and_then(|data| data.view()));
            if let Some(view) = view {
                let location = *origin + view.offset.to_f64();
                bounds = bounds.merge(Rectangle::new(location, view.dst.to_f64()));
                TraversalAction::DoChildren(location)
            } else {
                TraversalAction::SkipChildren
            }
        },
        |_, _, _| {},
        |_, _, _| true,
    );
    bounds
}

#[cfg(test)]
#[path = "scene_tile_tests.rs"]
mod tile_tests;
