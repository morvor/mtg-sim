//! cards5-referents-statics, family `results`: instructions reading the results of earlier
//! steps of the same ability (CR 608.2c, 608.2h).

use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn river_song_deals_damage_equal_to_its_power_after_the_counter() {
    cr!("608.2c");
    let mut t = TestGame::new(2);
    let song = t.battlefield(P0, "River Song");
    t.lands(P1, "Island", 1);
    t.library_top(P1, "Island");
    t.library_top(P1, "Island");
    let opt = t.hand(P1, "Opt");
    t.cast(P1, opt).go();
    t.resolve_all();
    // The counter is put on first: 3 damage, not 2.
    assert_eq!(t.counters(song, "+1/+1"), 1);
    assert_eq!(t.life(P1), 17);
}

fn supported(name: &str) {
    let def = card(name);
    assert!(
        def.unsupported_text().is_empty(),
        "{name} has unsupported text: {:?}",
        def.unsupported_text()
    );
}

#[test]
fn genesis_of_the_daleks_counts_the_power_of_every_dalek_that_died_this_turn() {
    cr!("715.2b", "608.2h", "700.4");
    supported("Genesis of the Daleks");
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    let saga = t.battlefield(P0, "Genesis of the Daleks");
    // Chapters I-III at once: three 3/3 Daleks each.
    t.g.add_counters(Entity::Object(saga), "lore", 3, None);
    t.resolve_all();
    let daleks: Vec<ObjectId> =
        t.g.permanents()
            .filter(|o| o.chars.has_subtype("Dalek"))
            .map(|o| o.id)
            .collect();
    assert_eq!(daleks.len(), 9);
    // One died earlier this turn, pumped to 5 power: it counts as it last existed.
    t.g.add_counters(Entity::Object(daleks[0]), "+1/+1", 2, None);
    t.g.destroy(daleks[0], None);
    t.settle();
    // Chapter IV: the opponent chooses to destroy the Daleks.
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.resolve_all();
    assert!(t.g.permanents().all(|o| !o.chars.has_subtype("Dalek")));
    assert_eq!(t.life(P1), 20 - (5 + 8 * 3));
}

fn danse(natural: u32, chosen_back: usize) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Swamp", 5);
    let spell = t.hand(P0, "Danse Macabre");
    t.g.dice.loaded.push_back(natural);
    let back: Vec<Entity> = [giant, bears][..chosen_back]
        .iter()
        .map(|o| Entity::Object(*o))
        .collect();
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.answer_choose(P1, &[Entity::Object(giant)]);
    t.answer_choose_moved(P0, &back);
    t.cast(P0, spell).go();
    t.resolve_all();
    (t, bears, giant)
}

#[test]
fn danse_macabre_adds_the_toughness_of_the_creature_you_sacrificed() {
    cr!("706.2", "608.2h");
    ruling!(
        "Danse Macabre",
        "You add only the toughness of the creature you sacrificed this way"
    );
    supported("Danse Macabre");
    // 12 + 2 (the Bears; not the Giant's 3) = 14: one card returns.
    let (t, _, giant) = danse(12, 1);
    assert!(t.on_battlefield(t.g.current(giant)));
    assert_eq!(t.g.obj(t.g.current(giant)).controller, P0);
    // 13 + 2 = 15: up to two.
    let (t, bears, giant) = danse(13, 2);
    assert!(t.on_battlefield(t.g.current(giant)));
    assert!(t.on_battlefield(t.g.current(bears)));
}

/// P0's Magma Pummeler with `counters` +1/+1 counters, whose ability will target P1; `extra`
/// is on the battlefield too.
fn pummeler(counters: u32, extra: &[&str]) -> (TestGame, ObjectId) {
    supported("Magma Pummeler");
    let mut t = TestGame::new(2);
    for name in extra {
        t.battlefield(P1, name);
    }
    let pummeler = t.battlefield(P0, "Magma Pummeler");
    t.g.add_counters(Entity::Object(pummeler), "+1/+1", counters, None);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    (t, pummeler)
}

#[test]
fn magma_pummeler_deals_as_much_damage_as_counters_were_removed() {
    cr!("603.12", "615.5");
    interp!("that-much-damage-of-magma-pummeler-is-the-counters-removed");
    ruling!(
        "Magma Pummeler",
        "Its reflexive triggered ability still triggers and it will still deal that much damage to any target"
    );
    // The counters, the damage that would be dealt, and the damage the ability deals: the
    // number of counters removed, which is the smaller of the two.
    for (counters, damage, dealt) in [(3, 2, 2), (3, 3, 3), (2, 3, 2), (5, 13, 5), (1, 13, 1)] {
        let (mut t, pummeler) = pummeler(counters, &[]);
        let x = damage as u32;
        t.lands(P1, "Mountain", x as usize + 1);
        let blaze = t.hand(P1, "Blaze");
        t.set_step(P1, Step::PrecombatMain);
        t.cast(P1, blaze)
            .x(damage)
            .target(Entity::Object(pummeler))
            .go();
        t.resolve();
        // All of the damage is prevented.
        if counters > x {
            assert_eq!(t.g.obj(pummeler).damage, 0);
            assert_eq!(t.counters(pummeler, "+1/+1"), counters - x);
        } else {
            assert!(!t.on_battlefield(pummeler));
        }
        t.resolve_all();
        assert_eq!(
            t.life(P1),
            20 - dealt,
            "{counters} counters, {damage} damage"
        );
    }
}

#[test]
fn magma_pummeler_counts_the_counters_removed_for_damage_that_cant_be_prevented() {
    cr!("603.12", "615.12");
    interp!("that-much-damage-of-magma-pummeler-is-the-counters-removed");
    // Leyline of Punishment: "Damage can't be prevented." The counters are removed all the
    // same (as Bloatfly Swarm's ruling of 2024-03-08 says of the same words). (9, 3): it's
    // a 6/6 with 3 damage marked on it afterwards.
    for (counters, dealt) in [(9, 3), (3, 3), (2, 2)] {
        let (mut t, pummeler) = pummeler(counters, &["Leyline of Punishment"]);
        t.lands(P1, "Mountain", 1);
        let bolt = t.hand(P1, "Lightning Bolt");
        t.cast(P1, bolt).target(Entity::Object(pummeler)).go();
        t.resolve();
        if counters == 9 {
            assert_eq!(t.g.obj(pummeler).damage, 3);
            assert_eq!(t.counters(pummeler, "+1/+1"), 6);
        } else {
            assert!(!t.on_battlefield(pummeler));
        }
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - dealt, "{counters} counters");
    }
}

#[test]
fn magma_pummeler_triggers_once_for_all_the_damage_dealt_at_once() {
    cr!("603.12", "615.5", "615.12a", "510.2");
    interp!("that-much-damage-of-magma-pummeler-is-the-counters-removed");
    interp!("prevention-additional-effect-once-for-unpreventable-damage");
    // "If damage would be dealt to this creature" is about all the damage dealt to it at the
    // same time, so it's applied once: one removal of the five counters for the 4 + 3 damage,
    // and one ability, whether all, none or some of it can be prevented (Excruciator:
    // "Damage that would be dealt by this creature can't be prevented.").
    for (extra, first) in [
        (&[][..], "Serra Angel"),
        (&["Leyline of Punishment"], "Serra Angel"),
        (&[], "Excruciator"),
    ] {
        let (mut t, pummeler) = pummeler(5, extra);
        let hits = [(first, 4), ("Hill Giant", 3)];
        let hits = hits.map(|(n, x)| (t.battlefield(P1, n), Entity::Object(pummeler), x));
        t.g.deal_damage_batch(hits.to_vec(), true);
        t.g.settle();
        assert_eq!(t.g.stack.len(), 1, "{extra:?} {first}");
        t.resolve_all();
        assert_eq!(t.life(P1), 15, "{extra:?} {first}");
    }
    // First-strike damage and regular damage aren't dealt at the same time: White Knight's 2
    // damage removes two of the three counters, then Grizzly Bears' 2 damage the last one.
    let (mut t, pummeler) = pummeler(3, &[]);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    let blocks = ["White Knight", "Grizzly Bears"].map(|n| (t.battlefield(P1, n), pummeler));
    t.attack(&[(pummeler, Entity::Player(P1))], &blocks);
    t.resolve_all();
    assert!(!t.on_battlefield(pummeler));
    assert_eq!(t.life(P1), 17);
}

#[test]
fn semesters_end_returns_each_with_the_counter_for_its_type() {
    cr!("614.1c", "122.6", "603.7a");
    ruling!(
        "Semester's End",
        "Use the characteristics of each permanent as it returns to the battlefield"
    );
    supported("Semester's End");
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ajani = t.battlefield(P0, "Ajani Goldmane");
    t.lands(P0, "Plains", 4);
    let spell = t.hand(P0, "Semester's End");
    t.cast(P0, spell)
        .targets(&[Entity::Object(bears), Entity::Object(ajani)])
        .go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let bears = t.g.current(bears);
    let ajani = t.g.current(ajani);
    assert!(t.on_battlefield(bears) && t.on_battlefield(ajani));
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    assert_eq!(t.counters(bears, "loyalty"), 0);
    assert_eq!(t.counters(ajani, "loyalty"), 5);
    assert_eq!(t.counters(ajani, "+1/+1"), 0);
}

#[test]
fn ensnared_by_the_mara_deals_the_total_mana_value_of_the_exiled_cards() {
    cr!("701.55a", "608.2c");
    supported("Ensnared by the Mara");
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    for c in [
        "Island",
        "Lightning Bolt",
        "Island",
        "Grizzly Bears",
        "Hill Giant",
    ] {
        t.library_top(P1, c);
    }
    t.lands(P0, "Mountain", 4);
    let spell = t.hand(P0, "Ensnared by the Mara");
    // The second option: exile the top four (4 + 2 + 0 + 1).
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.cast(P0, spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 7);
    assert!(t.in_exile("Hill Giant") && t.in_exile("Grizzly Bears"));
}

#[test]
fn saruman_of_many_colors_reflexive_trigger_needs_a_card_milled() {
    cr!("603.12", "701.17a", "707.12");
    ruling!(
        "Saruman of Many Colors",
        "ability triggers when one or more cards are milled this way"
    );
    supported("Saruman of Many Colors");
    let run = |library: &[&str]| {
        let mut t = TestGame::new(2);
        t.advance_to(P0, Step::PrecombatMain);
        t.battlefield(P0, "Saruman of Many Colors");
        for c in library {
            t.library_top(P1, c);
        }
        t.lands(P0, "Forest", 1);
        t.lands(P0, "Mountain", 4);
        for _ in 0..3 {
            t.library_top(P0, "Island");
        }
        let elves = t.hand(P0, "Llanowar Elves");
        t.cast(P0, elves).go();
        t.resolve_all();
        let giant = t.hand(P0, "Hill Giant");
        t.answer_yes(P0, true);
        t.cast(P0, giant).go();
        t.resolve_all();
        t
    };
    // Divination (3) milled by the second spell, Hill Giant (4): exiled, copied and cast.
    let t = run(&["Divination", "Island"]);
    assert!(t.in_exile("Divination"));
    assert_eq!(t.hand_size(P0), 2);
    // Nothing to mill: no reflexive trigger, nothing exiled.
    let t = run(&[]);
    assert_eq!(t.hand_size(P0), 0);
}

#[test]
fn gilgamesh_attaches_one_of_the_equipment_put_onto_the_battlefield_this_way() {
    cr!("603.12", "301.5");
    supported("Gilgamesh, Master-at-Arms");
    let run = |equipment: bool| {
        let mut t = TestGame::new(2);
        t.advance_to(P0, Step::PrecombatMain);
        for _ in 0..4 {
            t.library_top(P0, "Island");
        }
        let top: Vec<Entity> = if equipment {
            ["Bonesplitter", "Short Sword"]
                .iter()
                .map(|n| Entity::Object(t.library_top(P0, n)))
                .collect()
        } else {
            t.library_top(P0, "Island");
            t.library_top(P0, "Island");
            vec![]
        };
        t.answer_choose_moved(P0, &top);
        t.answer_yes(P0, true);
        let gil = t.enter(P0, "Gilgamesh, Master-at-Arms");
        t.resolve_all();
        (t, gil)
    };
    let (t, gil) = run(true);
    let attached: Vec<ObjectId> =
        t.g.permanents()
            .filter(|o| o.attached_to == Some(Entity::Object(gil)))
            .map(|o| o.id)
            .collect();
    assert_eq!(t.named_on_battlefield("Bonesplitter").len(), 1);
    assert_eq!(t.named_on_battlefield("Short Sword").len(), 1);
    assert_eq!(attached.len(), 1);
    // No Equipment put onto the battlefield: nothing triggers.
    let (t, _) = run(false);
    assert!(!t
        .asked()
        .iter()
        .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
}

/// Midnight Crusader Shuttle attacks P1 (crewed by a Grizzly Bears); P1 picks `option` of
/// the villainous choice and P0 the Hill Giant if it's the second.
fn shuttle_attacks(option: usize) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    let shuttle = t.battlefield(P0, "Midnight Crusader Shuttle");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.activate(P0, shuttle, 0, &[]).expect("crew");
    t.resolve_all();
    t.answer(P1, DecisionKind::Option, Answer::Index(option));
    t.answer_choose(P1, &[Entity::Object(giant)]);
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.attack(&[(shuttle, Entity::Player(P1))], &[]);
    (t, giant)
}

#[test]
fn midnight_crusader_shuttle_makes_the_stolen_creature_attack() {
    cr!("508.4", "701.55a");
    supported("Midnight Crusader Shuttle");
    // The second option: the Giant is P0's, tapped and attacking P1 (3 + 3 damage).
    let (t, giant) = shuttle_attacks(1);
    assert_eq!(t.life(P1), 20 - 6);
    assert_eq!(t.obj_now(giant).controller, P0);
    assert!(t.obj_now(giant).tapped);
    // The first option: P1 sacrifices the Giant; nothing else attacks.
    let (t, giant) = shuttle_attacks(0);
    assert!(!t.on_battlefield(giant));
    assert_eq!(t.life(P1), 20 - 3);
}

#[test]
fn bounty_of_the_hunt_removes_each_counter_it_put_at_the_next_cleanup_step() {
    cr!("603.7a", "514.3a", "614.1a");
    supported("Bounty of the Hunt");
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    // One more counter on each creature P0 controls: those count as put this way too.
    t.battlefield(P0, "Hardened Scales");
    let other = t.battlefield(P0, "Llanowar Elves");
    t.g.add_counters(Entity::Object(other), "+1/+1", 1, None);
    let before = t.counters(other, "+1/+1");
    t.lands(P0, "Forest", 4);
    let spell = t.hand(P0, "Bounty of the Hunt");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![2, 1]));
    t.cast(P0, spell)
        .targets(&[Entity::Object(bears), Entity::Object(giant)])
        .go();
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 3);
    assert_eq!(t.counters(giant, "+1/+1"), 2);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.counters(bears, "+1/+1"), 0);
    assert_eq!(t.counters(giant, "+1/+1"), 0);
    assert_eq!(t.counters(other, "+1/+1"), before);
}

/// Grizzly Bears enchanted with Infinite Authority attacks and `blocker` (P1's) blocks.
fn authority(blocker: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, blocker);
    t.lands(P0, "Plains", 3);
    let aura = t.hand(P0, "Infinite Authority");
    t.cast(P0, aura).target(Entity::Object(bears)).go();
    t.resolve_all();
    t.attack(&[(bears, Entity::Player(P1))], &[(b, bears)]);
    t.advance_to(P1, Step::Upkeep);
    (t, bears)
}

#[test]
fn infinite_authority_counter_only_if_the_other_creature_was_destroyed_this_way() {
    cr!("603.7c", "603.7a");
    supported("Infinite Authority");
    // Wall of Wood (0/3) survives the damage and is destroyed at end of combat.
    let (t, bears) = authority("Wall of Wood");
    assert!(t.named_on_battlefield("Wall of Wood").is_empty());
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    // Llanowar Elves die to combat damage first: not destroyed this way.
    let (t, bears) = authority("Llanowar Elves");
    assert!(t.named_on_battlefield("Llanowar Elves").is_empty());
    assert_eq!(t.counters(bears, "+1/+1"), 0);
}
