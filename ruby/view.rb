require_relative "game"
require_relative "raylib"

SIDEBAR_WIDTH = 940
SIDEBAR_HEIGHT = 700
REGULAR_WIDTH = 710
REGULAR_HEIGHT = 550
SPLIT_WIDTH = 810
TITLE_WIDTH = 660
SUMMARY_WIDTH = 870
ROW_GAP = 16
COMPACT_GAP = 5
BOTTOM = 10
PANEL_RADIUS = 12
SLIDER_SPAN = 200
COMPACT_SPAN = 120
HISTORY_HEIGHT = 61
OUTER = 22
PADDING = 14
PANEL = 230
PANEL_GAP = 18
BUTTON = 32
GAP = 8
PITCH_X = 13
PITCH_Y = 18
CREAM = 0xffe5aa
MUTED = 0x91a7b7
GREEN = 0x62d5a2
ACCENT = 0xe22222
PANEL_BG = 0x15232e
GRID_BG = 0x070e16
WHITE = 0xffffff
LEFT = 0
CENTER = 1
RIGHT = 2
SPECIES = ["", "Life", "Water", "Rock", "Grass", "Hares", "Wolves", "Spores"]
KEYS = ["KEY", "Space", "N", "F", "R", "S", "C", "D", "KEY", "1", "2", "3", "A",
        "KEY", "Arrows", "Z / -", "I J K L", "Enter", "Esc", "H", "Click", "KEY", "M", "T", "E", "W"]
ACTIONS = ["SIMULATION", "Play or pause", "Step one generation", "Cycle speed", "Restart seed",
           "New seed", "Clear world", "Change dimensions", "MODE", "Classic", "Ecosystem", "Chaos",
           "ASCII or pixel art", "VIEW & EDIT", "Pan map", "Zoom in / out", "Up / left / down / right",
           "Edit center cell", "Hide cursor or help", "Toggle shortcuts", "Edit selected cell",
           "EVENTS", "Meteor", "Tornado", "Earthquake", "Tsunami"]

class View
  # @param game [Game] current session
  def initialize(game)
    @game = game
    @dragging = false
    @hand = false
  end

  # @return [void] draw a frame in logical window coordinates
  def draw
    width = Ray.GetScreenWidth
    height = Ray.GetScreenHeight
    sidebar = width >= SIDEBAR_WIDTH && height >= SIDEBAR_HEIGHT
    regular = width >= REGULAR_WIDTH && height >= REGULAR_HEIGHT
    split = width < SPLIT_WIDTH
    gap = regular ? ROW_GAP : COMPACT_GAP
    top = OUTER + BUTTON + gap
    w = width - 2 * OUTER - (sidebar ? PANEL + PANEL_GAP : 0)
    h = height - top - BOTTOM - (split ? 3 : 2) * (BUTTON + gap) - gap
    @game.resize((w - 2 * PADDING) / PITCH_X, (h - 2 * PADDING) / PITCH_Y)
    @now = Ray.GetTime
    @game.tick(@now)
    key = Ray.bl_key
    while !key.empty?
      @game.press(key, @now)
      key = Ray.bl_key
    end
    @mx = Ray.GetMouseX
    @my = Ray.GetMouseY
    @click = Ray.bl_clicked == 1
    @hand = false
    controls(width, top + h + gap, gap, split, sidebar)
    Ray.bl_hand(@hand ? 1 : 0)
    Ray.bl_box(OUTER, top, w, h, GRID_BG, PANEL_RADIUS)
    if @game.help
      guide(top, w, h)
    else
      board(OUTER + PADDING, top + PADDING, w - 2 * PADDING, h - 2 * PADDING)
    end
    if sidebar
      stats(OUTER + w + PANEL_GAP, top, h)
    end
  end

  private

  # @return [Boolean] point lies in the half-open rectangle
  def over?(x, y, w, h)
    @mx >= x && @mx < x + w && @my >= y && @my < y + h
  end

  # @return [void]
  def board(x, y, w, h)
    g = @game
    if @click && over?(x, y, w, h)
      g.paint(((@mx - x + 1) * g.cols - 1) / w, ((@my - y + 1) * g.rows - 1) / h)
    end
    layout = [x, y, w, h, g.world.width, g.world.height, g.left, g.top, g.cols, g.rows,
              g.zoom, g.art ? 1 : 0, g.cursor ? 1 : 0, g.flashing ? 1 : 0]
    Ray.bl_grid(g.world.cells, g.world.impact, layout)
  end

  # @return [Integer] horizontal start of the next control
  def button(x, y, w, title, key, active)
    hover = over?(x, y, w, BUTTON)
    if hover
      @hand = true
      @game.press(key, @now) if @click
    end
    bg = active ? ACCENT : 0x233847
    if hover
      bg = active ? 0xff4938 : 0x385569
    end
    Ray.bl_box(x, y, w, BUTTON, bg, 7)
    Ray.bl_text(title, x + w / 2, y + BUTTON / 2, 14, WHITE, CENTER)
    x + w + GAP
  end

  # @return [void]
  def controls(width, y, gap, split, sidebar)
    g = @game
    right = width - OUTER
    x = OUTER
    if width >= TITLE_WIDTH
      Ray.bl_text("BLOODLINE", x, OUTER + BUTTON / 2, 24, 0xff6658, LEFT)
      x += 142
    end
    x = button(x, OUTER, 94, g.art ? "ASCII" : "Pixel art", "A", g.art)
    x = button(x, OUTER, 74, "Keys H", "H", g.help)
    if !sidebar && width >= SUMMARY_WIDTH
      Ray.bl_text("GEN #{g.world.generation}   POP #{g.world.population}", x, OUTER + BUTTON / 2, 12, MUTED, LEFT)
    end
    x = button(right - 280, OUTER, 86, "Classic", "1", g.world.mode == CLASSIC)
    x = button(x, OUTER, 104, "Ecosystem", "2", g.world.mode == ECOSYSTEM)
    button(x, OUTER, 74, "Chaos", "3", g.world.mode == CHAOS)
    x = button(OUTER, y, 68, g.playing ? "Pause" : "Play", "Space", true)
    x = button(x, y, 60, "Step", "N", false)
    x = button(x, y, 54, "#{g.speed}x", "F", false)
    x = button(x, y, 84, "Restart", "R", false)
    x = button(x, y, 94, "New seed", "S", false)
    if split
      x = OUTER
      y += BUTTON + gap
    end
    x = button(x, y, 72, "Clear", "C", false)
    button(x, y, 78, "Meteor", "M", false)
    button(right - 108, y, 108, "#{g.world.width} x #{g.world.height}", "D", false)
    y += BUTTON + gap
    x = button(OUTER, y, 84, "Tornado", "T", false)
    x = button(x, y, 108, "Earthquake", "E", false)
    button(x, y, 86, "Tsunami", "W", false)
    slider(right, y + BUTTON / 2, width >= REGULAR_WIDTH)
  end

  # @return [void]
  def slider(right, y, wide)
    span = wide ? SLIDER_SPAN : COMPACT_SPAN
    start = right - span - 26
    hover = over?(start - GAP, y - BUTTON / 2, span + 2 * GAP, BUTTON)
    @dragging = (hover && @click) || (@dragging && Ray.bl_held == 1)
    if @dragging
      @game.zoom_to(((@mx - start) * MAX_ZOOM + span / 2) / span)
    end
    if hover || @dragging
      @hand = true
    end
    zoom = @game.zoom
    if wide
      Ray.bl_text("ZOOM", start - 144, y, 12, MUTED, LEFT)
    end
    Ray.bl_text(zoom == 0 ? "World" : "#{zoom}x", start - 100, y, 14, CREAM, LEFT)
    Ray.bl_text("World", start - 12, y, 12, MUTED, RIGHT)
    Ray.bl_text("#{MAX_ZOOM}x", right, y, 12, MUTED, RIGHT)
    Ray.bl_box(start, y - 2, span, 4, 0x385569, 2)
    Ray.bl_box(start + span * zoom / MAX_ZOOM - GAP, y - GAP, GAP * 2, GAP * 2, GREEN, GAP)
  end

  # @return [void]
  def guide(top, w, h)
    rows = KEYS.length / 2
    col = (w - GAP) / 2
    pitch = [h / rows, 42].min
    size = col < 320 ? 12 : 14
    KEYS.each_with_index do |key, i|
      x = OUTER + i / rows * (col + GAP)
      y = top + i % rows * pitch
      header = key == "KEY"
      Ray.bl_box(x, y, col, pitch - 1, header ? 0x294152 : PANEL_BG, 0)
      Ray.bl_text(key, x + GAP, y + pitch / 2, size, CREAM, LEFT)
      Ray.bl_text(ACTIONS[i], x + (col < 320 ? 76 : 100), y + pitch / 2, size, header ? GREEN : WHITE, LEFT)
    end
  end

  # @return [void]
  def stats(x, y, h)
    world = @game.world
    Ray.bl_box(x, y, PANEL, h, PANEL_BG, PANEL_RADIUS)
    x += PANEL_GAP
    y += PANEL_GAP
    Ray.bl_text("GENERATION", x, y + 6, 12, MUTED, LEFT)
    Ray.bl_text(world.generation.to_s, x, y + 40, 28, CREAM, LEFT)
    Ray.bl_text("POPULATION", x, y + 78, 12, MUTED, LEFT)
    Ray.bl_text(@game.history.last.to_s, x, y + 112, 28, CREAM, LEFT)
    @game.history.each_with_index do |count, i|
      bar = 1 + HISTORY_HEIGHT * count / world.cells.length
      Ray.bl_box(x + i * 6, y + 204 - bar, 4, bar, GREEN, 0)
    end
    Ray.bl_text("FIELD GUIDE", x, y + 222, 12, MUTED, LEFT)
    counts = world.counts
    row = y + 250
    [LIFE, GRASS, HARE, WOLF, SPORE, WATER, ROCK].each do |cell|
      if (cell == LIFE) == (world.mode == CLASSIC)
        Ray.bl_mark(cell, x, row - 9, 18, 18, @game.art ? 1 : 0, 0)
        Ray.bl_text(SPECIES[cell], x + 26, row, 14, WHITE, LEFT)
        Ray.bl_text(counts[cell].to_s, x + PANEL - 2 * PANEL_GAP, row, 14, WHITE, RIGHT)
        row += 30
      end
    end
    Ray.bl_text("SEED  #{world.seed}", x, y + h - 2 * PANEL_GAP - 6, 12, MUTED, LEFT)
  end
end
