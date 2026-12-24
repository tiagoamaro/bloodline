use crate::world::{
    Cell, Event, INITIAL_SEED, Impact, MAX_WIDTH, Mode, START_WIDTH, Viewport, World,
};
use eframe::egui::Key;
use std::time::{Duration, Instant};

pub const MAX_ZOOM: usize = 8;
const MAX_SPEED: u32 = 32;
const FRAME: Duration = Duration::from_millis(400);
const FLASH: Duration = Duration::from_millis(850);
const HISTORY: usize = 32;
const PAN_X: isize = 4;
const PAN_Y: isize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Play,
    Step,
    Speed,
    Restart,
    Seed,
    Clear,
    Size,
    Art,
    Help,
    Escape,
    Mode(Mode),
    Disaster(Event),
    Pan(isize, isize),
    Aim(isize, isize),
    Paint(usize),
    Center,
    Zoom(usize),
}
impl Action {
    pub fn key(key: Key, zoom: usize) -> Option<Self> {
        Some(match key {
            Key::Num1 => Self::Mode(Mode::Classic),
            Key::Num2 => Self::Mode(Mode::Ecosystem),
            Key::Num3 => Self::Mode(Mode::Chaos),
            Key::Space => Self::Play,
            Key::N => Self::Step,
            Key::F => Self::Speed,
            Key::R => Self::Restart,
            Key::S => Self::Seed,
            Key::C => Self::Clear,
            Key::D => Self::Size,
            Key::A => Self::Art,
            Key::H => Self::Help,
            Key::Escape => Self::Escape,
            Key::M => Self::Disaster(Event::Meteor),
            Key::T => Self::Disaster(Event::Tornado),
            Key::E => Self::Disaster(Event::Earthquake),
            Key::W => Self::Disaster(Event::Tsunami),
            Key::ArrowLeft => Self::Pan(-PAN_X, 0),
            Key::ArrowRight => Self::Pan(PAN_X, 0),
            Key::ArrowUp => Self::Pan(0, -PAN_Y),
            Key::ArrowDown => Self::Pan(0, PAN_Y),
            Key::I => Self::Aim(0, -1),
            Key::J => Self::Aim(-1, 0),
            Key::K => Self::Aim(0, 1),
            Key::L => Self::Aim(1, 0),
            Key::Enter => Self::Center,
            Key::Z => Self::Zoom((zoom + 1) % (MAX_ZOOM + 1)),
            Key::Minus => Self::Zoom(zoom.saturating_sub(1)),
            _ => return None,
        })
    }
}

pub struct Game {
    pub world: World,
    pub speed: u32,
    pub zoom: usize,
    pub art: bool,
    pub help: bool,
    pub cursor: bool,
    pub history: [usize; HISTORY],
    pub impact: Option<(Impact, Instant)>,
    next_tick: Option<Instant>,
    left: usize,
    top: usize,
}
pub type Grid = [usize; 2];
impl Game {
    pub fn new(art: bool) -> Self {
        let mut game = Self {
            world: World::new(START_WIDTH, INITIAL_SEED, Mode::Ecosystem),
            speed: 1,
            zoom: 1,
            art,
            help: false,
            cursor: false,
            history: [0; HISTORY],
            impact: None,
            next_tick: None,
            left: 0,
            top: 0,
        };
        game.record();
        game
    }
    pub fn playing(&self) -> bool {
        self.next_tick.is_some()
    }
    pub fn view(&self, [cols, rows]: Grid) -> Viewport {
        let visible = |base: usize, limit: usize| {
            base.min(limit)
                .checked_div(self.zoom)
                .unwrap_or(limit)
                .max(1)
        };
        Viewport {
            left: self.left,
            top: self.top,
            cols: visible(cols, self.world.width),
            rows: visible(rows, self.world.height),
        }
    }
    fn record(&mut self) {
        self.history[HISTORY - 1] = self.world.population();
    }
    fn step(&mut self) {
        self.world.step();
        self.history.rotate_left(1);
        self.record();
    }
    fn restart(&mut self, width: usize, seed: u64, mode: Mode) {
        self.world = World::new(width, seed, mode);
        self.left = 0;
        self.top = 0;
        self.history.fill(0);
        self.impact = None;
        self.record();
    }
    pub fn tick(&mut self, now: Instant) -> Option<Duration> {
        if self.next_tick.is_some_and(|t| t <= now) {
            self.step();
            self.next_tick = Some(now + FRAME / self.speed);
        }
        if self.impact.as_ref().is_some_and(|(_, end)| *end <= now) {
            self.impact = None;
        }
        self.next_tick
            .into_iter()
            .chain(self.impact.as_ref().map(|(_, end)| *end))
            .min()
            .map(|t| t.saturating_duration_since(now))
    }
    pub fn apply(&mut self, action: Action, base: Grid, now: Instant) {
        use Action::*;
        let view = self.view(base);
        let (w, h, seed, mode) = (
            self.world.width,
            self.world.height,
            self.world.seed,
            self.world.mode,
        );
        if action != Help {
            self.help = false;
        }
        match action {
            Play => self.next_tick = (!self.playing()).then_some(now + FRAME / self.speed),
            Step => {
                self.next_tick = None;
                self.step();
            }
            Speed => {
                self.speed = if self.speed == MAX_SPEED {
                    1
                } else {
                    self.speed * 2
                }
            }
            Seed => self.restart(w, self.world.next_seed(), mode),
            Size => self.restart(if w == MAX_WIDTH { START_WIDTH } else { w * 2 }, seed, mode),
            Mode(m) => self.restart(w, seed, m),
            Restart => self.restart(w, seed, mode),
            Clear => {
                self.next_tick = None;
                self.world.generation = 0;
                self.world.cells.fill(Cell::Empty);
                self.history.fill(0);
                self.impact = None;
            }
            Help => self.help = !self.help,
            Art => self.art = !self.art,
            Escape => self.cursor = false,
            Pan(dx, dy) | Aim(dx, dy) => {
                if matches!(action, Aim(..)) {
                    self.cursor = true
                }
                self.left = (self.left as isize + dx).rem_euclid(w as isize) as usize;
                self.top = (self.top as isize + dy).rem_euclid(h as isize) as usize;
            }
            Paint(_) | Center => {
                let i = if let Paint(i) = action {
                    i
                } else {
                    self.world
                        .index(self.left + view.cols / 2, self.top + view.rows / 2)
                };
                self.world.cells[i] = self.world.cells[i].edit(mode);
                self.record();
            }
            Zoom(level) => {
                self.zoom = level;
                let new = self.view(base);
                self.left = (self.left + view.cols / 2 + w - new.cols / 2) % w;
                self.top = (self.top + view.rows / 2 + h - new.rows / 2) % h;
            }
            Disaster(event) => {
                self.impact = Some((self.world.strike(event, view), now + FLASH));
                self.record();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GRID: Grid = [56, 28];
    #[test]
    fn timers_and_speed() {
        let mut game = Game::new(false);
        let now = Instant::now();
        for expected in [2, 4, 8, 16, 32, 1] {
            game.apply(Action::Speed, GRID, now);
            assert_eq!(game.speed, expected);
        }
        game.apply(Action::Play, GRID, now);
        game.tick(now + FRAME);
        assert_eq!(game.world.generation, 1);
        game.apply(Action::Step, GRID, now + FRAME);
        game.tick(now + FRAME * 3);
        assert_eq!(game.world.generation, 2);
    }
    #[test]
    fn high_zoom_and_world_keep_the_same_center() {
        let mut game = Game::new(false);
        let now = Instant::now();
        game.apply(Action::Size, GRID, now);
        game.apply(Action::Clear, GRID, now);
        for level in [0, 8, 1] {
            game.apply(Action::Zoom(level), GRID, now);
            game.apply(Action::Center, GRID, now);
            assert_eq!(game.world.population(), 1);
            game.apply(Action::Clear, GRID, now);
            let v = game.view(GRID);
            assert_eq!(
                game.world.index(v.left + v.cols / 2, v.top + v.rows / 2),
                14 * 112 + 28
            );
        }
    }
    #[test]
    fn meteor_wraps_and_fades() {
        let mut game = Game::new(false);
        let now = Instant::now();
        game.apply(Action::Mode(Mode::Classic), GRID, now);
        game.world.cells.fill(Cell::Life);
        game.apply(Action::Pan(-3, -3), GRID, now);
        game.apply(Action::Disaster(Event::Meteor), [7, 7], now);
        assert_eq!(game.world.population(), 56 * 28 - 37);
        assert_eq!(game.world.cells[0], Cell::Empty);
        game.tick(now + FLASH);
        assert!(game.impact.is_none());
    }
}
