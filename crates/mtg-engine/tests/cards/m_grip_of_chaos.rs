//! Grip of Chaos (formerly hand-written; compiled by `src/oracle/patterns/put_onto_stack.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;
use rand::SeedableRng;

#[test]
fn a_single_target_is_reselected_at_random() {
    cr!("115.7");
    ruling!(
        "Grip of Chaos",
        "If there are multiple legal targets, it may still choose the original one"
    );
    let mut outcomes = [0, 0];
    for seed in 0..24 {
        let mut t = TestGame::new(2);
        t.g.rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        t.battlefield(P0, "Grip of Chaos");
        let a = t.battlefield(P1, "Grizzly Bears");
        let b = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Swamp", 2);
        let blade = t.hand(P0, "Doom Blade");
        t.cast(P0, blade).target(a).go();
        t.resolve_all();
        let a_died = !t.on_battlefield(a);
        let b_died = !t.on_battlefield(b);
        assert!(a_died != b_died, "exactly one died");
        outcomes[usize::from(b_died)] += 1;
    }
    assert!(outcomes[0] > 0 && outcomes[1] > 0, "{outcomes:?}");
}

#[test]
fn no_other_legal_target_keeps_it() {
    cr!("115.7");
    ruling!(
        "Grip of Chaos",
        "If there are no other legal targets, it keeps its target"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grip of Chaos");
    let a = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 2);
    let blade = t.hand(P0, "Doom Blade");
    t.cast(P0, blade).target(a).go();
    t.resolve_all();
    assert!(!t.on_battlefield(a));
}

/// The single target of the stack object `id`.
fn target_of(t: &TestGame, id: ObjectId) -> Entity {
    t.g.obj(id).stack.as_ref().unwrap().chosen[0].targets[0][0]
}

#[test]
fn the_new_target_is_chosen_as_the_ability_resolves() {
    cr!("603.2", "603.3");
    ruling!(
        "Grip of Chaos",
        "the spell or ability keeps its original target until this ability resolves"
    );
    // The other legal target leaves while Grip of Chaos's ability is on the stack: as it
    // resolves, the only legal target is the original one, whatever the random choice.
    for seed in 0..12 {
        let mut t = TestGame::new(2);
        t.g.rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        t.battlefield(P0, "Grip of Chaos");
        let a = t.battlefield(P1, "Grizzly Bears");
        let b = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Swamp", 2);
        let blade = t.hand(P0, "Doom Blade");
        let spell = t.cast(P0, blade).target(a).go();
        t.settle();
        assert_eq!(t.stack_len(), 2, "Doom Blade and Grip of Chaos's ability");
        assert_eq!(target_of(&t, spell), Entity::Object(a));
        t.g.destroy(b, None);
        t.g.flush_events();
        t.resolve_all();
        assert!(!t.on_battlefield(a), "seed {seed}");
    }
}

#[test]
fn reselecting_the_only_legal_target_doesnt_target_it_again() {
    cr!("601.2c", "603.2");
    interp!("random-reselection-same-target");
    // Tethered Skirge: "Whenever this creature becomes the target of a spell or ability,
    // you lose 1 life." It became the target of Giant Growth as it was cast; Grip of
    // Chaos's ability reselects Giant Growth's target among the creatures: only the
    // Skirge, which stays its target without becoming it again.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grip of Chaos");
    let skirge = t.battlefield(P1, "Tethered Skirge");
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    let spell = t.cast(P0, growth).target(skirge).go();
    t.settle();
    assert_eq!(
        t.stack_len(),
        3,
        "Giant Growth, the Skirge's and Grip of Chaos's abilities"
    );
    t.resolve_all();
    assert_eq!(t.pt(skirge), (5, 5), "Giant Growth resolved: {spell:?}");
    assert_eq!(t.life(P1), 19);
}

#[test]
fn a_copy_of_an_ability_is_put_onto_the_stack_too() {
    cr!("707.10", "603.2");
    // Strionic Resonator: "{2}, {T}: Copy target triggered ability you control. You may
    // choose new targets for the copy." The copy of Flametongue Kavu's ability ("When this
    // creature enters, it deals 4 damage to target creature.") is put onto the stack, so
    // Grip of Chaos's ability triggers for it as it does for the original and for the
    // Resonator's ability. (Grip's ability for the Resonator's ability may reselect its
    // target, so the copy is made only with some random choices.)
    let mut copies = 0;
    for seed in 0..12 {
        let mut t = TestGame::new(2);
        t.g.rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
        let grip = t.battlefield(P0, "Grip of Chaos");
        let resonator = t.battlefield(P0, "Strionic Resonator");
        t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Island", 2);
        let grips_on_stack = |t: &TestGame| {
            t.g.stack
                .iter()
                .filter(|id| {
                    matches!(
                        t.g.obj(**id).stack.as_deref().map(|s| &s.kind),
                        Some(mtg_engine::object::StackKind::Triggered { source, .. }) if *source == grip
                    )
                })
                .count()
        };
        t.enter(P0, "Flametongue Kavu");
        t.settle();
        // The Kavu's ability, and Grip of Chaos's for it (on top).
        assert_eq!(t.stack_len(), 2);
        assert_eq!(grips_on_stack(&t), 1);
        t.resolve();
        let kavu_ability = t.g.stack[0];
        t.activate(P0, resonator, 0, &[Entity::Object(kavu_ability)])
            .unwrap();
        t.settle();
        assert_eq!(grips_on_stack(&t), 1, "for the Resonator's ability");
        t.resolve();
        t.resolve();
        if t.stack_len() == 1 {
            // The Resonator's ability's target was reselected: no copy.
            continue;
        }
        // The Resonator's ability resolved: the copy is on the stack, and Grip of Chaos's
        // ability triggered for it.
        copies += 1;
        assert_eq!(grips_on_stack(&t), 1, "for the copy (seed {seed})");
        assert_eq!(
            t.stack_len(),
            3,
            "the Kavu's ability, its copy and Grip's ability"
        );
    }
    assert!(copies > 0);
}
