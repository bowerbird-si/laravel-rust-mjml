#![no_main]

use laravel_rust_mjml::{DEFAULT_MAX_OUTPUT_BYTES, compile};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    if let Ok(html) = compile(input) {
        assert!(html.len() <= DEFAULT_MAX_OUTPUT_BYTES);
    }
});
