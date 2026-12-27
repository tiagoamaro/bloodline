RUBY ?= ruby
BUILD := build
LOCAL_SPINEL := $(BUILD)/spinel-2026.12.22.1/spinel
SPINEL ?= $(if $(wildcard $(LOCAL_SPINEL)),$(LOCAL_SPINEL),spinel)

LOCAL_RAYLIB := $(BUILD)/raylib-6.2_macos
RAYLIB ?= $(if $(wildcard $(LOCAL_RAYLIB)/lib/libraylib.a),$(LOCAL_RAYLIB),$(shell brew --prefix raylib))
FRAMEWORKS := -Wl,-framework,Cocoa,-framework,OpenGL,-framework,IOKit,-framework,CoreVideo,-framework,QuartzCore

.PHONY: all check-jits test test-launch benchmark benchmark-all previews
all: $(BUILD)/bloodline

$(BUILD)/raylib.o: raylib.c
	mkdir -p $(BUILD)
	$(CC) -std=c11 -O2 -Wall -Wextra -I$(RAYLIB)/include -c $< -o $@

$(BUILD)/bloodline: main.rb view.rb game.rb world.rb raylib.rb $(BUILD)/raylib.o
	$(SPINEL) main.rb -o $@ --link $(BUILD)/raylib.o --link $(RAYLIB)/lib/libraylib.a --link $(FRAMEWORKS)

test-launch: $(BUILD)/bloodline
	cd $(BUILD) && ./bloodline --art --frames 1
	./$< --frames 1

previews: $(BUILD)/bloodline
	./$< --headless-render ../previews/ruby-ascii.png --frames 3
	./$< --art --headless-render ../previews/ruby-art.png --frames 3

$(BUILD)/test_game: game.rb

check-jits:
	$(RUBY) compare.rb --check

test: check-jits $(BUILD)/test_world $(BUILD)/test_game
	$(RUBY) --disable-yjit --disable-zjit test_world.rb
	$(RUBY) --yjit test_world.rb
	$(RUBY) --zjit test_world.rb
	./$(BUILD)/test_world
	$(RUBY) --disable-yjit --disable-zjit test_game.rb
	$(RUBY) --yjit test_game.rb
	$(RUBY) --zjit test_game.rb
	./$(BUILD)/test_game

benchmark: test $(BUILD)/benchmark
	$(RUBY) compare.rb

benchmark-all: test $(BUILD)/benchmark $(BUILD)/rust-benchmark $(BUILD)/blood/bloodline
	$(RUBY) compare.rb --all $(if $(filter 1,$(MEMORY)),--memory)

$(BUILD)/rust-benchmark: ../benchmarks/driver.rs ../rust/src/world.rs
	mkdir -p $(BUILD)
	rustc --edition 2024 -O $< -o $@

$(BUILD)/blood/bloodline: ../benchmarks/blood/driver.blood ../benchmarks/blood/package.blood ../blood/world.blood
	mkdir -p $(BUILD)/blood
	cp $^ $(BUILD)/blood/
	cd $(BUILD)/blood && blood build --release

$(BUILD)/%: %.rb world.rb
	mkdir -p $(BUILD)
	$(SPINEL) $< -o $@
