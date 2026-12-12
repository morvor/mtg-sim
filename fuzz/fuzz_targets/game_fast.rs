#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| mtg_fuzz::game::game_fast(data));
