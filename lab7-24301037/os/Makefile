TARGET := riscv64gc-unknown-none-elf
KERNEL_ELF := target/$(TARGET)/release/os
KERNEL_BIN := $(KERNEL_ELF).bin
OBJCOPY := rust-objcopy --binary-architecture=riscv64
BOOTLOADER := ../bootloader/rustsbi.bin

.PHONY: build kernel run clean
build: kernel
	@$(OBJCOPY) $(KERNEL_ELF) --strip-all -O binary $(KERNEL_BIN)
kernel:
	@cargo build --release
run: build
	@qemu-system-riscv64 -machine virt -smp 1 -m 128M -nographic -bios $(BOOTLOADER) -device loader,file=$(KERNEL_BIN),addr=0x80200000
clean:
	@cargo clean
