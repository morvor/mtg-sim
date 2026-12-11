//! A one-use prevention effect's additional effect ("You gain life equal to the damage
//! prevented this way", CR 615.5) happens once for the instance of damage it prevents, all
//! of it dealt at the same time (`next-time-damage-batch`): register
//! `prevented-this-way-once-per-instance` (provisional). Found by the comparison with the
//! clean-room reference (nversion-replacement-3), which gains the life once per damage
//! event.

use crate::r_p003_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn awe_strike_on_a_trampler_gains_life_once_for_all_the_damage_prevented() {
    cr!("615.5", "615.8", "119.9");
    interp!("prevented-this-way-once-per-instance");
    interp!("next-time-damage-batch");
    ruling!(
        "Ajani's Pridemate",
        "However, if a single creature you control with lifelink deals combat damage to multiple creatures, players, planeswalkers, and/or battles at the same time (perhaps because it has trample or was blocked by more than one creature), the ability will trigger only once."
    );
    // Awe Strike ("The next time target creature would deal damage this turn, prevent that
    // damage. You gain life equal to the damage prevented this way.") on a trampling
    // Colossal Dreadmaw (6/6) blocked by Grizzly Bears: 2 to the Bears and 4 to P0, all
    // prevented, are one instance of its damage; P0 gains 6 life in one event, so Ajani's
    // Pridemate ("Whenever you gain life, put a +1/+1 counter on this creature.") triggers
    // once.
    let mut t = TestGame::new(2);
    let maw = add(&mut t, P1, "Colossal Dreadmaw");
    let bears = add(&mut t, P0, "Grizzly Bears");
    let pridemate = add(&mut t, P0, "Ajani's Pridemate");
    t.set_step(P1, Step::BeginningOfCombat);
    cast_resolve(&mut t, P0, "Awe Strike", "W", &[obj(maw)]);
    t.attack(&[(maw, pl(P0))], &[(bears, maw)]);
    t.resolve_all();
    assert_eq!(dmg(&t, bears), 0);
    assert_eq!(t.life(P0), 26);
    assert_eq!(t.counters(pridemate, "+1/+1"), 1);
}
