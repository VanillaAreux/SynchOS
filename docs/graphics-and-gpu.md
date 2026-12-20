# SynchOS graphics and GPU support

## Current implementation

The kernel requests a Limine-provided framebuffer and draws the first desktop shell directly into it. The renderer uses the framebuffer's reported channel masks and pitch rather than assuming a particular RGB byte order.

The layout is resolution-aware and scales from a 1920x1080 reference design. It can draw at larger framebuffer sizes, including 2560x1440 and 3840x2160, when the firmware/bootloader supplies those modes. This is not yet a resolution-setting service: the active mode is currently selected before the kernel starts.

The current desktop is a static framebuffer composition. It does not yet have a mouse, keyboard event loop, windows, a compositor, display hot-plug, or accelerated rendering.

## NVIDIA compatibility: honest status

**Current:** SynchOS now scans conventional PCI configuration space for NVIDIA vendor ID `0x10DE` and reports detection in the desktop. Basic display output can work on an NVIDIA-equipped computer when UEFI GOP (or the bootloader's framebuffer handoff) has already initialized the display and exposes a supported 32-bit framebuffer. This is firmware-provided scanout, not an NVIDIA kernel driver. The PCI scan is identification only; it does not initialize the GPU or use its BARs.

**Not implemented:** Native NVIDIA device initialization, modesetting, VRAM management, power management, multi-monitor support, or 2D/3D acceleration. The existence of an NVIDIA GPU does not currently mean SynchOS has a native NVIDIA driver.

The proprietary NVIDIA Linux driver and NVIDIA's open Linux kernel modules are not drop-in drivers for SynchOS: both rely on Linux kernel interfaces. SynchOS needs its own driver architecture and GPU-specific implementation.

## Driver roadmap

1. **Framebuffer fallback (current):** Use UEFI GOP/Limine framebuffer so the desktop can appear without a native GPU driver.
2. **PCI discovery (initial):** Scan conventional PCI configuration space for NVIDIA vendor/device IDs. Next: enumerate and validate BARs/capabilities, bridge topology and PCIe extended configuration space.
3. **Memory and DMA foundations:** Implement physical page allocation, IOMMU awareness, DMA mapping and safe MMIO access before touching GPU registers.
4. **Display driver interface:** Define device-independent scanout, framebuffer allocation, mode enumeration and synchronization interfaces.
5. **NVIDIA bring-up research:** Select supported GPU generations and document public hardware interfaces, firmware requirements and licensing constraints. Start with a narrowly scoped display-only device implementation.
6. **Acceleration:** Add command submission, GPU memory management and eventually a graphics API. Do not claim Vulkan/OpenGL support until a real driver and conformance testing exist.

## Resolution goals

- Minimum target for the graphical shell: 1920x1080.
- HiDPI targets: 2560x1440 and 3840x2160.
- The renderer scales UI geometry based on the current framebuffer dimensions. Text and layout quality, fractional scaling, and user-selectable display modes remain future work.
- Unsupported framebuffer formats currently fall back to a halted kernel; add format conversion and diagnostics before broad hardware support.

## Testing

Test first in QEMU using its virtual display adapter. Then test physical systems in UEFI mode with the firmware configured to expose a high-resolution GOP mode. NVIDIA-specific claims must be tested on actual NVIDIA hardware; QEMU cannot validate a native NVIDIA driver.
