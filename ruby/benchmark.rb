require_relative "world"

GLYPHS = ".#~^*o@+".bytes

mode = ARGV[0].to_i
width = ARGV[1].to_i
steps = ARGV[2].to_i
seed_count = (MAX_WIDTH / width)**2
ARGV[3].to_i.times do
  seed_count.times do |offset|
    world = World.new(width, INITIAL_SEED + offset, mode)
    steps.times { world.step }
    puts world.cells.map { |cell| GLYPHS[cell] }.pack("C*")
  end
end
