require_relative "world"

GLYPHS = ".#~^*o@+".bytes
mode = ARGV[0].to_i
width = ARGV[1].to_i
steps = ARGV[2].to_i
seeds = ARGV[3].to_i
passes = ARGV[4].to_i

passes.times do
  elapsed = 0
  seeds.times do |offset|
    world = World.new(width, INITIAL_SEED + offset, mode)
    start = Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)
    steps.times { world.step }
    elapsed += Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond) - start
    puts world.cells.map { |cell| GLYPHS[cell] }.pack("C*")
  end
  puts elapsed
end
