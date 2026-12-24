![Bloodline, a red planet above a pixel-art valley](banner.png)

# Bloodline

A native ASCII sandbox built in [Blood](https://github.com/anomalyco/blood). Grow a forest, drop a meteor or watch a glider cross the edge of the world.

![Bloodline in Ecosystem mode with seed 82741](preview.png)

## Run on macOS

Install [Blood 0.0.21](https://github.com/anomalyco/blood/releases/tag/v0.0.21) and Xcode Command Line Tools 16.3 or newer. From the project folder, run

```sh
blood pkg fetch
blood run
```

Bloodline opens paused. Press **Space** to start. The sidebar counts the whole world, including cells outside the visible area. Each bar shows the fraction of the world covered by living cells for one generation.

## Try a glider

Select **Classic**, press **Clear** and click five cells to draw this pattern. Dots mark empty cells.

```text
.#.
..#
###
```

Press **Step** four times. The glider moves one cell down and one cell right. Both axes wrap, so it can travel indefinitely on an empty board.

## Worlds

| Mode | Rules |
| --- | --- |
| Classic | A dead cell becomes alive with three live neighbors. A live cell survives with two or three. |
| Ecosystem | Grass spreads over empty ground. Hares feed on grass and wolves feed on hares. Spores can spread or turn into grass. Water and rock stay fixed. |
| Chaos | Each generation gives every cell a 7% chance of a random replacement, including terrain. Other cells follow Ecosystem rules. |

All cells update together from the previous generation. Population counts include grass and spores. The chart keeps 32 generations.

## Controls

| Control | Action |
| --- | --- |
| Space or Play | Start or pause |
| Step | Pause and advance one generation |
| Speed multiplier | Cycle through 1×, 2×, 4× and 8× |
| Click a cell | Toggle life in Classic or cycle through species and terrain |
| Restart | Regenerate the current seed with the same size and mode |
| New seed | Advance to the next deterministic seed |
| Clear | Pause and empty the world |
| Meteor | Clear a random patch in view. Orange stars briefly mark the impact. |
| Dimensions | Regenerate at 56 × 28, 112 × 56 or 224 × 112 |
| Zoom and arrow keys | Switch between 1× and 2× and pan across the world |

## Development

```sh
blood test
blood check
blood lint
blood build
./bloodline --headless-render preview.png --frames 3
```

[world.blood](world.blood) defines the rules and seeded generator. [main.blood](main.blood) handles input and timers. [view.blood](view.blood) draws the grid and controls with Blood’s native UI toolkit.
