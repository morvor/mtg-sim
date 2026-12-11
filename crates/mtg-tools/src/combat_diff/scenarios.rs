//! (b) Scenarios: the reference's own test inputs (`crates/mtg-combat-ref/tests/combat`),
//! rebuilt in the engine with real cards where possible and played through combat with
//! `TestGame`; every combat decision point is compared.

use super::{Opts, Tally};
use mtg_engine::testing::*;
use mtg_engine::types::*;

type Build = fn(&mut TestGame);

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// The scenarios: (label, builder). Each builder sets up the board and plays a combat.
pub fn scenarios() -> Vec<(&'static str, Build)> {
    vec![
        ("vanilla attack and block", |t| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a)]);
        }),
    ]
}

/// Plays every scenario with recording on and compares its records.
pub fn run(opts: &Opts) -> Tally {
    let mut total = Tally::default();
    for (i, (label, build)) in scenarios().into_iter().enumerate() {
        mtg_engine::combat_export::start(8, 1000 + i as u64);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut t = TestGame::new(2);
            build(&mut t);
        }));
        let records = mtg_engine::combat_export::finish();
        if r.is_err() {
            total.error(&format!("scenario panicked: {label}"));
            continue;
        }
        if records.is_empty() {
            total.error(&format!("scenario recorded nothing: {label}"));
        }
        for (k, rec) in records.iter().enumerate() {
            total.record(&format!("{label} #{k}"), rec, opts);
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every scenario is recorded and the engine agrees with the reference on it, except
    /// where a registered reading explains the difference (the nversion-combat-2 report).
    #[test]
    fn scenarios_agree() {
        let opts = Opts {
            show: 50,
            dump: None,
            quiet: false,
            show_known: false,
        };
        let t = run(&opts);
        for r in &t.reports {
            eprintln!("{r}");
        }
        assert!(t.errors.is_empty(), "{:?}", t.errors);
        assert!(t.skipped.is_empty(), "{:?}", t.skipped);
        assert_eq!(t.disagreed, 0, "{:?}", t.groups.keys().collect::<Vec<_>>());
    }
}
