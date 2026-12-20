#![no_std]
#![no_main]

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

const BACKGROUND: u32 = 0x10131D;
const PANEL: u32 = 0x1B2232;
const ACCENT: u32 = 0x62D6C8;
const WHITE: u32 = 0xEAF0F6;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    if !BASE_REVISION.is_supported() {
        halt();
    }

    if let Some(response) = FRAMEBUFFER_REQUEST.response() {
        if let Some(framebuffer) = response.framebuffers().first() {
            // The first milestone only supports the common 32-bit RGB framebuffer.
            if framebuffer.bpp == 32 && framebuffer.memory_model == 1 {
                let width = framebuffer.width as usize;
                let height = framebuffer.height as usize;
                let pitch = framebuffer.pitch as usize / 4;
                let pixels = framebuffer.address() as *mut u32;

                unsafe {
                    fill(pixels, width, height, pitch, BACKGROUND);

                    // Centered splash panel and a simple geometric SynchOS mark.
                    let panel_w = width.min(720);
                    let panel_h = height.min(360);
                    let left = width.saturating_sub(panel_w) / 2;
                    let top = height.saturating_sub(panel_h) / 2;

                    rect(pixels, width, height, pitch, left, top, panel_w, panel_h, PANEL);

                    let mark_x = left + 56;
                    let mark_y = top + 72;
                    rect(pixels, width, height, pitch, mark_x, mark_y, 12, 104, ACCENT);
                    rect(pixels, width, height, pitch, mark_x + 24, mark_y, 72, 12, ACCENT);
                    rect(pixels, width, height, pitch, mark_x + 24, mark_y + 46, 56, 12, ACCENT);
                    rect(pixels, width, height, pitch, mark_x + 24, mark_y + 92, 72, 12, ACCENT);

                    // Small status line: a visible indication that our kernel owns the display.
                    rect(
                        pixels, width, height, pitch,
                        left + 56, top + panel_h - 56, panel_w.saturating_sub(112), 3, ACCENT,
                    );

                    // Bright boot indicator.
                    rect(pixels, width, height, pitch, left + 56, top + panel_h - 36, 10, 10, WHITE);
                }
            }
        }
    }

    halt()
}

unsafe fn fill(
    pixels: *mut u32,
    width: usize,
    height: usize,
    pitch: usize,
    color: u32,
) {
    for y in 0..height {
        for x in 0..width {
            unsafe { pixels.add(y * pitch + x).write_volatile(color) };
        }
    }
}

unsafe fn rect(
    pixels: *mut u32,
    width: usize,
    height: usize,
    pitch: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    color: u32,
) {
    let x_end = x.saturating_add(w).min(width);
    let y_end = y.saturating_add(h).min(height);

    for row in y.min(height)..y_end {
        for col in x.min(width)..x_end {
            unsafe { pixels.add(row * pitch + col).write_volatile(color) };
        }
    }
}

fn halt() -> ! {
    loop {
        // The CPU remains halted until the next interrupt.
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)) };
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt()
}
