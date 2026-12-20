#![no_std]
#![no_main]

mod desktop;
#[path = "arch/x86_64/pci.rs"]
mod pci;

use core::panic::PanicInfo;
use limine::{
    BaseRevision, RequestsEndMarker, RequestsStartMarker,
    request::FramebufferRequest,
};

#[used]
#[unsafe(link_section = ".requests_start")]
static REQUESTS_START: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests_end")]
static REQUESTS_END: RequestsEndMarker = RequestsEndMarker::new();

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    if !BASE_REVISION.is_supported() {
        halt();
    }

    if let Some(response) = FRAMEBUFFER_REQUEST.response() {
        if let Some(framebuffer) = response.framebuffers().first() {
            if framebuffer.bpp == 32 && framebuffer.memory_model == 1 {
                let display = desktop::Display {
                    pixels: framebuffer.address() as *mut u32,
                    width: framebuffer.width as usize,
                    height: framebuffer.height as usize,
                    pitch: framebuffer.pitch as usize / 4,
                    red_shift: framebuffer.red_mask_shift,
                    red_bits: framebuffer.red_mask_size,
                    green_shift: framebuffer.green_mask_shift,
                    green_bits: framebuffer.green_mask_size,
                    blue_shift: framebuffer.blue_mask_shift,
                    blue_bits: framebuffer.blue_mask_size,
                };

                let nvidia_detected = pci::find_nvidia().is_some();
                desktop::draw_desktop(&display, nvidia_detected);
            }
        }
    }

    halt()
}

fn halt() -> ! {
    loop {
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)) };
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt()
}
