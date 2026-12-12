//! cards4-referents-statics, family `results`: referents to what earlier steps did.

use mtg_engine::testing::*;
use mtg_engine::*;

fn supported(name: &str) {
    let def = card(name);
    assert!(
        def.unsupported_text().is_empty(),
        "{name} has unsupported text: {:?}",
        def.unsupported_text()
    );
}

#[test]
fn ambitious_augmenter_moves_its_last_known_counters_to_the_fractal() {
    cr!("608.2h", "122.1");
    supported("Ambitious Augmenter");
    let mut t = TestGame::new(2);
    let aug = t.battlefield(P0, "Ambitious Augmenter");
    t.g.add_counters(Entity::Object(aug), "+1/+1", 2, None);
    t.g.add_counters(Entity::Object(aug), "flying", 1, None);
    t.g.destroy(aug, None);
    t.settle();
    t.resolve_all();
    let fractal: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|o| t.g.obj(*o).chars.has_subtype("Fractal"))
            .collect();
    assert_eq!(fractal.len(), 1, "{}", t.dump_log());
    assert_eq!(t.counters(fractal[0], "+1/+1"), 2);
    assert_eq!(t.counters(fractal[0], "flying"), 1);
    assert_eq!(t.pt(fractal[0]), (2, 2));
}

#[test]
fn taigam_exiles_the_second_spell_with_time_counters_and_suspend() {
    cr!("702.62a", "707.10");
    supported("Taigam, Master Opportunist");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Taigam, Master Opportunist");
    t.lands(P0, "Mountain", 2);
    let a = t.hand(P0, "Shock");
    let b = t.hand(P0, "Shock");
    t.cast(P0, a).target(Entity::Player(P1)).go();
    t.resolve_all();
    t.cast(P0, b).target(Entity::Player(P1)).go();
    t.resolve_all();
    // The first Shock and the copy of the second dealt damage; the second is exiled.
    assert_eq!(t.life(P1), 16, "{}", t.dump_log());
    let exiled = t.g.current(b);
    assert_eq!(t.zone(exiled), mtg_engine::object::Zone::Exile);
    assert_eq!(t.counters(exiled, "time"), 4);
    assert!(t
        .g
        .obj(exiled)
        .has_keyword(mtg_engine::keywords::KeywordKind::Suspend));
}

#[test]
fn zimone_turns_a_face_down_permanent_face_up_the_second_time() {
    cr!("701.62a", "708.8");
    supported("Zimone, Mystery Unraveler");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zimone, Mystery Unraveler");
    t.library_top(P0, "Grizzly Bears");
    t.library_top(P0, "Grizzly Bears");
    // First land: manifest dread.
    t.enter(P0, "Forest");
    t.resolve_all();
    let down: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|o| t.g.obj(*o).face_down)
            .collect();
    assert_eq!(down.len(), 1, "{}", t.dump_log());
    // Second land: you may turn it face up.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(down[0])]);
    t.enter(P0, "Forest");
    t.resolve_all();
    assert!(!t.obj_now(down[0]).face_down, "{}", t.dump_log());
    assert_eq!(t.obj_now(down[0]).chars.name.as_str(), "Grizzly Bears");
}

#[test]
fn paranormal_analyst_returns_the_card_manifest_dread_put_into_the_graveyard() {
    cr!("701.62a", "701.62b", "603.2");
    supported("Paranormal Analyst");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Paranormal Analyst");
    t.battlefield(P0, "Zimone, Mystery Unraveler");
    t.library_top(P0, "Island");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.library_top(P0, "Mountain");
    // Zimone's landfall: manifest dread (the Bears manifested, the Mountain put into the
    // graveyard); Paranormal Analyst then returns the Mountain to your hand.
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Forest");
    t.resolve_all();
    assert!(t.in_hand(P0, "Mountain"), "{}", t.dump_log());
    assert_eq!(t.graveyard_size(P0), 0);
}

/// Call the Spirit Dragons' upkeep ability with these Dragons; whether P0 won.
fn spirit_dragons(dragons: &[&str]) -> (TestGame, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Call the Spirit Dragons");
    let ids = dragons.iter().map(|d| t.battlefield(P0, d)).collect();
    for _ in 0..3 {
        t.library_top(P0, "Island");
        t.library_top(P1, "Island");
    }
    let start = t.g.turn.number;
    t.g.run_until(10_000, |g| {
        g.player(P1).has_lost
            || (g.turn.number > start
                && g.turn.active == P0
                && g.turn.step == mtg_engine::turn::Step::Draw)
    });
    (t, ids)
}

#[test]
fn call_the_spirit_dragons_wins_with_counters_on_five_dragons() {
    cr!("608.2c", "104.2b");
    supported("Call the Spirit Dragons");
    let (t, _) = spirit_dragons(&[
        "Pearl Dragon",
        "Cloud Dragon",
        "Feral Deathgorger // Dusk Sight",
        "Dragon Hatchling",
        "Sagu Wildling // Roost Seek",
    ]);
    assert!(t.has_lost(P1), "{}", t.dump_log());
}

#[test]
fn call_the_spirit_dragons_doesnt_win_with_four_dragons() {
    cr!("608.2c");
    let (t, ids) = spirit_dragons(&[
        "Pearl Dragon",
        "Cloud Dragon",
        "Feral Deathgorger // Dusk Sight",
        "Dragon Hatchling",
    ]);
    assert!(!t.has_lost(P1), "{}", t.dump_log());
    assert_eq!(t.counters(ids[0], "+1/+1"), 1);
}

#[test]
fn vault_21_makes_treasure_for_each_revealed_card_sharing_a_mana_value() {
    cr!("202.3", "715.2b");
    supported("Vault 21: House Gambit");
    let mut t = TestGame::new(2);
    let saga = t.battlefield(P0, "Vault 21: House Gambit");
    let a = t.hand(P0, "Shock");
    let b = t.hand(P0, "Lightning Bolt");
    let c = t.hand(P0, "Grizzly Bears");
    let d = t.hand(P0, "Divination");
    let e = t.hand(P0, "Hill Giant");
    let _ = (c, d, e);
    // Chapter III: reveal Shock, Lightning Bolt (mana value 1 each) and Grizzly Bears
    // (2): two Treasures.
    t.answer_choose(
        P0,
        &[Entity::Object(a), Entity::Object(b), Entity::Object(c)],
    );
    t.g.add_counters(Entity::Object(saga), "lore", 2, None);
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.settle();
    t.resolve_all();
    let treasures =
        t.g.battlefield
            .iter()
            .filter(|o| t.g.obj(**o).chars.has_subtype("Treasure"))
            .count();
    assert_eq!(treasures, 2, "{}", t.dump_log());
}

#[test]
fn yannik_distributes_counters_equal_to_the_exiled_creatures_power() {
    cr!("603.12", "608.2h", "601.2d");
    supported("Yannik, Scavenging Sentinel");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(giant)]);
    // Partner with's trigger targets a player first; then the reflexive ability.
    t.answer_targets(P0, &[Entity::Player(P0)]);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    let y = t.enter(P0, "Yannik, Scavenging Sentinel");
    t.settle();
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"), "{}", t.dump_log());
    // Hill Giant's power: 3 counters, all on the Bears.
    assert_eq!(t.counters(bears, "+1/+1"), 3, "{}", t.dump_log());
    let _ = y;
}

#[test]
fn grishnakh_steals_a_creature_with_power_up_to_the_armys() {
    cr!("701.47a", "603.12", "611.2a");
    supported("Grishnákh, Brash Instigator");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.objects[bears.0 as usize].tapped = true;
    t.answer_targets(P0, &[Entity::Object(bears)]);
    let from = t.asked().len();
    t.enter(P0, "Grishnákh, Brash Instigator");
    t.settle();
    t.resolve_all();
    // Only creatures with power 2 or less could be targeted: the Bears, not the Giant.
    let candidates: Vec<Entity> = t.asked()[from..]
        .iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .expect("asked for a target");
    assert!(
        candidates.contains(&Entity::Object(bears)),
        "{candidates:?}"
    );
    assert!(
        !candidates.contains(&Entity::Object(giant)),
        "{candidates:?}"
    );
    // Amass Orcs 2: a 2-power Army; the Bears (power 2) is stolen, untapped, with haste.
    assert_eq!(t.obj_now(bears).controller, P0, "{}", t.dump_log());
    assert!(!t.obj_now(bears).tapped);
    assert!(t
        .obj_now(bears)
        .has_keyword(mtg_engine::keywords::KeywordKind::Haste));
    assert_eq!(t.obj_now(giant).controller, P1);
    // Until end of turn only.
    t.advance_to(P1, mtg_engine::turn::Step::Upkeep);
    assert_eq!(t.obj_now(bears).controller, P1);
}
