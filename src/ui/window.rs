//! What a window needs without a system frame: something to drag it by, its buttons and its edges.

use crate::ui::prelude::*;
use egui::ViewportCommand;

/// On macOS the window keeps the system's frame, which looks after its edges.
const SYSTEM_FRAME: bool = cfg!(target_os = "macos");

/// The room the window's three buttons take.
pub const BUTTONS_W: f32 = 3.0 * 42.0;

/// The frame's colour at `p`: from one corner of the window to the other.
pub fn frame_at(full: Rect, p: Pos2) -> Color32 {
    let t = (p.x - full.left()) / full.width().max(1.0) + (p.y - full.top()) / full.height().max(1.0);
    frame_between(tone().frame, t / 2.0)
}

/// Part of the way (`t`, 0..1) from the frame's first colour to its second.
pub fn frame_between(frame: [Color32; 2], t: f32) -> Color32 {
    lerp_color(frame[0], frame[1], t.clamp(0.0, 1.0))
}

/// What can be clicked and dragged without being a stop for the keyboard.
pub const POINTER_ONLY: Sense = Sense::CLICK.union(Sense::DRAG);

/// Moves the window when dragged, and maximizes it when double-clicked. Whatever is drawn after
/// it takes its own clicks.
pub fn drag_zone(ui: &mut Ui, r: Rect, id: &str) {
    let ctx = ui.ctx().clone();
    let drag = ui.interact(r, Id::unique(id), POINTER_ONLY);
    if drag.double_clicked() {
        let maximized = is_maximized(&ctx);
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

fn is_maximized(ctx: &egui::Context) -> bool {
    if SYSTEM_FRAME {
        // egui only asks macOS for this at the start, so see whether the window is as wide as the screen.
        return ctx.input(|i| {
            let v = i.viewport();
            v.outer_rect.zip(v.monitor_size).is_some_and(|(window, screen)| window.width() >= screen.x - 1.0)
        });
    }
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Resize from the window edges and corners (lost along with the system frame).
pub fn resize_edges(ctx: &egui::Context) {
    use egui::ResizeDirection as D;
    if SYSTEM_FRAME {
        return;
    }
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.latest_pos()) else { return };
    let r = ctx.content_rect();
    let m = 6.0;
    let (l, rt, t, b) = (pos.x - r.left() < m, r.right() - pos.x < m, pos.y - r.top() < m, r.bottom() - pos.y < m);
    let dir = match (l, rt, t, b) {
        (true, _, true, _) => Some(D::NorthWest),
        (_, true, true, _) => Some(D::NorthEast),
        (true, _, _, true) => Some(D::SouthWest),
        (_, true, _, true) => Some(D::SouthEast),
        (true, ..) => Some(D::West),
        (_, true, ..) => Some(D::East),
        (_, _, true, _) => Some(D::North),
        (_, _, _, true) => Some(D::South),
        _ => None,
    };
    let Some(dir) = dir else { return };
    ctx.set_cursor_icon(match dir {
        D::North | D::South => CursorIcon::ResizeVertical,
        D::East | D::West => CursorIcon::ResizeHorizontal,
        D::NorthWest | D::SouthEast => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

/// Minimize, maximize and close, ending at `right` and centred on `cy`. They're `rest` until
/// pointed at, and then on a field of colour `hover`.
pub fn window_buttons(ui: &mut Ui, right: f32, cy: f32, rest: Color32, hover: Color32) {
    let round = if tone().stage { 8 } else { R_CTRL };
    let maximized = is_maximized(ui.ctx());
    let size = if maximized { (ic::WIN_RESTORE, "Restore") } else { (ic::WIN_MAX, "Maximize") };
    let buttons = [
        (ic::WIN_MIN, "Minimize", ViewportCommand::Minimized(true)),
        (size.0, size.1, ViewportCommand::Maximized(!maximized)),
        (ic::WIN_CLOSE, "Close", ViewportCommand::Close),
    ];
    for (i, (glyph, tip, does)) in buttons.into_iter().enumerate() {
        let x = right - 42.0 * (3 - i) as f32;
        let r = Rect::from_min_size(pos2(x, cy - 20.0), vec2(40.0, 40.0));
        let resp = ui.interact(r, Id::unique(("winbtn", i)), Sense::click()).on_hover_text(tip);
        describe(&resp, tip);
        let closes = does == ViewportCommand::Close;
        let (fill, lit) = if closes { (Color32::from_rgb(0xC4, 0x2B, 0x1C), Color32::WHITE) } else { (hover, TEXT) };
        if resp.hovered() {
            ui.painter().rect_filled(r, round, fill);
        }
        let col = if resp.hovered() { lit } else { rest };
        ui.painter().text(r.center(), Align2::CENTER_CENTER, glyph, icon(10.0), col);
        if resp.clicked() {
            #[cfg(target_os = "macos")]
            if does == ViewportCommand::Minimized(true) {
                minimize();
                continue;
            }
            ui.ctx().send_viewport_cmd(does);
        }
    }
}

/// Minimize the window without egui: on macOS that remembers its own command for good, and wouldn't
/// draw the window again once it's back from the Dock.
#[cfg(target_os = "macos")]
fn minimize() {
    let Some(main) = objc2::MainThreadMarker::new() else { return };
    let app = objc2_app_kit::NSApplication::sharedApplication(main);
    if let Some(window) = app.mainWindow().or_else(|| app.keyWindow()) {
        window.miniaturize(None);
    }
}
