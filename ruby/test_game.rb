require_relative "game"

# @return [void] fail the executable on the first behavior mismatch
def check(ok, message)
  if !ok
    puts message
    exit 1
  end
end

game = Game.new(false)
game.resize(42, 20)
game.press("1", 0.0)
game.press("C", 0.0)
game.press("J", 0.0)
game.press("I", 0.0)
game.press("Enter", 0.0)
check(game.history.last == 1 && game.cursor, "edit across seam")
game.zoom_to(8)
game.press("Enter", 0.0)
check(game.world.population == 0, "zoom preserves center")
game.press("Z", 0.0)
check(game.cols == START_WIDTH && game.zoom == 0, "world zoom")
game.press("H", 0.0)
check(game.help, "shortcut guide")
game.press("Esc", 0.0)
check(!game.cursor && !game.help, "dismiss guide")
game.press("3", 0.0)
game.press("D", 0.0)
game.press("S", 0.0)
check(game.world.mode == CHAOS && game.world.width == START_WIDTH * 2, "mode and dimensions")
check(game.world.seed != INITIAL_SEED, "new seed")
game.press("A", 0.0)
5.times { game.press("F", 0.0) }
check(game.art && game.speed == MAX_SPEED, "sprites and speed")
game.press("Space", 0.0)
game.tick(STEP_SECONDS / MAX_SPEED)
check(game.world.generation == 1, "playback")
game.press("N", 1.0)
game.tick(2.0)
check(!game.playing && game.world.generation == 2, "pause and step")
game.press("W", 2.0)
check(game.flashing && game.history.last == game.world.population, "impact history")
game.tick(3.0)
check(!game.flashing, "impact fade")
game.press("R", 3.0)
check(game.world.generation == 0 && game.history.first == 0, "restart")
puts "Game controls passed"
