//! CR 115.5: a spell or ability on the stack is an illegal target for itself, also when its
//! target is described by a filter that reaches the stack among other zones (found by the
//! differential harness against the clean-room stack reference, nversion-stack-2).

use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn lots(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 3);
    }
}

fn last_candidates(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .expect("no target choice")
}

#[test]
fn endless_detour_cant_target_itself() {
    cr!("115.5");
    // "The owner of target spell, nonland permanent, or card in a graveyard puts it on the
    // top or bottom of their library."
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    lots(&mut t, P1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let bolt = t.cast(P1, bolt).target(P0).go();
    lots(&mut t, P0);
    let detour = t.hand(P0, "Endless Detour");
    // Naming itself is refused: the default target is used instead.
    let me = ObjectId(t.g.objects.len() as u32);
    let detour = t.cast(P0, detour).target(Entity::Object(me)).go();
    assert_eq!(detour, me, "the spell on the stack is the next object");
    let cands = last_candidates(&t, P0);
    assert!(cands.contains(&Entity::Object(bolt)));
    assert!(!cands.contains(&Entity::Object(detour)), "{cands:?}");
    t.resolve();
    // It put Lightning Bolt into its owner's library, not itself.
    assert!(!t.g.stack.contains(&bolt));
    assert_eq!(t.life(P0), 20);
}
