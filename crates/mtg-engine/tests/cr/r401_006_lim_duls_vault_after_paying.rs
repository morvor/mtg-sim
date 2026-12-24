//! Lim-Dûl's Vault with the top card of the library revealed: the last five cards looked at end
//! on top, whichever became new objects (CR 401.6).

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn names(t: &TestGame, p: PlayerId) -> Vec<String> {
    let l = &t.g.player(p).library;
    l.iter()
        .rev()
        .map(|o| t.obj(*o).chars.name.to_string())
        .collect()
}

/// Lim-Dûl's Vault with 0 to 4 payments: the last five cards looked at end on top.
#[test]
fn lim_duls_vault_after_paying() {
    cr!("701.20d", "701.24b");
    supported("Lim-Dûl's Vault");
    let packs = [
        ["Grizzly Bears", "Craw Wurm", "Shock", "Gray Ogre", "Swamp"],
        [
            "Hill Giant",
            "Walking Corpse",
            "Island",
            "Divination",
            "Plains",
        ],
        [
            "Air Elemental",
            "Giant Growth",
            "Mountain",
            "Raging Goblin",
            "Unsummon",
        ],
        ["Naturalize", "Disenchant", "Duress", "Cancel", "Wastes"],
    ];
    for courser in [false, true] {
        for pays in 0..=4usize {
            {
                let mut t = TestGame::new(2);
                t.g.players[P0.idx()].library.clear();
                let filler = if pays == 4 { 0 } else { 20 };
                for _ in 0..filler {
                    t.library_top(P0, "Forest");
                }
                for p in packs.iter().rev() {
                    for n in p.iter().rev() {
                        t.library_top(P0, n);
                    }
                }
                if courser {
                    t.battlefield(P0, "Courser of Kruphix");
                }
                t.set_step(P0, Step::PrecombatMain);
                for _ in 0..pays {
                    t.answer_yes(P0, true);
                }
                t.answer_yes(P0, false);
                cast_resolve(&mut t, P0, "Lim-Dûl's Vault", &[]);
                assert_eq!(
                    t.life(P0),
                    20 - pays as i32,
                    "Courser {courser} pays {pays}\n{}",
                    t.dump_log()
                );
                let mut top: Vec<String> = names(&t, P0)[..5].to_vec();
                top.sort();
                let mut want: Vec<String> = packs[pays % 4].map(String::from).to_vec();
                want.sort();
                assert_eq!(top, want, "Courser {courser} pays {pays}\n{}", t.dump_log());
                assert_eq!(names(&t, P0).len(), 20 + filler);
            }
        }
    }
}
