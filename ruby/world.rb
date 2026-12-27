CLASSIC = 0
ECOSYSTEM = 1
CHAOS = 2

EMPTY = 0
LIFE = 1
WATER = 2
ROCK = 3
GRASS = 4
HARE = 5
WOLF = 6
SPORE = 7
CELL_TYPES = 8

METEOR = 0
TORNADO = 1
EARTHQUAKE = 2
TSUNAMI = 3
SWAY = [0, 1, 2, 2, 1, 0]
FAULT = [0, 1, 2, 1, 2, 3, 2, 1]

START_WIDTH = 56
MAX_WIDTH = 224
INITIAL_SEED = 82741
MULTIPLIER = 48271
MODULUS = 2147483647
SEED_LIMIT = 99991
CELLS_PER_PATCH = 75
ROCK_INTERVAL = 3
MAX_RADIUS = 4
CHAOS_RATE = 7
LIFE_RATE = 31
GRASS_RATE = 35
HARE_LIMIT = GRASS_RATE + 11
WOLF_LIMIT = HARE_LIMIT + 3
SPORE_LIMIT = WOLF_LIMIT + 3
GRAZE = 27
HUNT = 32
HARE_DEATH = 9
WOLF_DEATH = 12
GERMINATE = 45
SPREAD = 18
BASE_GROWTH = 4
NEIGHBOR_GROWTH = 6
CRATER = 7
CORNER_CUT = 2
FUNNEL_RADIUS = 2
PERCENT = 100

# Eight neighbors fit in four bits per species. Life and grass never coexist.
HARE_UNIT = 16
WOLF_UNIT = HARE_UNIT * HARE_UNIT
SPORE_UNIT = WOLF_UNIT * HARE_UNIT
WEIGHT = [0, 1, 0, 0, 1, HARE_UNIT, WOLF_UNIT, SPORE_UNIT]

class World
  attr_reader :width, :height, :seed, :mode, :cells, :generation, :impact

  # @param width [Integer] twice the board height
  # @param seed [Integer] repeatable initial random state
  # @param mode [Integer] simulation rules
  def initialize(width, seed, mode)
    @width = width
    @height = width / 2
    @seed = seed
    @mode = mode
    @state = seed % (MODULUS - 1) + 1
    @generation = 0
    size = width * @height
    @cells = Array.new(size, EMPTY)
    @buffer = Array.new(size, EMPTY)
    @impact = Array.new(size, 0)
    size.times { |i| @cells[i] = spawn }
    if mode != CLASSIC
      (size / CELLS_PER_PATCH).times do |patch|
        terrain = patch % ROCK_INTERVAL == 0 ? ROCK : WATER
        patch_terrain(position(width), position(@height), 1 + roll % MAX_RADIUS, terrain)
      end
    end
  end

  # @return [Integer] next planet seed
  def next_seed
    @seed * MULTIPLIER % SEED_LIMIT + 1
  end

  # @return [Integer] row-major offset on the torus
  def index(x, y)
    y % @height * @width + x % @width
  end

  # @return [Array<Integer>] totals by cell type
  def counts
    totals = Array.new(CELL_TYPES, 0)
    @cells.each { |cell| totals[cell] += 1 }
    totals
  end

  # @return [Integer] living population across the whole board
  def population
    totals = counts
    @cells.length - totals[EMPTY] - totals[WATER] - totals[ROCK]
  end

  # @return [void]
  def clear
    @cells.fill(EMPTY)
    @generation = 0
  end

  # @return [void]
  def edit(i)
    if @mode == CLASSIC
      @cells[i] = @cells[i] == LIFE ? EMPTY : LIFE
    else
      @cells[i] = [GRASS, EMPTY, ROCK, EMPTY, HARE, WOLF, SPORE, WATER][@cells[i]]
    end
  end

  # @return [void] advance one synchronous generation
  def step
    cells = @cells
    width = @width
    row = 0
    above = cells.length - width
    while row < cells.length
      below = row + width
      if below == cells.length
        below = 0
      end
      left = width - 1
      x = 0
      while x < width
        right = x + 1 == width ? 0 : x + 1
        i = row + x
        cell = cells[i]
        if @mode == CLASSIC
          live = cells[above + left] + cells[above + x] + cells[above + right] +
                 cells[row + left] + cells[row + right] +
                 cells[below + left] + cells[below + x] + cells[below + right]
          @buffer[i] = live == 3 || (live == 2 && cell == LIFE) ? LIFE : EMPTY
        else
          chance = roll
          if @mode == CHAOS && chance < CHAOS_RATE
            @buffer[i] = spawn
          elsif cell == WATER || cell == ROCK
            @buffer[i] = cell
          else
            neighbors = WEIGHT[cells[above + left]] + WEIGHT[cells[above + x]] +
                        WEIGHT[cells[above + right]] + WEIGHT[cells[row + left]] +
                        WEIGHT[cells[row + right]] + WEIGHT[cells[below + left]] +
                        WEIGHT[cells[below + x]] + WEIGHT[cells[below + right]]
            @buffer[i] = evolve(cell, neighbors, chance)
          end
        end
        left = x
        x += 1
      end
      above = row
      row += width
    end
    @cells = @buffer
    @buffer = cells
    @generation += 1
  end

  # @return [void] apply a disaster within a possibly wrapped viewport
  def strike(event, left, top, cols, rows)
    w = event == METEOR || event == TORNADO ? [cols, CRATER].min : cols
    h = event == TORNADO ? rows : [rows, CRATER].min
    origin_x = left + position(cols - w + 1)
    origin_y = top + position(rows - h + 1)
    phase = event == METEOR ? 0 : roll
    replacement = EMPTY
    if @mode != CLASSIC
      if event == EARTHQUAKE
        replacement = ROCK
      elsif event == TSUNAMI
        replacement = WATER
      end
    end
    @impact.fill(0)
    h.times do |y|
      w.times do |x|
        if hit?(event, x, y, w, h, phase)
          i = index(origin_x + x, origin_y + y)
          @impact[i] = event + 1
          @cells[i] = replacement
        end
      end
    end
  end

  private

  # @return [Integer] deterministic percentile
  def roll
    @state = @state * MULTIPLIER % MODULUS
    @state % PERCENT
  end

  # @return [Integer] coordinate within a span
  def position(span)
    roll * span / PERCENT
  end

  # @return [Integer] randomly selected cell
  def spawn
    chance = roll
    if @mode == CLASSIC
      return chance < LIFE_RATE ? LIFE : EMPTY
    end
    return GRASS if chance < GRASS_RATE
    return HARE if chance < HARE_LIMIT
    return WOLF if chance < WOLF_LIMIT
    return SPORE if chance < SPORE_LIMIT
    EMPTY
  end

  # @return [void]
  def patch_terrain(cx, cy, radius, terrain)
    (-radius..radius).each do |dy|
      (-radius..radius).each do |dx|
        if dx * dx + dy * dy <= radius * radius
          @cells[index(cx + dx + @width, cy + dy + @height)] = terrain
        end
      end
    end
  end

  # @return [Integer] next inhabitant from packed neighbor counts
  def evolve(cell, neighbors, chance)
    grass = neighbors % HARE_UNIT
    hares = neighbors % WOLF_UNIT >= HARE_UNIT
    wolves = neighbors % SPORE_UNIT >= WOLF_UNIT
    case cell
    when GRASS
      return HARE if hares && chance < GRAZE
    when HARE
      return WOLF if wolves && chance < HUNT
      return EMPTY if grass == 0 || chance < HARE_DEATH
    when WOLF
      return EMPTY if !hares || chance < WOLF_DEATH
    when SPORE
      return chance < GERMINATE ? GRASS : EMPTY
    when EMPTY
      return SPORE if neighbors >= SPORE_UNIT && chance < SPREAD
      return GRASS if chance < BASE_GROWTH + grass * NEIGHBOR_GROWTH
    end
    cell
  end

  # @return [Integer] coordinate scaled for narrow views
  def local(v, span)
    span < CRATER ? (2 * v + 1) * CRATER / (2 * span) : v
  end

  # @return [Boolean] whether the event covers this position
  def hit?(event, x, y, w, h, phase)
    lx = local(x, w)
    ly = local(y, h)
    case event
    when METEOR
      [lx, CRATER - 1 - lx].min + [ly, CRATER - 1 - ly].min >= CORNER_CUT
    when TORNADO
      center = FUNNEL_RADIUS + SWAY[(y + phase) % SWAY.length]
      (lx - center).abs <= FUNNEL_RADIUS - y * (FUNNEL_RADIUS + 1) / h
    when EARTHQUAKE
      start = (1 + FAULT[(x + phase) % FAULT.length]) * h / CRATER
      y == start || y == start + 1
    else
      ly >= SWAY[(x + phase) % SWAY.length]
    end
  end
end
