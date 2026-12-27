require_relative "world"

# Blood's row-major glyph checksums, grouped by mode and then width.
EXPECTED = [
  839615614, 95868621, 643505524, 288237260,
  594360831, 245673174, 109767351, 376818553,
  35857509, 485554038, 901571657, 219760960,
  768102004, 484238776, 178435581, 285137126,
  711917501, 575707575, 625890373, 919391513,
  714538144, 822286894, 197470344, 903626675,
  768102004, 760140416, 661756889, 156025244,
  711917501, 737482170, 39285405, 314768755,
  714538144, 905877088, 560022675, 314636958
]
GLYPH_BYTES = ".#~^*o@+".bytes
HASH_BASE = 257
HASH_MOD = 1_000_000_007
CHECKPOINT = 10

# @return [Integer] checksum of the visible cell types, independent of storage
def checksum(world)
  value = 0
  world.cells.each do |cell|
    value = (value * HASH_BASE + GLYPH_BYTES[cell]) % HASH_MOD
  end
  value
end

checks = 0
[CLASSIC, ECOSYSTEM, CHAOS].each do |mode|
  [START_WIDTH, START_WIDTH * 2, MAX_WIDTH].each do |width|
    world = World.new(width, INITIAL_SEED, mode)
    4.times do |stage|
      case stage
      when 1
        CHECKPOINT.times { world.step }
      when 2
        [METEOR, TORNADO, EARTHQUAKE, TSUNAMI].each do |event|
          world.strike(event, width - 12, world.height - 6, 28, 14)
        end
      when 3
        world.step
      end
      actual = checksum(world)
      if actual != EXPECTED[checks]
        puts "mode #{mode}, width #{width}, stage #{stage}: #{actual} != #{EXPECTED[checks]}"
        exit 1
      end
      checks += 1
    end
  end
end
if checks != EXPECTED.length
  exit 1
end
puts "#{checks} Blood reference checks passed"
