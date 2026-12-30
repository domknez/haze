//! Small painted pieces shared by the views.

use super::icons::{self, Icon};
use super::style::{colors, metrics, typography};
use eframe::egui::{self, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

/// A floating panel over the picture.
pub fn glass(radius: u8) -> egui::Frame {
    let p = colors();
    egui::Frame::new().fill(p.glass).stroke(Stroke::new(1.0, p.line)).corner_radius(CornerRadius::same(radius))
}

/// A menu or dialog: nearly opaque.
pub fn popover() -> egui::Frame {
    let p = colors();
    egui::Frame::new()
        .fill(p.glass_strong)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(8))
        .shadow(egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: Color32::from_black_alpha(90) })
}

/// `resp` is a button called `name`, for a screen reader (VoiceOver): haze paints
/// its controls itself, so egui can't tell what they are.
pub fn button_named(resp: &Response, name: &str) {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, resp.enabled(), name));
}

/// `resp` is one of several choices, called `name`; `on` when it's the one picked.
pub fn choice_named(resp: &Response, name: &str, on: bool) {
    resp.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::RadioButton, resp.enabled(), on, name));
}

/// `resp` is an on/off switch called `name`.
pub fn switch_named(resp: &Response, name: &str, on: bool) {
    resp.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Switch, resp.enabled(), on, name));
}

/// How far a screen reader moves a slider at a time.
const STEP: f32 = 0.05;

/// `resp` is a slider called `name` at `value` (0 to 1), `said` in words. Returns
/// where the screen reader's own way of moving it took it, if it did.
pub fn slider_named(ui: &Ui, resp: &Response, name: &str, said: &str, value: f32) -> Option<f32> {
    use egui::accesskit::Action::{Decrement, Increment};
    let asked = |action| ui.input(|i| i.num_accesskit_action_requests(resp.id, action)) as f32;
    let steps = asked(Increment) - asked(Decrement);
    resp.widget_info(|| egui::WidgetInfo {
        current_text_value: Some(said.to_string()),
        ..egui::WidgetInfo::slider(resp.enabled(), f64::from(value), name)
    });
    ui.ctx().accesskit_node_builder(resp.id, |node| {
        node.add_action(Increment);
        node.add_action(Decrement);
    });
    (steps != 0.0 && resp.enabled()).then(|| (value + steps * STEP).clamp(0.0, 1.0))
}

/// A row's texts as one name: those that aren't empty.
pub fn all_said(texts: &[&str]) -> String {
    texts.iter().copied().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ")
}

/// A square icon button with a hover fill.
pub fn icon_button(ui: &mut Ui, icon: Icon, size: f32, color: Color32, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    button_named(&resp, tip);
    let p = colors();
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(9), p.hl);
    }
    let inner = size * 0.52;
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(inner, inner)), icon, color);
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if tip.is_empty() { resp } else { resp.on_hover_text(tip) }
}

/// A round, filled button (play/pause), called `name`.
pub fn round_button(ui: &mut Ui, icon: Icon, size: f32, fill: Color32, color: Color32, name: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    button_named(&resp, name);
    let fill = if resp.hovered() { fill.gamma_multiply(0.9) } else { fill };
    ui.painter().circle_filled(rect.center(), size / 2.0, fill);
    let inner = size * 0.38;
    icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(inner, inner)), icon, color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Space on each side of a [`pill`]'s content, and what its icon takes.
const PILL_PAD: f32 = 12.0;
const PILL_ICON: f32 = 22.0;

/// A rounded button with an optional icon; `filled` uses the accent.
pub fn pill(ui: &mut Ui, icon: Option<Icon>, text: &str, filled: bool) -> Response {
    let p = colors();
    let galley = ui.painter().layout_no_wrap(text.to_string(), typography::control(), Color32::PLACEHOLDER);
    let size = vec2(pill_content_width(galley.size().x, icon.is_some()), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    button_named(&resp, text);
    let (fill, fg) = if filled { (p.accent, p.on_accent) } else { (p.hl, p.text) };
    let fill = if resp.hovered() { if filled { fill.gamma_multiply(0.9) } else { p.hl_strong } } else { fill };
    ui.painter().rect_filled(rect, CornerRadius::same(metrics::CONTROL_RADIUS), fill);
    let mut x = rect.left() + PILL_PAD;
    if let Some(icon) = icon {
        icons::paint(ui.painter(), Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)), icon, fg);
        x += PILL_ICON;
    }
    ui.painter().galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// How wide a [`pill`] with `text` (and an icon, if `icon`) is.
pub fn pill_width(ui: &Ui, text: &str, icon: bool) -> f32 {
    let galley = ui.painter().layout_no_wrap(text.to_string(), typography::control(), Color32::PLACEHOLDER);
    pill_content_width(galley.size().x, icon)
}

fn pill_content_width(text: f32, icon: bool) -> f32 {
    text + if icon { PILL_ICON } else { 0.0 } + 2.0 * PILL_PAD
}

/// A small monospaced tag (`LIVE`, `XC`, `HD`).
pub fn tag(painter: &egui::Painter, left_center: egui::Pos2, text: &str, fill: Color32, color: Color32) -> Rect {
    let galley = painter.layout_no_wrap(text.to_string(), typography::tag(), color);
    let rect = Rect::from_min_size(pos2(left_center.x, left_center.y - 9.0), vec2(galley.size().x + 10.0, 18.0));
    painter.rect_filled(rect, CornerRadius::same(5), fill);
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
    rect
}

/// A channel's logo on a tile, or its initials on a colour of its own.
pub fn logo_tile(painter: &egui::Painter, rect: Rect, name: &str, logo: Option<egui::TextureId>, logo_size: Option<egui::Vec2>) {
    let radius = CornerRadius::same((rect.width() * 0.26) as u8);
    match logo {
        Some(tex) => {
            // Logos come in every colour, many white on transparent: a dark tile suits most.
            painter.rect_filled(rect, radius, Color32::from_rgb(0x26, 0x26, 0x2c));
            let inner = rect.shrink(rect.width() * 0.12);
            let fitted = match logo_size {
                Some(s) if s.x > 0.0 && s.y > 0.0 => super::video::fit(inner, s.x / s.y),
                _ => inner,
            };
            painter.image(tex, fitted, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        None => {
            painter.rect_filled(rect, radius, tile_color(name));
            let font = egui::FontId::new(rect.width() * 0.3, typography::extrabold());
            painter.text(rect.center(), Align2::CENTER_CENTER, initials(name), font, Color32::WHITE);
        }
    }
}

/// A steady colour per name, picked from a set that suits white text.
fn tile_color(name: &str) -> Color32 {
    const COLORS: [Color32; 8] = [
        Color32::from_rgb(0xc2, 0x41, 0x2a),
        Color32::from_rgb(0x1d, 0x4e, 0xd8),
        Color32::from_rgb(0x0f, 0x76, 0x6e),
        Color32::from_rgb(0x7c, 0x3a, 0xed),
        Color32::from_rgb(0xdb, 0x27, 0x77),
        Color32::from_rgb(0xb4, 0x53, 0x09),
        Color32::from_rgb(0x15, 0x80, 0x3d),
        Color32::from_rgb(0x33, 0x41, 0x55),
    ];
    let h = name.bytes().fold(5381u32, |h, b| h.wrapping_mul(33) ^ u32::from(b));
    COLORS[h as usize % COLORS.len()]
}

/// Up to three letters or digits that name a channel: `HRT 1` → `HRT1`, `Sport Klub 2` → `SK2`.
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let s: String = match words.as_slice() {
        [] => "TV".into(),
        [one] => one.chars().take(4).collect(),
        [first, ..] if first.len() <= 4 && first.chars().all(|c| c.is_uppercase() || c.is_ascii_digit()) => {
            let digits: String = words[1..].iter().filter(|w| w.chars().all(|c| c.is_ascii_digit())).copied().collect();
            format!("{first}{digits}")
        }
        many => {
            many.iter()
                .map(|w| {
                    if w.chars().all(|c| c.is_ascii_digit()) {
                        w.to_string()
                    } else {
                        w.chars().next().map(String::from).unwrap_or_default()
                    }
                })
                .collect()
        }
    };
    s.to_uppercase().chars().take(4).collect()
}

/// A text field on a soft fill.
pub fn field(ui: &mut Ui, text: &mut String, hint: &str, password: bool, width: f32) -> Response {
    let p = colors();
    let frame = egui::Frame::new()
        .fill(p.hl)
        .corner_radius(CornerRadius::same(metrics::CONTROL_RADIUS))
        .inner_margin(egui::Margin::symmetric(11, 9));
    frame
        .show(ui, |ui| {
            ui.add_sized(
                [width - 22.0, 18.0],
                egui::TextEdit::singleline(text)
                    .hint_text(egui::RichText::new(hint).color(p.faint))
                    .password(password)
                    .frame(egui::Frame::NONE)
                    .font(typography::body())
                    .text_color(p.text),
            )
        })
        .inner
}

/// The search field: a magnifier, the text, and a cross to clear it.
pub fn search_field(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    filter_field(ui, text, "Search", width)
}

/// A search-style field with its own hint.
pub fn filter_field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    let p = colors();
    let frame = egui::Frame::new()
        .fill(p.hl)
        .corner_radius(CornerRadius::same(metrics::CONTROL_RADIUS))
        .inner_margin(egui::Margin::symmetric(10, 7));
    frame
        .show(ui, |ui| {
            ui.set_width(width - 20.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 22.0), Sense::hover());
                icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(14.0, 14.0)), Icon::Search, p.faint);
                let edit = ui.add_sized(
                    [width - if text.is_empty() { 48.0 } else { 76.0 }, 22.0],
                    // Its id by its hint, not its place: a field that moves (a button
                    // beside it comes and goes) keeps the keyboard.
                    egui::TextEdit::singleline(text)
                        .id_salt(hint)
                        .hint_text(egui::RichText::new(hint).color(p.faint))
                        .frame(egui::Frame::NONE)
                        .font(typography::body())
                        .text_color(p.text),
                );
                if !text.is_empty() && icon_button(ui, Icon::Close, 22.0, p.dim, "Clear").clicked() {
                    text.clear();
                }
                edit
            })
            .inner
        })
        .inner
}

/// A thin bar showing `fraction` done.
pub fn progress(painter: &egui::Painter, rect: Rect, fraction: f32, fill: Color32, track: Color32) {
    let r = CornerRadius::same((rect.height() / 2.0) as u8);
    painter.rect_filled(rect, r, track);
    let done = Rect::from_min_size(rect.min, vec2(rect.width() * fraction.clamp(0.0, 1.0), rect.height()));
    if done.width() > 0.5 {
        painter.rect_filled(done, r, fill);
    }
}

/// A turning arc while something loads.
pub fn spinner(ui: &Ui, center: egui::Pos2, radius: f32, color: Color32) {
    let t = ui.input(|i| i.time) as f32;
    let start = t * 5.0;
    let pts: Vec<egui::Pos2> = (0..=24).map(|i| start + i as f32 / 24.0 * 4.2).map(|a| center + vec2(a.cos(), a.sin()) * radius).collect();
    ui.painter().add(egui::Shape::line(pts, Stroke::new(2.5, color)));
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
}

/// `text` cut to `width` with an ellipsis.
pub fn ellipsize(ui: &Ui, text: &str, font: egui::FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    ui.painter().layout_job(job)
}

/// An on/off switch in `rect`, its knob sliding over (`id` keeps the slide going).
pub fn switch(ui: &Ui, id: egui::Id, rect: Rect, on: bool) {
    let p = colors();
    let t = ui.ctx().animate_bool_responsive(id, on);
    ui.painter().rect_filled(rect, CornerRadius::same((rect.height() / 2.0) as u8), p.hl_strong.lerp_to_gamma(p.accent, t));
    let r = rect.height() / 2.0 - 2.5;
    let knob = pos2(egui::lerp(rect.left() + r + 2.5..=rect.right() - r - 2.5, t), rect.center().y);
    ui.painter().circle_filled(knob, r, Color32::WHITE);
}

/// Options side by side in a track (each with an icon, if given), the picked one
/// raised; the one clicked, if any.
pub fn segments<T: Copy + PartialEq>(ui: &mut Ui, salt: &str, options: &[(T, Option<Icon>, &str)], picked: T, width: f32) -> Option<T> {
    let p = colors();
    let mut clicked = None;
    let (track, _) = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover());
    ui.painter().rect_filled(track, CornerRadius::same(10), p.hl);
    let w = track.width() / options.len() as f32;
    for (i, (option, icon, label)) in options.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(track.left() + w * i as f32, track.top()), vec2(w, track.height())).shrink(3.0);
        let resp = ui.interact(cell, ui.scope_id().with((salt, i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = *option == picked;
        choice_named(&resp, label, on);
        if on {
            ui.painter().rect(cell, CornerRadius::same(8), p.glass_strong, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
        } else if resp.hovered() {
            ui.painter().rect_filled(cell, CornerRadius::same(8), p.hl_strong);
        }
        let font = if on { typography::small_strong() } else { typography::secondary() };
        let color = if on || resp.hovered() { p.text } else { p.dim };
        let galley = ui.painter().layout_no_wrap(label.to_string(), font, color);
        let icon_w = if icon.is_some() { 14.0 + 7.0 } else { 0.0 };
        let x = cell.center().x - (icon_w + galley.size().x) / 2.0;
        if let Some(icon) = icon {
            icons::paint(ui.painter(), Rect::from_center_size(pos2(x + 7.0, cell.center().y), vec2(14.0, 14.0)), *icon, color);
        }
        ui.painter().galley(pos2(x + icon_w, cell.center().y - galley.size().y / 2.0), galley, color);
        if resp.clicked() {
            clicked = Some(*option);
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId};

    /// What a screen reader is told of a frame of `part`, after `asked`.
    fn told(ctx: &egui::Context, asked: Option<(NodeId, Action)>, mut part: impl FnMut(&mut Ui)) -> Vec<(NodeId, Node)> {
        ctx.enable_accesskit();
        let request = asked.map(|(target_node, action)| {
            egui::Event::AccessKitActionRequest(ActionRequest { action, target_tree: TreeId::ROOT, target_node, data: None })
        });
        let screen_rect = Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0)));
        let input = egui::RawInput { screen_rect, events: request.into_iter().collect(), ..Default::default() };
        let mut output = ctx.run_ui(input, |ui| part(ui));
        output.textures_delta.clear();
        output.platform_output.accesskit_update.expect("a tree").nodes
    }

    #[test]
    fn every_control_has_a_name() {
        let ctx = egui::Context::default();
        let mut text = String::new();
        let nodes = told(&ctx, None, |ui| {
            icon_button(ui, Icon::Settings, 32.0, Color32::WHITE, "Settings (⌘,)");
            round_button(ui, Icon::Play, 44.0, Color32::WHITE, Color32::BLACK, "Play");
            pill(ui, Some(Icon::Plus), "Add a source", true);
            segments(ui, "theme", &[(1, None, "Dark"), (2, None, "Light")], 1, 200.0);
            field(ui, &mut text, "Name", false, 200.0);
        });
        let controls: Vec<_> = nodes.iter().filter(|(_, n)| n.supports_action(Action::Click) || n.role() == Role::TextInput).collect();
        assert_eq!(controls.len(), 6);
        for (_, node) in controls {
            let named = node.label().or(node.placeholder()).is_some_and(|l| !l.is_empty());
            assert!(named && node.role() != Role::Unknown, "{node:?}");
        }
        let dark = nodes.iter().find(|(_, n)| n.label() == Some("Dark")).expect("a choice");
        assert_eq!((dark.1.role(), dark.1.toggled()), (Role::RadioButton, Some(egui::accesskit::Toggled::True)));
    }

    #[test]
    fn a_screen_reader_moves_a_slider() {
        let ctx = egui::Context::default();
        let mut moved = None;
        let mut slider = |ui: &mut Ui| {
            let (_, resp) = ui.allocate_exact_size(vec2(84.0, 30.0), Sense::click_and_drag());
            moved = slider_named(ui, &resp, "Volume", "50%", 0.5);
        };
        let nodes = told(&ctx, None, &mut slider);
        let (id, node) = nodes.iter().find(|(_, n)| n.label() == Some("Volume")).expect("the slider");
        assert_eq!((node.role(), node.value()), (Role::Slider, Some("50%")));
        assert!(node.supports_action(Action::Increment));
        told(&ctx, Some((*id, Action::Increment)), &mut slider);
        assert_eq!(moved, Some(0.55));
    }

    #[test]
    fn makes_initials() {
        assert_eq!(initials("HRT 1"), "HRT1");
        assert_eq!(initials("Sport Klub 2"), "SK2");
        assert_eq!(initials("Arena Sport 1 HD"), "AS1H");
        assert_eq!(initials("CNN"), "CNN");
        assert_eq!(initials("Discovery"), "DISC");
        assert_eq!(initials("--"), "TV");
    }
}
