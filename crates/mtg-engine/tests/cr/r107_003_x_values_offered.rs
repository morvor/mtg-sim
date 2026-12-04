//! CR 107.3, 601.2b, 601.2f: the values of X a spell may be cast with. A cost reduction can
//! let X exceed the mana available, also when there is none at all; and when the text
//! defines X (CR 107.3c, "X is the number of ... in an opponent's graveyard as you cast this
//! spell"), a value it doesn't allow is never announced, even if it's the only one the
//! player could pay for (the casting is illegal, CR 601.2e). Kills casting.rs mutation
//! survivors of the fresh sample (docs/MUTATION.md, "casting.rs (fresh sample)").

use crate::r601_audit_common::*;
use mtg_engine::object::*;
use mtg_engine::turn;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// `2099:33` (`avail + 64` became `avail * 64`): with no mana at all the search for the
/// greatest X a reduction lets the player pay for found none.
#[test]
fn a_cost_reduction_lets_x_exceed_the_mana_available_with_no_mana_at_all() {
    cr!("601.2f", "601.2b", "107.3m");
    ruling!(
        "Etherium Sculptor",
        "This effect doesn't change the mana cost or mana value of an artifact spell. Rather, it reduces the total cost of the spell"
    );
    supported("Stonecoil Serpent");
    supported("Etherium Sculptor");
    let mut t = TestGame::new(2);
    t.set_step(P0, turn::Step::PrecombatMain);
    t.battlefield(P0, "Etherium Sculptor");
    let serpent = t.hand(P0, "Stonecoil Serpent");
    // X = 1 costs {1}, which the Sculptor reduces to {0}: the greatest X P0 can pay for
    // with no mana, offered and taken by default (`default-numbers`).
    let spell = t.cast(P0, serpent).go();
    assert_eq!(offered_x_max(&t, P0), Some(1));
    assert_eq!(x_of(&t, spell), Some(1));
    t.resolve();
    let perm = t.g.current(serpent);
    assert!(t.on_battlefield(perm), "it enters with a +1/+1 counter");
    assert_eq!(t.counters(perm, counters::PLUS1), 1);
    assert_eq!(t.pt(perm), (1, 1));
}

/// `2206:55` (`x > cap || !x_ok(x)` became `&&`): when no allowed value of X can be paid
/// for, the value the casting falls back to isn't an allowed one either, and the casting
/// is illegal instead of going ahead with it.
#[test]
fn x_defined_by_an_opponents_graveyard_cant_be_another_value_even_one_you_can_pay_for() {
    cr!("107.3c", "601.2b", "601.2e");
    ruling!(
        "Spoils of War",
        "You can’t choose a higher or lower value for X."
    );
    ruling!(
        "Goblin Electromancer",
        "Goblin Electromancer's effect reduces only generic mana in the spell's total cost."
    );
    supported("Spoils of War");
    supported("Goblin Electromancer");
    for in_graveyard in [2, 3] {
        let mut t = TestGame::new(2);
        t.set_step(P0, turn::Step::PrecombatMain);
        t.battlefield(P0, "Goblin Electromancer");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Swamp", 2);
        for _ in 0..in_graveyard {
            t.graveyard(P1, "Grizzly Bears");
        }
        let spoils = t.hand(P0, "Spoils of War");
        // X must be the number in P1's graveyard. With two Swamps and the Electromancer's
        // {1} less, X = 2 costs {1}{B}, X = 3 costs {2}{B}.
        let r = t.cast(P0, spoils).target(bears).try_go();
        if in_graveyard == 3 {
            assert!(r.is_err(), "X can only be 3, which P0 can't pay for: {r:?}");
            assert!(t.in_hand(P0, "Spoils of War"), "the casting is reversed");
            assert_eq!(untapped_lands(&t, P0), 2);
        } else {
            let spell = r.expect("X = 2 is cast");
            assert_eq!(x_of(&t, spell), Some(2));
            t.resolve();
            assert_eq!(t.counters(bears, counters::PLUS1), 2);
        }
    }
}
