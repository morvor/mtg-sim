//! "If you cast it", for a permanent spell another player gained control of: they control the
//! permanent as it enters (CR 608.3a) but didn't cast it.

use crate::r614_audit_common::{cast, supported};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts `name`, P1 takes the spell with Aethersnatch and it resolves.
fn taken(t: &mut TestGame, name: &str) -> ObjectId {
    supported(name);
    t.set_step(P0, Step::PrecombatMain);
    let spell = cast(t, P0, name, &[]);
    cast(t, P1, "Aethersnatch", &[Entity::Object(spell)]);
    t.resolve();
    assert_eq!(t.obj(spell).controller, P1);
    t.resolve_all();
    spell
}

#[test]
fn a_player_who_took_a_permanent_spell_didnt_cast_it() {
    cr!("608.3a", "603.4");
    let mut t = TestGame::new(2);
    let tapped = t.battlefield(P1, "Forest");
    t.g.tap(tapped);
    let zacama = taken(&mut t, "Zacama, Primal Calamity");
    let zacama = t.g.current(zacama);
    assert_eq!(
        (t.on_battlefield(zacama), t.obj(zacama).controller),
        (true, P1)
    );
    assert!(
        t.obj(tapped).tapped,
        "P1 didn't cast Zacama:\n{}",
        t.dump_log()
    );
}

#[test]
fn phage_defeats_a_player_who_took_the_spell() {
    cr!("608.3a", "603.4");
    let mut t = TestGame::new(2);
    taken(&mut t, "Phage the Untouchable");
    assert!(
        t.g.result.is_some(),
        "P1 didn't cast Phage from their hand:\n{}",
        t.dump_log()
    );
}

#[test]
fn it_was_cast_whoever_took_the_spell() {
    cr!("608.3a", "603.4");
    // "When this artifact enters, if it was cast, target opponent creates a token that's a
    // copy of it."
    let mut t = TestGame::new(2);
    taken(&mut t, "Wedding Ring");
    let rings = t.named_on_battlefield("Wedding Ring");
    assert_eq!(rings.len(), 2, "{}", t.dump_log());
}

#[test]
fn another_permanent_whose_spell_was_taken_wasnt_cast_by_its_controller() {
    cr!("608.3a", "603.4");
    // Light-Paws, Emperor's Voice: "Whenever an Aura you control enters, if you cast it, you
    // may search your library for an Aura card ...".
    supported("Light-Paws, Emperor's Voice");
    for take in [true, false] {
        let mut t = TestGame::new(2);
        let (caster, other) = if take { (P0, P1) } else { (P1, P0) };
        t.battlefield(P1, "Light-Paws, Emperor's Voice");
        let bears = t.battlefield(other, "Grizzly Bears");
        t.set_step(caster, Step::PrecombatMain);
        let aura = cast(&mut t, caster, "Holy Strength", &[Entity::Object(bears)]);
        if take {
            cast(&mut t, P1, "Aethersnatch", &[Entity::Object(aura)]);
            t.resolve();
        }
        t.resolve();
        let aura = t.g.current(aura);
        assert_eq!(t.obj(aura).controller, P1, "{}", t.dump_log());
        assert_eq!(t.g.stack.len(), usize::from(!take), "{}", t.dump_log());
    }
}
