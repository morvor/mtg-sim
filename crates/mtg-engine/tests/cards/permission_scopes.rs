//! Where a permission lets cards be played from (CR 601.3, 305.1; `permission_grammar`):
//! the top of a graveyard, any graveyard, cards in exile with a counter, a face-down card
//! the player may look at.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn assert_supported(names: &[&str]) {
    for n in names {
        let u = card(n).unsupported_text().join(" | ");
        assert!(u.is_empty(), "{n} has unsupported text: {u}");
    }
}

#[test]
fn bosium_strip_casts_only_the_top_card_of_your_graveyard() {
    cr!("601.3", "614.1a");
    assert_supported(&["Bösium Strip"]);
    let mut t = TestGame::new(2);
    let strip = t.battlefield(P0, "Bösium Strip");
    t.lands(P0, "Mountain", 5);
    let shock = t.graveyard(P0, "Shock");
    let bolt = t.graveyard(P0, "Lightning Bolt");
    t.activate(P0, strip, 0, &[]).unwrap();
    t.resolve_all();
    // Shock isn't on top.
    assert!(t
        .cast(P0, shock)
        .target(Entity::Player(P1))
        .try_go()
        .is_err());
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert!(t.in_exile("Lightning Bolt"));
    // Now Shock is on top.
    t.cast(P0, shock).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    assert!(t.in_exile("Shock"));
}

/// A sorcery with `text`, compiled.
fn sorcery(name: &str, text: &str) -> mtg_engine::card::CardDef {
    let tl = mtg_engine::types::TypeLine::parse("Sorcery");
    let ctx = mtg_engine::oracle::CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = mtg_engine::oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: name.into(),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

#[test]
fn urabrask_chapter_three_casts_from_any_graveyard() {
    cr!("601.3");
    assert_supported(&["Urabrask // The Great Work"]);
    // The Great Work's chapter III permission.
    let mut t = TestGame::new(2);
    let s = t.custom(
        P0,
        sorcery(
            "Great Work III",
            "Until end of turn, you may cast instant and sorcery spells from any graveyard.",
        ),
        Zone::Hand(P0),
    );
    t.cast(P0, s).go();
    t.resolve_all();
    t.lands(P0, "Mountain", 1);
    let bolt = t.graveyard(P1, "Lightning Bolt");
    let bears = t.graveyard(P1, "Grizzly Bears");
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    t.lands(P0, "Forest", 2);
    assert!(t.cast(P0, bears).try_go().is_err());
}

#[test]
fn lara_croft_plays_a_card_with_a_discovery_counter() {
    cr!("601.3", "122.1");
    assert_supported(&["Lara Croft, Tomb Raider"]);
    let mut t = TestGame::new(2);
    let lara = t.battlefield(P0, "Lara Croft, Tomb Raider");
    let ruins = t.graveyard(P1, "Academy Ruins");
    t.answer_targets(P0, &[Entity::Object(ruins)]);
    t.attack(&[(lara, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    let ruins = t.g.current(ruins);
    assert_eq!(t.zone(ruins), Zone::Exile);
    assert_eq!(t.counters(ruins, "discovery"), 1);
    t.play_land(P0, ruins).unwrap();
    assert_eq!(t.named_on_battlefield("Academy Ruins").len(), 1);
}

#[test]
fn headliner_scarlett_looks_at_and_plays_the_exiled_card() {
    cr!("406.3", "601.3");
    assert_supported(&["Headliner Scarlett"]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Headliner Scarlett");
    t.lands(P0, "Forest", 2);
    t.library_top(P0, "Island");
    t.library_top(P0, "Grizzly Bears");
    t.advance_to(P1, Step::End);
    let bears = t.g.library_top(P0).unwrap();
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(t.zone(bears), Zone::Exile);
    assert!(mtg_engine::facedown::can_look_at(&t.g, P0, bears));
    assert!(!mtg_engine::facedown::can_look_at(&t.g, P1, bears));
    t.advance_to(P0, Step::PrecombatMain);
    t.cast(P0, bears).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

/// Headliner Scarlett exiles `top` face down during P0's upkeep; returns the exiled card.
fn scarlett_exiles(t: &mut TestGame, top: &str) -> (ObjectId, ObjectId) {
    let s = t.battlefield(P0, "Headliner Scarlett");
    t.library_top(P0, "Island");
    t.library_top(P0, top);
    t.advance_to(P1, Step::End);
    let card = t.g.library_top(P0).unwrap();
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let card = t.g.current(card);
    assert_eq!(t.zone(card), Zone::Exile);
    assert!(t.obj_now(card).face_down);
    (s, card)
}

#[test]
fn headliner_scarlett_permission_lasts_the_turn_even_if_she_leaves() {
    cr!("611.2a");
    ruling!(
        "Headliner Scarlett",
        "If Headliner Scarlett leaves the battlefield, the effect allowing you to look at and play the exiled card continues to apply for the rest of the turn."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 2);
    let (s, bears) = scarlett_exiles(&mut t, "Grizzly Bears");
    t.g.destroy(s, None);
    t.settle();
    assert!(t.in_graveyard(P0, "Headliner Scarlett"));
    t.advance_to(P0, Step::PrecombatMain);
    t.cast(P0, bears).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn headliner_scarlett_card_cant_be_played_after_that_turn() {
    // "this turn": the permission to play it ends with the turn; the card stays face down
    // in exile. (Having been allowed to look at it, the player may still look at it while
    // it stays exiled: CR 406.3. The ruling's "can't look at" and "no one can look at it"
    // are set aside by the user's decision of Nov 12; docs/RULING_DISCREPANCIES.md.)
    cr!("611.2a", "406.3");
    ruling!(
        "Headliner Scarlett",
        "or play the card exiled with Headliner Scarlett that turn. It remains face down in exile"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 2);
    let (_, bears) = scarlett_exiles(&mut t, "Grizzly Bears");
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.zone(bears), Zone::Exile);
    assert!(t.obj_now(bears).face_down);
    assert!(t.cast(P0, bears).try_go().is_err());
    assert!(mtg_engine::facedown::can_look_at(&t.g, P0, bears));
    assert!(!mtg_engine::facedown::can_look_at(&t.g, P1, bears));
}

#[test]
fn kaya_emblem_casts_a_legendary_card_headliner_scarlett_exiled_on_an_earlier_turn() {
    // P0 was allowed to look at the face-down card Headliner Scarlett exiled, so P0 may
    // still look at it after that turn (CR 406.3), and Kaya the Inexorable's emblem ("you
    // may cast a legendary spell ... from among cards you own in exile") may cast it on a
    // later upkeep (CR 406.3b). The user's decision of Nov 12 sets aside the ruling's
    // "no one can look at it" (docs/RULING_DISCREPANCIES.md).
    cr!("406.3", "406.3b");
    ruling!(
        "Kaya the Inexorable",
        "If you own a face-down card in exile, Kaya’s emblem will let you cast it only if you can look at the card"
    );
    assert_supported(&[
        "Headliner Scarlett",
        "Kaya the Inexorable",
        "Isamaru, Hound of Konda",
    ]);
    let mut t = TestGame::new(2);
    let (scarlett, isamaru) = scarlett_exiles(&mut t, "Isamaru, Hound of Konda");
    t.advance_to(P0, Step::PrecombatMain);
    let kaya = t.battlefield(P0, "Kaya the Inexorable");
    t.g.obj_mut(kaya).counters.insert("loyalty".into(), 7);
    t.activate(P0, kaya, 2, &[]).unwrap();
    t.resolve_all();
    // Scarlett leaves, so no new card is exiled on the next upkeep.
    t.g.destroy(scarlett, None);
    t.settle();
    t.advance_to(P1, Step::Upkeep);
    // The look outlasts the turn of the permission.
    assert!(t.obj_now(isamaru).face_down);
    assert!(mtg_engine::facedown::can_look_at(&t.g, P0, isamaru));
    t.answer_choose(P0, &[Entity::Object(t.g.current(isamaru))]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    let now = t.g.current(isamaru);
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Isamaru, Hound of Konda"), vec![now]);
}

#[test]
fn hildibrand_cast_from_graveyard_only_as_an_adventure() {
    cr!("716.3", "601.3");
    assert_supported(&["Hildibrand Manderville // Gentleman's Rise"]);
    let mut t = TestGame::new(2);
    let h = t.battlefield(P0, "Hildibrand Manderville // Gentleman's Rise");
    t.lands(P0, "Swamp", 3);
    t.lands(P0, "Plains", 2);
    t.g.destroy(h, None);
    t.settle();
    t.resolve_all();
    let card = t.g.current(h);
    assert!(matches!(t.zone(card), Zone::Graveyard(_)));
    // Not as the creature.
    assert!(t.cast(P0, card).try_go().is_err());
    t.cast(P0, card)
        .method(mtg_engine::object::CastMethod::Half(1))
        .go();
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Zombie Token").len() + t.named_on_battlefield("Zombie").len(),
        1
    );
    // On an adventure: it may be cast as the creature from exile.
    assert!(
        t.in_exile("Hildibrand Manderville // Gentleman's Rise")
            || t.in_exile("Hildibrand Manderville")
    );
}

#[test]
fn a_permission_to_play_something_later_is_no_choice_as_it_is_given() {
    cr!("305.2", "601.3", "608.2d");
    ruling!(
        "Explore",
        "Explore's effect allows you to play an additional land during your main phase."
    );
    // (Predatory Focus, "you may have creatures you control assign their combat damage this
    // turn as though they weren't blocked", is chosen as it resolves, by its ruling.)
    let asked = |t: &TestGame| -> usize {
        let whether = |(_, d): &&(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
        t.asked().iter().filter(whether).count()
    };
    for spell in [
        "Explore",
        "Summer Bloom",
        "Journey of Discovery",
        "Nahiri's Lithoforming",
    ] {
        assert_supported(&[spell]);
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 3);
        t.lands(P0, "Mountain", 3);
        let card = t.hand(P0, spell);
        match spell {
            "Journey of Discovery" => t.cast(P0, card).modes(&[1]).go(),
            "Nahiri's Lithoforming" => t.cast(P0, card).x(2).go(),
            _ => t.cast(P0, card).go(),
        };
        t.answer_yes(P0, false);
        t.resolve_all();
        assert_eq!(asked(&t), 0, "{spell}");
        for _ in 0..2 {
            let land = t.hand(P0, "Swamp");
            t.play_land(P0, land).unwrap();
        }
    }
    for (name, half) in [
        ("Hildibrand Manderville", "Gentleman's Rise"),
        ("Mosswood Dreadknight", "Dread Whispers"),
    ] {
        let mut t = TestGame::new(2);
        let creature = t.battlefield(P0, name);
        t.lands(P0, "Swamp", 5);
        t.lands(P0, "Plains", 2);
        t.answer_yes(P0, false);
        t.g.destroy(creature, None);
        t.settle();
        t.resolve_all();
        assert_eq!(asked(&t), 0, "{name}");
        t.set_step(P0, Step::PrecombatMain);
        let card = t.g.current(creature);
        t.cast(P0, card)
            .method(mtg_engine::object::CastMethod::Half(1))
            .go();
        t.resolve_all();
        assert_eq!(t.zone(card), Zone::Exile, "{half}");
    }
}

#[test]
fn risen_executioner_costs_more_for_each_other_creature_card() {
    cr!("601.2f", "601.3");
    assert_supported(&["Risen Executioner"]);
    let mut t = TestGame::new(2);
    let re = t.graveyard(P0, "Risen Executioner");
    t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Hill Giant");
    t.graveyard(P0, "Lightning Bolt");
    t.lands(P0, "Swamp", 5);
    // {2}{B}{B} + {2}: six mana.
    assert!(t.cast(P0, re).try_go().is_err());
    t.lands(P0, "Swamp", 1);
    t.cast(P0, re).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Risen Executioner").len(), 1);
}

#[test]
fn ashiok_casts_face_up_cards_opponents_own_in_exile() {
    cr!("608.2g", "118.9");
    assert_supported(&["Ashiok, Nightmare Muse"]);
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Ashiok, Nightmare Muse");
    t.g.objects[a.0 as usize]
        .counters
        .insert("loyalty".into(), 7);
    let wurm = t.exile(P1, "Craw Wurm");
    let mine = t.exile(P0, "Hill Giant");
    t.answer_choose(P0, &[Entity::Object(wurm)]);
    t.activate(P0, a, 2, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    assert_eq!(t.zone(mine), Zone::Exile);
}

#[test]
fn kaya_emblem_casts_a_legendary_spell_from_hand_graveyard_or_exile() {
    cr!("608.2g", "114.1");
    assert_supported(&["Kaya the Inexorable"]);
    let mut t = TestGame::new(2);
    let k = t.battlefield(P0, "Kaya the Inexorable");
    t.g.objects[k.0 as usize]
        .counters
        .insert("loyalty".into(), 7);
    t.activate(P0, k, 2, &[]).unwrap();
    t.resolve_all();
    // A legendary creature card P0 owns in exile; another in an opponent's graveyard.
    let mine = t.exile(P0, "Isamaru, Hound of Konda");
    let theirs = t.graveyard(P1, "Isamaru, Hound of Konda");
    t.advance_to(P1, Step::End);
    t.answer_choose(P0, &[Entity::Object(mine)]);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Isamaru, Hound of Konda").len(), 1);
    assert!(matches!(t.zone(theirs), Zone::Graveyard(_)));
}

#[test]
fn whispersteel_dagger_casts_a_creature_from_the_damaged_players_graveyard() {
    cr!("601.3", "609.4b", "608.2h");
    assert_supported(&["Whispersteel Dagger"]);
    let mut t = TestGame::new(3);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let dagger = t.battlefield(P0, "Whispersteel Dagger");
    t.g.attach(dagger, Entity::Object(bear));
    let giant = t.graveyard(P1, "Hill Giant");
    let other = t.graveyard(P2, "Hill Giant");
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    // Paid with black mana as though it were red.
    t.lands(P0, "Swamp", 4);
    assert!(t.cast(P0, other).try_go().is_err());
    t.cast(P0, giant).go();
    t.resolve_all();
    let g = t.named_on_battlefield("Hill Giant");
    assert_eq!(g.len(), 1);
    assert_eq!(t.obj_now(g[0]).controller, P0);
}

#[test]
fn tinybones_the_pickpocket_casts_target_card_from_that_players_graveyard() {
    cr!("608.2g", "118.14");
    assert_supported(&["Tinybones, the Pickpocket"]);
    let mut t = TestGame::new(2);
    let tb = t.battlefield(P0, "Tinybones, the Pickpocket");
    let giant = t.graveyard(P1, "Hill Giant");
    t.lands(P0, "Swamp", 4);
    t.answer_targets(P0, &[Entity::Object(giant)]);
    t.answer_yes(P0, true);
    t.attack(&[(tb, Entity::Player(P1))], &[]);
    t.resolve_all();
    let g = t.named_on_battlefield("Hill Giant");
    assert_eq!(g.len(), 1);
    assert_eq!(t.obj_now(g[0]).controller, P0);
}

#[test]
fn curse_of_hospitality_the_creatures_controller_may_play_the_card() {
    cr!("601.3", "609.4b");
    assert_supported(&["Curse of Hospitality"]);
    let mut t = TestGame::new(2);
    let curse = t.battlefield(P0, "Curse of Hospitality");
    t.g.attach(curse, Entity::Player(P1));
    let bear = t.battlefield(P0, "Grizzly Bears");
    let wurm = t.library_top(P1, "Craw Wurm");
    t.attack(&[(bear, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    let wurm = t.g.current(wurm);
    assert_eq!(t.zone(wurm), Zone::Exile);
    // {4}{G}{G} paid with red mana as though it were green.
    t.lands(P0, "Mountain", 6);
    t.cast(P0, wurm).go();
    t.resolve_all();
    let w = t.named_on_battlefield("Craw Wurm");
    assert_eq!(w.len(), 1);
    assert_eq!(t.obj_now(w[0]).controller, P0);
}
