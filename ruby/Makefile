RUBY ?= ruby
SPINEL ?= spinel
BUILD := build

.PHONY: test benchmark

test: $(BUILD)/test_world
	$(RUBY) --disable-yjit test_world.rb
	$(RUBY) --yjit test_world.rb
	./$(BUILD)/test_world

benchmark: test $(BUILD)/benchmark
	$(RUBY) compare.rb

$(BUILD)/%: %.rb world.rb
	mkdir -p $(BUILD)
	$(SPINEL) $< -o $@
