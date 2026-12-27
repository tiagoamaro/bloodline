![Bloodline, a red planet above a pixel-art valley](assets/banner.png)

# Bloodline

Grow a forest, drop a meteor or watch a glider cross the edge of a planet. Bloodline is a cellular automaton sandbox with three native desktop apps written in [Blood](blood/), [Rust](rust/) and [Ruby compiled with Spinel](ruby/).

All three versions use the same simulation rules, seeded generator, controls and [sprite sheet](assets/sprites.png). The native toolkits render fonts and buttons slightly differently.

[Compare six simulation engines](#benchmarks) or [jump to the controls](#controls).

## Run on macOS

Choose one app and start in the repository root. The Ruby benchmarks also run without opening a window.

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

[Spinel](https://github.com/matz/spinel) compiles the Ruby code to a native executable. A [raylib](https://www.raylib.com/) adapter draws the board and handles window input. You can launch the app from any directory. Keep the executable in `ruby/build/` so it can find the repository’s `assets/sprites.png`.

Use Xcode Command Line Tools, Ruby with Prism and the GitHub CLI to build the app. For the benchmark, use **Ruby 4.1.0 compiled with both YJIT and ZJIT**. The JITs run in separate processes. Spinel builds the desktop executable ahead of time.

If you use [mise](https://mise.jdx.dev/), install Rust first so Ruby can compile both JITs. These commands select Ruby in the current shell and leave your global default alone.

```sh
MISE_RUBY_COMPILE=true RUBY_CONFIGURE_OPTS="--enable-yjit --enable-zjit --disable-install-doc" mise install ruby@4.1.0
export PATH="$(mise where ruby@4.1.0)/bin:$PATH"
ruby -v
```

Build Spinel and unpack raylib locally in the ignored `ruby/build/` directory.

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

All three apps open paused in Ecosystem mode with seed 82741. Press **Space** to start or pause. Press **A** to switch artwork without restarting.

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

### Ruby and cross-language benchmarks

Run from `ruby/` after [setting up Spinel](#ruby-with-spinel). In a new shell, use `make benchmark-all RUBY="$(mise where ruby@4.1.0)/bin/ruby"` to select the installed Ruby for one run. CRuby with both JITs off, YJIT, ZJIT and Spinel share the [simulation](ruby/world.rb) and [controls tests](ruby/test_game.rb). Simulation tests and benchmarks run without raylib. The launch check and previews require a graphics session.

`make benchmark-all` also needs `blood` and `rustc` on your PATH. It compiles the [native drivers](benchmarks/) against the same world code as the desktop apps.

```sh
make check-jits     # verify each runtime before timing it
make test           # run the board checks and controls tests on all four Ruby engines
make benchmark      # compare CRuby, YJIT, ZJIT and Spinel
make benchmark-all  # include Blood and Rust
make benchmark-all MEMORY=1  # also report peak resident memory on macOS
make test-launch    # open one desktop frame from ruby/build/ and ruby/
make previews       # render both PNGs using a hidden raylib window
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

**ZJIT beat YJIT in all nine cases on Ruby 4.1.0.** ZJIT ran 1.08–1.27× as many generations per second on the first pass and 1.23–1.40× as many on the second. Spinel led Classic at every size. Rust led Ecosystem and Chaos.

The first two tables report **microseconds per generation**. Lower is faster. Bold marks the fastest engine for each board. The [memory table](#peak-resident-memory) reports peak usage separately.

### Warm simulation

The second pass repeats the same seeds in the same process. On the largest Ecosystem board, ZJIT took 628.74 µs per generation and YJIT took 880.45 µs.

| Mode | Board | Blood | Rust | CRuby (no JIT) | Ruby + YJIT | Ruby + ZJIT | Spinel |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Classic | 56 × 28 | 14.82 | 17.24 | 257.19 | 29.23 | 23.71 | **11.02** |
| Classic | 112 × 56 | 58.84 | 69.20 | 1006.36 | 117.60 | 92.47 | **41.50** |
| Classic | 224 × 112 | 229.14 | 272.49 | 4000.55 | 508.51 | 370.18 | **167.86** |
| Ecosystem | 56 × 28 | 44.57 | **13.02** | 451.27 | 53.77 | 40.45 | 17.12 |
| Ecosystem | 112 × 56 | 177.41 | **52.30** | 1792.78 | 221.13 | 159.42 | 67.05 |
| Ecosystem | 224 × 112 | 690.06 | **209.26** | 7080.88 | 880.45 | 628.74 | 259.05 |
| Chaos | 56 × 28 | 58.09 | **15.22** | 529.60 | 62.75 | 48.19 | 20.22 |
| Chaos | 112 × 56 | 232.78 | **60.60** | 2105.51 | 260.93 | 192.06 | 82.88 |
| Chaos | 224 × 112 | 933.21 | **242.41** | 8452.32 | 989.48 | 758.77 | 306.71 |

### First simulation pass

Each process starts with a fresh runtime. Timing begins when the first board is ready to advance.

| Mode | Board | Blood | Rust | CRuby (no JIT) | Ruby + YJIT | Ruby + ZJIT | Spinel |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Classic | 56 × 28 | 14.85 | 17.32 | 255.55 | 34.57 | 27.78 | **11.04** |
| Classic | 112 × 56 | 58.51 | 68.77 | 1002.92 | 172.75 | 149.09 | **42.56** |
| Classic | 224 × 112 | 232.13 | 271.46 | 4008.42 | 1319.89 | 1187.58 | **174.04** |
| Ecosystem | 56 × 28 | 46.06 | **12.94** | 449.04 | 56.43 | 45.31 | 17.07 |
| Ecosystem | 112 × 56 | 177.01 | **52.56** | 1788.44 | 272.37 | 226.44 | 66.88 |
| Ecosystem | 224 × 112 | 693.96 | **208.79** | 7077.91 | 1801.53 | 1664.01 | 270.63 |
| Chaos | 56 × 28 | 57.97 | **15.10** | 530.86 | 65.80 | 54.09 | 20.09 |
| Chaos | 112 × 56 | 232.00 | **60.37** | 2099.64 | 334.38 | 263.61 | 82.07 |
| Chaos | 224 × 112 | 927.67 | **240.67** | 8450.88 | 2066.77 | 1915.41 | 340.87 |

### Peak resident memory

Ruby + ZJIT used 1.09–2.67 MiB more peak resident memory than Ruby + YJIT across these workloads. Bold marks the lowest **MiB** value per row, including ties at the displayed precision.

| Mode | Board | Blood | Rust | CRuby (no JIT) | Ruby + YJIT | Ruby + ZJIT | Spinel |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Classic | 56 × 28 | **1.62** | 1.64 | 17.25 | 18.52 | 20.30 | 2.73 |
| Classic | 112 × 56 | 1.77 | **1.64** | 17.38 | 18.64 | 19.73 | 3.75 |
| Classic | 224 × 112 | 1.95 | **1.69** | 16.88 | 18.25 | 19.41 | 3.75 |
| Ecosystem | 56 × 28 | **1.62** | **1.62** | 17.58 | 18.78 | 21.17 | 2.73 |
| Ecosystem | 112 × 56 | 1.77 | **1.64** | 17.62 | 18.92 | 20.72 | 3.77 |
| Ecosystem | 224 × 112 | 2.08 | **1.69** | 17.36 | 18.53 | 20.30 | 3.73 |
| Chaos | 56 × 28 | **1.62** | **1.62** | 17.83 | 18.88 | 21.55 | 2.78 |
| Chaos | 112 × 56 | 1.77 | **1.64** | 17.77 | 18.97 | 20.84 | 3.78 |
| Chaos | 224 × 112 | 2.16 | **1.69** | 17.36 | 18.66 | 20.33 | 3.78 |

Run `make benchmark-all MEMORY=1` from `ruby/` on macOS to add `peak_rss_mib` to the CSV. We measured memory separately from the timing tables using the same workloads. Each value is the median of three process peaks reported by `/usr/bin/time -l` as maximum resident set size, converted from bytes to MiB.

Each peak covers startup, both simulation passes and board output, including runtime and JIT memory. The desktop UI and graphics assets are outside this measurement.

### How to reproduce the simulation

Run `make benchmark-all` from `ruby/` after the [development setup](#development). The [runner](ruby/compare.rb) prints six CSV rows per case. Each row reports the median time per generation across three fresh processes. The runner rotates engine order between rounds.

Each process runs the same workload twice. The first pass includes any JIT compilation during simulation. The second pass starts with fresh boards in the same process so compiled code can be reused. Neither pass includes process startup, board construction, drawing, population tracking or output.

Each board advances 128 generations. Starting at seed 82741, the three sizes use 16, 4 and 1 consecutive seeds respectively. Each pass updates 3,211,264 cells. The runner checks all 63 final boards byte for byte across engines, passes and rounds.

We used an Apple M4 Pro running macOS 27.3, Blood 0.0.21 in release mode, Rust 1.99.1 with `-O`, Ruby 4.1.0 and Spinel 2026.12.22.1. The four Ruby columns run [the same source](ruby/world.rb). CRuby has both JITs disabled. YJIT and ZJIT each run with only the named compiler enabled.

### Headless preview export

Only the three desktop apps render previews. Each application reproduced its own 2100 × 1448 previews byte for byte. These times include startup, graphics initialization and PNG output. They don’t measure interactive frame rates.

| Preview | Blood (ms) | Rust (ms) | Ruby with Spinel and raylib (ms) |
| --- | ---: | ---: | ---: |
| ASCII | 75.89 | **63.19** | 291.23 |
| Pixel art | 90.45 | **63.66** | 281.99 |

These earlier measurements used all three apps at `1aee169` with one warm-up and ten timed runs per preview, rotating the order. Each value is the median elapsed time for `--headless-render <path> --frames 1` at generation zero with seed 82741. Pixel art also used `--art`.
