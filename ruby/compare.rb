require "open3"
require_relative "world"

ENGINES = {
  "Spinel" => ["./build/benchmark"],
  "CRuby" => [RbConfig.ruby, "--disable-yjit", "benchmark.rb"],
  "YJIT" => [RbConfig.ruby, "--yjit", "benchmark.rb"]
}
GENERATIONS = 128
REPEATS = 4
SAMPLES = 7
MICROSECONDS = 1_000_000

# @return [Float] process time including board construction and output
def measure(command, args, references)
  start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  output, status = Open3.capture2(*command, *args)
  elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
  abort "Benchmark failed: #{command}" if !status.success? || output.empty?
  references[args] ||= output
  abort "Board mismatch: #{command} #{args}" if references[args] != output
  elapsed
end

$stdout.sync = true
abort "Ruby needs YJIT support" if !system(RbConfig.ruby, "--yjit", "-e", "exit RubyVM::YJIT.enabled?")
puts "mode,width,engine,us_per_generation"
%w[Classic Ecosystem Chaos].each_with_index do |name, mode|
  [START_WIDTH, START_WIDTH * 2, MAX_WIDTH].each do |width|
    references = {}
    samples = Hash.new { |hash, key| hash[key] = [] }
    (0..SAMPLES).each do |round|
      ENGINES.keys.rotate(round).each do |engine|
        %w[baseline full].each do |trial|
          steps = trial == "full" ? GENERATIONS : 0
          args = [mode, width, steps, REPEATS].map(&:to_s)
          elapsed = measure(ENGINES.fetch(engine), args, references)
          samples[[engine, trial]] << elapsed if round > 0
        end
      end
    end
    generations = GENERATIONS * REPEATS * (MAX_WIDTH / width)**2
    ENGINES.each_key do |engine|
      baseline = samples[[engine, "baseline"]].sort[SAMPLES / 2]
      full = samples[[engine, "full"]].sort[SAMPLES / 2]
      time = (full - baseline) * MICROSECONDS / generations
      puts "#{name},#{width},#{engine},#{time.round(2)}"
    end
  end
end
