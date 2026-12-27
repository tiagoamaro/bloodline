![Bloodline, a red planet above a pixel-art valley](assets/banner.png)

# Bloodline

Bloodline is a native cellular automaton sandbox with three implementations, [Blood](blood/), [Rust](rust/) and [Ruby compiled with Spinel](ruby/). Grow a forest, drop a meteor or watch a glider cross the edge of the world.

All three versions use the same simulation rules, seeded generator, controls and [sprite sheet](assets/sprites.png). The native toolkits render fonts and buttons slightly differently.

## Run on macOS

Choose one version. Start in the repository root.

### Rust

Install [Rust](https://rustup.rs/) 1.95 or newer. Cargo builds the desktop app with eframe, egui and wgpu. The executable includes the sprites.

```sh
cd rust
cargo run --locked
```

Use `cargo run --locked -- --art` to start in pixel-art mode.

### Blood

Install [Blood 0.0.21](https://github.com/anomalyco/blood/releases/tag/v0.0.21) and Xcode Command Line Tools 16.3 or newer. Run from `blood/` so the app can load `../assets/sprites.png`.

```sh
cd blood
blood pkg fetch
blood run
```

Use `blood run -- --art` to start in pixel-art mode.

### Ruby with Spinel

[Spinel](https://github.com/matz/spinel) compiles the Ruby code to a native executable. A [raylib](https://www.raylib.com/) adapter draws the board and handles window input. The executable needs the shared sprite sheet at runtime. Run it from `ruby/`.

Use Xcode Command Line Tools, Ruby 4 with Prism and YJIT, and the GitHub CLI. To build with the tested macOS releases without a system-wide installation, run the following commands.

```sh
cd ruby
mkdir -p build
gh release download 2026.12.22.1 --repo matz/spinel --pattern spinel-2026.12.22.1.tar.xz --dir build
tar -xf build/spinel-2026.12.22.1.tar.xz -C build
make -C build/spinel-2026.12.22.1
gh release download 6.2 --repo raysan5/raylib --pattern raylib-6.2_macos.tar.gz --dir build
tar -xf build/raylib-6.2_macos.tar.gz -C build
make
./build/bloodline
```

Use `./build/bloodline --art` for pixel art. To use existing installations, pass `SPINEL=/path/to/spinel RAYLIB=/path/to/raylib` to `make`. The raylib directory must contain `include/raylib.h` and `lib/libraylib.a`.

## Previews

All three apps open paused on Ecosystem seed 82741. Press **Space** to start or pause. Press **A** to switch artwork without restarting.

| Blood | Rust | Ruby (Spinel) |
| --- | --- | --- |
| ![Blood ASCII](previews/blood-ascii.png) | ![Rust ASCII](previews/rust-ascii.png) | ![Ruby ASCII](previews/ruby-ascii.png) |
| ![Blood pixel art](previews/blood-art.png) | ![Rust pixel art](previews/rust-art.png) | ![Ruby pixel art](previews/ruby-art.png) |

## Try a glider

Select **Classic**, press **Clear** and click five cells to draw this pattern. Dots mark empty cells.

```text
.#.
..#
###
```

Press **Step** four times. The glider moves one cell down and one cell right. Both axes wrap, so it can travel indefinitely on an empty board.

## Worlds

**Selecting a mode or changing world dimensions regenerates the planet from the current seed.** This discards edits and resets the generation counter. Resizing the window only changes the view.

| Mode | Rules |
| --- | --- |
| Classic | A dead cell becomes alive with three live neighbors. A live cell survives with two or three. |
| Ecosystem | Grass spreads over empty ground. Hares feed on grass and wolves feed on hares. Spores can spread or turn into grass. Water and rock stay fixed. |
| Chaos | Each generation gives every cell a 7% chance of a random replacement, including terrain. Other cells follow Ecosystem rules. |

All cells update together from the previous generation. The sidebar counts living cells across the whole planet, including grass and spores. Each bar shows the fraction of the planet covered by life for one of the last 32 generations.

If the sidebar disappears, enlarge the window to at least 940 × 700 points.

### Edit cells

Click any cell to edit it. Press **Enter** to edit the center cell. In Classic, each edit toggles life. In Ecosystem and Chaos, repeated edits cycle through the following states.

```text
Empty → Grass → Hare → Wolf → Spore → Water → Rock → Empty
  .       *       o      @       +       ~       ^      .
```

## Controls

Press **H** or click **Keys** to open the shortcut table. Press **H** again or **Esc** to close it. Opening the table leaves playback running.

Use letter keys without modifiers. The pointer changes to a hand over buttons and the zoom slider.

| Key | Action |
| --- | --- |
| 1 / 2 / 3 | Choose Classic, Ecosystem or Chaos |
| Space | Start or pause |
| N | Pause and step one generation |
| F | Cycle speed through 1×, 2×, 4×, 8×, 16× and 32× |
| R | Restart with the same seed, size and mode |
| S | Generate the next seed |
| C | Pause and clear the world |
| D | Cycle dimensions through 56 × 28, 112 × 56 and 224 × 112 |
| `Z` / `-` | Zoom in or out by one step. Z wraps from 8× to World. |
| Arrows | Pan across the world |
| I / J / K / L | Pan one cell up, left, down or right and highlight the center cell |
| Enter | Edit the center cell. Clicking any cell edits it directly. |
| Esc | Hide the cursor and close the guide |
| A | Switch between ASCII and pixel art |
| H | Toggle the shortcut guide |

Drag the zoom slider between **World** and **8×**. World fits the entire planet in the window using colored squares in both modes. The center cell stays in place as you zoom.

## Events

Events strike inside the current view, even when it wraps across an edge. Colored symbols briefly mark each impact. In Classic, every event clears the affected cells.

| Key | Event | Ecosystem and Chaos |
| --- | --- | --- |
| M | Meteor | Clear a round crater |
| T | Tornado | Clear a winding path that narrows from top to bottom |
| E | Earthquake | Raise a jagged ridge of rock |
| W | Tsunami | Flood a band of cells with water |

## Development

The [Rust](rust/src/world.rs) and [Ruby](ruby/test_world.rb) simulation tests compare 36 board checksums against Blood. They cover every mode and size at generation zero, after ten steps, after four disasters and one step later.

### Ruby

Run from `ruby/` after the setup above. The same [world](ruby/world.rb) runs under all three engines.

```sh
make test       # 36 Blood reference checks each on CRuby, YJIT and Spinel
make benchmark  # verify final boards and print microseconds per generation
make previews   # render both PNGs using a hidden raylib window
```

### Rust

Run from `rust/`. The [renderer](rust/src/capture.rs) uses the same wgpu drawing code for screenshots without opening a window. Headless rendering requires a compatible graphics adapter.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
./target/debug/bloodline --headless-render ../previews/rust-ascii.png --frames 3
./target/debug/bloodline --art --headless-render ../previews/rust-art.png --frames 3
```

### Blood

Run from `blood/`.

```sh
blood test
blood check
blood lint
blood build
./bloodline --headless-render ../previews/blood-ascii.png --frames 3
./bloodline --art --headless-render ../previews/blood-art.png --frames 3
```

## License

The [MIT License](LICENSE) covers Bloodline and its artwork, including the ImageGen [banner](assets/banner.png), [sprite sheet](assets/sprites.png) and all six previews. You can use, reproduce, modify and distribute these assets, including commercially. Include the copyright and permission notice with copies or substantial portions.

## Benchmarks

Rust ran the default 56 × 28 Ecosystem simulation **3.19× as fast as Blood**. Rust also led in Chaos. Blood ran Classic **1.29–1.30× as fast as Rust** across all three board sizes.

These results are for commit `f89e28f` on an Apple M4 Pro running macOS 27.3, with Blood 0.0.21 and Rust 1.99.1.

### Simulation

Lower times are better. Both engines produced identical final ASCII boards in every run.

| Mode | Board | Blood (µs/generation) | Rust (µs/generation) | Faster engine |
| --- | ---: | ---: | ---: | ---: |
| Classic | 56 × 28 | 13.21 | 17.11 | Blood 1.29× |
| Classic | 112 × 56 | 53.20 | 68.64 | Blood 1.29× |
| Classic | 224 × 112 | 211.43 | 275.35 | Blood 1.30× |
| Ecosystem | 56 × 28 | 41.98 | 13.17 | Rust 3.19× |
| Ecosystem | 112 × 56 | 167.91 | 55.92 | Rust 3.00× |
| Ecosystem | 224 × 112 | 663.07 | 215.16 | Rust 3.08× |
| Chaos | 56 × 28 | 55.04 | 15.92 | Rust 3.46× |
| Chaos | 112 × 56 | 222.26 | 63.17 | Rust 3.52× |
| Chaos | 224 × 112 | 879.43 | 244.08 | Rust 3.60× |

Temporary command-line drivers called Blood’s `advance` and Rust’s `World::step` directly, without rendering or history tracking. The drivers used `blood build --release` and `rustc --edition 2024 -O`.

Each board ran for 128 generations. Starting at seed 82741, the small, medium and large boards used 16, 4 and 1 consecutive seeds respectively. Each run repeated its seed set four times for 12,845,056 cell updates.

After one warm-up, we alternated engine order over seven timed runs per case. We subtracted the median runtime with zero steps from the median full runtime, then divided by the number of generations. This accounts for process startup, board setup and output.

### Headless preview export

Both release builds exported the same 2100 × 1448 PNGs byte for byte. Each time includes startup, graphics initialization and PNG output. These measurements don’t predict interactive frame rates.

| Preview | Blood (ms) | Rust (ms) | Faster engine |
| --- | ---: | ---: | ---: |
| ASCII | 72.57 | 59.86 | Rust 1.21× |
| Pixel art | 88.96 | 65.20 | Rust 1.36× |

Each result is the median of ten runs after one warm-up, alternating engine order. Both builds used `--headless-render <path> --frames 1` with seed 82741 at generation zero. Pixel art also used `--art`.
