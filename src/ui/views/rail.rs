//! The channel list down the left: search, the group, and what's on each channel.

use crate::iptv::model::{Channel, Programme, Shelf};
use crate::iptv::time;
use crate::library::Left;
use crate::ui::app::{Act, App, Tab};
use crate::ui::icons::{self, Icon};
use crate::ui::load::Load;
use crate::ui::style::{colors, metrics, typography};
use crate::ui::widgets;
use eframe::egui::{self, Align2, CornerRadius, Rect, Sense, Stroke, pos2, vec2};

impl App {
    /// Whether the column of groups shows beside the channels.
    pub fn shows_groups(&self) -> bool {
        self.panels.groups_open && matches!(self.browse.tab, Tab::Live | Tab::Movies | Tab::Series) && self.browse.groups().counts.len() > 1
    }

    /// How wide the rail is now.
    pub fn rail_width(&self) -> f32 {
        metrics::RAIL_WIDTH + if self.shows_groups() { metrics::GROUPS_WIDTH } else { 0.0 }
    }

    pub fn rail(&mut self, ctx: &egui::Context, screen: Rect, acts: &mut Vec<Act>) {
        let top = screen.top() + metrics::GAP - 4.0 + metrics::TOP_BAR + metrics::GAP;
        let bottom = if self.session.player.is_some() {
            screen.bottom() - metrics::BOTTOM - metrics::GAP * 2.0
        } else {
            screen.bottom() - metrics::GAP
        };
        let width = self.rail_width().min(screen.width() - metrics::GAP * 2.0);
        let rect = Rect::from_min_max(pos2(screen.left() + metrics::GAP, top), pos2(screen.left() + metrics::GAP + width, bottom));
        if rect.height() < 120.0 {
            return;
        }
        egui::Area::new(egui::Id::unique("rail")).order(egui::Order::Middle).fixed_pos(rect.min).show(ctx, |ui| {
            widgets::glass(metrics::PANEL_RADIUS).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                let inner = rect.size() - vec2(20.0, 20.0);
                ui.set_min_size(inner);
                ui.set_max_size(inner);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if self.shows_groups() {
                        let w = metrics::GROUPS_WIDTH - 10.0;
                        ui.allocate_ui_with_layout(vec2(w, inner.y), egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.set_min_size(vec2(w, inner.y));
                            self.groups_column(ui, w, acts);
                        });
                        // A hairline between the columns.
                        let (line, _) = ui.allocate_exact_size(vec2(10.0, inner.y), Sense::hover());
                        ui.painter().vline(line.center().x - 1.0, line.y_range(), Stroke::new(1.0, colors().line));
                    }
                    let w = ui.available_width();
                    ui.allocate_ui_with_layout(vec2(w, inner.y), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_min_size(vec2(w, inner.y));
                        self.rail_header(ui, w, acts);
                        ui.add_space(6.0);
                        self.rail_list(ui, acts);
                    });
                });
            });
        });
    }

    /// The groups: a filter when there are many, then every group with its count.
    fn groups_column(&mut self, ui: &mut egui::Ui, width: f32, acts: &mut Vec<Act>) {
        let p = colors();
        let library = matches!(self.browse.tab, Tab::Movies | Tab::Series);
        ui.horizontal(|ui| {
            ui.set_height(34.0);
            ui.add_space(6.0);
            ui.label(egui::RichText::new(if library { "CATEGORIES" } else { "GROUPS" }).font(typography::meta()).color(p.faint));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::icon_button(ui, Icon::Close, 26.0, p.faint, "Hide the groups").clicked() {
                    acts.push(Act::ToggleGroups);
                }
            });
        });
        if self.browse.groups().counts.len() > 12 {
            widgets::filter_field(ui, &mut self.browse.group_filter, "Filter groups", width);
            ui.add_space(4.0);
        }
        let current = self.browse.groups().picked.clone();
        let continuing = self.browse.continuing();
        let needle = self.browse.group_filter.trim().to_lowercase();
        let counts = &self.browse.groups().counts;
        let total: usize = counts.iter().map(|(_, n)| n).sum();
        let shown: Vec<&(String, usize)> = counts.iter().filter(|(g, _)| needle.is_empty() || g.to_lowercase().contains(&needle)).collect();
        let all = all_label(self.browse.tab);
        // Movies and series left part of the way through, first after them all.
        let left = if library { self.left_count() } else { 0 };
        let extra = 1 + usize::from(left > 0);
        let mut chosen = None;
        let mut carry_on = false;
        // Playlists' groups can be moved between channels, movies and series.
        let movable = self.source().is_some_and(|s| s.login().is_none());
        let here = match self.browse.tab {
            Tab::Movies => Shelf::Movies,
            Tab::Series => Shelf::Series,
            _ => Shelf::Channels,
        };
        let moved = |g: &str| self.source().is_some_and(|s| s.shelves.contains_key(g));
        egui::ScrollArea::vertical().id_salt(("groups", self.browse.tab)).auto_shrink([false, false]).show_rows(
            ui,
            metrics::GROUP_ROW,
            shown.len() + extra,
            |ui, range| {
                for i in range {
                    if i == 1 && extra == 2 {
                        if group_row(ui, CONTINUING, left, continuing, false).clicked() {
                            carry_on = true;
                        }
                        continue;
                    }
                    let (name, count, on) = match i {
                        0 => (all, total, current.is_none() && !continuing),
                        _ => {
                            let (g, n) = shown[i - extra];
                            (g.as_str(), *n, !continuing && current.as_deref() == Some(g.as_str()))
                        }
                    };
                    let hidden = i > 0 && self.browse.hidden.contains(name);
                    let row = group_row(ui, name, count, on, hidden);
                    if row.clicked() {
                        chosen = Some(if i == 0 { None } else { Some(name.to_string()) });
                    }
                    if i > 0 {
                        row.context_menu(|ui| {
                            if movable {
                                for (shelf, label) in [
                                    (Shelf::Channels, "Show as channels"),
                                    (Shelf::Movies, "Show as movies"),
                                    (Shelf::Series, "Show as series"),
                                ] {
                                    if shelf != here && ui.button(label).clicked() {
                                        acts.push(Act::Shelve(name.to_string(), Some(shelf)));
                                        ui.close();
                                    }
                                }
                                if moved(name) && ui.button("Sort automatically").clicked() {
                                    acts.push(Act::Shelve(name.to_string(), None));
                                    ui.close();
                                }
                                ui.separator();
                            }
                            if ui.button(if hidden { "Show group" } else { "Hide group" }).clicked() {
                                acts.push(Act::Hide(name.to_string(), !hidden));
                                ui.close();
                            }
                        });
                    }
                }
            },
        );
        if let Some(g) = chosen {
            acts.push(Act::Group(g));
        }
        if carry_on {
            acts.push(Act::Continuing);
        }
    }

    fn rail_header(&mut self, ui: &mut egui::Ui, width: f32, acts: &mut Vec<Act>) {
        let p = colors();
        let resp = widgets::search_field(ui, &mut self.browse.search, width);
        if self.panels.focus_search {
            resp.request_focus();
            self.panels.focus_search = false;
        }
        if resp.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
            && let Some(&first) = self.browse.list.first()
            && let Some(act) = self.play_act(first)
        {
            acts.push(act);
        }
        ui.add_space(4.0);
        if let Some(i) = self.browse.open_series {
            self.series_header(ui, width, i, acts);
            return;
        }
        // What's listed: the group (click to show the column of groups) and how many.
        let browsing = matches!(self.browse.tab, Tab::Live | Tab::Movies | Tab::Series);
        let label = match (browsing, self.browse.groups().picked.clone()) {
            _ if self.browse.continuing() => CONTINUING.into(),
            (true, Some(g)) => g,
            (true, None) => all_label(self.browse.tab).into(),
            (false, _) => self.browse.tab.label().into(),
        };
        let can_open = browsing && !self.shows_groups() && self.browse.groups().counts.len() > 1;
        let (r, click) = ui.allocate_exact_size(vec2(width, 30.0), if can_open { Sense::click() } else { Sense::hover() });
        if can_open {
            widgets::button_named(&click, &format!("Groups: {label}"));
        }
        if can_open && click.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(9), p.hl);
        }
        let mut x = r.left() + 8.0;
        if can_open {
            icons::paint(ui.painter(), Rect::from_center_size(pos2(x + 6.0, r.center().y), vec2(13.0, 13.0)), Icon::List, p.dim);
            x += 20.0;
        }
        let text = widgets::ellipsize(ui, &label, typography::small_strong(), p.text, r.right() - x - 60.0);
        ui.painter().galley(pos2(x, r.center().y - text.size().y / 2.0), text, p.text);
        ui.painter().text(
            pos2(r.right() - 8.0, r.center().y),
            Align2::RIGHT_CENTER,
            self.browse.list.len().to_string(),
            typography::meta(),
            p.faint,
        );
        if can_open && click.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Show the groups").clicked() {
            acts.push(Act::ToggleGroups);
        }
    }

    /// The way back to the series, then the open one's name and how many episodes.
    fn series_header(&self, ui: &mut egui::Ui, width: f32, index: usize, acts: &mut Vec<Act>) {
        let p = colors();
        let Some(series) = self.catalog.ready().and_then(|c| c.series.get(index)) else { return };
        let (r, click) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
        widgets::button_named(&click, &format!("Back from {}", series.name));
        if click.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(9), p.hl);
        }
        icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 14.0, r.center().y), vec2(12.0, 12.0)), Icon::Prev, p.dim);
        let x = r.left() + 28.0;
        let text = widgets::ellipsize(ui, &series.name, typography::small_strong(), p.text, r.right() - x - 60.0);
        ui.painter().galley(pos2(x, r.center().y - text.size().y / 2.0), text, p.text);
        if !self.browse.episodes.is_loading() {
            let n = self.browse.list.len();
            let count = if n == 1 { "1 episode".to_string() } else { format!("{n} episodes") };
            ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, count, typography::meta(), p.faint);
        }
        if click.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Back to the series").clicked() {
            acts.push(Act::OpenSeries(None));
        }
        let about: Vec<String> =
            [series.year.map(|y| y.to_string()), series.rating.map(|r| format!("★ {r:.1}"))].into_iter().flatten().collect();
        if series.plot.is_none() && about.is_empty() {
            return;
        }
        let mut job = egui::text::LayoutJob::default();
        if !about.is_empty() {
            let line = about.join(" · ") + if series.plot.is_some() { "\n" } else { "" };
            job.append(&line, 0.0, egui::TextFormat::simple(typography::meta(), p.faint));
        }
        if let Some(plot) = &series.plot {
            job.append(plot, 0.0, egui::TextFormat::simple(typography::secondary(), p.dim));
        }
        job.wrap =
            egui::text::TextWrapping { max_width: width - 16.0, max_rows: 5, break_anywhere: false, overflow_character: Some('…') };
        let galley = ui.painter().layout_job(job);
        let (r, resp) = ui.allocate_exact_size(vec2(width, galley.size().y + 10.0), Sense::hover());
        ui.painter().galley(pos2(r.left() + 8.0, r.top() + 2.0), galley.clone(), p.dim);
        if galley.elided
            && let Some(plot) = &series.plot
        {
            resp.on_hover_text(plot);
        }
    }

    /// What picking entry `index` of the list does: play it, or open the series.
    fn play_act(&self, index: usize) -> Option<Act> {
        let c = self.catalog.ready()?;
        Some(match self.browse.tab {
            Tab::Movies => Act::PlayMovie(c.movies.get(index)?.key.clone()),
            Tab::Series if self.browse.open_series.is_some() => Act::PlayEpisode(index),
            Tab::Series if self.browse.continuing() => Act::CarryOn(index),
            Tab::Series => Act::OpenSeries(Some(index)),
            _ => Act::PlayChannel(c.channels.get(index)?.key.clone()),
        })
    }

    fn rail_list(&mut self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        let p = colors();
        match &self.catalog {
            Load::Loading(_) | Load::Idle => {
                let c = ui.available_rect_before_wrap().center();
                widgets::spinner(ui, c, 12.0, p.accent);
                return;
            }
            Load::Failed(e) => {
                ui.add_space(12.0);
                ui.label(egui::RichText::new(format!("The channels couldn't be loaded: {e}")).font(typography::body()).color(p.danger));
                return;
            }
            Load::Ready(_) => {}
        }
        if self.browse.open_series.is_some() {
            match &self.browse.episodes {
                Load::Loading(_) | Load::Idle => {
                    let c = ui.available_rect_before_wrap().center();
                    widgets::spinner(ui, c, 12.0, p.accent);
                    return;
                }
                Load::Failed(e) => {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(format!("The episodes couldn't be loaded: {e}")).font(typography::body()).color(p.danger));
                    return;
                }
                Load::Ready(_) => {}
            }
        }
        if self.browse.list.is_empty() {
            ui.add_space(16.0);
            let text = match self.browse.tab {
                Tab::Favorites => "No favourites yet. Right-click a channel, or press the star while it plays.",
                Tab::Recent => "Channels you watch show up here.",
                Tab::Movies if self.browse.continuing() => "Movies you stop part of the way through show up here.",
                Tab::Series if self.browse.continuing() => "Series you're in the middle of show up here.",
                Tab::Movies if self.catalog.ready().is_some_and(|c| c.movies.is_empty()) => "This source has no movies.",
                Tab::Series if self.catalog.ready().is_some_and(|c| c.series.is_empty()) => "This source has no series.",
                _ => "Nothing matches.",
            };
            ui.label(egui::RichText::new(text).font(typography::body()).color(p.dim));
            return;
        }
        let playing = self.session.playing.as_ref().map(|pl| pl.key().to_string());
        let list = std::mem::take(&mut self.browse.list);
        let salt = ("rail", self.browse.tab, self.browse.groups().picked.clone(), self.browse.open_series);
        let area = egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(salt);
        // Favourites can be put in order: dragged, or moved from their menu.
        let ordering = self.browse.tab == Tab::Favorites && list.len() > 1;
        area.show_rows(ui, metrics::CHANNEL_ROW, list.len(), |ui, range| {
            for at in range {
                let index = list[at];
                match self.browse.tab {
                    Tab::Movies => self.movie_row(ui, index, playing.as_deref(), acts),
                    Tab::Series if self.browse.open_series.is_some() => self.episode_row(ui, index, playing.as_deref(), acts),
                    Tab::Series => self.series_row(ui, index, acts),
                    _ if ordering => {
                        let place = self.catalog.ready().map(|c| Place::of(c, &list, at));
                        self.channel_row(ui, index, playing.as_deref(), place.as_ref(), acts);
                    }
                    _ => self.channel_row(ui, index, playing.as_deref(), None, acts),
                }
            }
            if ordering {
                scroll_near_edges(ui);
            }
        });
        self.browse.list = list;
        if ordering {
            self.carried(ui.ctx());
        }
    }

    /// The favourite being dragged, by the pointer.
    fn carried(&mut self, ctx: &egui::Context) {
        let Some(lifted) = egui::DragAndDrop::payload::<Lifted>(ctx) else { return };
        let Some(pointer) = ctx.pointer_latest_pos() else { return };
        let Some(channel) = self.catalog.ready().and_then(|c| c.channels.iter().find(|c| c.key == lifted.0)) else { return };
        let p = colors();
        let name = channel.name.clone();
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        egui::Area::new(egui::Id::unique("favorite-carried"))
            .order(egui::Order::Tooltip)
            .fixed_pos(pointer + vec2(14.0, -12.0))
            .interactable(false)
            .show(ctx, |ui| {
                widgets::popover().inner_margin(egui::Margin::symmetric(12, 7)).show(ui, |ui| {
                    ui.label(egui::RichText::new(name).font(typography::small_strong()).color(p.text));
                });
            });
    }

    /// A channel; `place`: where it is among the favourites, when they can be put in order.
    fn channel_row(&mut self, ui: &mut egui::Ui, index: usize, playing: Option<&str>, place: Option<&Place>, acts: &mut Vec<Act>) {
        let p = colors();
        let Some(catalog) = self.catalog.ready() else { return };
        let channel = &catalog.channels[index];
        let sense = if place.is_some() { Sense::click_and_drag() } else { Sense::click() };
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), metrics::CHANNEL_ROW), sense);
        let lifted = place.is_some() && egui::DragAndDrop::payload::<Lifted>(ui.ctx()).is_some_and(|l| l.0 == channel.key);
        let opacity = ui.opacity();
        if lifted {
            ui.multiply_opacity(0.35);
        }
        let on = playing == Some(channel.key.as_str());
        let programme = self.now_on(channel).map(|p| p.title.clone()).unwrap_or_default();
        widgets::choice_named(
            &resp,
            &widgets::all_said(&[&channel.number.map(|n| n.to_string()).unwrap_or_default(), &channel.name, &programme]),
            on,
        );
        if on || (resp.hovered() && !lifted) {
            ui.painter().rect_filled(rect, CornerRadius::same(11), if on { p.hl_strong } else { p.hl });
        }
        let key = channel.key.clone();
        let favorite = self.marks.is_favorite(&self.source_id(), &key);
        let now = self.now_on(channel).cloned();
        let tex = channel.logo.as_deref().and_then(|u| self.logos.get(u));
        paint_channel(ui, rect, channel, tex, now.as_ref());
        let badge = pos2(rect.right() - 16.0, rect.center().y);
        // While a live channel plays, the pointer over another one offers to watch
        // it alongside (multiview), in place of its badge; so does ⌘-click.
        let alongside = self.session.live() && !on && !self.multi.order.contains(&key);
        let mut add = false;
        if alongside && resp.contains_pointer() && !lifted {
            let button = Rect::from_center_size(badge, vec2(28.0, 28.0));
            let b = ui.interact(button, ui.scope_id().with(("alongside", &key)), Sense::click());
            widgets::button_named(&b, "Watch alongside");
            if b.hovered() {
                ui.painter().rect_filled(button, CornerRadius::same(9), p.hl_strong);
            }
            icons::paint(
                ui.painter(),
                Rect::from_center_size(badge, vec2(15.0, 15.0)),
                Icon::Split,
                if b.hovered() { p.text } else { p.dim },
            );
            let tip = format!("Watch alongside ({}click)", if cfg!(target_os = "macos") { "⌘-" } else { "Ctrl+" });
            add = b.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip).clicked();
        } else if favorite {
            icons::paint(ui.painter(), Rect::from_center_size(badge, vec2(13.0, 13.0)), Icon::Star, p.accent);
        } else if let Some(prog) = &now {
            progress_ring(ui.painter(), badge, prog.progress(time::now()));
        }
        ui.set_opacity(opacity);
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if add || resp.clicked() && alongside && ui.input(|i| i.modifiers.command) {
            acts.push(Act::AddTile(key.clone()));
        } else if resp.clicked() {
            acts.push(Act::PlayChannel(key.clone()));
        }
        if place.is_some() {
            favorite_drop(ui, &resp, rect, &key, acts);
        }
        resp.context_menu(|ui| channel_menu(ui, &key, favorite, alongside, place, acts));
    }

    fn movie_row(&mut self, ui: &mut egui::Ui, index: usize, playing: Option<&str>, acts: &mut Vec<Act>) {
        let Some(catalog) = self.catalog.ready() else { return };
        let movie = catalog.movies[index].clone();
        let meta = [movie.year.map(|y| y.to_string()), movie.rating.map(|r| format!("★ {r:.1}")), Some(movie.group.clone())];
        let on = playing == Some(movie.key.as_str());
        // The year shows below; `Dune (2021)` reads as `Dune`.
        let name = movie.year.and_then(|y| movie.name.strip_suffix(&format!(" ({y})"))).unwrap_or(&movie.name);
        let watched = self.progress.fraction(&self.source_id(), &movie.key);
        if self.poster_row(ui, name, movie.poster.as_deref(), &meta, on, watched).clicked() {
            acts.push(Act::PlayMovie(movie.key.clone()));
        }
    }

    fn series_row(&mut self, ui: &mut egui::Ui, index: usize, acts: &mut Vec<Act>) {
        let Some(catalog) = self.catalog.ready() else { return };
        let series = catalog.series[index].clone();
        let episodes = match series.episodes.len() {
            0 => None,
            1 => Some("1 episode".to_string()),
            n => Some(format!("{n} episodes")),
        };
        let meta = [series.year.map(|y| y.to_string()), series.rating.map(|r| format!("★ {r:.1}")), episodes, Some(series.group.clone())];
        if self.poster_row(ui, &series.name, series.poster.as_deref(), &meta, false, None).clicked() {
            acts.push(if self.browse.continuing() { Act::CarryOn(index) } else { Act::OpenSeries(Some(index)) });
        }
    }

    /// A movie or series: its poster, name, and a line of what's known about it.
    /// `watched`: how much of it was seen (1 when all of it).
    fn poster_row(
        &mut self,
        ui: &mut egui::Ui,
        name: &str,
        poster: Option<&str>,
        meta: &[Option<String>],
        on: bool,
        watched: Option<f32>,
    ) -> egui::Response {
        let p = colors();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), metrics::CHANNEL_ROW), Sense::click());
        let said: Vec<&str> = std::iter::once(name).chain(meta.iter().flatten().map(String::as_str)).collect();
        widgets::choice_named(&resp, &widgets::all_said(&said), on);
        if on || resp.hovered() {
            ui.painter().rect_filled(rect, CornerRadius::same(11), if on { p.hl_strong } else { p.hl });
        }
        let frame = Rect::from_min_size(pos2(rect.left() + 8.0, rect.top() + 5.0), vec2(30.0, metrics::CHANNEL_ROW - 10.0));
        match poster.and_then(|u| self.logos.get(u)) {
            Some((t, _)) => {
                ui.painter().image(t, frame, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
            }
            None => widgets::logo_tile(ui.painter(), frame, name, None, None),
        }
        let x = frame.right() + 12.0;
        let w = rect.right() - x - 8.0 - if watched.is_some() { 22.0 } else { 0.0 };
        watched_mark(ui, rect, frame, watched);
        let title = widgets::ellipsize(ui, name, typography::item(), p.text, w);
        ui.painter().galley(pos2(x, rect.center().y - title.size().y + 1.0), title, p.text);
        let meta: Vec<&str> = meta.iter().flatten().map(String::as_str).collect();
        let sub = widgets::ellipsize(ui, &meta.join(" · "), typography::secondary(), p.dim, w);
        ui.painter().galley(pos2(x, rect.center().y + 2.0), sub, p.dim);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    fn episode_row(&mut self, ui: &mut egui::Ui, index: usize, playing: Option<&str>, acts: &mut Vec<Act>) {
        let p = colors();
        let Some(episode) = self.browse.episodes.ready().and_then(|l| l.get(index)) else { return };
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), metrics::CHANNEL_ROW), Sense::click());
        let on = playing == Some(episode.key.as_str());
        let named = if episode.title.is_empty() { format!("Episode {}", episode.number) } else { episode.title.clone() };
        widgets::choice_named(&resp, &format!("{named}, season {} episode {}", episode.season, episode.number), on);
        if on || resp.hovered() {
            ui.painter().rect_filled(rect, CornerRadius::same(11), if on { p.hl_strong } else { p.hl });
        }
        let x = rect.left() + 14.0;
        let watched = self.progress.fraction(&self.source_id(), &episode.key);
        let w = rect.right() - x - 8.0 - if watched.is_some() { 22.0 } else { 0.0 };
        let track = Rect::from_min_max(pos2(x - 6.0, rect.top() + 6.0), pos2(x - 3.0, rect.bottom() - 6.0));
        watched_mark(ui, rect, track, watched);
        let title = if episode.title.is_empty() { format!("Episode {}", episode.number) } else { episode.title.clone() };
        let title = widgets::ellipsize(ui, &title, typography::item(), p.text, w);
        ui.painter().galley(pos2(x, rect.center().y - title.size().y + 1.0), title, p.text);
        let code = format!("Season {} · Episode {}", episode.season, episode.number);
        let sub = widgets::ellipsize(ui, &code, typography::secondary(), if on { p.accent } else { p.dim }, w);
        ui.painter().galley(pos2(x, rect.center().y + 2.0), sub, p.dim);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            acts.push(Act::PlayEpisode(index));
        }
    }
}

/// What's dragged when favourites are put in order: a channel's key.
struct Lifted(String);

/// Where a favourite is in the list on screen: the keys of the first and last, and
/// of those either side of it.
struct Place {
    first: String,
    prev: Option<String>,
    next: Option<String>,
    last: String,
}

impl Place {
    fn of(catalog: &crate::iptv::model::Catalog, list: &[usize], at: usize) -> Place {
        let key = |i: usize| catalog.channels[list[i]].key.clone();
        Place {
            first: key(0),
            prev: at.checked_sub(1).map(key),
            next: (at + 1 < list.len()).then(|| key(at + 1)),
            last: key(list.len() - 1),
        }
    }
}

/// While a favourite is dragged near the top or bottom of the list, scroll it,
/// faster the closer it gets.
fn scroll_near_edges(ui: &egui::Ui) {
    const EDGE: f32 = 40.0;
    if !egui::DragAndDrop::has_payload_of_type::<Lifted>(ui.ctx()) {
        return;
    }
    let Some(ptr) = ui.ctx().pointer_latest_pos() else { return };
    let view = ui.clip_rect();
    if !view.x_range().contains(ptr.x) {
        return;
    }
    let up = (view.top() + EDGE - ptr.y).clamp(0.0, EDGE);
    let down = (ptr.y - (view.bottom() - EDGE)).clamp(0.0, EDGE);
    if up > 0.0 || down > 0.0 {
        ui.scroll_with_delta(vec2(0.0, (up - down) * 0.4));
        ui.ctx().request_repaint();
    }
}

/// How much of a movie or episode was seen: while part of it was, a bar filling
/// `track` (a thin strip fills bottom up, a poster along its bottom edge); once all
/// of it was, a tick at the right of `row`.
fn watched_mark(ui: &egui::Ui, row: Rect, track: Rect, watched: Option<f32>) {
    let p = colors();
    let Some(f) = watched else { return };
    if f >= 1.0 {
        let r = Rect::from_center_size(pos2(row.right() - 18.0, row.center().y), vec2(14.0, 14.0));
        icons::paint(ui.painter(), r, Icon::Check, p.accent);
        return;
    }
    let (base, filled) = if track.height() > track.width() * 3.0 {
        (track, Rect::from_min_max(pos2(track.left(), track.bottom() - track.height() * f), track.right_bottom()))
    } else {
        let bar = Rect::from_min_max(pos2(track.left(), track.bottom() - 3.0), track.right_bottom());
        (bar, Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * f, bar.bottom())))
    };
    ui.painter().rect_filled(base, CornerRadius::same(2), p.hl_strong);
    ui.painter().rect_filled(filled, CornerRadius::same(2), p.accent);
}

/// The first row of the groups: everything the tab has.
/// The group of movies or series left part of the way through.
const CONTINUING: &str = "Continue watching";

impl App {
    /// How many movies or series (by the tab on screen) were left part of the way through.
    fn left_count(&self) -> usize {
        let movies = self.browse.tab == Tab::Movies;
        self.progress.left(&self.source_id()).iter().filter(|l| matches!(l, Left::Movie(_)) == movies).count()
    }
}

fn all_label(tab: Tab) -> &'static str {
    match tab {
        Tab::Movies => "All movies",
        Tab::Series => "All series",
        _ => "All channels",
    }
}

/// `hidden`: a group the viewer hid, showing while hidden groups do.
pub(super) fn group_row(ui: &mut egui::Ui, title: &str, count: usize, on: bool, hidden: bool) -> egui::Response {
    let p = colors();
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), metrics::GROUP_ROW), Sense::click());
    widgets::choice_named(&resp, &format!("{title}, {count}"), on);
    if on || resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(8), if on { p.hl_strong } else { p.hl });
    }
    if on {
        let bar = Rect::from_min_size(pos2(r.left(), r.center().y - 8.0), vec2(3.0, 16.0));
        ui.painter().rect_filled(bar, CornerRadius::same(2), p.accent);
    }
    let color = if hidden {
        p.faint
    } else if on {
        p.text
    } else {
        p.dim
    };
    let t = widgets::ellipsize(ui, title, typography::small_strong(), color, r.width() - 64.0);
    ui.painter().galley(pos2(r.left() + 12.0, r.center().y - t.size().y / 2.0), t, color);
    let count = if hidden { format!("hidden · {count}") } else { count.to_string() };
    ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, count, typography::meta(), p.faint);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A channel's number, logo, name and what's on now, across `rect`.
fn paint_channel(ui: &egui::Ui, rect: Rect, channel: &Channel, logo: Option<(egui::TextureId, egui::Vec2)>, now: Option<&Programme>) {
    let p = colors();
    let mut x = rect.left() + 6.0;
    let number = channel.number.map(|n| n.to_string()).unwrap_or_default();
    ui.painter().text(pos2(x + 24.0, rect.center().y), Align2::RIGHT_CENTER, number, typography::meta(), p.faint);
    x += 32.0;
    let logo_rect = Rect::from_min_size(pos2(x, rect.center().y - metrics::LOGO / 2.0), vec2(metrics::LOGO, metrics::LOGO));
    widgets::logo_tile(ui.painter(), logo_rect, &channel.name, logo.map(|t| t.0), logo.map(|t| t.1));
    x += metrics::LOGO + 11.0;
    let text_w = rect.right() - x - 34.0;
    let title = widgets::ellipsize(ui, &channel.name, typography::item(), p.text, text_w);
    let ty = if now.is_some() { rect.center().y - title.size().y + 1.0 } else { rect.center().y - title.size().y / 2.0 };
    ui.painter().galley(pos2(x, ty), title, p.text);
    if let Some(prog) = now {
        let sub = widgets::ellipsize(ui, &prog.title, typography::secondary(), p.dim, text_w);
        ui.painter().galley(pos2(x, rect.center().y + 2.0), sub, p.dim);
    }
}

/// How far the programme on now is (0 to 1): a ring around `center`.
fn progress_ring(painter: &egui::Painter, center: egui::Pos2, done: f32) {
    let p = colors();
    painter.circle_stroke(center, 8.0, Stroke::new(2.5, p.hl_strong));
    let pts: Vec<_> = (0..=24)
        .map(|i| -std::f32::consts::FRAC_PI_2 + done * std::f32::consts::TAU * i as f32 / 24.0)
        .map(|a| center + vec2(a.cos(), a.sin()) * 8.0)
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(2.5, p.accent)));
}

/// A favourite's row as a place to drop another: on its upper half before it, on
/// its lower half after it, with a line where it would go.
fn favorite_drop(ui: &egui::Ui, resp: &egui::Response, rect: Rect, key: &str, acts: &mut Vec<Act>) {
    resp.dnd_set_drag_payload(Lifted(key.to_string()));
    let after = ui.ctx().pointer_latest_pos().is_some_and(|ptr| ptr.y > rect.center().y);
    if let Some(held) = resp.dnd_hover_payload::<Lifted>()
        && held.0 != key
    {
        let y = if after { rect.bottom() } else { rect.top() };
        ui.painter().hline(rect.x_range().shrink(6.0), y, Stroke::new(2.0, colors().accent));
    }
    if let Some(held) = resp.dnd_release_payload::<Lifted>()
        && held.0 != key
    {
        acts.push(Act::MoveFavorite(held.0.clone(), key.to_string(), after));
    }
}

/// A channel's right-click menu: moving it among the favourites, and (un)marking it.
/// `alongside`: a live channel plays, which this one can be watched beside.
fn channel_menu(ui: &mut egui::Ui, key: &str, favorite: bool, alongside: bool, place: Option<&Place>, acts: &mut Vec<Act>) {
    if let Some(place) = place {
        let moves = [
            ("Move to the top", place.prev.as_ref().map(|_| (&place.first, false))),
            ("Move up", place.prev.as_ref().map(|k| (k, false))),
            ("Move down", place.next.as_ref().map(|k| (k, true))),
            ("Move to the bottom", place.next.as_ref().map(|_| (&place.last, true))),
        ];
        for (label, to) in moves {
            if let Some((target, after)) = to
                && ui.button(label).clicked()
            {
                acts.push(Act::MoveFavorite(key.to_string(), target.clone(), after));
                ui.close();
            }
        }
        ui.separator();
    }
    if ui.button(if favorite { "Remove from favorites" } else { "Add to favorites" }).clicked() {
        acts.push(Act::ToggleFavorite(key.to_string()));
        ui.close();
    }
    if alongside && ui.button("Watch alongside (multiview)").clicked() {
        acts.push(Act::AddTile(key.to_string()));
        ui.close();
    }
}
