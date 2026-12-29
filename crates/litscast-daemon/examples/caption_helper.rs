//! A stand-in speech-to-text program for the transcriber tests.
//!
//! It reads 16 kHz mono s16le PCM on stdin, counts the loud samples it hears
//! (the engine's tone), and writes one caption line after each 1600 loud
//! samples (100 ms of tone). It ends when stdin closes.

use std::io::{Read, Write};

/// Loud samples in 100 ms at 16 kHz.
const LOUD_NEEDED: usize = 1600;

/// Above this a sample counts as sound, not silence.
const LOUD: i16 = 2000;

fn main() {
    let mut stdin = std::io::stdin().lock();
    let mut buf = [0u8; 8192];
    let mut carry: Option<u8> = None;
    let mut loud = 0usize;
    let mut written = 0usize;
    let lines = ["Hola des del motor", "Segona línia"];
    loop {
        let read = match stdin.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        for &byte in &buf[..read] {
            let Some(low) = carry.replace(byte) else {
                continue;
            };
            let sample = i16::from_le_bytes([low, byte]);
            if sample.unsigned_abs() > LOUD as u16 {
                loud += 1;
            }
        }
        if loud >= LOUD_NEEDED {
            loud = 0;
            if let Some(line) = lines.get(written) {
                println!("{line}");
                let _ = std::io::stdout().flush();
            }
            written += 1;
        }
    }
}
