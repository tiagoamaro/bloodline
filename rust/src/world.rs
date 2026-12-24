use Cell::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    Classic,
    Ecosystem,
    Chaos,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cell {
    Empty,
    Life,
    Water,
    Rock,
    Grass,
    Hare,
    Wolf,
    Spore,
}
impl Cell {
    pub const ALL: [Self; 8] = [Empty, Life, Water, Rock, Grass, Hare, Wolf, Spore];
    pub fn glyph(self) -> char {
        b".#~^*o@+"[self as usize] as char
    }
    pub fn edit(self, mode: Mode) -> Self {
        if mode == Mode::Classic {
            return if self == Life { Empty } else { Life };
        }
        match self {
            Empty => Grass,
            Grass => Hare,
            Hare => Wolf,
            Wolf => Spore,
            Spore => Water,
            Water => Rock,
            _ => Empty,
        }
    }
}
pub const START_WIDTH: usize = 56;
pub const MAX_WIDTH: usize = 224;
pub const INITIAL_SEED: u64 = 82741;
const MULTIPLIER: u64 = 48271;
const MODULUS: u64 = 2147483647;
const SEED_LIMIT: u64 = 99991;
const CELLS_PER_PATCH: usize = 75;
const ROCK_INTERVAL: usize = 3;
const MAX_RADIUS: usize = 4;
const CHAOS_RATE: usize = 7;
const LIFE_RATE: usize = 31;
const GRASS_RATE: usize = 35;
const HARE_LIMIT: usize = GRASS_RATE + 11;
const WOLF_LIMIT: usize = HARE_LIMIT + 3;
const SPORE_LIMIT: usize = WOLF_LIMIT + 3;
const GRAZE: usize = 27;
const HUNT: usize = 32;
const HARE_DEATH: usize = 9;
const WOLF_DEATH: usize = 12;
const GERMINATE: usize = 45;
const SPREAD: usize = 18;
const BASE_GROWTH: usize = 4;
const NEIGHBOR_GROWTH: usize = 6;

struct Random(u64);
impl Random {
    fn roll(&mut self) -> usize {
        self.0 = self.0 * MULTIPLIER % MODULUS;
        (self.0 % 100) as usize
    }
    fn position(&mut self, range: usize) -> usize {
        self.roll() * range / 100
    }
    fn spawn(&mut self, mode: Mode) -> Cell {
        let n = self.roll();
        if mode == Mode::Classic {
            return if n < LIFE_RATE { Life } else { Empty };
        }
        if n < GRASS_RATE {
            Grass
        } else if n < HARE_LIMIT {
            Hare
        } else if n < WOLF_LIMIT {
            Wolf
        } else if n < SPORE_LIMIT {
            Spore
        } else {
            Empty
        }
    }
}

pub struct World {
    pub width: usize,
    pub height: usize,
    pub mode: Mode,
    pub seed: u64,
    pub generation: u64,
    pub cells: Vec<Cell>,
    next: Vec<Cell>,
    random: Random,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    Meteor,
    Tornado,
    Earthquake,
    Tsunami,
}
pub struct Impact {
    pub event: Event,
    pub cells: Vec<bool>,
}
const CRATER: usize = 7;
const CORNER_CUT: usize = 2;
const SWAY: [usize; 6] = [0, 1, 2, 2, 1, 0];
const FAULT: [usize; 8] = [0, 1, 2, 1, 2, 3, 2, 1];

impl World {
    pub fn new(width: usize, seed: u64, mode: Mode) -> Self {
        let height = width / 2;
        let size = width * height;
        let mut random = Random(seed % (MODULUS - 1) + 1);
        let mut cells: Vec<_> = (0..size).map(|_| random.spawn(mode)).collect();
        if mode != Mode::Classic {
            for patch in 0..size / CELLS_PER_PATCH {
                let cx = random.position(width);
                let cy = random.position(height);
                let radius = 1 + random.roll() % MAX_RADIUS;
                for y in 0..=2 * radius {
                    for x in 0..=2 * radius {
                        if x.abs_diff(radius).pow(2) + y.abs_diff(radius).pow(2) <= radius * radius
                        {
                            let row = (cy + height + y - radius) % height;
                            let col = (cx + width + x - radius) % width;
                            cells[row * width + col] = if patch % ROCK_INTERVAL == 0 {
                                Rock
                            } else {
                                Water
                            };
                        }
                    }
                }
            }
        }
        Self {
            width,
            height,
            mode,
            seed,
            generation: 0,
            cells,
            next: vec![Empty; size],
            random,
        }
    }
    pub fn next_seed(&self) -> u64 {
        self.seed * MULTIPLIER % SEED_LIMIT + 1
    }
    pub fn index(&self, x: usize, y: usize) -> usize {
        y % self.height * self.width + x % self.width
    }
    pub fn counts(&self) -> [usize; 8] {
        let mut result = [0; 8];
        for &c in &self.cells {
            result[c as usize] += 1;
        }
        result
    }
    pub fn population(&self) -> usize {
        self.cells
            .iter()
            .filter(|c| !matches!(c, Empty | Water | Rock))
            .count()
    }
    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let mut neighbors = [0usize; 8];
                for dy in 0..3 {
                    for dx in 0..3 {
                        if dx == 1 && dy == 1 {
                            continue;
                        }
                        let i = self.index(x + self.width + dx - 1, y + self.height + dy - 1);
                        neighbors[self.cells[i] as usize] += 1;
                    }
                }
                let i = self.index(x, y);
                let c = self.cells[i];
                self.next[i] = if self.mode == Mode::Classic {
                    let live = neighbors[Life as usize];
                    if live == 3 || (live == 2 && c == Life) {
                        Life
                    } else {
                        Empty
                    }
                } else {
                    let roll = self.random.roll();
                    if self.mode == Mode::Chaos && roll < CHAOS_RATE {
                        self.random.spawn(self.mode)
                    } else {
                        evolve(c, neighbors, roll)
                    }
                };
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
        self.generation += 1;
    }
    pub fn strike(&mut self, event: Event, view: Viewport) -> Impact {
        use Event::*;
        let w = if matches!(event, Meteor | Tornado) {
            CRATER.min(view.cols)
        } else {
            view.cols
        };
        let h = if event == Tornado {
            view.rows
        } else {
            CRATER.min(view.rows)
        };
        let left = view.left + self.random.position(view.cols - w + 1);
        let top = view.top + self.random.position(view.rows - h + 1);
        let phase = if event == Meteor {
            0
        } else {
            self.random.roll()
        };
        let replacement = match (self.mode, event) {
            (Mode::Classic, _) => Empty,
            (_, Earthquake) => Rock,
            (_, Tsunami) => Water,
            _ => Empty,
        };
        let mut cells = vec![false; self.cells.len()];
        for y in 0..h {
            for x in 0..w {
                if event.hits(x, y, w, h, phase) {
                    let i = self.index(left + x, top + y);
                    cells[i] = true;
                    self.cells[i] = replacement;
                }
            }
        }
        Impact { event, cells }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub left: usize,
    pub top: usize,
    pub cols: usize,
    pub rows: usize,
}
impl Event {
    fn hits(self, x: usize, y: usize, w: usize, h: usize, phase: usize) -> bool {
        let local = |v: usize, n: usize| {
            if n < CRATER {
                (2 * v + 1) * CRATER / (2 * n)
            } else {
                v
            }
        };
        let (lx, ly) = (local(x, w), local(y, h));
        match self {
            Self::Meteor => lx.min(CRATER - 1 - lx) + ly.min(CRATER - 1 - ly) >= CORNER_CUT,
            Self::Tornado => {
                const RADIUS: usize = 2;
                let center = RADIUS + SWAY[(y + phase) % SWAY.len()];
                lx.abs_diff(center) <= RADIUS - y * (RADIUS + 1) / h
            }
            Self::Earthquake => {
                let start = (1 + FAULT[(x + phase) % FAULT.len()]) * h / CRATER;
                y == start || y == start + 1
            }
            Self::Tsunami => ly >= SWAY[(x + phase) % SWAY.len()],
        }
    }
}
fn evolve(cell: Cell, neighbors: [usize; 8], roll: usize) -> Cell {
    let [_, _, _, _, grass, hares, wolves, spores] = neighbors;
    match cell {
        Water | Rock => cell,
        Grass if hares > 0 && roll < GRAZE => Hare,
        Hare if wolves > 0 && roll < HUNT => Wolf,
        Hare if grass == 0 || roll < HARE_DEATH => Empty,
        Wolf if hares == 0 || roll < WOLF_DEATH => Empty,
        Spore if roll < GERMINATE => Grass,
        Spore => Empty,
        Empty if spores > 0 && roll < SPREAD => Spore,
        Empty if roll < BASE_GROWTH + grass * NEIGHBOR_GROWTH => Grass,
        _ => cell,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blinker_across_both_edges() {
        let mut w = World::new(10, 1, Mode::Classic);
        w.cells.fill(Empty);
        for i in [9, 0, 1] {
            w.cells[i] = Life;
        }
        let start = w.cells.clone();
        w.step();
        assert_eq!(w.population(), 3);
        for i in [40, 0, 10] {
            assert_eq!(w.cells[i], Life);
        }
        w.step();
        assert_eq!(w.cells, start);
    }

    #[test]
    fn blood_reference_boards() {
        // Row-major glyph checksums from Blood, grouped by mode then width.
        let expected = [
            [839615614, 95868621, 643505524, 288237260],
            [594360831, 245673174, 109767351, 376818553],
            [35857509, 485554038, 901571657, 219760960],
            [768102004, 484238776, 178435581, 285137126],
            [711917501, 575707575, 625890373, 919391513],
            [714538144, 822286894, 197470344, 903626675],
            [768102004, 760140416, 661756889, 156025244],
            [711917501, 737482170, 39285405, 314768755],
            [714538144, 905877088, 560022675, 314636958],
        ];
        let mut boards = expected.into_iter();
        for mode in [Mode::Classic, Mode::Ecosystem, Mode::Chaos] {
            for width in [56, 112, 224] {
                let mut w = World::new(width, INITIAL_SEED, mode);
                let view = Viewport {
                    left: width - 12,
                    top: width / 2 - 6,
                    cols: 28,
                    rows: 14,
                };
                for (stage, checksum) in boards.next().unwrap().into_iter().enumerate() {
                    match stage {
                        1 => {
                            for _ in 0..10 {
                                w.step()
                            }
                        }
                        2 => {
                            for e in [
                                Event::Meteor,
                                Event::Tornado,
                                Event::Earthquake,
                                Event::Tsunami,
                            ] {
                                w.strike(e, view);
                            }
                        }
                        3 => w.step(),
                        _ => (),
                    }
                    let actual = w
                        .cells
                        .iter()
                        .fold(0u64, |h, c| (h * 257 + c.glyph() as u64) % 1_000_000_007);
                    assert_eq!(actual, checksum, "{mode:?} width {width} stage {stage}");
                }
            }
        }
    }
}
