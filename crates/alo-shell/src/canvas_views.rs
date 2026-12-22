//! Screen-space shortcuts to overview, workspace and focus.
use crate::window_menu_paint::{a_rounded_fill, in_a_weight, metrics};
use alo_canvas::{Camera, Zoom};
use smithay::utils::{Physical, Point, Rectangle};
use std::time::Instant;
/// A screen-space rectangle, independent of the canvas camera.
pub(crate) type Area = Rectangle<i32, Physical>;

/// Geometry retained from the frame that the person sees.
pub(crate) struct Control {
    /// The three adjacent buttons, in physical pixels.
    area: Area,
    /// The output centre preserved by workspace and overview.
    center: (i32, i32),
}

/// Step toward a preset without reversing at the extremes of manual zoom.
fn preset(current: u32, part: i32) -> u32 {
    match part {
        0 if current <= 1000 => current.min(350),
        2 if current >= 1000 => current.max(1750),
        _ => 1000,
    }
}
/// Centre focus on the foreground window, preserving the viewport anchor otherwise.
fn destination(
    camera: Camera,
    level: u32,
    center: (i32, i32),
    front: Option<alo_canvas::Frame>,
) -> Option<Camera> {
    let next = camera.zoomed_to(Zoom::of(level).ok()?, center)?;
    if level == 1750
        && let Some(frame) = front
    {
        let a = frame.at();
        let b = frame.opposite()?;
        let here = next.plane_of(center)?;
        return crate::canvas_pan::by_plane_units(
            next,
            a.x.midpoint(b.x) - here.x,
            a.y.midpoint(b.y) - here.y,
        );
    }
    Some(next)
}
impl crate::Server {
    /// Exclude the control from canvas grabs.
    pub(crate) fn on_canvas_view(&self, at: Point<i32, Physical>) -> bool {
        self.canvas_views
            .get(&self.the_display_being_worked_on())
            .is_some_and(|r| r.area.contains(at))
    }
    /// Use the pending destination for repeated presses during a transition.
    pub(crate) fn press_canvas_view(&mut self, at: Point<i32, Physical>, now: Instant) -> bool {
        if self.whose_bands_panel_is_open().is_some() {
            return false;
        }
        let Some(&Control { area, center }) = self
            .canvas_views
            .get(&self.the_display_being_worked_on())
            .filter(|c| c.area.contains(at))
        else {
            return false;
        };
        let current = self.the_camera_after_the_glide();
        let level = preset(
            current.zoom().thousandths(),
            (at.x - area.loc.x) * 3 / area.size.w,
        );
        self.select_canvas_view(level, center, now);
        true
    }

    /// Use the same anchor, motion setting and retargeting for keys and the dock.
    pub(crate) fn select_canvas_view(&mut self, level: u32, center: (i32, i32), now: Instant) {
        let current = self.the_camera_after_the_glide();
        if let Some(next) = destination(
            current,
            level,
            center,
            self.the_window_in_front_as_a_frame(),
        ) {
            self.glide_camera(next, now);
        }
    }
    /// Append one fixed control to the dock layer and refresh its hit target.
    pub(crate) fn draw_canvas_views(
        &mut self,
        name: &str,
        desktop: &mut crate::desktop_raster::DesktopPicture,
        labels: &mut crate::WindowControlLabels,
        scale: u32,
    ) {
        let key = if self.the_screens().is_some() {
            name
        } else {
            ""
        };
        self.canvas_views.remove(key);
        let Some(dock) = desktop.dock.as_mut() else {
            return;
        };
        let (w, h) = desktop.size;
        let unit = i32::try_from(scale).unwrap_or(100);
        let width = 144 * unit / 100;
        let height = 44 * unit / 100;
        let gap = 20 * unit / 100;
        if w < width + 2 * gap || height < 1 {
            return;
        }
        let mut area = Area::new(
            (w - width - gap, h - height - gap).into(),
            (width, height).into(),
        );
        if area.overlaps(dock.band) {
            area.loc.y = dock.band.loc.y - height - gap;
        }
        if area.loc.y < gap || area.overlaps(desktop.panel.rail) {
            return;
        }
        // The picture is local to this output, but pointer events use desktop coordinates.
        let mut target = area;
        if let Some(place) = self
            .the_screens()
            .and_then(|screens| screens.each().find(|p| p.name().name() == key))
        {
            target.loc.x = target.loc.x.saturating_add(place.at().across());
            target.loc.y = target.loc.y.saturating_add(place.at().down());
        }
        self.canvas_views.insert(
            key.to_owned(),
            Control {
                area: target,
                center: (w / 2, h / 2),
            },
        );
        let percent = (self.surfaces.camera_of(key).zoom().thousandths() + 5) / 10;
        let round = f32::from(i16::try_from(height).unwrap_or(44)) / 2.;
        dock.panels.extend(a_rounded_fill(area, round, [210; 3]));
        let mut inner = area;
        inner.loc.x += 1;
        inner.loc.y += 1;
        inner.size.w -= 2;
        inner.size.h -= 2;
        dock.panels
            .extend(a_rounded_fill(inner, round - 1., [255; 3]));
        for (i, text) in [(0, "−"), (1, &*format!("{percent}%")), (2, "+")] {
            let shaped = in_a_weight(
                &mut labels.fonts,
                text,
                cosmic_text::Weight::MEDIUM,
                metrics(if i == 1 { 14. } else { 21. }, 24., f64::from(scale) / 100.),
                width / 2,
                [255; 3],
                [30; 3],
            )
            .cropped_to_its_ink();
            let x = area.loc.x + width * (2 * i + 1) / 6 - shaped.width / 2;
            let y = area.loc.y + (height - shaped.height) / 2;
            dock.inked.extend(shaped.placed(x, y, h));
        }
    }
}
/// Sample a world-anchored lattice, thinning by powers of two at low zoom.
#[expect(
    clippy::cast_possible_truncation,
    reason = "coordinates within the physical output fit i32"
)]
pub(crate) fn dots(area: Area, camera: Camera) -> Vec<Area> {
    let zoom = crate::scene::drawn_at(camera);
    let mut pitch = 24. * zoom;
    let w = f64::from(area.size.w);
    let h = f64::from(area.size.h);
    while pitch < 15. || (w / pitch + 1.) * (h / pitch + 1.) > 32768. {
        pitch *= 2.;
    }
    let start = |v: i32| (-f64::from(v) * zoom).rem_euclid(pitch);
    let mut y = start(camera.at().y);
    let mut points = Vec::new();
    while y < h {
        let mut x = start(camera.at().x);
        while x < w {
            points.push(Area::new((x as i32, y as i32).into(), (1, 1).into()));
            x += pitch;
        }
        y += pitch;
    }
    points
}

#[test]
fn canvas_presets_from_manual_zoom() {
    assert_eq!(preset(1000, 0), 350);
    assert_eq!(preset(350, 2), 1000);
    assert_eq!(preset(1000, 2), 1750);
    assert_eq!(preset(1750, 0), 1000);
    assert_eq!(preset(1350, 1), 1000);
}
