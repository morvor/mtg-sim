//! Card pool benchmarks (docs/BENCHMARKS.md): loading the Scryfall card data and
//! compiling every card's Oracle text. Slow (seconds per iteration), so they have a
//! binary of their own and few samples.
//!
//! ```sh
//! cargo bench -p mtg-engine --bench card_pool
//! ```

use criterion::{criterion_group, criterion_main, Criterion};
use mtg_engine::CardDef;
use std::hint::black_box;
use std::time::Duration;

/// Loading `data/oracle_cards.jsonl.gz` (decompressing and parsing ~37,000 cards).
fn load(c: &mut Criterion) {
    let path = mtg_engine::mtg_data::data_dir().join("oracle_cards.jsonl.gz");
    let mut g = c.benchmark_group("card_pool");
    g.sample_size(10);
    g.measurement_time(Duration::from_secs(20));
    g.bench_function("load_oracle_cards", |b| {
        b.iter(|| {
            let db = mtg_engine::mtg_data::scryfall::CardDatabase::load(&path).expect("load");
            black_box(db.len())
        })
    });
    g.finish();
}

/// Compiling every playable paper card legal in some format (what the coverage reports
/// count) from its Scryfall data: the Oracle compiler over the whole pool.
fn compile_all(c: &mut Criterion) {
    let cards: Vec<_> = mtg_engine::mtg_data::cards()
        .iter()
        .filter(|c| c.is_playable_card() && c.is_legal_somewhere() && c.is_paper())
        .collect();
    let mut g = c.benchmark_group("card_pool");
    g.sample_size(10);
    // About 26 s an iteration on a 4-core machine: ten samples take about 5 minutes.
    g.measurement_time(Duration::from_secs(270));
    g.bench_function(format!("compile_{}_cards", cards.len()), |b| {
        b.iter(|| {
            let n: usize = cards
                .iter()
                .map(|c| CardDef::from_scryfall(c).faces.len())
                .sum();
            black_box(n)
        })
    });
    g.finish();
}

criterion_group!(benches, load, compile_all);
criterion_main!(benches);
