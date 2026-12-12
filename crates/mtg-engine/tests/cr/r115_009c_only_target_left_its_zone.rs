//! CR 115.9b–c: "a spell that targets only [something]" checks the one object chosen as it is
//! now; once it has left the zone it was in, it's ignored, so the spell no longer targets only
//! a creature (reading 18 of the clean-room stack reference, checked against the engine by
//! nversion-stack-2).

use mtg_engine::ability::*;
use mtg_engine::events::MoveCause;
use mtg_engine::mana::ManaType;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_spell_whose_only_target_left_doesnt_target_only_a_creature() {
    cr!("115.9b", "115.9c");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    for ty in [ManaType::G, ManaType::W, ManaType::C] {
        t.g.players[1].mana_pool.add_type(ty, 3);
    }
    let seeds = t.hand(P1, "Seeds of Strength");
    t.answer_targets(P1, &[Entity::Object(bears)]);
    t.answer_targets(P1, &[Entity::Object(bears)]);
    let s = t.cast(P1, seeds).target(bears).go();
    let ctx = mtg_engine::eval::Ctx::new(None, P0);
    let only_a_creature = Filter::StackTargets(Box::new(TargetsFilter::Only {
        objects: Some(Filter::creature()),
        players: None,
    }));
    assert!(t.g.matches(s, &only_a_creature, &ctx));
    // The Bears die: the spell's only target is gone.
    t.g.move_object(bears, Zone::Graveyard(P1), MoveCause::Effect, None);
    t.g.recompute();
    assert!(!t.g.matches(s, &only_a_creature, &ctx));
}
