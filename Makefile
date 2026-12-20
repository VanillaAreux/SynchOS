CARGO ?= cargo
QEMU ?= qemu-system-x86_64
LIMINE_DIR ?= limine
BUILD_DIR ?= build
KERNEL := target/x86_64-unknown-none/debug/synchos-kernel
ISO_ROOT := $(BUILD_DIR)/iso-root
ISO := $(BUILD_DIR)/synchos.iso

.PHONY: all kernel iso run clean check-tools

all: iso

kernel:
	$(CARGO) build --target x86_64-unknown-none

check-tools:
	@command -v xorriso >/dev/null || (echo "Missing xorriso"; exit 1)
	@test -f "$(LIMINE_DIR)/limine-bios.sys" || (echo "Missing $(LIMINE_DIR)/limine-bios.sys: extract the Limine binary release into ./limine"; exit 1)
	@test -f "$(LIMINE_DIR)/limine-bios-cd.bin" || (echo "Missing $(LIMINE_DIR)/limine-bios-cd.bin"; exit 1)
	@test -f "$(LIMINE_DIR)/limine-uefi-cd.bin" || (echo "Missing $(LIMINE_DIR)/limine-uefi-cd.bin"; exit 1)
	@test -f "$(LIMINE_DIR)/BOOTX64.EFI" || (echo "Missing $(LIMINE_DIR)/BOOTX64.EFI"; exit 1)
	@test -x "$(LIMINE_DIR)/limine" || test -f "$(LIMINE_DIR)/limine" || (echo "Missing Limine host utility"; exit 1)

iso: kernel check-tools
	rm -rf "$(ISO_ROOT)"
	mkdir -p "$(ISO_ROOT)/boot" "$(ISO_ROOT)/EFI/BOOT"
	cp "$(KERNEL)" "$(ISO_ROOT)/boot/synchos.elf"
	cp limine.conf "$(ISO_ROOT)/limine.conf"
	cp "$(LIMINE_DIR)/limine-bios.sys" "$(ISO_ROOT)/"
	cp "$(LIMINE_DIR)/limine-bios-cd.bin" "$(ISO_ROOT)/"
	cp "$(LIMINE_DIR)/limine-uefi-cd.bin" "$(ISO_ROOT)/"
	cp "$(LIMINE_DIR)/BOOTX64.EFI" "$(ISO_ROOT)/EFI/BOOT/"
	xorriso -as mkisofs -R -r -J \
		-b limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table \
		--efi-boot limine-uefi-cd.bin -efi-boot-part --efi-boot-image --protective-msdos-label \
		"$(ISO_ROOT)" -o "$(ISO)"
	"$(LIMINE_DIR)/limine" bios-install "$(ISO)"
	@echo "Created $(ISO)"

run: iso
	$(QEMU) -M q35 -m 512M -cdrom "$(ISO)" -boot d -serial stdio

clean:
	rm -rf "$(BUILD_DIR)" target
