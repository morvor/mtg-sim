//! Cards of the autumn 2026 sets that compiled to the wrong thing though their text was
//! supported (work item cards7-review), and older cards of the same shapes.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.unsupported_text().is_empty(),
        "{name} has unsupported text: {:?}",
        c.unsupported_text()
    );
}

fn charge(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, counters::CHARGE)
}

fn set_charge(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.objects[id.0 as usize]
        .counters
        .insert(counters::CHARGE.into(), n);
    t.g.recompute();
}

fn die(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    t.settle();
    t.resolve_all();
}

/// The prompts of the yes-or-no questions `p` was asked.
fn asked_yes_no(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::YesNo { prompt, .. } if q == p => Some(prompt),
            _ => None,
        })
        .collect()
}

// --- "it" after a condition about the source ------------------------------------------

#[test]
fn sarcophagus_puts_the_charge_counter_on_itself() {
    cr!("603.4", "608.2c");
    ruling!(
        "Sarcophagus, Ship of the Dead",
        "will check whenever a creature dies to see if Sarcophagus is a creature. If it is, the ability won't trigger at all."
    );
    supported("Sarcophagus, Ship of the Dead");
    let mut t = TestGame::new(2);
    let ship = t.battlefield(P0, "Sarcophagus, Ship of the Dead");
    let bears = t.battlefield(P1, "Grizzly Bears");
    die(&mut t, bears);
    assert_eq!(charge(&t, ship), 1, "{}", t.dump_log());
    assert_eq!(charge(&t, t.g.current(bears)), 0);
    // With ten counters it's a creature: the ability doesn't trigger.
    set_charge(&mut t, ship, 10);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.destroy(bears, None);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(charge(&t, ship), 10);
}

#[test]
fn sarcophagus_checks_again_as_its_ability_resolves() {
    cr!("603.4");
    ruling!(
        "Sarcophagus, Ship of the Dead",
        "If Sarcophagus is a creature at that time, the ability won't resolve and its effect won't happen."
    );
    let mut t = TestGame::new(2);
    let ship = t.battlefield(P0, "Sarcophagus, Ship of the Dead");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.destroy(bears, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    set_charge(&mut t, ship, 10);
    t.resolve_all();
    assert_eq!(charge(&t, ship), 10);
}

#[test]
fn romulan_bird_of_prey_puts_the_charge_counters_on_itself() {
    cr!("603.4", "608.2c");
    ruling!(
        "Romulan Bird-of-Prey",
        "will check whenever you cast a noncreature spell to see if Romulan Bird-of-Prey is a creature. If it is, the ability won't trigger at all."
    );
    supported("Romulan Bird-of-Prey");
    let mut t = TestGame::new(2);
    let ship = t.battlefield(P0, "Romulan Bird-of-Prey");
    t.lands(P0, "Mountain", 2);
    let shock = t.hand(P0, "Shock");
    let spell = t.cast(P0, shock).target(P1).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!(charge(&t, ship), 2, "{}", t.dump_log());
    assert_eq!(charge(&t, spell), 0);
    t.resolve_all();
    // With eight counters it's a creature: the ability doesn't trigger.
    set_charge(&mut t, ship, 8);
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(P1).go();
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn that_noun_after_a_condition_about_the_source_is_the_triggers_object() {
    // "Whenever a Wolf you control attacks, if ~ attacked this combat, target creature an
    // opponent controls blocks that Wolf this combat if able."
    cr!("608.2c", "509.1c");
    supported("Tolsimir, Midnight's Light");
    supported("Frantic Scapegoat");
    let mut t = TestGame::new(2);
    let tolsimir = t.battlefield(P0, "Tolsimir, Midnight's Light");
    let wolf = t.battlefield(P0, "Russet Wolves");
    let blocker = t.battlefield(P1, "Grizzly Bears");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer_targets(P0, &[Entity::Object(blocker)]);
    t.attack(
        &[(tolsimir, Entity::Player(P1)), (wolf, Entity::Player(P1))],
        &[],
    );
    // The Bears had to block the Wolf, not Tolsimir.
    assert_eq!(t.life(P1), 20 - t.pt(tolsimir).0, "{}", t.dump_log());
}

// --- One payment after "unless" -------------------------------------------------------

/// Tresserhorn's Lord enters under P0's control with three other creatures there.
fn lord(pay: bool, setup: impl FnOnce(&mut TestGame)) -> (TestGame, ObjectId) {
    supported("Tresserhorn's Lord, Returned");
    let mut t = TestGame::new(2);
    for _ in 0..3 {
        t.battlefield(P0, "Grizzly Bears");
    }
    setup(&mut t);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_yes(P0, pay);
    let bears: Vec<Entity> = t
        .named_on_battlefield("Grizzly Bears")
        .into_iter()
        .map(Entity::Object)
        .collect();
    t.answer_choose(P0, &bears);
    let lord = t.enter(P0, "Tresserhorn's Lord, Returned");
    t.settle();
    t.resolve_all();
    (t, lord)
}

#[test]
fn tresserhorns_lord_stays_if_everything_was_paid() {
    cr!("118.12a", "121.3a");
    let (t, lord) = lord(true, |_| {});
    assert!(t.on_battlefield(lord), "{}", t.dump_log());
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert_eq!(t.life(P0), 17);
    assert_eq!(t.hand_size(P1), 3);
    assert_eq!(t.hand_size(P0), 3, "a card for each creature sacrificed");
}

#[test]
fn tresserhorns_lords_opponent_draws_nothing_if_it_wasnt_paid() {
    cr!("118.12a");
    let (t, lord) = lord(false, |_| {});
    assert!(!t.on_battlefield(lord));
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 3);
    assert_eq!(t.life(P0), 20);
    assert_eq!(
        t.hand_size(P1),
        0,
        "the draw is part of what's done instead"
    );
}

#[test]
fn tresserhorns_lord_cant_be_kept_if_the_opponent_cant_draw_three_cards() {
    // "Each player can't draw more than one card each turn."
    cr!("121.2b", "121.3a");
    let (t, lord) = lord(true, |t| {
        t.battlefield(P1, "Spirit of the Labyrinth");
    });
    assert!(!t.on_battlefield(lord), "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 3);
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.hand_size(P1), 0);
}

// --- The player from before a change of control ---------------------------------------

#[test]
fn rules_of_acquisition_the_opponent_who_lost_the_permanent_draws() {
    cr!("608.2c", "608.2h");
    supported("Rules of Acquisition");
    let mut t = TestGame::new(3);
    t.lands(P0, "Island", 5);
    let ring = t.battlefield(P2, "Sol Ring");
    let spell = t.hand(P0, "Rules of Acquisition");
    t.cast(P0, spell).modes(&[0]).target(ring).go();
    t.resolve_all();
    assert_eq!(t.g.obj(ring).controller, P0);
    assert_eq!(
        [P0, P1, P2].map(|p| t.hand_size(p)),
        [0, 0, 3],
        "{}",
        t.dump_log()
    );
}

#[test]
fn rules_of_acquisition_first_mode_with_an_illegal_target() {
    cr!("608.2b");
    ruling!(
        "Rules of Acquisition",
        "If the first mode is chosen and the target permanent is an illegal target as Rules of Acquisition tries to resolve, it won't resolve and none of its effects will happen. No player will draw cards."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 5);
    let ring = t.battlefield(P1, "Sol Ring");
    let spell = t.hand(P0, "Rules of Acquisition");
    t.cast(P0, spell).modes(&[0]).target(ring).go();
    t.g.destroy(ring, None);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0));
}

#[test]
fn rules_of_acquisition_second_mode() {
    cr!("608.2b", "118.12");
    ruling!(
        "Rules of Acquisition",
        "If the second mode is chosen and one of the targets is an illegal target as Rules of Acquisition tries to resolve, the opponent won't gain control of the permanent."
    );
    // Both targets legal; the permanent gone; the opponent an illegal target; both.
    for (gone, hexproof) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 5);
        let ring = t.battlefield(P0, "Sol Ring");
        let spell = t.hand(P0, "Rules of Acquisition");
        t.cast(P0, spell).modes(&[1]).target(P1).target(ring).go();
        if gone {
            t.g.destroy(ring, None);
        }
        if hexproof {
            t.battlefield(P1, "Leyline of Sanctity");
        }
        t.resolve_all();
        let legal = !gone && !hexproof;
        if !gone {
            let c = t.g.obj(ring).controller;
            assert_eq!(c, if legal { P1 } else { P0 }, "{gone} {hexproof}");
        }
        assert_eq!(t.hand_size(P0), if legal { 3 } else { 0 });
        assert_eq!(t.hand_size(P1), 0);
    }
}

// --- "that card" after one of several was chosen --------------------------------------

#[test]
fn goramou_returns_only_the_exiled_card() {
    cr!("400.7", "603.7c", "608.2c");
    supported("Goramou the Coral-Taken");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Goramou the Coral-Taken");
    let forest = t.hand(P0, "Forest");
    let island = t.hand(P0, "Island");
    t.answer_yes(P0, true);
    t.g.discard_together(&[(P0, forest), (P0, island)], None);
    let forest = t.g.current(forest);
    t.answer_choose(P0, &[Entity::Object(forest)]);
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(forest)), Zone::Exile, "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Island"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let forest = t.g.current(forest);
    assert!(t.on_battlefield(forest), "{}", t.dump_log());
    assert!(t.g.obj(forest).tapped);
    assert!(
        t.in_graveyard(P0, "Island"),
        "the other card discarded stays"
    );
}

#[test]
fn goramou_returns_nothing_if_no_card_was_exiled() {
    cr!("608.2c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Goramou the Coral-Taken");
    let forest = t.hand(P0, "Forest");
    t.answer_yes(P0, false);
    t.g.discard(P0, forest, None);
    t.settle();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Forest"));
}

// --- Sentences that belong to the delayed ability before them -------------------------

/// A land enters under P0's control with Farragut there, and P0 puts Grizzly Bears onto
/// the battlefield.
fn farragut() -> (TestGame, ObjectId) {
    supported("U.S.S. Farragut, Bold Explorer");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "U.S.S. Farragut, Bold Explorer");
    let bears = t.hand(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.enter(P0, "Forest");
    t.settle();
    t.resolve_all();
    let bears = t.g.current(bears);
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    (t, bears)
}

#[test]
fn farragut_draws_when_the_creature_goes_to_the_library() {
    cr!("603.7", "603.12");
    let (mut t, bears) = farragut();
    assert_eq!(t.hand_size(P0), 0, "nothing was put into the library yet");
    let library = t.library_size(P0);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Library(P0));
    assert_eq!(t.hand_size(P0), 1, "{}", t.dump_log());
    assert_eq!(t.library_size(P0), library, "one put there, one drawn");
}

#[test]
fn farragut_doesnt_draw_for_a_creature_that_left() {
    cr!("603.7c", "603.12");
    let (mut t, bears) = farragut();
    die(&mut t, bears);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.hand_size(P0), 0, "{}", t.dump_log());
}

#[test]
fn the_wrath_of_khan_untaps_the_creature_as_it_changes_hands() {
    cr!("603.7", "603.7c", "608.2c");
    interp!("sentences-after-a-delayed-gain-of-control");
    supported("The Wrath of Khan");
    let mut t = TestGame::new(2);
    let mastodon = t.battlefield(P1, "Siege Mastodon");
    t.g.tap(mastodon);
    t.answer_targets(P0, &[Entity::Object(mastodon)]);
    let saga = t.enter(P0, "The Wrath of Khan");
    t.settle();
    t.resolve_all();
    assert_eq!(t.counters(saga, "lore"), 1);
    // Chapter I has resolved: 4 damage, and nothing else until combat.
    let haste = |t: &TestGame| {
        t.g.obj(mastodon)
            .chars
            .has_keyword(mtg_engine::keywords::KeywordKind::Haste)
    };
    assert_eq!(t.g.obj(mastodon).damage, 4);
    assert_eq!(t.g.obj(mastodon).controller, P1);
    assert!(
        t.g.obj(mastodon).tapped,
        "it's untapped with the control change"
    );
    assert!(!haste(&t));
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.g.obj(mastodon).controller, P0, "{}", t.dump_log());
    assert!(!t.g.obj(mastodon).tapped);
    assert!(haste(&t));
    t.attack(&[(mastodon, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 17);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.obj(mastodon).controller, P1);
}

// --- "that creature" and "the exiled card" --------------------------------------------

#[test]
fn massimo_gives_the_creature_that_entered_the_exiled_card() {
    cr!("608.2c", "707.12");
    supported("Massimo, the Magician");
    let mut t = TestGame::new(2);
    let shock = t.graveyard(P0, "Shock");
    let salve = t.graveyard(P0, "Healing Salve");
    t.battlefield(P0, "Massimo, the Magician");
    let mut creatures = vec![];
    for (name, exiled) in [("Grizzly Bears", shock), ("Hill Giant", salve)] {
        t.answer_targets(P0, &[Entity::Object(exiled)]);
        creatures.push(t.enter(P0, name));
        t.settle();
        t.resolve_all();
        assert_eq!(t.zone(t.g.current(exiled)), Zone::Exile);
    }
    let bears = creatures[0];
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    // The Bears copy the Shock exiled as they entered, and only that card.
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.attack(&[(bears, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20 - 2 - 2, "{}", t.dump_log());
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.zone(t.g.current(shock)), Zone::Exile);
}

#[test]
fn massimo_gives_nothing_if_no_card_was_exiled() {
    cr!("608.2c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Massimo, the Magician");
    let bears = t.enter(P0, "Grizzly Bears");
    t.settle();
    t.resolve_all();
    assert!(t.g.obj(bears).chars.abilities.is_empty());
}

// --- "[subtype] or [subtype] creature card" -------------------------------------------

#[test]
fn the_sword_of_kahless_wants_a_creature_card() {
    // Firdoch Core has every creature type and Obsidian Battle-Axe is a Warrior: neither is
    // a creature card.
    cr!("300.2b", "308.2", "702.73a");
    supported("The Sword of Kahless");
    for (name, put) in [
        ("Firdoch Core", false),
        ("Obsidian Battle-Axe", false),
        ("Mardu Hordechief", true),
        ("Battle-Scarred Survivalist", true),
        ("Grizzly Bears", false),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Hill Giant");
        let sword = t.battlefield(P0, "The Sword of Kahless");
        t.g.attach(sword, Entity::Object(bears));
        let found = t.library_top(P0, name);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(found)]);
        t.attack(&[(bears, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert_eq!(
            t.on_battlefield(t.g.current(found)),
            put,
            "{name}: {}",
            t.dump_log()
        );
    }
}

#[test]
fn kenessos_wants_a_creature_card() {
    // Firdoch Core has every creature type and isn't a creature card.
    cr!("300.2b", "308.2", "702.73a");
    ruling!(
        "Kenessos, Priest of Thassa",
        "you may choose to leave the card on top of your library"
    );
    supported("Kenessos, Priest of Thassa");
    for (name, put) in [("Firdoch Core", false), ("Kraken Hatchling", true)] {
        let mut t = TestGame::new(2);
        let kenessos = t.battlefield(P0, "Kenessos, Priest of Thassa");
        t.lands(P0, "Island", 4);
        let top = t.library_top(P0, name);
        t.advance_to(P0, Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.activate(P0, kenessos, 0, &[]).expect("activation");
        t.resolve_all();
        let now = t.g.current(top);
        assert_eq!(t.on_battlefield(now), put, "{name}: {}", t.dump_log());
        // Not put onto the battlefield: the one question was about the bottom.
        assert_eq!(asked_yes_no(&t, P0).len(), 1, "{:?}", asked_yes_no(&t, P0));
        if !put {
            assert_eq!(t.g.player(P0).library.first(), Some(&now));
        }
    }
}

// --- "If you don't draw a card this way" ----------------------------------------------

/// P0 activates B'Elanna's ability with `top` on top of the library, and reveals it or not.
fn belanna(top: &str, reveal: bool, dredge: bool) -> TestGame {
    supported("B'Elanna Torres, Scrapper");
    let mut t = TestGame::new(2);
    let b = t.battlefield(P0, "B'Elanna Torres, Scrapper");
    t.lands(P0, "Island", 2);
    if dredge {
        t.graveyard(P0, "Golgari Thug");
    }
    t.library_top(P0, top);
    t.answer_yes(P0, reveal);
    if dredge {
        t.answer_yes(P0, true);
    }
    t.activate(P0, b, 0, &[]).expect("activation");
    t.resolve_all();
    t
}

fn plus_ones(t: &TestGame, name: &str) -> u32 {
    t.counters(t.named_on_battlefield(name)[0], counters::PLUS1)
}

#[test]
fn belanna_torres_gets_counters_unless_you_drew_a_card() {
    cr!("608.2c", "614.6");
    ruling!(
        "B'Elanna Torres, Scrapper",
        "to clarify her function if you choose not to reveal the top card of your library"
    );
    const B: &str = "B'Elanna Torres, Scrapper";
    // An artifact card revealed: a card is drawn.
    let t = belanna("Sol Ring", true, false);
    assert_eq!((t.hand_size(P0), plus_ones(&t, B)), (1, 0));
    // Another card revealed, or none.
    for (top, reveal) in [("Grizzly Bears", true), ("Sol Ring", false)] {
        let t = belanna(top, reveal, false);
        assert_eq!(
            (t.hand_size(P0), plus_ones(&t, B)),
            (0, 2),
            "{top} {reveal}"
        );
    }
    // The draw is replaced (dredge 4 returns the card instead): no card was drawn.
    let t = belanna("Sol Ring", true, true);
    assert!(t.in_hand(P0, "Golgari Thug"), "{}", t.dump_log());
    assert_eq!(plus_ones(&t, B), 2, "{}", t.dump_log());
}

#[test]
fn an_artifact_put_into_the_graveyard_by_the_surveil_isnt_revealed() {
    cr!("608.2c", "701.25a");
    let mut t = TestGame::new(2);
    let b = t.battlefield(P0, "B'Elanna Torres, Scrapper");
    t.lands(P0, "Island", 2);
    t.library_top(P0, "Grizzly Bears");
    let ring = t.library_top(P0, "Sol Ring");
    t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![ring]));
    t.answer_yes(P0, false);
    t.activate(P0, b, 0, &[]).expect("activation");
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0, "{}", t.dump_log());
    assert_eq!(plus_ones(&t, "B'Elanna Torres, Scrapper"), 2);
}

#[test]
fn trade_route_envoy_gets_a_counter_unless_you_drew_a_card() {
    cr!("608.2c", "614.6");
    supported("Trade Route Envoy");
    for (counter, dredge) in [(false, false), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        if counter {
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.add_counters(Entity::Object(bears), counters::PLUS1, 1, None);
        }
        if dredge {
            t.graveyard(P0, "Golgari Thug");
            t.answer_yes(P0, true);
        }
        t.enter(P0, "Trade Route Envoy");
        t.settle();
        t.resolve_all();
        let drew = counter && !dredge;
        assert_eq!(
            plus_ones(&t, "Trade Route Envoy"),
            u32::from(!drew),
            "{counter} {dredge}: {}",
            t.dump_log()
        );
        assert_eq!(t.hand_size(P0), usize::from(counter));
    }
}

#[test]
fn mr_foxglove_didnt_draw_if_the_draw_was_replaced() {
    cr!("608.2c", "614.6", "702.52a");
    let mut t = TestGame::new(2);
    let fox = t.battlefield(P0, "Mr. Foxglove");
    t.graveyard(P0, "Golgari Thug");
    t.hand(P1, "Llanowar Elves");
    t.advance_to(P0, Step::PrecombatMain);
    t.answer_yes(P0, true).answer_yes(P0, true);
    t.attack(&[(fox, Entity::Player(P1))], &[]);
    // Golgari Thug, returned by dredge, is the one creature card in hand.
    assert_eq!(
        t.named_on_battlefield("Golgari Thug").len(),
        1,
        "{}",
        t.dump_log()
    );
}

// --- "If you do" after a permission ---------------------------------------------------

#[test]
fn a_finality_counter_only_with_the_cards_own_permission() {
    cr!("601.3", "614.1c");
    ruling!(
        "Storied Veteran",
        "with the permission from its last ability"
    );
    for (name, land) in [
        ("Storied Veteran", "Swamp"),
        ("Hundred-Battle Veteran", "Swamp"),
    ] {
        supported(name);
        for own in [true, false] {
            let mut t = TestGame::new(2);
            // "Once during each of your turns, you may cast a creature spell from your
            // graveyard."
            let karador = t.battlefield(P0, "Karador, Ghost Chieftain");
            t.lands(P0, land, 4);
            let veteran = t.graveyard(P0, name);
            let with = if own { veteran } else { karador };
            t.answer_choose(P0, &[Entity::Object(with)]);
            t.cast(P0, veteran).go();
            t.resolve_all();
            let v = t.g.current(veteran);
            assert!(t.on_battlefield(v), "{}", t.dump_log());
            assert_eq!(
                t.counters(v, "finality"),
                u32::from(own),
                "{name}, own permission {own}: {}",
                t.dump_log()
            );
        }
    }
}
