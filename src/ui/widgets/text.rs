//! Text: lines and paragraphs cut to fit, titles, and words for empty places.

use crate::ui::{bidi, prelude::*};

/// "1 song", "2 songs".
pub fn plural(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// A line of text, cut off with an ellipsis where it's longer than `max_w`.
pub fn line_galley(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<Galley> {
    if bidi::is_rtl(text) {
        let text = fit_rtl(ui, text, &font, max_w);
        return ui.painter().layout_job(bidi::job(&text, font, color));
    }
    let mut job = bidi::job(text, font, color);
    job.wrap = egui::text::TextWrapping {
        max_width: max_w.max(8.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

/// Text wrapped to `max_w`, cut off with an ellipsis after `rows` lines.
pub fn wrap_galley(ui: &Ui, text: &str, font: FontId, color: Color32, max_w: f32, rows: usize) -> Arc<Galley> {
    if bidi::has_rtl(text) {
        // Wrap in reading order, then lay each row out in drawing order.
        let mut job = LayoutJob::default();
        for (i, row) in rtl_rows(ui, text, &font, max_w, rows).iter().enumerate() {
            if i > 0 {
                job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), color));
            }
            bidi::push(&mut job, &fit_rtl(ui, row, &font, max_w), font.clone(), color);
        }
        return ui.painter().layout_job(job);
    }
    let mut job = LayoutJob::simple(text.to_owned(), font, color, max_w.max(8.0));
    job.wrap.max_rows = rows;
    job.wrap.overflow_character = Some('…');
    ui.painter().layout_job(job)
}

pub fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter().layout_job(bidi::job(text, font, TEXT)).size().x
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
pub fn rtl_rows(ui: &Ui, text: &str, font: &FontId, max_w: f32, rows: usize) -> Vec<String> {
    bidi::rows(text, max_w, rows.max(1), |s| text_width(ui, s, font.clone()))
}

/// Largest of a few heading sizes at which `text` fits on one line.
pub fn fit_title(ui: &Ui, text: &str, max_w: f32, start: f32) -> f32 {
    let mut s = start;
    while s > 24.0 && text_width(ui, text, heavy(s)) > max_w {
        s -= 8.0;
    }
    s
}

/// Where two lines of text in these sizes go to be centred on `cy`: the top of each.
pub fn two_lines(cy: f32, first: f32, second: f32) -> (f32, f32) {
    // Figtree's line height.
    let (a, b) = (first * 1.2, second * 1.2);
    let top = cy - (a + b + 1.0) / 2.0;
    (top, top + a + 1.0)
}

/// A title and the line under it, centred on `at`; `now` marks what's playing.
pub fn text_pair(ui: &Ui, at: Pos2, w: f32, title: &str, sub: &str, now: bool) {
    text_pair_in(ui, at, w, [13.5, 12.0], title, sub, now);
}

/// `text_pair` in other sizes.
pub fn text_pair_in(ui: &Ui, at: Pos2, w: f32, size: [f32; 2], title: &str, sub: &str, now: bool) {
    let col = if now { tone().live } else { TEXT };
    let g = line_galley(ui, title, semi(size[0]), col, w);
    if sub.is_empty() {
        ui.painter().galley(pos2(at.x, at.y - g.size().y / 2.0), g, col);
        return;
    }
    let (y1, y2) = two_lines(at.y, size[0], size[1]);
    ui.painter().galley(pos2(at.x, y1), g, col);
    let g = line_galley(ui, sub, body(size[1]), tone().dim, w);
    ui.painter().galley(pos2(at.x, y2), g, TEXT);
}

/// A title of one line at `pos`. Returns the height it used.
pub fn title(ui: &Ui, pos: Pos2, text: &str, size: f32, max_w: f32) -> f32 {
    let g = wrap_galley(ui, text, heavy(size), TEXT, max_w, 1);
    let h = g.size().y;
    // Big letters start a little to the right of small ones.
    ui.painter().galley(pos2(pos.x - size * 0.04, pos.y), g, TEXT);
    h
}

/// The title at the top of a page.
pub fn page_title(ui: &mut Ui, text: &str) {
    let w = ui.available_width();
    let h = title(ui, ui.cursor().min, text, 30.0, w);
    ui.allocate_space(vec2(w, h));
    ui.add_space(20.0);
}

/// A section heading, with an optional link on the right; true when the link is clicked.
pub fn section_head(ui: &mut Ui, title: &str, link_text: Option<&str>) -> bool {
    let w = ui.available_width();
    let g = line_galley(ui, title, heavy(20.0), TEXT, w - if link_text.is_some() { 120.0 } else { 0.0 });
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, TEXT);
    let mut clicked = false;
    if let Some(t) = link_text {
        let lw = text_width(ui, t, semi(13.0));
        let at = Rect::from_min_size(pos2(r.right() - lw, r.center().y - 7.0), vec2(lw, 16.0));
        clicked = inside(ui, at, |ui| link(ui, t).clicked());
    }
    ui.add_space(8.0);
    clicked
}

/// A line of quiet text, placed by the layout.
pub fn quiet(ui: &mut Ui, text: &str) -> Response {
    ui.label(egui::RichText::new(text).font(body(14.0)).color(tone().dim))
}

/// What to say where there's nothing: what's missing, and how to change that.
pub fn empty(ui: &mut Ui, what: &str, how: &str) {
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
