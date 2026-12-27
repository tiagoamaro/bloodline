require_relative "view"

WINDOW_WIDTH = 1050
WINDOW_HEIGHT = 724
art = false
output = ""
limit = 0
i = 0
while i < ARGV.length
  case ARGV[i]
  when "--art"
    art = true
  when "--headless-render"
    i += 1
    if i >= ARGV.length || ARGV[i].empty?
      abort "Missing output PNG"
    end
    output = ARGV[i]
  when "--frames"
    i += 1
    if i >= ARGV.length || ARGV[i].to_i <= 0
      abort "Expected a positive frame count"
    end
    limit = ARGV[i].to_i
  else
    abort "Unknown argument: #{ARGV[i]}"
  end
  i += 1
end

hidden = !output.empty?
if hidden && limit == 0
  limit = 1
end
if Ray.bl_open(WINDOW_WIDTH, WINDOW_HEIGHT, hidden ? 1 : 0) == 0
  abort "Cannot initialize raylib or load assets/sprites.png. Keep the executable in ruby/build/."
end
view = View.new(Game.new(art))
frames = 0
while hidden || Ray.bl_quit == 0
  Ray.bl_begin
  view.draw
  frames += 1
  if Ray.bl_end(frames == limit ? output : "") == 0
    Ray.bl_close
    abort "PNG export failed"
  end
  break if frames == limit
end
Ray.bl_close
