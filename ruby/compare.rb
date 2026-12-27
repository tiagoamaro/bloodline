require "open3"
require_relative "world"

RUBY_FLAGS = {
  "CRuby" => ["--disable-yjit", "--disable-zjit"],
  "YJIT" => ["--yjit"],
  "ZJIT" => ["--zjit"]
}

# Some builds accept the flag but only warn when the requested JIT is absent.
RUBY_FLAGS.each do |engine, flags|
  probe = <<~RUBY
    yjit = defined?(RubyVM::YJIT) && RubyVM::YJIT.enabled?
    zjit = defined?(RubyVM::ZJIT) && RubyVM::ZJIT.enabled?
    exit((!!yjit == (ARGV.first == "YJIT")) && (!!zjit == (ARGV.first == "ZJIT")))
  RUBY
  if !system(RbConfig.ruby, *flags, "-e", probe, engine)
    abort "Cannot run #{engine} with #{RUBY_DESCRIPTION}. Use Ruby 4.1 with both JITs built."
  end
end
exit if ARGV == ["--check"]

ENGINES = RUBY_FLAGS.transform_values { |flags| [RbConfig.ruby, *flags, "benchmark.rb"] }
ENGINES["Spinel"] = ["./build/benchmark"]
if ARGV.include?("--all")
  ENGINES["Blood"] = ["./build/blood/bloodline"]
  ENGINES["Rust"] = ["./build/rust-benchmark"]
end

GENERATIONS = 128
SAMPLES = 3
PASSES = 2
NS_PER_US = 1_000.0

# @return [Array<Float>] first and repeated pass times in microseconds per generation
def measure(engine, mode, width, reference)
  seeds = (MAX_WIDTH / width)**2
  args = [mode, width, GENERATIONS, seeds, PASSES].map(&:to_s)
  output, status = Open3.capture2(*ENGINES.fetch(engine), *args)
  abort "#{engine} failed for #{args}" if !status.success?

  lines = output.lines(chomp: true)
  abort "Incomplete #{engine} output" if lines.length != PASSES * (seeds + 1)
  lines.each_slice(seeds + 1).map do |boards|
    elapsed = Integer(boards.pop)
    abort "Invalid #{engine} timer" if elapsed <= 0
    boards.each_with_index do |board, offset|
      reference[offset] ||= board
      if board.length != width * width / 2 || board != reference[offset]
        abort "#{engine} mismatch at mode #{mode}, width #{width}, seed #{INITIAL_SEED + offset}"
      end
    end
    elapsed / (GENERATIONS * seeds * NS_PER_US)
  end
end

$stdout.sync = true
puts "mode,width,engine,first_us_per_generation,warm_us_per_generation"
%w[Classic Ecosystem Chaos].each_with_index do |name, mode|
  [START_WIDTH, START_WIDTH * 2, MAX_WIDTH].each do |width|
    reference = []
    samples = Hash.new { |hash, key| hash[key] = [] }
    SAMPLES.times do |round|
      ENGINES.keys.rotate(round).each do |engine|
        samples[engine] << measure(engine, mode, width, reference)
      end
    end
    samples.each do |engine, runs|
      medians = runs.transpose.map { |times| format("%.2f", times.sort[SAMPLES / 2]) }
      puts [name, width, engine, *medians].join(",")
    end
  end
end
