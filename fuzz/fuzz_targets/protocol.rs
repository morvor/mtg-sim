#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| mtg_fuzz::protocol::protocol(data));
