#[allow(dead_code)]
#[path = "../rust/src/world.rs"]
mod world;

use std::time::Instant;
use world::{INITIAL_SEED, Mode, World};

fn main() {
    let mut args = std::env::args()
        .skip(1)
        .map(|s| s.parse::<usize>().unwrap());
    let [mode, width, steps, seeds, passes] = std::array::from_fn(|_| args.next().unwrap());
    let mode = [Mode::Classic, Mode::Ecosystem, Mode::Chaos][mode];
    for _ in 0..passes {
        let mut elapsed = 0;
        for offset in 0..seeds {
            let mut board = World::new(width, INITIAL_SEED + offset as u64, mode);
            let start = Instant::now();
            for _ in 0..steps {
                board.step();
            }
            elapsed += start.elapsed().as_nanos();
            println!(
                "{}",
                board.cells.iter().map(|c| c.glyph()).collect::<String>()
            );
        }
        println!("{elapsed}");
    }
}
