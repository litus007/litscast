//! `litscast-browser`: renders one web page for an Litscast browser source,
//! in a process of its own that litscastd starts and watches.
//!
//! On Windows the page lives in a WebView2 composition controller captured
//! offscreen: see `win.rs`.
//!
//! Protocol (litscastd's `browser::protocol` reads it): records of a 4-byte
//! tag, a little-endian u32 payload length and the payload:
//! - `REDY` (empty): the page is loading;
//! - `FRAM`: u32 width, u32 height, then width × height × 4 bytes BGRA;
//! - `FRMT`: u32 width, u32 height, u32 capture age in microseconds, then
//!   width × height × 4 bytes BGRA;
//! - `AUDI`: u32 sample rate, then interleaved stereo f32 samples;
//! - `AUDT`: u32 sample rate, u8 kind (0 continuous, 1 resumed), u64 page
//!   `Date.now()` wall time in microseconds, then interleaved stereo f32;
//! - `FAIL`: a UTF-8 reason, before exiting.
//!
//! Lines on stdin: `reload`, `unload`, `load`. stdin closing ends it.

#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

#[cfg(windows)]
mod out;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    std::process::exit(win::main());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("litscast-browser: browser sources use this helper on Windows only");
    std::process::exit(2);
}
