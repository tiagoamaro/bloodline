![Bloodline, a red planet above a pixel-art valley](banner.png)

# Bloodline

A native cellular automaton sandbox built in [Blood](https://github.com/anomalyco/blood). Grow a forest, drop a meteor or watch a glider cross the edge of the world.

## Previews

Both views show Ecosystem seed 82741 at generation zero. Press **A** to switch without restarting.

### ASCII

![ASCII map with colored characters for grass, hares, wolves and terrain](preview.png)

### Pixel art

![The same map with pixel-art animals, grass, mushrooms, waves and mountains](preview-art.png)

## Run on macOS

Install [Blood 0.0.21](https://github.com/anomalyco/blood/releases/tag/v0.0.21) and Xcode Command Line Tools 16.3 or newer. From the project folder, run

```sh
blood pkg fetch
blood run
```

Run from the project folder so Bloodline can load [sprites.png](sprites.png). Use `blood run -- --art` to start in pixel-art mode.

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

Press **H** or click **Keys** to open the shortcut table. It groups controls by simulation, mode, view and editing, and events. Use unmodified letter keys. The pointer changes to a hand over buttons and the zoom slider.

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
| Z / − | Zoom in or out by one step. Z wraps from 8× to World. |
| Arrows | Pan across the world |
| I / J / K / L | Move the center cursor up, left, down or right by one cell |
| Enter | Edit the center cell. Clicking any cell edits it directly. |
| Esc | Hide the cursor or close the guide |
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

```sh
blood test
blood check
blood lint
blood build
./bloodline --headless-render preview.png --frames 3
./bloodline --art --headless-render preview-art.png --frames 3
```

[world.blood](world.blood) defines the rules and seeded generator. [main.blood](main.blood) handles input and timers. [view.blood](view.blood) draws the grid and controls with Blood’s native UI toolkit.

## License

The [MIT License](LICENSE) covers Bloodline and its artwork, including the ImageGen [banner](banner.png), [sprite sheet](sprites.png) and both previews. You can use, reproduce, modify and distribute these assets, including commercially. Include the copyright and permission notice with copies or substantial portions.
