//! CR 602.2, 605.3: activating a mana ability is activating an ability, for "whenever you
//! activate an ability" and "when you next activate an ability" that don't leave mana abilities
//! out; what it cost and what was spent on it are known (`mana_activations.rs`). A mana ability
//! can't be copied.

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for n in names {
        let c = card(n);
        let text = c.unsupported_text();
        assert!(text.is_empty(), "{n}: {text:?}");
    }
}

fn pool(t: &TestGame, p: PlayerId) -> usize {
    t.g.player(p).mana_pool.mana.len()
}

fn treasure(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let spec = mtg_engine::tokens::predefined("Treasure").expect("Treasure token");
    let tc = mtg_engine::replacement::TokenCreate {
        chars: mtg_engine::tokens::token_characteristics(&spec),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    t.g.create_tokens(p, tc, 1, None)[0]
}

/// P0 activates Wizard's Rockets ("{X}, {T}, Sacrifice this artifact: Add X mana in any
/// combination of colors.") with X = 2.
fn rockets(t: &mut TestGame) {
    supported(&["Wizard's Rockets"]);
    t.lands(P0, "Wastes", 2);
    let rockets = t.battlefield(P0, "Wizard's Rockets");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.activate(P0, rockets, 0, &[]).unwrap();
    assert_eq!(pool(t, P0), 2);
}

#[test]
fn unbound_flourishing_triggers_on_a_mana_ability_with_x_and_copies_nothing() {
    cr!("602.2", "605.3", "107.3");
    interp!("mana-abilities-cant-be-copied");
    supported(&["Unbound Flourishing"]);
    let mut t = TestGame::new(2);
    t.library_top(P0, "Island");
    let flourishing = t.battlefield(P0, "Unbound Flourishing");
    rockets(&mut t);
    t.settle();
    // Its trigger, and the Rockets' as they went to the graveyard.
    assert_eq!(t.stack_len(), 2);
    let of = |t: &TestGame, src: ObjectId| {
        let from = |o: &&ObjectId| {
            matches!(&t.g.obj(**o).stack.as_deref().unwrap().kind,
                object::StackKind::Triggered { source, .. } if *source == src)
        };
        t.g.stack.iter().filter(from).count()
    };
    assert_eq!(of(&t, flourishing), 1);
    while of(&t, flourishing) == 1 {
        t.resolve();
    }
    // Nothing more on the stack than there was, and no more mana.
    assert!(t.stack_len() <= 1);
    t.resolve_all();
    assert_eq!(pool(&t, P0), 2);
}

#[test]
fn unbound_flourishing_ignores_a_mana_ability_without_x() {
    cr!("602.2", "603.4");
    supported(&["Unbound Flourishing", "Izzet Signet"]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Unbound Flourishing");
    let signet = t.battlefield(P0, "Izzet Signet");
    t.lands(P0, "Wastes", 1);
    t.activate(P0, signet, 0, &[]).unwrap();
    t.settle();
    assert_eq!((pool(&t, P0), t.stack_len()), (2, 0));
}

#[test]
fn a_mana_ability_with_x_uses_up_magus_lucea_kanes_delayed_trigger() {
    cr!("602.2", "605.3", "603.7b");
    interp!("mana-abilities-cant-be-copied");
    supported(&["Magus Lucea Kane", "Blaze"]);
    let damage = |first: bool| {
        let mut t = TestGame::new(2);
        for _ in 0..3 {
            t.library_top(P0, "Island");
        }
        if first {
            let magus = t.battlefield(P0, "Magus Lucea Kane");
            t.activate(P0, magus, 0, &[]).unwrap();
            // (Its {C}{C} pays the {X}.)
            let rockets = t.battlefield(P0, "Wizard's Rockets");
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            t.activate(P0, rockets, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(pool(&t, P0), 2);
        } else {
            let magus = t.battlefield(P0, "Magus Lucea Kane");
            t.activate(P0, magus, 0, &[]).unwrap();
        }
        t.lands(P0, "Mountain", 3);
        let blaze = t.hand(P0, "Blaze");
        t.cast(P0, blaze).x(1).target(P1).go();
        t.answer_yes(P0, false);
        t.resolve_all();
        20 - t.life(P1)
    };
    // Blaze and its copy; Blaze alone after the Rockets.
    assert_eq!(damage(false), 2);
    assert_eq!(damage(true), 1);
}

#[test]
fn vazi_sees_treasure_mana_spent_to_activate_a_mana_ability() {
    cr!("602.2", "605.3", "106.3", "603.4");
    supported(&["Vazi, Keen Negotiator", "Izzet Signet"]);
    let game = |with_treasure: bool| {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Island");
        let vazi = t.battlefield(P0, "Vazi, Keen Negotiator");
        let signet = t.battlefield(P1, "Izzet Signet");
        if with_treasure {
            treasure(&mut t, P1);
        } else {
            t.lands(P1, "Wastes", 1);
        }
        let hand = t.hand_size(P0);
        t.answer_targets(P0, &[Entity::Object(vazi)]);
        t.activate(P1, signet, 0, &[]).unwrap();
        assert_eq!(pool(&t, P1), 2);
        t.resolve_all();
        (t.counters(vazi, "+1/+1"), t.hand_size(P0) - hand)
    };
    assert_eq!(game(true), (1, 1));
    assert_eq!(game(false), (0, 0));
}

#[test]
fn mana_made_with_treasure_mana_isnt_from_the_treasure() {
    cr!("106.3");
    supported(&["Vazi, Keen Negotiator", "Izzet Signet"]);
    // The Signet's ability was activated with the Treasure's mana; the Signet makes the mana
    // the spell is cast with.
    let mut t = TestGame::new(2);
    for _ in 0..2 {
        t.library_top(P0, "Island");
    }
    let vazi = t.battlefield(P0, "Vazi, Keen Negotiator");
    let signet = t.battlefield(P1, "Izzet Signet");
    treasure(&mut t, P1);
    t.answer_targets(P0, &[Entity::Object(vazi)]);
    t.activate(P1, signet, 0, &[]).unwrap();
    let bolt = t.hand(P1, "Lightning Bolt");
    t.cast(P1, bolt).target(P0).go();
    t.resolve_all();
    assert_eq!(t.counters(vazi, "+1/+1"), 1);
}

#[test]
fn sunken_palaces_mana_spent_on_a_mana_ability_copies_nothing() {
    cr!("602.2", "605.3", "106.6");
    interp!("mana-abilities-cant-be-copied");
    supported(&["Sunken Palace", "Izzet Signet"]);
    // "When you spend this mana to cast a spell or activate an ability, copy that spell or
    // ability. ... (Mana abilities can't be copied.)"
    let mut t = TestGame::new(2);
    let palace = t.battlefield(P0, "Sunken Palace");
    for _ in 0..7 {
        t.graveyard(P0, "Island");
    }
    t.lands(P0, "Island", 2);
    let signet = t.battlefield(P0, "Izzet Signet");
    t.activate(P0, palace, 1, &[]).unwrap();
    assert_eq!(pool(&t, P0), 1);
    t.activate(P0, signet, 0, &[]).unwrap();
    assert_eq!(pool(&t, P0), 2);
    t.settle();
    // The delayed ability triggers: the mana was spent to activate an ability.
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(pool(&t, P0), 2);
}

#[test]
fn an_exhaust_ability_that_is_a_mana_ability_is_left_out_where_the_text_says_so() {
    cr!("605.1a", "602.2");
    supported(&["Loot, the Pathfinder"]);
    // Sala: "Whenever you activate an exhaust ability that isn't a mana ability, copy it."
    // Loot: "Exhaust — {G}, {T}: Add three mana of any one color."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sala, Deck Boss");
    let loot = t.battlefield(P0, "Loot, the Pathfinder");
    t.lands(P0, "Forest", 1);
    t.activate(P0, loot, 0, &[]).unwrap();
    t.settle();
    assert_eq!((pool(&t, P0), t.stack_len()), (3, 0));
}
