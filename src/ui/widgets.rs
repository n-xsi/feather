//! Small drawing helpers and widgets shared by the whole interface.

use crate::ui::*;

pub(crate) fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// "1 song", "2 songs".
pub(crate) fn plural(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

pub(crate) fn line_galley(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<Galley> {
    if crate::ui::bidi::is_rtl(text) {
        let text = fit_rtl(ui, text, &font, max_w);
        return ui.painter().layout_job(crate::ui::bidi::job(&text, font, color));
    }
    let mut job = crate::ui::bidi::job(text, font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: max_w.max(8.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

pub(crate) fn wrap_galley(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32, rows: usize) -> Arc<Galley> {
    if crate::ui::bidi::has_rtl(text) {
        // Wrap in reading order, then lay each row out in drawing order.
        let mut job = LayoutJob::default();
        for (i, row) in rtl_rows(ui, text, &font, max_w, rows).iter().enumerate() {
            if i > 0 {
                job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), color));
            }
            crate::ui::bidi::push(&mut job, &fit_rtl(ui, row, &font, max_w), font.clone(), color);
        }
        return ui.painter().layout_job(job);
    }
    let mut job = LayoutJob::simple(text.to_owned(), font, color, max_w.max(8.0));
    job.wrap.max_rows = rows;
    job.wrap.overflow_character = Some('…');
    ui.painter().layout_job(job)
}

pub(crate) fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter().layout_job(crate::ui::bidi::job(text, font, TEXT)).size().x
}

/// As much of a line of right-to-left text as fits in `max_w`. It's cut where it ends, on the left.
fn fit_rtl(ui: &Ui, text: &str, font: &FontId, max_w: f32) -> String {
    if text_width(ui, text, font.clone()) <= max_w {
        return text.to_owned();
    }
    let cut: Vec<String> = text.char_indices().map(|(i, _)| format!("{}…", text[..i].trim_end())).collect();
    let n = cut.partition_point(|s| text_width(ui, s, font.clone()) <= max_w);
    cut[n.saturating_sub(1)].clone()
}

/// Rows of right-to-left text, wrapped to `max_w`, each in reading order.
pub(crate) fn rtl_rows(ui: &Ui, text: &str, font: &FontId, max_w: f32, rows: usize) -> Vec<String> {
    crate::ui::bidi::rows(text, max_w, rows.max(1), |s| {
        ui.painter().layout_job(crate::ui::bidi::job(s, font.clone(), TEXT)).size().x
    })
}

/// Largest of a few heading sizes at which `text` fits on one line.
pub(crate) fn fit_title(ui: &Ui, text: &str, max_w: f32, start: f32) -> f32 {
    let mut s = start;
    while s > 24.0 && text_width(ui, text, heavy(s)) > max_w {
        s -= 8.0;
    }
    s
}

/// Where two lines of text in these sizes go to be centred on `cy`: the top of each.
pub(crate) fn two_lines(cy: f32, first: f32, second: f32) -> (f32, f32) {
    // Figtree's line height.
    let (a, b) = (first * 1.2, second * 1.2);
    let top = cy - (a + b + 1.0) / 2.0;
    (top, top + a + 1.0)
}

/// False while the wheel is moving content, so rows don't flash their hover colour as they
/// slide under a still cursor, while something is being dragged over them, and while the pointer
/// is on something that covers them.
pub(crate) fn hover_ok(ui: &Ui) -> bool {
    !ui.ctx().data(|d| d.get_temp::<bool>(Id::unique("resona-no-hover")).unwrap_or(false))
}

/// How much something is lit by the pointer, 0..1: it fades in and out in a moment.
pub(crate) fn hover_t(ui: &Ui, id: Id, on: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id.with("hover"), on, 0.12)
}

/// The background of a row or card under the pointer.
pub(crate) fn hover_fill(ui: &Ui, rect: Rect, id: Id, on: bool, r: u8, fill: Color32) {
    let t = hover_t(ui, id, on);
    if t > 0.0 {
        ui.painter().rect_filled(rect, r, fill.gamma_multiply(t));
    }
}

/// Says what a drawn button is, for screen readers.
pub(crate) fn describe(resp: &Response, label: &str) {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, resp.enabled(), label));
}

/// Snap a rect to physical pixels so images are sampled 1:1.
pub(crate) fn snap(ui: &Ui, r: Rect) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let f = |v: f32| (v * ppp).round() / ppp;
    Rect::from_min_max(pos2(f(r.min.x), f(r.min.y)), pos2(f(r.max.x), f(r.max.y)))
}

/// Texture for `url` scaled for drawing `points` wide, plus a 0..1 fade-in factor: art that
/// was still loading when first asked for fades in instead of popping.
pub(crate) fn art_texture(ui: &Ui, url: &str, points: f32) -> Option<(egui::load::SizedTexture, f32)> {
    let ctx = ui.ctx();
    let uri = crate::art::art_uri(url, points * ctx.pixels_per_point());
    crate::art::touch(&uri);
    let key = Id::unique(("art-fade", &uri));
    match ctx.try_load_texture(&uri, egui::TextureOptions::LINEAR, egui::SizeHint::default()) {
        Ok(egui::load::TexturePoll::Ready { texture }) => {
            let now = ctx.input(|i| i.time);
            let a = match ctx.data(|d| d.get_temp::<f64>(key)) {
                Some(t) if t < 0.0 => {
                    ctx.data_mut(|d| d.insert_temp(key, now));
                    0.0
                }
                Some(t) => ((now - t) / 0.2).clamp(0.0, 1.0) as f32,
                None => 1.0,
            };
            if a < 1.0 {
                ctx.request_repaint();
            }
            Some((texture, a * a * (3.0 - 2.0 * a)))
        }
        Ok(_) => {
            ctx.data_mut(|d| {
                if d.get_temp::<f64>(key).is_none() {
                    d.insert_temp(key, -1.0f64);
                }
            });
            None
        }
        Err(_) => None,
    }
}

/// Start loading art that's about to scroll into view.
pub(crate) fn prefetch(ui: &Ui, url: &str, points: f32) {
    let _ = art_texture(ui, url, points);
}

/// UV rect that crops a texture to fill `rect` (like CSS object-fit: cover).
pub(crate) fn cover_uv(size: Vec2, rect: Rect) -> Rect {
    let ta = size.x / size.y.max(1.0);
    let ra = rect.width() / rect.height().max(1.0);
    if ta > ra {
        let w = ra / ta;
        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ta / ra;
        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
    }
}

pub(crate) fn paint_texture(ui: &Ui, rect: Rect, tex: egui::load::SizedTexture, r: u8, alpha: f32) {
    egui::Image::from_texture(tex)
        .corner_radius(r)
        .uv(cover_uv(tex.size, rect))
        .tint(Color32::from_white_alpha((alpha * 255.0).round() as u8))
        .paint_at(ui, rect);
}

/// Cover art with a placeholder underneath while it loads.
pub(crate) fn art(ui: &Ui, rect: Rect, url: Option<&str>, r: u8, glyph: &str) {
    art_for(ui, rect, url, r, glyph, rect.width());
}

/// Like `art`, for a rect that grows and shrinks: the picture is loaded once, for `points` wide.
pub(crate) fn art_for(ui: &Ui, rect: Rect, url: Option<&str>, r: u8, glyph: &str, points: f32) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let rect = if points == rect.width() { snap(ui, rect) } else { rect };
    let tex = url.and_then(|u| art_texture(ui, u, points));
    let alpha = tex.as_ref().map(|t| t.1).unwrap_or(0.0);
    if alpha < 1.0 {
        ui.painter().rect_filled(rect, r, tone().raised);
        if !glyph.is_empty() {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icon((rect.height() * 0.3).max(10.0)),
                tone().faint,
            );
        }
    }
    if let Some((t, a)) = tex {
        paint_texture(ui, rect, t, r, a);
    }
}

/// `art` that dissolves into the next picture when `url` changes.
pub(crate) fn art_dissolve(ui: &Ui, rect: Rect, url: Option<&str>, r: u8, glyph: &str, id: Id) {
    #[derive(Clone, Default)]
    struct Shown {
        url: Option<String>,
        before: Option<String>,
        at: f64,
    }
    let now = ui.input(|i| i.time);
    let mut s = ui.data(|d| d.get_temp::<Shown>(id)).unwrap_or_else(|| Shown {
        url: url.map(str::to_owned),
        at: -1.0,
        ..Default::default()
    });
    // The old one stays until the next has loaded.
    if s.url.as_deref() != url && url.is_none_or(|u| art_texture(ui, u, rect.width()).is_some()) {
        s = Shown { url: url.map(str::to_owned), before: s.url, at: now };
    }
    let t = ((now - s.at) / 0.22).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        art(ui, rect, s.before.as_deref(), r, glyph);
        if let Some((tex, a)) = s.url.as_deref().and_then(|u| art_texture(ui, u, rect.width())) {
            paint_texture(ui, snap(ui, rect), tex, r, a * smooth(t));
        }
        ui.ctx().request_repaint();
    } else {
        art(ui, rect, s.url.as_deref(), r, glyph);
    }
    ui.data_mut(|d| d.insert_temp(id, s));
}

/// Just the image, nothing while it loads.
pub(crate) fn art_image(ui: &Ui, rect: Rect, url: &str, r: u8) {
    let rect = snap(ui, rect);
    if let Some((t, a)) = art_texture(ui, url, rect.width()) {
        paint_texture(ui, rect, t, r, a);
    }
}

/// Eased fade between `bg` and transparent across `r`. `horizontal` fades along x;
/// `solid_at_end` puts the solid colour on the right (or bottom) edge.
pub(crate) fn fade(p: &Painter, r: Rect, bg: Color32, horizontal: bool, solid_at_end: bool) {
    let steps = 16u32;
    let mut m = egui::Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let k = if solid_at_end { t } else { 1.0 - t };
        let c = bg.gamma_multiply(k * k * (3.0 - 2.0 * k));
        let (a, b) = if horizontal {
            let x = egui::lerp(r.left()..=r.right(), t);
            (pos2(x, r.top()), pos2(x, r.bottom()))
        } else {
            let y = egui::lerp(r.top()..=r.bottom(), t);
            (pos2(r.left(), y), pos2(r.right(), y))
        };
        m.colored_vertex(a, c);
        m.colored_vertex(b, c);
        if i > 0 {
            let n = i * 2;
            m.add_triangle(n - 2, n - 1, n);
            m.add_triangle(n - 1, n + 1, n);
        }
    }
    p.add(m);
}

pub(crate) fn spaced(ui: &Ui, text: &str, font: FontId, col: Color32, spacing: f32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat { font_id: font, color: col, extra_letter_spacing: spacing, ..Default::default() },
    );
    ui.painter().layout_job(job)
}

/// A page's or list's title, shortened to `rows` lines. Returns the height it used.
pub(crate) fn title(ui: &Ui, pos: Pos2, text: &str, size: f32, max_w: f32, rows: usize) -> f32 {
    let g = wrap_galley(ui, text, heavy(size), TEXT, max_w, rows);
    let h = g.size().y;
    // Big letters start a little to the right of small ones.
    ui.painter().galley(pos2(pos.x - size * 0.04, pos.y), g, TEXT);
    h
}

/// The title at the top of a page.
pub(crate) fn page_title(ui: &mut Ui, text: &str) {
    let w = ui.available_width();
    let h = title(ui, ui.cursor().min, text, 30.0, w, 1);
    ui.allocate_space(vec2(w, h));
    ui.add_space(20.0);
}

/// A quiet label over a group in a menu.
pub(crate) fn small_label(ui: &mut Ui, t: &str) {
    let g = ui.painter().layout_no_wrap(t.to_owned(), semi(12.0), tone().faint);
    let w = menu_row_width(ui, g.size().x + 20.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
    ui.painter().galley(pos2(r.left() + 10.0, r.center().y - g.size().y / 2.0), g, TEXT);
}

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    /// The main thing to do here. At most one on a page.
    Main,
    /// Anything else.
    Soft,
}

/// What's drawn before a button's label.
#[derive(Clone, Copy)]
pub(crate) enum Mark {
    None,
    /// Play, or pause while playing.
    Play(bool),
}

/// A button filling `rect`.
pub(crate) fn button(ui: &mut Ui, rect: Rect, mark: Mark, label: &str, look: Look, id: Id) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    paint_button(ui, resp, mark, label, look, true)
}

/// How wide a button with this label likes to be.
pub(crate) fn button_w(ui: &Ui, mark: Mark, label: &str) -> f32 {
    let mark = if matches!(mark, Mark::None) { 0.0 } else { 24.0 };
    (text_width(ui, label, semi(13.5)) + 32.0 + mark).max(64.0)
}

/// A button as wide as its label, placed by the layout.
pub(crate) fn btn(ui: &mut Ui, label: &str, look: Look, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (_, resp) = ui.allocate_exact_size(vec2(button_w(ui, Mark::None, label), 36.0), sense);
    paint_button(ui, resp, Mark::None, label, look, enabled)
}

fn paint_button(ui: &Ui, resp: Response, mark: Mark, label: &str, look: Look, enabled: bool) -> Response {
    let (t, rect) = (tone(), resp.rect);
    let (rest, hot, ink) = match look {
        _ if !enabled => (t.hover, t.hover, t.faint),
        Look::Main => (TEXT, Color32::WHITE, INK),
        Look::Soft => (t.raised, t.lifted, TEXT),
    };
    let mut fill = lerp_color(rest, hot, hover_t(ui, resp.id, enabled && resp.hovered()));
    if enabled && resp.is_pointer_button_down_on() {
        fill = lerp_color(fill, t.page, 0.18);
    }
    let p = ui.painter();
    p.rect_filled(rect, if rect.height() > 40.0 { R_CARD } else { R_CTRL }, fill);
    let g = p.layout_no_wrap(label.to_owned(), semi(if rect.height() > 40.0 { 14.5 } else { 13.5 }), ink);
    let mark_w = if matches!(mark, Mark::None) { 0.0 } else { 24.0 };
    let x = rect.center().x - (g.size().x + mark_w) / 2.0;
    let c = pos2(x + 7.0, rect.center().y);
    match mark {
        Mark::None => {}
        Mark::Play(playing) => play_glyph(p, c, 11.0, playing, ink),
    }
    p.galley(pos2(x + mark_w, rect.center().y - g.size().y / 2.0), g, ink);
    describe(&resp, label);
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

/// A round button showing only an icon, `d` wide, with a circle behind it under the pointer. `on`
/// marks what it stands for as switched on.
pub(crate) fn icon_btn(ui: &mut Ui, c: Pos2, d: f32, glyph: &str, size: f32, on: bool, tip: &str, id: Id) -> Response {
    let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(d)), id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    if t > 0.0 {
        ui.painter().circle_filled(c, d / 2.0, tone().raised.gamma_multiply(t));
    }
    let col = lerp_color(if on { TEXT } else { tone().dim }, TEXT, t);
    ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(size), col);
    describe(&resp, tip);
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip)
}

/// Three dots that open a menu. Shown in `rest` until pointed at.
pub(crate) fn more_btn(ui: &mut Ui, c: Pos2, rest: Color32, id: Id) -> Response {
    let resp = ui.interact(Rect::from_center_size(c, vec2(30.0, 30.0)), id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    if t > 0.0 {
        ui.painter().circle_filled(c, 15.0, tone().lifted.gamma_multiply(t));
    }
    let col = lerp_color(rest, TEXT, t);
    for dx in [-5.0, 0.0, 5.0] {
        ui.painter().circle_filled(c + vec2(dx, 0.0), 1.5, col);
    }
    describe(&resp, "More");
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Tabs as plain words, with a line that slides to the one that's open. Returns the index clicked.
/// They wrap where the page is too narrow for them.
pub(crate) fn tabs(ui: &mut Ui, labels: &[&str], selected: usize, salt: &str) -> Option<usize> {
    const ROW: f32 = 36.0;
    let w = ui.available_width();
    let mut at = Vec::with_capacity(labels.len());
    let (mut x, mut row) = (0.0, 0.0);
    for label in labels {
        let g = ui.painter().layout_no_wrap((*label).to_owned(), semi(15.0), TEXT);
        if x > 0.0 && x + g.size().x > w {
            (x, row) = (0.0, row + ROW);
        }
        at.push((vec2(x, row), g.size()));
        x += g.size().x + 26.0;
    }
    let (bar, _) = ui.allocate_exact_size(vec2(w, row + ROW), Sense::hover());
    let mut out = None;
    for (i, (label, (offset, size))) in labels.iter().zip(&at).enumerate() {
        let r = Rect::from_min_size(bar.min + *offset, vec2(size.x, ROW));
        let id = Id::unique((salt, i));
        let resp = ui.interact(r.expand2(vec2(8.0, 0.0)), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = if i == selected { 1.0 } else { hover_t(ui, id, resp.hovered()) };
        let col = lerp_color(tone().dim, TEXT, lit);
        ui.painter().text(pos2(r.left(), r.center().y - 2.0), Align2::LEFT_CENTER, *label, semi(15.0), col);
        describe(&resp, label);
        if resp.clicked() && i != selected {
            out = Some(i);
        }
    }
    if let Some((offset, size)) = at.get(selected) {
        // Slides along its own row only.
        let id = Id::unique((salt, "line", offset.y as i32));
        let x = ui.ctx().animate_value_with_time(id.with("x"), offset.x, 0.16);
        let w = ui.ctx().animate_value_with_time(id.with("w"), size.x, 0.16);
        let line = Rect::from_min_size(bar.min + vec2(x, offset.y + ROW - 4.0), vec2(w, 2.0));
        ui.painter().rect_filled(line, 1, TEXT);
    }
    out
}

/// A button showing one of several choices, which opens the rest as a menu. Returns whether
/// another one was picked.
pub(crate) fn choice<T: Copy + PartialEq>(ui: &mut Ui, cur: &mut T, all: &[(T, &str)]) -> bool {
    let label = all.iter().find(|(v, _)| v == cur).map_or("", |(_, l)| *l);
    // As wide as its longest choice, so it stays put when that changes.
    let w = all.iter().map(|(_, l)| text_width(ui, l, semi(13.5))).fold(0.0, f32::max) + 50.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let fill = lerp_color(tone().raised, tone().lifted, hover_t(ui, resp.id, resp.hovered()));
    ui.painter().rect_filled(r, R_CTRL, fill);
    ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::LEFT_CENTER, label, semi(13.5), TEXT);
    let arrow = pos2(r.right() - 17.0, r.center().y + 1.0);
    ui.painter().text(arrow, Align2::CENTER_CENTER, ic::DOWN, icon(9.0), tone().dim);
    describe(&resp, label);
    let mut picked = false;
    egui::Popup::menu(&resp).show(|ui| {
        for (v, l) in all {
            if menu_item(ui, if v == cur { ic::CHECK } else { "" }, l).clicked() {
                picked = v != cur;
                *cur = *v;
                ui.close();
            }
        }
    });
    let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
    picked
}

/// Words that act, underlined under the pointer.
pub(crate) fn link(ui: &mut Ui, label: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), semi(13.0), TEXT);
    let (rect, resp) = ui.allocate_exact_size(g.size(), Sense::click());
    let col = if resp.hovered() { TEXT } else { tone().dim };
    ui.painter().text(rect.left_top(), Align2::LEFT_TOP, label, semi(13.0), col);
    if resp.hovered() {
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, col));
    }
    describe(&resp, label);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// The mark: a record. In the colour of what's playing, with the frame showing through its hole.
pub(crate) fn mark(p: &Painter, c: Pos2, r: f32, hole: Color32) {
    let col = tone().live;
    p.circle_filled(c, r, col);
    p.circle_filled(c, r * 0.80, lerp_color(col, hole, 0.16));
    p.circle_filled(c, r * 0.34, hole);
}

/// Liked Songs' cover, where there's only room for a heart.
pub(crate) fn liked_art(p: &Painter, rect: Rect, r: u8) {
    p.rect_filled(rect, r, tone().lifted);
    p.text(rect.center(), Align2::CENTER_CENTER, ic::HEART_FILL, icon(rect.height() * 0.4), TEXT);
}

pub(crate) fn play_glyph(p: &Painter, c: Pos2, s: f32, playing: bool, col: Color32) {
    if playing {
        let bw = s * 0.32;
        let gap = s * 0.3;
        for dx in [-(gap / 2.0 + bw / 2.0), gap / 2.0 + bw / 2.0] {
            p.rect_filled(Rect::from_center_size(c + vec2(dx, 0.0), vec2(bw, s * 1.1)), 1.5, col);
        }
    } else {
        let pts = vec![c + vec2(-s * 0.38, -s * 0.58), c + vec2(-s * 0.38, s * 0.58), c + vec2(s * 0.62, 0.0)];
        p.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
    }
}

pub(crate) fn spinner(p: &Painter, c: Pos2, r: f32, t: f64, col: Color32) {
    let start = (t * 6.0) as f32;
    let pts: Vec<Pos2> = (0..=20)
        .map(|i| {
            let a = start + i as f32 / 20.0 * std::f32::consts::PI * 1.4;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
}

/// Bars that dance while a song plays (`t` is the time), and rest while it's paused.
pub(crate) fn eq_bars(p: &Painter, c: Pos2, t: Option<f64>) {
    for (i, (speed, ph)) in [(6.1f64, 0.0f64), (7.9, 1.7), (5.3, 3.1), (7.1, 4.4)].iter().enumerate() {
        let level = t.map_or(0.12, |t| ((t * speed + ph).sin() * 0.5 + 0.5) as f32);
        let h = 3.0 + 9.0 * level;
        let x = c.x - 6.0 + i as f32 * 4.0;
        p.rect_filled(Rect::from_center_size(pos2(x, c.y), vec2(2.0, h)), 1.0, tone().live);
    }
}

/// `eq_bars` for the song on now, moving only while it plays.
pub(crate) fn playing_bars(ui: &Ui, c: Pos2, playing: bool) {
    eq_bars(ui.painter(), c, playing.then(|| ui.input(|i| i.time)));
    if playing {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
}

/// The round play or pause button over a cover.
pub(crate) fn play_dot(ui: &mut Ui, c: Pos2, d: f32, playing: bool, id: Id) -> Response {
    let resp = ui.interact(Rect::from_center_size(c, vec2(d, d)), id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    ui.painter().circle_filled(c, d / 2.0 + t, lerp_color(TEXT, Color32::WHITE, t));
    play_glyph(ui.painter(), c, d * 0.3, playing, INK);
    describe(&resp, if playing { "Pause" } else { "Play" });
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Width for a menu row: just its content while egui measures the menu (its sizing pass),
/// then the menu's full width, so every row's highlight lines up.
pub(crate) fn menu_row_width(ui: &Ui, content: f32) -> f32 {
    if ui.is_sizing_pass() { content } else { ui.available_width().max(content) }
}

pub(crate) fn menu_item(ui: &mut Ui, glyph: &str, label: &str) -> Response {
    menu_row(ui, Some(glyph), label)
}

/// A menu row without an icon, for lists of names.
pub(crate) fn menu_name(ui: &mut Ui, name: &str) -> Response {
    menu_row(ui, None, name)
}

fn menu_row(ui: &mut Ui, glyph: Option<&str>, label: &str) -> Response {
    let g = line_galley(ui, label, body(13.5), TEXT, 240.0);
    let x = if glyph.is_some() { 38.0 } else { 12.0 };
    let w = menu_row_width(ui, x + g.size().x + 20.0);
    ui.spacing_mut().item_spacing.y = 1.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 7, tone().lifted);
    }
    if let Some(glyph) = glyph {
        let col = if resp.hovered() { TEXT } else { tone().dim };
        ui.painter().text(pos2(rect.left() + 19.0, rect.center().y), Align2::CENTER_CENTER, glyph, icon(13.0), col);
    }
    ui.painter().galley(pos2(rect.left() + x, rect.center().y - g.size().y / 2.0), g, TEXT);
    describe(&resp, label);
    resp
}

/// A menu row that opens another menu beside it.
pub(crate) fn sub_menu(ui: &mut Ui, glyph: &str, label: &str, add: impl FnOnce(&mut Ui)) {
    let resp = menu_item(ui, glyph, label);
    let open = egui::containers::menu::SubMenu::new().show(ui, &resp, add).is_some();
    let arrow = Rect::from_center_size(resp.rect.right_center() - vec2(10.0, 0.0), vec2(12.0, 14.0));
    let col = if open { TEXT } else { tone().dim };
    ui.painter().add(egui::containers::menu::SubMenuButton::arrow_shape(arrow, col));
}

/// Two columns of dots: the handle of a row that can be dragged.
pub(crate) fn drag_dots(p: &Painter, c: Pos2, col: Color32) {
    for dx in [-2.5, 2.5] {
        for dy in [-5.0, 0.0, 5.0] {
            p.circle_filled(c + vec2(dx, dy), 1.3, col);
        }
    }
}

/// A text field with a magnifier, and a cross that empties it.
/// Soft edges for a list that scrolls on the frame itself: where there's more, it fades out.
pub(crate) fn soft_edges<R>(ui: &Ui, out: &egui::scroll_area::ScrollAreaOutput<R>) {
    const FADE: f32 = 26.0;
    let (r, y) = (out.inner_rect, out.state.clamped_offset().y);
    let below = out.content_size.y - r.height() - y;
    let edge = |r: Rect, more: f32, at_end: bool| {
        if more > 0.5 {
            let back = frame_at(ui.ctx().content_rect(), r.center());
            fade(ui.painter(), r, back.gamma_multiply((more / FADE).min(1.0)), false, at_end);
        }
    };
    edge(Rect::from_min_size(r.min, vec2(r.width(), FADE)), y, false);
    edge(Rect::from_min_max(pos2(r.left(), r.bottom() - FADE), r.max), below, true);
}

pub(crate) fn search_field(
    ui: &mut Ui,
    text: &mut String,
    id: &str,
    hint: &str,
    w: f32,
    h: f32,
    focus: bool,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let id = Id::unique(("search_field", id));
    let focused = ui.memory(|m| m.has_focus(id));
    field_back(ui, rect, id, focused, if h > 36.0 { R_CARD } else { R_CTRL });
    let mark = pos2(rect.left() + h * 0.46, rect.center().y);
    ui.painter().text(mark, Align2::CENTER_CENTER, ic::SEARCH, icon(h * 0.36), tone().dim);
    let clear = !text.is_empty();
    let font = typed(text, if h > 36.0 { 14.5 } else { 13.5 });
    let right = rect.right() - if clear { 34.0 } else { 12.0 };
    let inner = Rect::from_min_max(pos2(rect.left() + h * 0.88, rect.top()), pos2(right, rect.bottom()));
    let edit = egui::TextEdit::singleline(text)
        .id(id)
        .hint_text(egui::RichText::new(hint).color(tone().dim))
        .frame(Frame::NONE)
        .font(font)
        .text_color(TEXT)
        .align(Align2::LEFT_CENTER)
        .desired_width(inner.width());
    let mut resp = put(ui, inner, edit);
    if clear {
        let c = pos2(rect.right() - 19.0, rect.center().y);
        if icon_btn(ui, c, 26.0, ic::CLOSE, 9.0, false, "Clear", id.with("clear")).clicked() {
            text.clear();
            resp.mark_changed();
            resp.request_focus();
        }
    }
    if focus {
        resp.request_focus();
    }
    resp
}

/// A plain text field for codes and keys; `secret` hides what's typed.
pub(crate) fn plain_field(ui: &mut Ui, text: &mut String, hint: &str, w: f32, secret: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
    let id = ui.scope_id().with(("field", hint));
    let focused = ui.memory(|m| m.has_focus(id));
    field_back(ui, rect, id, focused, R_CTRL);
    let inner = rect.shrink2(vec2(12.0, 0.0));
    let edit = egui::TextEdit::singleline(text)
        .id(id)
        .password(secret)
        .hint_text(egui::RichText::new(hint).font(body(13.5)).color(tone().dim))
        .frame(Frame::NONE)
        .font(FontId::monospace(13.0))
        .text_color(TEXT)
        .align(Align2::LEFT_CENTER)
        .desired_width(inner.width());
    put(ui, inner, edit)
}

/// Like `ui.put`, without moving where the next widget goes.
fn put(ui: &mut Ui, r: Rect, edit: egui::TextEdit) -> Response {
    ui.new_child(egui::UiBuilder::new().max_rect(r)).put(r, edit)
}

fn field_back(ui: &Ui, rect: Rect, id: Id, focused: bool, r: u8) {
    let t = hover_t(ui, id, focused || ui.rect_contains_pointer(rect));
    ui.painter().rect_filled(rect, r, lerp_color(tone().raised, tone().lifted, t * 0.6));
    if focused {
        ui.painter().rect_stroke(rect, r, Stroke::new(1.5, tone().dim), egui::StrokeKind::Inside);
    }
}

/// What to say where there's nothing: what's missing, and how to change that.
pub(crate) fn empty(ui: &mut Ui, what: &str, how: &str) {
    ui.add_space(8.0);
    ui.label(wrap_galley(ui, what, semi(16.0), TEXT, ui.available_width(), 2));
    if !how.is_empty() {
        ui.add_space(2.0);
        ui.scope(|ui| {
            ui.set_max_width(520.0);
            ui.add(egui::Label::new(egui::RichText::new(how).font(body(14.0)).color(tone().dim)).wrap());
        });
    }
}

/// Stands in for something that's loading: a shape in its place, breathing slowly.
pub(crate) fn bone(ui: &Ui, rect: Rect, r: u8) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let t = ui.input(|i| i.time);
    let level = 0.7 + 0.3 * (t * 2.4 - rect.left() as f64 * 0.003).sin() as f32;
    ui.painter().rect_filled(rect, r, tone().raised.gamma_multiply(level));
    ui.ctx().request_repaint_after(Duration::from_millis(50));
}

/// `n` song rows that are loading.
pub(crate) fn bone_rows(ui: &mut Ui, n: usize) {
    let w = ui.available_width();
    for i in 0..n {
        let (r, _) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
        let x = r.left() + 56.0;
        let share = [0.34, 0.26, 0.40, 0.22, 0.30][i % 5];
        bone(ui, Rect::from_min_size(pos2(x, r.center().y - 15.0), vec2(w * share, 12.0)), 6);
        bone(ui, Rect::from_min_size(pos2(x, r.center().y + 5.0), vec2(w * share * 0.6, 10.0)), 5);
    }
}

/// Rows of cards that are loading.
pub(crate) fn bone_cards(ui: &mut Ui, rows: usize) {
    let (n, cw, gap) = App::shelf_layout(ui);
    for _ in 0..rows {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), cw + 60.0), Sense::hover());
        for i in 0..n {
            let at = r.min + vec2(i as f32 * (cw + gap), 0.0);
            bone(ui, Rect::from_min_size(at, vec2(cw, cw)), R_CARD);
            bone(ui, Rect::from_min_size(at + vec2(0.0, cw + 12.0), vec2(cw * 0.7, 12.0)), 6);
        }
    }
}

/// Cover the corners outside a rounded rect, where a picture reaches its edges. `back` is the
/// colour behind the rect at a point.
pub(crate) fn round_corners(p: &Painter, rect: Rect, r: f32, back: impl Fn(Pos2) -> Color32) {
    const STEPS: u32 = 10;
    for (corner, dir) in [
        (rect.left_top(), vec2(1.0, 1.0)),
        (rect.right_top(), vec2(-1.0, 1.0)),
        (rect.left_bottom(), vec2(1.0, -1.0)),
        (rect.right_bottom(), vec2(-1.0, -1.0)),
    ] {
        let c = corner + dir * r;
        let mut m = egui::Mesh::default();
        m.colored_vertex(corner, back(corner));
        for i in 0..=STEPS {
            let a = i as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2;
            let out = vec2(-a.cos() * dir.x, -a.sin() * dir.y);
            let edge = c + out * (r + 0.5);
            m.colored_vertex(edge, back(edge));
            m.colored_vertex(c + out * (r - 0.5), Color32::TRANSPARENT);
            if i > 0 {
                let (a, b) = (2 * i - 1, 2 * i + 1);
                m.add_triangle(0, a, b);
                m.add_triangle(a, a + 1, b);
                m.add_triangle(a + 1, b + 1, b);
            }
        }
        p.add(m);
    }
}

/// A ring around what the keyboard is on. (Text fields show it themselves.)
pub(crate) fn focus_ring(ctx: &egui::Context) {
    let Some(resp) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
    if resp.sense.senses_click() && !ctx.text_edit_focused() {
        let p = ctx.layer_painter(resp.layer_id).with_clip_rect(ctx.content_rect());
        let r = resp.rect.expand(2.0);
        let round = (r.height() / 2.0).min(12.0) as u8;
        p.rect_stroke(r, round, Stroke::new(2.0, TEXT), egui::StrokeKind::Outside);
    }
}
