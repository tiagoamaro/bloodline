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
BYTES_PER_MIB = 1024.0**2
MEMORY = ARGV.include?("--memory")
if MEMORY && !RUBY_PLATFORM.include?("darwin")
  abort "Peak RSS measurement requires macOS /usr/bin/time -l"
end

# @return [Array<Float>] first and warm µs per generation, optionally followed by peak RSS in MiB
def measure(engine, mode, width, reference)
  seeds = (MAX_WIDTH / width)**2
  args = [mode, width, GENERATIONS, seeds, PASSES].map(&:to_s)
  prefix = MEMORY ? ["/usr/bin/time", "-l"] : []
  output, report, status = Open3.capture3(*prefix, *ENGINES.fetch(engine), *args)
  abort "#{engine} failed for #{args}: #{report}" if !status.success?

  lines = output.lines(chomp: true)
  abort "Incomplete #{engine} output" if lines.length != PASSES * (seeds + 1)
  metrics = lines.each_slice(seeds + 1).map do |boards|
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
  if MEMORY
    bytes = report[/^\s*(\d+)\s+maximum resident set size$/, 1]
    abort "Missing peak RSS for #{engine}: #{report}" if bytes.to_i <= 0
    metrics << bytes.to_i / BYTES_PER_MIB
  elsif !report.empty?
    warn report
  end
  metrics
end

$stdout.sync = true
header = "mode,width,engine,first_us_per_generation,warm_us_per_generation"
puts MEMORY ? "#{header},peak_rss_mib" : header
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
      medians = runs.transpose.map { |values| format("%.2f", values.sort[SAMPLES / 2]) }
      puts [name, width, engine, *medians].join(",")
    end
  end
end
