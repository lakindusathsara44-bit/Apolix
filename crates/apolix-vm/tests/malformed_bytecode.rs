//! Robustness: corrupted `.apxb` images must be rejected or run without panicking.
//!
//! Each round mutates a valid image, repairs its length and checksum so the
//! corruption reaches the parser and verifier, then decodes it. Any image that
//! decodes is executed under small limits. A panic anywhere fails the test.

use apolix_bytecode::{decode, encode};
use apolix_compiler::compile;
use apolix_vm::{Limits, run_with_limits};

const HEADER: usize = 20;
const ROUNDS: u32 = 3_000;

const SOURCE: &str = r#"apolix "Robust" {
    main {
        var n: Int := 4;
        when n > 1 { out("සිංහල"); } else { out("no"); }
        loop 2 times { out(n); }
        out(twice(n));
    }
    fn twice(x: Int) -> Int { return x * 2; }
}"#;

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Rewrites the payload length and checksum so the image passes the container checks.
fn reseal(mut bytes: Vec<u8>) -> Vec<u8> {
    let payload_len = (bytes.len() - HEADER) as u64;
    let checksum = crc32(&bytes[HEADER..]);
    bytes[8..16].copy_from_slice(&payload_len.to_le_bytes());
    bytes[16..20].copy_from_slice(&checksum.to_le_bytes());
    bytes
}

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

#[test]
fn corrupted_images_never_panic_in_decode_or_execution() {
    let program = compile(SOURCE).expect("sample compiles");
    let original = encode(&program).expect("sample encodes");
    let payload_len = original.len() - HEADER;
    let limits = Limits {
        max_call_depth: 64,
        max_execution_steps: 200_000,
    };
    let mut rng = XorShift(0x9E37_79B9_7F4A_7C15);
    let mut executed = 0_u32;

    for round in 0..ROUNDS {
        let mut bytes = original.clone();
        match round % 4 {
            // Flip a few payload bytes.
            0 => {
                for _ in 0..=rng.below(4) {
                    let at = HEADER + rng.below(payload_len);
                    bytes[at] ^= (rng.next() as u8) | 1;
                }
            }
            // Overwrite one payload byte with an arbitrary value.
            1 => {
                let at = HEADER + rng.below(payload_len);
                bytes[at] = rng.next() as u8;
            }
            // Truncate the payload.
            2 => bytes.truncate(HEADER + rng.below(payload_len)),
            // Replace a random run of bytes with random data.
            _ => {
                let start = HEADER + rng.below(payload_len);
                let end = (start + 1 + rng.below(8)).min(bytes.len());
                for byte in &mut bytes[start..end] {
                    *byte = rng.next() as u8;
                }
            }
        }
        // Also exercise the header checks on some rounds.
        if round % 16 == 15 {
            bytes[rng.below(HEADER)] ^= 0xFF;
        }

        let bytes = reseal(bytes);
        if let Ok(decoded) = decode(&bytes) {
            executed += 1;
            // Runtime errors are expected for some programs; panics are not.
            let _ = run_with_limits(&decoded, &mut Vec::new(), &limits);
        }
    }

    // Sanity check that the harness is not rejecting everything before the VM sees it.
    assert!(executed > 0, "no mutated image survived decoding");
}

#[test]
fn every_truncation_of_a_valid_image_is_rejected_without_panicking() {
    let program = compile(SOURCE).expect("sample compiles");
    let original = encode(&program).expect("sample encodes");
    for cut in 0..original.len() {
        let mut bytes = original[..cut].to_vec();
        // Images shorter than the header cannot be resealed; they must still be rejected.
        if bytes.len() >= HEADER {
            bytes = reseal(bytes);
        }
        assert!(decode(&bytes).is_err(), "truncation at {cut} was accepted");
    }
}
