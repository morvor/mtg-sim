//! Provisional readings on continuous effects, replacement and prevention (CR 613-616), each with
//! its entry in the interpretation register.

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn rats(t: &TestGame, p: PlayerId) -> usize {
    let all = t.g.battlefield.iter();
    all.filter(|o| t.g.obj(**o).controller == p && t.g.obj(**o).chars.has_subtype("Rat"))
        .count()
}

#[test]
fn the_life_paid_is_what_the_player_chose_to_pay() {
    cr!("119.4", "118.3b", "614.6");
    interp!("life-paid-is-the-payment-chosen");
    for (theirs, paying_with, life) in [
        (None, "nothing", 17),
        (Some(P0), "Bloodletter of Aclazotz", 14),
        (Some(P1), "Ashiok, Wicked Manipulator", 20),
    ] {
        let mut t = TestGame::new(2);
        if let Some(p) = theirs {
            t.battlefield(p, paying_with);
        }
        for _ in 0..6 {
            t.library_top(P1, "Forest");
        }
        t.lands(P0, "Swamp", 7);
        let plague = t.hand(P0, "Plague of Vermin");
        for (p, n) in [(P0, 0), (P1, 3), (P0, 0), (P1, 0)] {
            t.answer(p, DecisionKind::Number, Answer::Number(n));
        }
        t.cast(P0, plague).go();
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{paying_with}");
        assert_eq!((rats(&t, P0), rats(&t, P1)), (0, 3), "{paying_with}");
    }
}

#[test]
fn an_ability_on_prevented_damage_triggers_for_each_creature() {
    cr!("615.13", "603.2c");
    interp!("prevented-from-a-creature-triggers-for-each-creature");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.objects[giant.0 as usize].is_commander = true;
    t.g.dirty = true;
    let turtle = t.battlefield(P1, "Horned Turtle");
    let wall = t.battlefield(P1, "Giant Tortoise");
    t.lands(P0, "Plains", 3);
    let judgment = t.hand(P0, "Judgment of Alexander");
    t.cast(P0, judgment).go();
    t.resolve_all();
    t.set_step(P1, Step::PrecombatMain);
    let attack = vec![(turtle, Entity::Player(P0)), (wall, Entity::Player(P0))];
    t.answer(P1, DecisionKind::Attackers, Answer::Attackers(attack));
    t.advance_to(P1, Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.obj(turtle).damage, t.obj(wall).damage), (3, 3));
}

#[test]
fn counters_moved_are_counted_as_they_leave() {
    cr!("122.5", "614.6");
    interp!("counters-moved-counted-as-removed");
    for (vorinclex, put) in [(None, 3), (Some(P1), 1), (Some(P0), 6)] {
        let mut t = TestGame::new(2);
        let panther = t.battlefield(P0, "Black Panther, Wakandan King");
        let land = t.battlefield(P0, "Mountain");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(Entity::Object(land), "+1/+1", 3, None);
        if let Some(p) = vorinclex {
            t.battlefield(p, "Vorinclex, Monstrous Raider");
        }
        t.lands(P0, "Forest", 3);
        t.library_top(P0, "Forest");
        t.activate(
            P0,
            panther,
            0,
            &[Entity::Object(land), Entity::Object(bears)],
        )
        .unwrap();
        t.resolve_all();
        assert_eq!(t.counters(land, "+1/+1"), 0);
        assert_eq!(t.counters(bears, "+1/+1"), put, "{vorinclex:?}");
        assert_eq!(t.life(P0), 23, "{vorinclex:?}");
    }
}

#[test]
fn a_counter_put_to_have_an_ability_do_more_is_put_by_an_effect() {
    cr!("118.12", "609.1", "614.16");
    interp!("cost-paid-as-an-ability-resolves-is-also-its-effect");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Doubling Season");
    let wand = t.battlefield(P0, "Sphinx-Bone Wand");
    t.lands(P0, "Island", 1);
    let opt = t.hand(P0, "Opt");
    t.library_top(P0, "Forest");
    t.library_top(P0, "Forest");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_yes(P0, true);
    t.cast(P0, opt).go();
    t.resolve_all();
    assert_eq!(t.counters(wand, "charge"), 2);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn setting_a_land_type_waits_for_nothing() {
    cr!("613.8a", "613.7", "305.7", "611.2c");
    interp!("land-type-set-in-timestamp-order-with-what-makes-the-land");
    // Made an Island while Ashaya's effect makes it a land; hers is newer once she's back.
    let mut t = TestGame::new(2);
    let ashaya = t.battlefield(P0, "Ashaya, Soul of the Wild");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let mystic = t.battlefield(P0, "Tideshaper Mystic");
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.activate(P0, mystic, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    let is = |t: &TestGame, s: &str| t.obj(bears).chars.has_subtype(s);
    assert!(is(&t, "Island") && !is(&t, "Forest"));
    t.lands(P0, "Plains", 1);
    let shift = t.hand(P0, "Cloudshift");
    t.cast(P0, shift).target(ashaya).go();
    t.resolve_all();
    assert!(is(&t, "Forest") && !is(&t, "Island"));

    // Made an Island, then no land: what its new type took from it stays away.
    for island in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Living Plane");
        let mystic = t.battlefield(P0, "Tideshaper Mystic");
        let urborg = t.battlefield(P0, "Urborg, Tomb of Yawgmoth");
        let forest = t.battlefield(P0, "Forest");
        if island {
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.activate(P0, mystic, 0, &[Entity::Object(urborg)])
                .unwrap();
            t.resolve_all();
        }
        t.lands(P0, "Tundra", 4);
        let stars = t.hand(P0, "One with the Stars");
        t.cast(P0, stars).target(urborg).go();
        t.resolve_all();
        assert!(!t.obj(urborg).chars.is_land());
        assert_eq!(t.obj(forest).chars.has_subtype("Swamp"), !island);
    }
}

#[test]
fn what_being_suspected_gives_is_as_old_as_the_suspicion() {
    cr!("701.60c", "613.7", "613.7f");
    interp!("suspected-abilities-dated-from-becoming-suspected");
    let menace = |t: &TestGame, o| t.obj(o).has_keyword(KeywordKind::Menace);
    // Suspected under a Humility that came after the creature.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Humility");
    assert!(mtg_engine::kwa::suspect_detain::suspect(&mut t.g, bears));
    t.settle();
    assert!(menace(&t, bears));
    // Turn to Frog after it takes the abilities, and a new timestamp doesn't give them back.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(mtg_engine::kwa::suspect_detain::suspect(&mut t.g, bears));
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Island", 7);
    let frog = t.hand(P1, "Turn to Frog");
    t.cast(P1, frog).target(bears).go();
    t.resolve_all();
    assert!(!menace(&t, bears) && t.obj(bears).suspected);
    let ixidron = t.hand(P1, "Ixidron");
    t.cast(P1, ixidron).go();
    t.resolve_all();
    assert!(t.obj(bears).face_down);
    assert!(!menace(&t, bears) && t.obj(bears).suspected);
}
