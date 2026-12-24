![Bloodline, a red planet above a pixel-art valley](assets/banner.png)

# Bloodline

A native cellular automaton sandbox built in [Blood](https://github.com/anomalyco/blood). Grow a forest, drop a meteor or watch a glider cross the edge of the world.

## Previews

Both views show Ecosystem seed 82741 at generation zero. Press **A** to switch without restarting.

### ASCII

![ASCII map with colored characters for grass, hares, wolves and terrain](previews/blood-ascii.png)

### Pixel art

![The same map with pixel-art animals, grass, mushrooms, waves and mountains](previews/blood-art.png)

## Run on macOS

Install [Blood 0.0.21](https://github.com/anomalyco/blood/releases/tag/v0.0.21) and Xcode Command Line Tools 16.3 or newer. Run these commands from the project folder so Bloodline can load [sprites.png](assets/sprites.png).

```sh
cd blood
blood pkg fetch
blood run
```

Bloodline opens paused in ASCII. Use `blood run -- --art` to start in pixel-art mode. Press **Space** to start or pause.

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

Run these commands from `blood/`.

```sh
blood test
blood check
blood lint
blood build
./bloodline --headless-render ../previews/blood-ascii.png --frames 3
./bloodline --art --headless-render ../previews/blood-art.png --frames 3
```

[world.blood](blood/world.blood) defines the rules and seeded generator. [main.blood](blood/main.blood) handles input and timers. [view.blood](blood/view.blood) draws the grid and controls with Blood’s native UI toolkit. [sprites.blood](blood/sprites.blood) loads the sprite sheet and runs the window.

## License

The [MIT License](LICENSE) covers Bloodline and its artwork, including the ImageGen [banner](assets/banner.png), [sprite sheet](assets/sprites.png) and both previews. You can use, reproduce, modify and distribute these assets, including commercially. Include the copyright and permission notice with copies or substantial portions.
