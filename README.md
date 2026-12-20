# SynchOS

SynchOS is an independent x86_64 operating system being built from scratch in Rust. It does **not** use the Linux kernel or an existing userspace.

## Current milestone

The current milestone is a Limine-based Rust kernel that takes control after the bootloader, requests a framebuffer, and draws an early resolution-aware SynchOS desktop shell. The shell is a static framebuffer UI prototype, not yet a complete interactive desktop.

- **Architecture:** x86_64
- **Kernel language:** Rust (`no_std`)
- **Boot protocol:** Limine (UEFI and BIOS)
- **Initial graphics:** Limine framebuffer, resolution-aware 2D drawing and bitmap text
- **Desktop target:** 1920x1080 baseline, with larger supplied framebuffer modes supported
- **GPU fallback:** Firmware-initialized framebuffer plus initial NVIDIA PCI vendor/device detection; native driver and acceleration are not implemented
- **Test environment:** QEMU

Limine is only the bootloader/protocol implementation. The kernel and all operating-system functionality are SynchOS code.

## Build prerequisites

Install:

- Rust nightly via rustup
- The `x86_64-unknown-none` Rust target
- QEMU
- GNU Make
- xorriso
- Limine binary release files (see below)

The repository pins the Rust toolchain channel in `rust-toolchain.toml`.

### Limine boot files

Download and extract a **Limine binary release** from https://github.com/limine-bootloader/limine/releases into a directory named `limine/` at the repository root. The directory must contain:

- `limine-bios.sys`
- `limine-bios-cd.bin`
- `limine-uefi-cd.bin`
- `BOOTX64.EFI`
- `limine` (the Limine host utility)

### Build the kernel

```sh
rustup target add x86_64-unknown-none --toolchain nightly
make kernel
```

### Build a bootable ISO

```sh
make iso
```

### Run in QEMU

```sh
make run
```

The ISO is written to `build/synchos.iso`.

## Repository layout

```text
.cargo/             Cargo target and linker settings
kernel/src/         Bare-metal Rust kernel and desktop renderer
docs/               Graphics and GPU support roadmap
limine/             Locally extracted Limine binary release (not committed)
limine.conf         Boot menu configuration
linker.ld           Kernel ELF linker layout
Makefile            Build, ISO and QEMU targets
```

## Roadmap

1. [x] Establish the independent Rust kernel repository and boot scaffold.
2. [ ] Compile and verify the desktop shell in QEMU at 1920x1080 and 4K.
3. [ ] Add serial logging, CPU exception handling and interrupts.
4. [ ] Add physical and virtual memory management.
5. [ ] Add keyboard/mouse input, display mode selection and a compositor.
6. [ ] Build a real window manager, taskbar, launcher and settings app.
7. [x] Add initial PCI discovery and NVIDIA GPU identification.
8. [ ] Extend PCIe support, implement native display support and later GPU acceleration for selected NVIDIA generations.
9. [ ] Add storage, filesystems, processes, networking and applications.

## Status

Early development. The desktop renderer has been committed but has not yet been compiled or boot-tested. NVIDIA support currently means only the potential use of a firmware-initialized framebuffer; native NVIDIA drivers and acceleration are future work. See [Graphics and GPU support](docs/graphics-and-gpu.md).
