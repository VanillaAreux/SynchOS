//! Minimal PCI configuration-space discovery for early x86_64 bring-up.
//! This identifies NVIDIA devices only; it is not a GPU driver.

#[derive(Clone, Copy)]
pub struct NvidiaDevice {
    pub vendor_id: u16,
    pub device_id: u16,
    pub bus: u8,
    pub device: u8,
    pub function: u8,
}

#[inline]
unsafe fn config_read(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    let address = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xFC);

    unsafe {
        core::arch::asm!(
            "out dx, eax",
            in("dx") 0xCF8u16,
            in("eax") address,
            options(nostack, preserves_flags)
        );
    }

    let value: u32;
    unsafe {
        core::arch::asm!(
            "in eax, dx",
            in("dx") 0xCFCu16,
            out("eax") value,
            options(nostack, preserves_flags)
        );
    }
    value
}

/// Search conventional PCI configuration space for NVIDIA vendor ID 0x10DE.
/// This uses legacy PCI config mechanism #1 and does not map or initialize BARs.
pub fn find_nvidia() -> Option<NvidiaDevice> {
    for bus in 0u16..=255 {
        for device in 0u8..32 {
            let id0 = unsafe { config_read(bus as u8, device, 0, 0x00) };
            if id0 as u16 == 0xFFFF {
                continue;
            }

            let header = unsafe { config_read(bus as u8, device, 0, 0x0C) };
            let function_count = if (header & (1 << 23)) != 0 { 8 } else { 1 };

            for function in 0..function_count {
                let id = if function == 0 {
                    id0
                } else {
                    unsafe { config_read(bus as u8, device, function as u8, 0x00) }
                };

                let vendor_id = id as u16;
                if vendor_id == 0x10DE {
                    return Some(NvidiaDevice {
                        vendor_id,
                        device_id: (id >> 16) as u16,
                        bus: bus as u8,
                        device,
                        function: function as u8,
                    });
                }
            }
        }
    }
    None
}
