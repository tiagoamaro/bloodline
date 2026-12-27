require_relative "world"

MAX_SPEED = 32
MAX_ZOOM = 8
STEP_SECONDS = 0.4
FLASH_SECONDS = 0.85
HISTORY = 32
PAN_X = 4
PAN_Y = 2

class Game
  attr_reader :world, :speed, :zoom, :art, :help, :cursor, :playing, :history
  attr_reader :left, :top, :cols, :rows, :flashing

  # @param art [Boolean] start with sprites
  def initialize(art)
    @world = World.new(START_WIDTH, INITIAL_SEED, ECOSYSTEM)
    @speed = 1
    @zoom = 1
    @art = art
    @help = false
    @cursor = false
    @playing = false
    @flashing = false
    @next_tick = 0.0
    @fade = 0.0
    @left = 0
    @top = 0
    @history = Array.new(HISTORY, 0)
    record
    resize(START_WIDTH, START_WIDTH / 2)
  end

  # @return [void] update visible dimensions without reseeding
  def resize(base_cols, base_rows)
    @base_cols = base_cols
    @base_rows = base_rows
    @cols = visible(base_cols, @world.width)
    @rows = visible(base_rows, @world.height)
  end

  # @return [void] preserve the center cell across zoom changes
  def zoom_to(level)
    @help = false
    cx = @left + @cols / 2
    cy = @top + @rows / 2
    @zoom = level.clamp(0, MAX_ZOOM)
    resize(@base_cols, @base_rows)
    @left = (cx + @world.width - @cols / 2) % @world.width
    @top = (cy + @world.height - @rows / 2) % @world.height
  end

  # @return [void] advance playback and expire event highlights
  def tick(now)
    if @playing && now >= @next_tick
      advance
      @next_tick = now + STEP_SECONDS / @speed
    end
    if now >= @fade
      @flashing = false
    end
  end

  # @return [void] edit a viewport-relative position
  def paint(x, y)
    @world.edit(@world.index(@left + x, @top + y))
    record
  end

  # @return [void] keyboard and button actions share the same bindings
  def press(key, now)
    if key != "H"
      @help = false
    end
    width = @world.width
    seed = @world.seed
    mode = @world.mode
    case key
    when "1", "2", "3"
      restart(width, seed, key.to_i - 1)
    when "Space"
      @playing = !@playing
      @next_tick = now + STEP_SECONDS / @speed
    when "N"
      @playing = false
      advance
    when "F"
      @speed = @speed == MAX_SPEED ? 1 : @speed * 2
    when "R"
      restart(width, seed, mode)
    when "S"
      restart(width, @world.next_seed, mode)
    when "D"
      restart(width == MAX_WIDTH ? START_WIDTH : width * 2, seed, mode)
    when "C"
      @playing = false
      @world.clear
      reset_history
    when "A"
      @art = !@art
    when "H"
      @help = !@help
    when "Esc"
      @cursor = false
    when "Left"
      pan(-PAN_X, 0)
    when "Right"
      pan(PAN_X, 0)
    when "Up"
      pan(0, -PAN_Y)
    when "Down"
      pan(0, PAN_Y)
    when "I"
      aim(0, -1)
    when "J"
      aim(-1, 0)
    when "K"
      aim(0, 1)
    when "L"
      aim(1, 0)
    when "Enter"
      paint(@cols / 2, @rows / 2)
    when "Z"
      zoom_to((@zoom + 1) % (MAX_ZOOM + 1))
    when "-"
      zoom_to(@zoom - 1)
    when "M", "T", "E", "W"
      event = METEOR
      if key == "T"
        event = TORNADO
      elsif key == "E"
        event = EARTHQUAKE
      elsif key == "W"
        event = TSUNAMI
      end
      @world.strike(event, @left, @top, @cols, @rows)
      @flashing = true
      @fade = now + FLASH_SECONDS
      record
    end
  end

  private

  # @return [Integer] visible span at the current magnification
  def visible(base, limit)
    return limit if @zoom == 0
    [[base, limit].min / @zoom, 1].max
  end

  # @return [void]
  def aim(dx, dy)
    @cursor = true
    pan(dx, dy)
  end

  # @return [void]
  def pan(dx, dy)
    @left = (@left + @world.width + dx) % @world.width
    @top = (@top + @world.height + dy) % @world.height
  end

  # @return [void]
  def restart(width, seed, mode)
    @world = World.new(width, seed, mode)
    @left = 0
    @top = 0
    resize(@base_cols, @base_rows)
    reset_history
  end

  # @return [void]
  def reset_history
    @flashing = false
    @history.fill(0)
    record
  end

  # @return [void]
  def record
    @history[HISTORY - 1] = @world.population
  end

  # @return [void]
  def advance
    @world.step
    (HISTORY - 1).times { |i| @history[i] = @history[i + 1] }
    record
  end
end
