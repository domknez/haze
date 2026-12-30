//! Where a picture of a given shape goes in a space (the video, channel logos).

use eframe::egui::{self, Rect};

/// The largest rect of aspect `aspect` centred in `area`.
pub fn fit(area: Rect, aspect: f32) -> Rect {
    place(area, aspect, false)
}

/// Where a picture of `aspect` goes in `area`: all of it, with bars where the shapes
/// differ, or (`fill`) over all of `area`, its edges cut off.
pub fn place(area: Rect, aspect: f32, fill: bool) -> Rect {
    if aspect <= 0.0 || !aspect.is_finite() {
        return area;
    }
    let (w, h) = (area.width(), area.height());
    let wider = w / h > aspect;
    let size = if wider != fill { egui::vec2(h * aspect, h) } else { egui::vec2(w, w / aspect) };
    Rect::from_center_size(area.center(), size)
}
