//! The right column: what plays next, and places to go back to.

use crate::ui::*;

/// Height of a place to go back to, and of a song in the column.
pub(crate) const JUMP_H: f32 = 54.0;
const H: f32 = JUMP_H;

/// Where a row of "Up next" comes from, which decides what can be done with it.
#[derive(Clone, Copy, PartialEq)]
enum From {
    Queue(usize),
    List(usize),
    Similar(usize),
}

impl App {
    /// Whether the column shows: there's room for it, and it isn't switched off.
    pub(crate) fn has_column(&self) -> bool {
        // (The queue's own page says all of it.)
        self.show_queue && self.fit != Fit::Slim && self.route != Route::Queue
    }

    pub(crate) fn column(&mut self, ui: &mut Ui, rect: Rect) {
        let inner = Rect::from_min_max(rect.min + vec2(18.0, GAP), rect.max - vec2(14.0, 0.0));
        // Its heading, beside the window's buttons, leads to the whole queue.
        let g = ui.painter().layout_no_wrap("Up next".into(), heavy(18.0), TEXT);
        let cy = inner.top() + TOP_H / 2.0;
        let r = Rect::from_min_size(pos2(inner.left(), cy - g.size().y / 2.0), g.size());
        let resp = ui.interact(r.expand(6.0), Id::unique("up-next-head"), Sense::click());
        ui.painter().galley(r.min, g, TEXT);
        let t = hover_t(ui, resp.id, resp.hovered());
        if t > 0.0 {
            ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, TEXT.gamma_multiply(t)));
        }
        describe(&resp, "Open the queue");
        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Open the queue").clicked() {
            self.acts.push(Act::Go(Route::Queue));
        }

        // As many places as leave the queue most of the height. (Home has them if this doesn't.)
        let jump = self.home.as_ref().map(|h| self.jump_items(&h.jump)).unwrap_or_default();
        let room = ((inner.height() - 420.0) / (H + 8.0)).floor().clamp(0.0, 5.0) as usize;
        let n = if room < 2 { 0 } else { jump.len().min(room) };
        self.column_jumps = n > 0;
        let jump_h = if n > 0 { 46.0 + n as f32 * (H + 8.0) } else { 0.0 };
        let list = Rect::from_min_max(
            pos2(inner.left() - 8.0, inner.top() + TOP_H - 6.0),
            pos2(inner.right(), inner.bottom() - jump_h),
        );
        self.up_next(ui, list);
        if n > 0 {
            let top = inner.bottom() - jump_h;
            let head = pos2(inner.left(), top + 24.0);
            ui.painter().text(head, Align2::LEFT_CENTER, "Jump back in", heavy(18.0), TEXT);
            for (i, it) in jump.iter().take(n).enumerate() {
                let y = top + 46.0 + i as f32 * (H + 8.0);
                let r = Rect::from_min_size(pos2(inner.left() - 8.0, y), vec2(inner.width() + 8.0, H));
                self.jump_card(ui, r, it, tone().page);
            }
        }
    }

    /// A place to go back to, on a card of colour `fill`.
    pub(crate) fn jump_card(&mut self, ui: &mut Ui, r: Rect, it: &Shortcut, fill: Color32) {
        let id = Id::unique(("jump", &it.key));
        let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        describe(&resp, &it.title);
        let menu = id.with("menu");
        let open = resp.context_menu_opened() || egui::Popup::is_id_open(ui.ctx(), menu);
        let lit = ui.rect_contains_pointer(r) || open;
        let t = hover_t(ui, id, lit);
        ui.painter().rect_filled(r, R_CARD, lerp_color(fill, tone().raised, t));
        let a = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - 19.0), vec2(38.0, 38.0));
        let round = if it.key.starts_with("artist:") { 19 } else { R_ART };
        if it.key == "liked" {
            liked_art(ui.painter(), a, round);
        } else {
            art(ui, a, it.image.as_deref(), round, ic::NOTE);
        }
        let here = self.is_ctx(&it.key);
        let end = pos2(r.right() - 22.0, r.center().y);
        let x = a.right() + 11.0;
        text_pair(ui, pos2(x, r.center().y), end.x - 18.0 - x, &it.title, &it.subtitle, here);
        if here && !lit {
            playing_bars(ui, end, self.pb.playing);
        } else {
            let more = more_btn(ui, end, if lit { tone().dim } else { tone().faint }, id.with("more"));
            egui::Popup::menu(&more).id(menu).show(|ui| self.place_menu(ui, &it.key));
        }
        resp.context_menu(|ui| self.place_menu(ui, &it.key));
        if resp.clicked() {
            self.acts.extend(Route::from_key(&it.key).map(Act::Go));
        }
    }

    /// The song on now, then everything after it.
    fn up_next(&mut self, ui: &mut Ui, rect: Rect) {
        let queue = self.pb.queue.clone();
        let upcoming = self.pb.upcoming.clone();
        let autoplay = self.pb.autoplay.clone();
        let from = self.pb.context.as_deref().map(|k| self.context_title(k)).unwrap_or_default();
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).id_salt("up-next"), |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.y = 0.0;
            let out = egui::ScrollArea::vertical().id_salt("queue").auto_shrink([false, false]).show(ui, |ui| {
                if let Some(t) = self.pb.track.clone() {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::hover());
                    ui.painter().rect_filled(r, R_CARD, tone().raised);
                    song_line(ui, r, &t, true, 30.0);
                    playing_bars(ui, pos2(r.right() - 22.0, r.center().y), self.pb.playing);
                    ui.add_space(6.0);
                }
                if queue.is_empty() && upcoming.is_empty() && autoplay.is_empty() {
                    group(ui, "Nothing after this. Songs you add to the queue show up here.", None);
                    return;
                }
                if !queue.is_empty() {
                    if group(ui, "In your queue", Some("Clear")) {
                        self.acts.push(Act::Cmd(Cmd::ClearQueue));
                    }
                    let mut rows = Vec::with_capacity(queue.len());
                    let mut started = None;
                    for (i, t) in queue.iter().enumerate() {
                        let r = self.next_row(ui, t, From::Queue(i));
                        if r.drag_started() {
                            started = Some(i);
                        }
                        rows.push(r.rect);
                    }
                    if let Some((a, b)) = crate::ui::pages::reorder(ui, &rows, started, "up-next") {
                        self.move_queued(a, b);
                    }
                }
                if !upcoming.is_empty() {
                    let label = if from.is_empty() { "After that".to_owned() } else { format!("From {from}") };
                    group(ui, &label, None);
                    for (j, t) in upcoming.iter().enumerate() {
                        self.next_row(ui, t, From::List(j));
                    }
                }
                if !autoplay.is_empty() && (self.pb.radio || upcoming.is_empty()) {
                    group(ui, "Similar songs", None);
                    for (k, t) in autoplay.iter().enumerate() {
                        self.next_row(ui, t, From::Similar(k));
                    }
                }
                ui.add_space(10.0);
            });
            soft_edges(ui, &out);
        });
    }

    fn next_row(&mut self, ui: &mut Ui, t: &Track, from: From) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::hover());
        let (kind, i) = match from {
            From::Queue(i) => ("q", i),
            From::List(i) => ("n", i),
            From::Similar(i) => ("a", i),
        };
        let id = Id::unique(("up-next", kind, i));
        let sense = if kind == "q" { Sense::click_and_drag() } else { Sense::click() };
        let resp = ui.interact(rect, id, sense);
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let lit = (hover_ok(ui) && ui.rect_contains_pointer(rect)) || resp.context_menu_opened();
        hover_fill(ui, rect, id, lit, R_CARD, tone().page);
        // Buttons take the end of the row under the pointer.
        let up = lit && kind == "q" && i > 0;
        song_line(
            ui,
            rect,
            t,
            false,
            if up {
                58.0
            } else if lit && kind != "a" {
                32.0
            } else {
                0.0
            },
        );
        let at = |n: f32| pos2(rect.right() - 22.0 - n * 28.0, rect.center().y);
        if lit && kind != "a" {
            let tip = if kind == "q" { "Remove from queue" } else { "Skip this one" };
            if icon_btn(ui, at(0.0), 28.0, ic::CLOSE, 9.5, false, tip, id.with("x")).clicked() {
                self.acts.push(Act::Cmd(if kind == "q" { Cmd::Dequeue(i) } else { Cmd::RemoveNext(i) }));
            }
        }
        if up && icon_btn(ui, at(1.0), 28.0, ic::UP, 10.0, false, "Move to top", id.with("up")).clicked() {
            self.acts.push(Act::Cmd(Cmd::QueueTop(i)));
        }
        let play = match from {
            From::Queue(i) => Act::Cmd(Cmd::JumpQueue(i)),
            From::List(i) => Act::Cmd(Cmd::JumpNext(i)),
            From::Similar(_) => Act::Play { key: "radio".into(), tracks: vec![t.clone()], index: 0 },
        };
        let mut play = Some(play);
        if resp.double_clicked() {
            self.acts.extend(play.take());
        }
        let last = self.pb.queue.len();
        resp.context_menu(|ui| {
            let mut out = None;
            if menu_item(ui, ic::PLAY, "Play now").clicked() {
                out = play.take();
            }
            let mut item = |ui: &mut Ui, show: bool, glyph: &str, label: &str, cmd: Cmd| {
                if show && menu_item(ui, glyph, label).clicked() {
                    out = Some(Act::Cmd(cmd));
                }
            };
            match from {
                From::Queue(i) => {
                    item(ui, i > 0, ic::UP, "Move to top", Cmd::QueueTop(i));
                    item(ui, i > 0, ic::UP, "Move up", Cmd::QueueMove(i, false));
                    item(ui, i + 1 < last, ic::DOWN, "Move down", Cmd::QueueMove(i, true));
                    item(ui, true, ic::CLOSE, "Remove from queue", Cmd::Dequeue(i));
                }
                From::List(i) => {
                    item(ui, true, ic::QUEUE, "Play next", Cmd::PlayNext(t.clone()));
                    item(ui, true, ic::CLOSE, "Skip this one", Cmd::RemoveNext(i));
                }
                From::Similar(_) => item(ui, true, ic::ADD, "Add to queue", Cmd::Enqueue(t.clone())),
            }
            if let Some(a) = out {
                self.acts.push(a);
                ui.close();
            }
            self.go_menu_items(ui, t);
        });
        resp
    }
}

/// A quiet label over some rows, with an action at its end. Returns whether that was clicked.
fn group(ui: &mut Ui, label: &str, act: Option<&str>) -> bool {
    let w = ui.available_width();
    let g = wrap_galley(ui, label, semi(12.5), tone().dim, w - 16.0 - if act.is_some() { 50.0 } else { 0.0 }, 3);
    let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y + 16.0), Sense::hover());
    ui.painter().galley(pos2(r.left() + 8.0, r.bottom() - 6.0 - g.size().y), g, TEXT);
    let Some(act) = act else { return false };
    let r = Rect::from_min_max(pos2(r.right() - 54.0, r.top() + 4.0), r.max);
    let resp = ui.interact(r, Id::unique(("group", label)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let col = lerp_color(tone().dim, TEXT, hover_t(ui, resp.id, resp.hovered()));
    ui.painter().text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, act, semi(12.5), col);
    describe(&resp, act);
    resp.clicked()
}

/// A song's cover, title and artists; `end` is left free at the right.
fn song_line(ui: &Ui, r: Rect, t: &Track, now: bool, end: f32) {
    let a = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - 19.0), vec2(38.0, 38.0));
    art(ui, a, t.image(64).as_deref(), R_ART, ic::NOTE);
    let x = a.right() + 11.0;
    text_pair(ui, pos2(x, r.center().y), r.right() - 10.0 - end - x, &t.name, &t.artist_line(), now);
}

/// A title and the line under it, centred on `at`; `now` marks what's playing.
pub(crate) fn text_pair(ui: &Ui, at: Pos2, w: f32, title: &str, sub: &str, now: bool) {
    let col = if now { tone().live } else { TEXT };
    let g = line_galley(ui, title, semi(13.5), col, w);
    if sub.is_empty() {
        ui.painter().galley(pos2(at.x, at.y - g.size().y / 2.0), g, col);
        return;
    }
    let (y1, y2) = two_lines(at.y, 13.5, 12.0);
    ui.painter().galley(pos2(at.x, y1), g, col);
    let g = line_galley(ui, sub, body(12.0), tone().dim, w);
    ui.painter().galley(pos2(at.x, y2), g, TEXT);
}
