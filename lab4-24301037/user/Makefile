TARGET := riscv64gc-unknown-none-elf
TARGET_DIR := target/$(TARGET)/release
APPS := $(sort $(wildcard src/bin/*.rs))
ELFS := $(patsubst src/bin/%.rs,$(TARGET_DIR)/%,$(APPS))
OBJCOPY := rust-objcopy --binary-architecture=riscv64

.PHONY: elf binary build clean
elf:
	@python3 build.py
binary: elf
	@set -e; for elf in $(ELFS); do $(OBJCOPY) "$$elf" --strip-all -O binary "$$elf.bin"; done
build: binary
clean:
	@cargo clean
