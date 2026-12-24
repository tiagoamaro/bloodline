use crate::game::{Action, Game, Grid, MAX_ZOOM};
use crate::world::{Cell, Event as Disaster, Mode};
use eframe::egui::{self, *};
use std::time::Instant;

pub const WINDOW: Vec2 = vec2(1050., 724.);
const OUTER: f32 = 22.;
const GRID_PAD: f32 = 14.;
const CELL: Vec2 = vec2(13., 18.);
const PANEL_WIDTH: f32 = 230.;
const PANEL_GAP: f32 = 18.;
const CONTROL_HEIGHT: f32 = 32.;
const CONTROL_GAP: f32 = 8.;
const BOTTOM_PAD: f32 = 10.;
const PANEL_RADIUS: u8 = 12;
const REGULAR_GAP: f32 = 16.;
const COMPACT_GAP: f32 = 5.;
const SIDEBAR_MIN: Vec2 = vec2(940., 700.);
const SPLIT_WIDTH: f32 = 810.;
const HINT_MIN: Vec2 = vec2(710., 550.);
const CREAM: Color32 = rgb(0xffe5aa);
const MUTED: Color32 = rgb(0x91a7b7);
const ACCENT: Color32 = rgb(0xe22222);
const GRID_BG: Color32 = rgb(0x070e16);
const GREEN: Color32 = rgb(0x62d5a2);
const KEY_TABLE: [(&str, &str); 26] = [
    ("KEY", "SIMULATION"),
    ("Space", "Play or pause"),
    ("N", "Step one generation"),
    ("F", "Cycle speed"),
    ("R", "Restart seed"),
    ("S", "New seed"),
    ("C", "Clear world"),
    ("D", "Change dimensions"),
    ("KEY", "MODE"),
    ("1", "Classic"),
    ("2", "Ecosystem"),
    ("3", "Chaos"),
    ("A", "ASCII or pixel art"),
    ("KEY", "VIEW & EDIT"),
    ("Arrows", "Pan map"),
    ("Z / -", "Zoom in / out"),
    ("I J K L", "Up / left / down / right"),
    ("Enter", "Edit center cell"),
    ("Esc", "Hide cursor or help"),
    ("H", "Toggle shortcuts"),
    ("Click", "Edit selected cell"),
    ("KEY", "EVENTS"),
    ("M", "Meteor"),
    ("T", "Tornado"),
    ("E", "Earthquake"),
    ("W", "Tsunami"),
];

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn ink(c: Cell) -> Color32 {
    rgb([
        0x394754, 0xff6958, 0x3898c3, 0x88849b, 0x62d5a2, 0xffe5aa, 0xff5849, 0xc896ff,
    ][c as usize])
}
fn label(p: &Painter, at: Pos2, align: Align2, text: impl ToString, size: f32, color: Color32) {
    p.text(at, align, text, FontId::monospace(size), color);
}
fn sprite(p: &Painter, id: TextureId, tile: usize, r: Rect) {
    const SIDE: usize = 3;
    let uv = pos2(
        (tile % SIDE) as f32 / SIDE as f32,
        (tile / SIDE) as f32 / SIDE as f32,
    );
    let size = Vec2::splat(1. / SIDE as f32);
    p.image(id, r, Rect::from_min_size(uv, size), Color32::WHITE);
}

struct Layout {
    board: Rect,
    base: Grid,
    sidebar: bool,
    split: bool,
    regular: bool,
    gap: f32,
}
impl Layout {
    fn new(rect: Rect) -> Self {
        let regular = rect.size().x >= HINT_MIN.x && rect.height() >= HINT_MIN.y;
        let sidebar = rect.width() >= SIDEBAR_MIN.x && rect.height() >= SIDEBAR_MIN.y;
        let split = rect.width() < SPLIT_WIDTH;
        let gap = if regular { REGULAR_GAP } else { COMPACT_GAP };
        let rows = if split { 4. } else { 3. };
        let width = rect.width() - 2. * OUTER - if sidebar { PANEL_WIDTH + PANEL_GAP } else { 0. };
        let height = rect.height() - OUTER - BOTTOM_PAD - rows * (CONTROL_HEIGHT + gap) - gap;
        let board = Rect::from_min_size(
            rect.min + vec2(OUTER, OUTER + CONTROL_HEIGHT + gap),
            vec2(width, height),
        );
        let count = board.shrink(GRID_PAD).size() / CELL;
        Self {
            board,
            base: [count.x as usize, count.y as usize],
            sidebar,
            split,
            regular,
            gap,
        }
    }
}

pub struct Bloodline {
    pub game: Game,
    sheet: TextureHandle,
    frames_left: Option<u32>,
}
impl Bloodline {
    pub fn new(ctx: &Context, art: bool) -> Self {
        let img = image::load_from_memory(include_bytes!("../../assets/sprites.png"))
            .expect("bundled sprite sheet")
            .into_rgba8();
        let pixels =
            ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img);
        let sheet = ctx.load_texture("Bloodline", pixels, TextureOptions::LINEAR);
        Self {
            game: Game::new(art),
            sheet,
            frames_left: None,
        }
    }
    pub fn with_frame_limit(mut self, frames: Option<u32>) -> Self {
        self.frames_left = frames;
        self
    }
    pub fn draw(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        let layout = Layout::new(rect);
        let now = Instant::now();
        if let Some(wait) = self.game.tick(now) {
            ui.ctx().request_repaint_after(wait);
        }
        let keys = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } if modifiers.is_none() => Some(*key),
                    _ => None,
                })
                .collect::<Vec<_>>()
        });
        for key in keys {
            if let Some(a) = Action::key(key, self.game.zoom) {
                self.game.apply(a, layout.base, now);
                ui.ctx().request_repaint();
            }
        }
        ui.painter().rect_filled(rect, 0, rgb(0x0d1720));
        let action = controls(ui, &self.game, &layout);
        let paint = if self.game.help {
            guide(ui, layout.board);
            None
        } else {
            self.board(ui, &layout)
        };
        if layout.sidebar {
            self.stats(
                ui.painter(),
                Rect::from_min_size(
                    layout.board.right_top() + vec2(PANEL_GAP, 0.),
                    vec2(PANEL_WIDTH, layout.board.height()),
                ),
            );
        }
        if let Some(a) = action.or(paint) {
            self.game.apply(a, layout.base, now);
            ui.ctx().request_repaint();
        }
    }
    fn board(&self, ui: &Ui, layout: &Layout) -> Option<Action> {
        let g = &self.game;
        let w = &g.world;
        let view = g.view(layout.base);
        let rect = layout.board.shrink(GRID_PAD);
        let pitch = rect.size() / vec2(view.cols as f32, view.rows as f32);
        let size = (pitch.x * 1.15).min(pitch.y * 0.83);
        let p = ui.painter();
        p.rect_filled(layout.board, PANEL_RADIUS, GRID_BG);
        // Reuse the same eight glyph layouts throughout the frame.
        let glyphs = Cell::ALL
            .map(|c| p.layout_no_wrap(c.glyph().to_string(), FontId::monospace(size), ink(c)));
        for y in 0..view.rows {
            for x in 0..view.cols {
                let i = w.index(view.left + x, view.top + y);
                let cell = w.cells[i];
                let r = Rect::from_min_size(rect.min + pitch * vec2(x as f32, y as f32), pitch);
                let aimed = g.cursor && x == view.cols / 2 && y == view.rows / 2;
                let hit = g
                    .impact
                    .as_ref()
                    .filter(|(impact, _)| impact.cells[i])
                    .map(|(impact, _)| impact.event);
                let (mark, color, tile) = match hit {
                    Some(Disaster::Meteor) => ('*', rgb(0xffa34d), Some(7)),
                    Some(Disaster::Tornado) => ('@', rgb(0xd7b0ff), Some(8)),
                    Some(Disaster::Earthquake) => ('/', rgb(0xff7959), None),
                    Some(Disaster::Tsunami) => ('~', rgb(0x5edfff), None),
                    None => (cell.glyph(), ink(cell), (cell as usize).checked_sub(1)),
                };
                if aimed {
                    p.rect_filled(r, 0, CREAM);
                    label(p, r.center(), Align2::CENTER_CENTER, mark, size, GRID_BG);
                } else if g.zoom == 0 {
                    p.rect_filled(r, 0, color);
                } else if g.art
                    && let Some(tile) = tile
                {
                    sprite(p, self.sheet.id(), tile, r);
                } else if hit.is_some() {
                    label(p, r.center(), Align2::CENTER_CENTER, mark, size, color);
                } else {
                    let glyph = &glyphs[cell as usize];
                    p.galley(r.center() - glyph.size() / 2., glyph.clone(), color);
                }
            }
        }
        let click = ui.interact(rect, Id::unique("board"), Sense::click());
        if click.clicked()
            && let Some(pos) = click.interact_pointer_pos()
        {
            let local = (pos - rect.min) / pitch;
            return Some(Action::Paint(w.index(
                view.left + (local.x as usize).min(view.cols - 1),
                view.top + (local.y as usize).min(view.rows - 1),
            )));
        }
        None
    }

    fn stats(&self, p: &Painter, r: Rect) {
        let world = &self.game.world;
        p.rect_filled(r, PANEL_RADIUS, rgb(0x15232e));
        let body = r.shrink(PANEL_GAP);
        let at = |y| body.left_top() + vec2(0., y);
        let heading = |y, name| label(p, at(y), Align2::LEFT_TOP, name, 12., MUTED);
        heading(0., "GENERATION");
        label(p, at(26.), Align2::LEFT_TOP, world.generation, 28., CREAM);
        heading(72., "POPULATION");
        label(p, at(98.), Align2::LEFT_TOP, world.population(), 28., CREAM);
        const BAR_HEIGHT: f32 = 61.;
        for (i, n) in self.game.history.iter().enumerate() {
            let height = 1. + BAR_HEIGHT * (*n as f32 / world.cells.len() as f32);
            p.rect_filled(
                Rect::from_min_size(
                    at(204. - height) + vec2(i as f32 * 6., 0.),
                    vec2(4., height),
                ),
                0,
                rgb(0x51cfac),
            );
        }
        heading(216., "FIELD GUIDE");
        let counts = world.counts();
        let mut y = 250.;
        for (cell, name) in [
            (Cell::Life, "Life"),
            (Cell::Grass, "Grass"),
            (Cell::Hare, "Hares"),
            (Cell::Wolf, "Wolves"),
            (Cell::Spore, "Spores"),
            (Cell::Water, "Water"),
            (Cell::Rock, "Rock"),
        ] {
            if (cell == Cell::Life) != (world.mode == Mode::Classic) {
                continue;
            }
            let color = ink(cell);
            if self.game.art {
                sprite(
                    p,
                    self.sheet.id(),
                    cell as usize - 1,
                    Rect::from_center_size(at(y) + vec2(9., 0.), Vec2::splat(18.)),
                );
            } else {
                label(p, at(y), Align2::LEFT_CENTER, cell.glyph(), 14., color);
            }
            label(
                p,
                at(y) + vec2(26., 0.),
                Align2::LEFT_CENTER,
                name,
                14.,
                color,
            );
            label(
                p,
                pos2(body.right(), at(y).y),
                Align2::RIGHT_CENTER,
                counts[cell as usize],
                14.,
                color,
            );
            y += 30.;
        }
        label(
            p,
            body.left_bottom(),
            Align2::LEFT_BOTTOM,
            format!("SEED  {}", world.seed),
            12.,
            MUTED,
        );
    }
}
impl eframe::App for Bloodline {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
        if let Some(left) = &mut self.frames_left {
            *left = left.saturating_sub(1);
            if *left == 0 {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            } else {
                ui.ctx().request_repaint();
            }
        }
    }
}

fn guide(ui: &mut Ui, r: Rect) {
    const ROWS: usize = KEY_TABLE.len() / 2;
    let width = (r.width() - CONTROL_GAP) / 2.;
    let compact = width < 320.;
    let size = if compact { 12. } else { 14. };
    let key_width = if compact { 70. } else { 100. };
    let height = (r.height() / ROWS as f32).clamp(23., 42.);
    let mut child = ui.new_child(UiBuilder::new().max_rect(r));
    ScrollArea::vertical().show(&mut child, |ui| {
        let (area, _) =
            ui.allocate_exact_size(vec2(r.width(), height * ROWS as f32), Sense::hover());
        for (i, &(key, action)) in KEY_TABLE.iter().enumerate() {
            let y = i % ROWS;
            let cell = Rect::from_min_size(
                area.min + vec2((i / ROWS) as f32 * (width + CONTROL_GAP), y as f32 * height),
                vec2(width, height),
            );
            let header = key == "KEY";
            let bg = if header {
                rgb(0x203744)
            } else if y.is_multiple_of(2) {
                rgb(0x12202c)
            } else {
                GRID_BG
            };
            ui.painter().rect_filled(cell, 0, bg);
            let at = cell.left_center() + vec2(if compact { 8. } else { GRID_PAD }, 0.);
            label(
                ui.painter(),
                at,
                Align2::LEFT_CENTER,
                key,
                size,
                if header { GREEN } else { CREAM },
            );
            label(
                ui.painter(),
                at + vec2(key_width, 0.),
                Align2::LEFT_CENTER,
                action,
                size,
                if header { GREEN } else { rgb(0xd2e0ec) },
            );
        }
    });
}

// Keep all hit targets and their painted bounds together.
struct Row<'a> {
    ui: &'a Ui,
    at: Pos2,
    action: Option<Action>,
}
impl Row<'_> {
    fn button(&mut self, name: &str, active: bool, action: Action) {
        let p = self.ui.painter();
        let text = p.layout_no_wrap(name.to_owned(), FontId::proportional(14.), Color32::WHITE);
        let width = text.size().x.ceil() + 24.;
        let r = Rect::from_min_size(self.at, vec2(width, CONTROL_HEIGHT));
        let response = self
            .ui
            .interact(r, Id::unique(action), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let bg = if active { ACCENT } else { rgb(0x1a1a1d) };
        let fill = if response.is_pointer_button_down_on() {
            bg.gamma_multiply(0.75)
        } else if response.hovered() {
            bg.gamma_multiply(1.4)
        } else {
            bg
        };
        let stroke = if active {
            Stroke::NONE
        } else {
            Stroke::new(1., rgb(0x414147))
        };
        p.rect(r, 7, fill, stroke, StrokeKind::Inside);
        p.galley(r.center() - text.size() / 2., text, Color32::WHITE);
        if response.clicked() {
            self.action = Some(action);
        }
        self.at.x += width + CONTROL_GAP;
    }
}
fn controls(ui: &Ui, g: &Game, l: &Layout) -> Option<Action> {
    use Action::*;
    let r = ui.max_rect().shrink(OUTER);
    let p = ui.painter();
    let mut row = Row {
        ui,
        at: r.min,
        action: None,
    };
    if ui.max_rect().width() >= 640. {
        label(
            p,
            row.at + vec2(0., CONTROL_HEIGHT / 2.),
            Align2::LEFT_CENTER,
            "BLOODLINE",
            24.,
            rgb(0xff6658),
        );
        row.at.x += 142.;
    }
    row.button(if g.art { "ASCII" } else { "Pixel art" }, g.art, Art);
    row.button("Keys H", g.help, Help);
    if !l.sidebar && ui.max_rect().width() >= 870. {
        label(
            p,
            row.at + vec2(0., CONTROL_HEIGHT / 2.),
            Align2::LEFT_CENTER,
            format!("GEN {}   POP {}", g.world.generation, g.world.population()),
            12.,
            MUTED,
        );
    }
    let modes = [
        ("Classic", crate::world::Mode::Classic),
        ("Ecosystem", crate::world::Mode::Ecosystem),
        ("Chaos", crate::world::Mode::Chaos),
    ];
    let text_width = |s: &str| {
        p.layout_no_wrap(s.to_owned(), FontId::proportional(14.), Color32::WHITE)
            .size()
            .x
            .ceil()
            + 24.
    };
    row.at.x = r.right()
        - modes
            .iter()
            .map(|(s, _)| text_width(s) + CONTROL_GAP)
            .sum::<f32>()
        + CONTROL_GAP;
    for (name, m) in modes {
        row.button(name, g.world.mode == m, Mode(m));
    }
    row.at = pos2(r.left(), l.board.bottom() + l.gap);
    row.button(if g.playing() { "Pause" } else { "Play" }, true, Play);
    row.button("Step", false, Step);
    row.button(&format!("{}x", g.speed), false, Speed);
    row.button("Restart", false, Restart);
    row.button("New seed", false, Seed);
    if l.split {
        row.at = pos2(r.left(), row.at.y + CONTROL_HEIGHT + l.gap);
    }
    row.button("Clear", false, Clear);
    row.button("Meteor", false, Disaster(crate::world::Event::Meteor));
    let dimensions = format!("{} x {}", g.world.width, g.world.height);
    row.at.x = r.right() - text_width(&dimensions);
    row.button(&dimensions, false, Size);
    row.at = pos2(r.left(), row.at.y + CONTROL_HEIGHT + l.gap);
    row.button("Tornado", false, Disaster(crate::world::Event::Tornado));
    row.button(
        "Earthquake",
        false,
        Disaster(crate::world::Event::Earthquake),
    );
    row.button("Tsunami", false, Disaster(crate::world::Event::Tsunami));
    let center = row.at.y + CONTROL_HEIGHT / 2.;
    let width = if l.regular { 200. } else { 120. };
    let track =
        Rect::from_center_size(pos2(r.right() - width / 2. - 24., center), vec2(width, 24.));
    let label_at = |dx| pos2(track.left() - dx, center);
    if l.regular {
        label(p, label_at(140.), Align2::LEFT_CENTER, "ZOOM", 12., MUTED);
    }
    let level = if g.zoom == 0 {
        "World".into()
    } else {
        format!("{}x", g.zoom)
    };
    label(p, label_at(100.), Align2::LEFT_CENTER, level, 14., CREAM);
    label(p, label_at(44.), Align2::LEFT_CENTER, "World", 12., MUTED);
    label(
        p,
        pos2(r.right(), center),
        Align2::RIGHT_CENTER,
        format!("{MAX_ZOOM}x"),
        12.,
        MUTED,
    );
    let response = ui
        .interact(track, Id::unique("zoom"), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    let rail = track.shrink2(vec2(8., 10.));
    let x = rail.left() + rail.width() * g.zoom as f32 / MAX_ZOOM as f32;
    p.rect_filled(rail, 2, rgb(0x414147));
    p.rect_filled(
        Rect::from_min_max(rail.min, pos2(x, rail.bottom())),
        2,
        ACCENT,
    );
    p.circle_filled(pos2(x, center), 8., Color32::WHITE);
    if (response.is_pointer_button_down_on() || response.clicked())
        && let Some(pos) = response.interact_pointer_pos()
    {
        let ratio = ((pos.x - rail.left()) / rail.width()).clamp(0., 1.);
        row.action = Some(Zoom((ratio * MAX_ZOOM as f32).round() as usize));
    }
    row.action
}
#[cfg(test)]
mod tests {
    use super::*;
    use egui::Event;
    fn frame(ctx: &Context, app: &mut Bloodline, size: Vec2, events: Vec<Event>) -> CursorIcon {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app.draw(ui));
        output.textures_delta.clear();
        output.platform_output.cursor_icon
    }
    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }
    fn key(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }
    #[test]
    fn pointer_edits_board_and_drags_zoom() {
        let ctx = Context::default();
        let mut app = Bloodline::new(&ctx, false);
        let render = |app: &mut Bloodline, events| frame(&ctx, app, WINDOW, events);
        render(&mut app, vec![]);
        let play = pos2(45., 635.);
        assert_eq!(
            render(&mut app, vec![Event::PointerMoved(play)]),
            CursorIcon::PointingHand
        );
        let cell = pos2(41., 92.);
        let initial = app.game.world.cells[0];
        render(
            &mut app,
            vec![Event::PointerMoved(cell), button(cell, true)],
        );
        render(&mut app, vec![button(cell, false)]);
        assert_ne!(app.game.world.cells[0], initial);
        let left = pos2(810., 682.);
        let right = pos2(1000., 682.);
        render(
            &mut app,
            vec![Event::PointerMoved(left), button(left, true)],
        );
        assert_eq!(app.game.zoom, 0);
        render(&mut app, vec![Event::PointerMoved(right)]);
        render(&mut app, vec![button(right, false)]);
        assert_eq!(app.game.zoom, 8);
    }
    #[test]
    fn compact_window_shortcuts() {
        let ctx = Context::default();
        let mut app = Bloodline::new(&ctx, false);
        for k in [
            Key::Num1,
            Key::C,
            Key::L,
            Key::Enter,
            Key::N,
            Key::A,
            Key::H,
        ] {
            frame(&ctx, &mut app, vec2(600., 500.), vec![key(k)]);
        }
        assert_eq!(app.game.world.mode, Mode::Classic);
        assert!(app.game.help && app.game.art);
        assert_eq!(app.game.world.generation, 1);
        assert_eq!(app.game.world.population(), 0);
    }
}
