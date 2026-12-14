APPS := $(wildcard src/bin/*.rs)
.PHONY: elf build clean
elf: $(APPS)
	@cargo build --release
build: elf
clean:
	@cargo clean
