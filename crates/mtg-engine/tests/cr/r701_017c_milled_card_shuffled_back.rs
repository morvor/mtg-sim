//! CR 701.17c: an effect can find a milled card only in a public zone it moved to. A card
//! whose replacement effect reveals it and puts it back into its owner's library (Darksteel
//! Colossus, Progenitus, Wheel of Sun and Moon) can't be found there to do anything with it,
//! but every player saw it: "if two cards that share a color were milled this way" asks
//! about it too. "The milled card's mana value" doesn't: that is asked of the card, which can't
//! be found (register `milled-card-revealed-into-a-hidden-zone-still-counts`; Matt Tabak of
//! Wizards, once the rules manager, on Palantír of Orthanc, July 25, 2025,
//! <https://bsky.app/profile/wotcmatt.bsky.social/post/3lusgutrsik2h>).

use mtg_engine::ability::{AbilityKind, ReplacementAction, StaticEffect};
use mtg_engine::card::CardDef;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

/// A game in P0's main phase with P1's library the named cards from the top.
fn game(library: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    set_library(&mut t, P1, library);
    t
}

fn set_library(t: &mut TestGame, p: PlayerId, library: &[&str]) {
    t.g.player_mut(p).library.clear();
    for c in library.iter().rev() {
        t.library_top(p, c);
    }
}

fn library_names(t: &TestGame, p: PlayerId) -> Vec<String> {
    let lib = &t.g.player(p).library;
    lib.iter()
        .map(|c| t.obj(*c).chars.name.to_string())
        .collect()
}

/// P0 has Grindstone and Painter's Servant naming blue, and activates Grindstone.
fn painted_grindstone(library: &[&str], wheel: bool) -> TestGame {
    let mut t = game(library);
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(blue));
    t.enter(P0, "Painter's Servant");
    if wheel {
        let w = t.battlefield(P0, "Wheel of Sun and Moon");
        t.g.obj_mut(w).attached_to = Some(Entity::Player(P1));
    }
    let g = t.battlefield(P0, "Grindstone");
    t.lands(P0, "Wastes", 3);
    t.activate(P0, g, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    t
}

#[test]
fn grindstone_goes_on_past_a_card_shuffled_back() {
    cr!("701.17c", "608.2c", "614.1a");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Painter's Servant makes every card blue. Whatever Darksteel Colossus is milled with
    // shares a color with it, so the process goes on until the Colossus is the only card
    // left, and one card alone doesn't share a color with another.
    for back in ["Darksteel Colossus", "Progenitus", "Nexus of Fate"] {
        for at in 0..5 {
            let mut library = vec!["Island", "Forest", "Memnite", "Mountain"];
            library.insert(at, back);
            let t = painted_grindstone(&library, false);
            assert_eq!(library_names(&t, P1), [back], "{back} at {at}");
            assert_eq!(t.graveyard_size(P1), 4);
        }
    }
}

#[test]
fn a_card_put_back_by_an_effect_that_doesnt_reveal_it_isnt_counted() {
    cr!("701.17c", "614.1a");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Wheel of Sun and Moon's effect without its "that card is revealed", as Yawgmoth's
    // Testament has it ("put it on the bottom of your library instead"), from an
    // enchantment P0 controls: two Shocks go to the bottom, and nothing more is milled.
    let mut t = game(&["Shock", "Shock", "Island", "Island", "Island"]);
    let wheel = mtg_engine::card::card("Wheel of Sun and Moon");
    let mut chars = wheel.faces[0].chars.clone();
    chars.name = "Silent Wheel".into();
    let mut silenced = 0;
    for a in &mut chars.abilities {
        let mut def = (**a).clone();
        if let AbilityKind::Static(s) = &mut def.kind {
            if let StaticEffect::Replacement(d) = &mut s.effect {
                if let ReplacementAction::RevealAndMoveInstead(to) = d.action.clone() {
                    d.action = ReplacementAction::MoveInstead(to);
                    silenced += 1;
                    *a = def.into();
                }
            }
        }
    }
    assert_eq!(silenced, 1);
    let w = t.custom(P0, CardDef::custom(chars), Zone::Battlefield);
    t.g.obj_mut(w).attached_to = Some(Entity::Player(P1));
    let g = t.battlefield(P0, "Grindstone");
    t.lands(P0, "Wastes", 3);
    t.activate(P0, g, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    // From the bottom up.
    assert_eq!(
        library_names(&t, P1),
        ["Shock", "Shock", "Island", "Island", "Island"]
    );
    assert_eq!(t.graveyard_size(P1), 0);
}

#[test]
fn grindstone_against_the_wheel_repeats_for_the_cards_everyone_saw() {
    cr!("701.17c", "614.1a");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Two red cards revealed and put on the bottom share a color: two more are milled, an
    // Island and a Forest, which don't.
    let mut t = game(&["Shock", "Shock", "Island", "Forest", "Plains"]);
    let w = t.battlefield(P0, "Wheel of Sun and Moon");
    t.g.obj_mut(w).attached_to = Some(Entity::Player(P1));
    let g = t.battlefield(P0, "Grindstone");
    t.lands(P0, "Wastes", 3);
    t.activate(P0, g, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.g.player(P1).library.len(), 5);
    assert_eq!(library_names(&t, P1).last().unwrap(), "Plains");
}

#[test]
fn painted_cards_that_always_come_back_end_the_process_a_known_deviation() {
    // Two such cards, or the Wheel, would repeat the process forever: CR 733.4 makes that a
    // draw. The engine stops after `repeat_process::MAX_PASSES` and the game goes on.
    cr!("701.17c", "608.2c");
    interp!("endless-process-stops-at-a-limit");
    let two = ["Darksteel Colossus", "Island", "Forest", "Progenitus"];
    let t = painted_grindstone(&two, false);
    let mut left = library_names(&t, P1);
    left.sort();
    assert_eq!(left, ["Darksteel Colossus", "Progenitus"]);
    assert!(t.g.result.is_none(), "not a draw (the deviation)");
    let t = painted_grindstone(&["Island", "Forest", "Plains"], true);
    assert_eq!(t.library_size(P1), 3);
    assert!(t.g.result.is_none(), "not a draw (the deviation)");
}

#[test]
fn the_name_of_a_card_shuffled_back_counts_but_it_has_no_mana_value_to_find() {
    cr!("701.17c", "608.2i");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Predict: "Choose a card name, then target player mills a card. If a card with the
    // chosen name was milled this way, you draw two cards. Otherwise, you draw a card."
    // Lammastide Weave: "... If a card with the chosen name was milled this way, you gain life
    // equal to its mana value. Draw a card." The card isn't found in the library, so no life.
    for (spell, draws, life) in [("Predict", 2, 20), ("Lammastide Weave", 1, 20)] {
        let mut t = game(&["Darksteel Colossus", "Island"]);
        let s = t.hand(P0, spell);
        t.lands(P0, "Island", 2);
        t.lands(P0, "Forest", 2);
        t.answer(
            P0,
            DecisionKind::Name,
            Answer::Text("Darksteel Colossus".into()),
        );
        t.cast(P0, s).target(Entity::Player(P1)).go();
        let hand = t.hand_size(P0);
        t.resolve();
        assert_eq!(t.hand_size(P0) - hand, draws, "{spell}");
        assert_eq!(t.life(P0), life, "{spell}");
        assert_eq!(t.library_size(P1), 2);
        assert_eq!(t.graveyard_size(P1), 0);
    }
}

#[test]
fn milled_cards_of_a_type_are_counted_even_if_shuffled_back() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Gorging Vulture: "When this creature enters, mill four cards. You gain 1 life for each
    // creature card milled this way."
    let mut t = game(&[]);
    set_library(
        &mut t,
        P0,
        &["Darksteel Colossus", "Island", "Grizzly Bears", "Shock"],
    );
    t.enter(P0, "Gorging Vulture");
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.graveyard_size(P0), 3);
    assert_eq!(library_names(&t, P0), ["Darksteel Colossus"]);
}

#[test]
fn values_of_the_milled_card_arent_found_on_one_shuffled_back() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Heretic's Punishment: "Choose any target, then mill three cards. This enchantment
    // deals damage to that permanent or player equal to the greatest mana value among the
    // milled cards." Shock has 1; Darksteel Colossus, with 11, isn't found.
    let mut t = game(&["Plains"]);
    set_library(&mut t, P0, &["Darksteel Colossus", "Shock", "Island"]);
    let h = t.battlefield(P0, "Heretic's Punishment");
    t.lands(P0, "Mountain", 4);
    t.activate(P0, h, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    // Heed the Mists: "Mill a card, then draw cards equal to the milled card's mana value."
    let mut t = game(&["Plains"]);
    let mut lib = vec!["Progenitus"];
    lib.extend(["Island"; 14]);
    set_library(&mut t, P0, &lib);
    let s = t.hand(P0, "Heed the Mists");
    t.lands(P0, "Island", 5);
    t.cast(P0, s).go();
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
}

#[test]
fn a_card_milled_as_a_cost_and_shuffled_back_gives_no_mana() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Charmed Pendant: "{T}, Mill a card: For each colored mana symbol in the milled card's
    // mana cost, add one mana of that color." Progenitus costs {W}{W}{U}{U}{B}{B}{R}{R}{G}{G},
    // but it isn't found in the library. (Boros Charm, {R}{W}, is, in the graveyard.)
    for (top, mana, left) in [("Progenitus", 0, 2), ("Boros Charm", 2, 1)] {
        let mut t = game(&["Plains"]);
        set_library(&mut t, P0, &[top, "Island"]);
        let p = t.battlefield(P0, "Charmed Pendant");
        t.activate(P0, p, 0, &[]).unwrap();
        t.resolve();
        assert_eq!(t.g.player(P0).mana_pool.total(), mana, "{top}");
        assert_eq!(t.library_size(P0), left, "{top}");
    }
}

#[test]
fn grists_token_gets_its_counter_for_a_black_card_shuffled_back() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Grist, the Plague Swarm: "+1: Create a 1/1 black and green Insect creature token, then
    // mill two cards. Put a deathtouch counter on the token if a black card was milled this
    // way." Progenitus is all colors.
    for (top, counters) in [("Progenitus", 1), ("Darksteel Colossus", 0)] {
        let mut t = game(&["Plains"]);
        set_library(&mut t, P0, &[top, "Island", "Island"]);
        let g = t.battlefield(P0, "Grist, Voracious Larva // Grist, the Plague Swarm");
        mtg_engine::dfc::transform(&mut t.g, g);
        t.g.add_counters(Entity::Object(g), "loyalty", 3, None);
        t.g.recompute();
        t.activate(P0, g, 0, &[]).unwrap();
        t.resolve_all();
        let token = t.named_on_battlefield("Insect Token")[0];
        assert_eq!(t.counters(token, "deathtouch"), counters, "{top}");
    }
}

/// The cards that do something with the cards they mill can't do it to one shuffled back.
#[test]
fn a_card_shuffled_back_cant_be_moved_or_cast() {
    cr!("701.17c", "400.7j");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    for card in [
        "Vivien on the Hunt",
        "Grub's Command",
        "Random Encounter",
        "Seed of Hope",
        "Szarekh, the Silent King",
        "Patient Naturalist",
        "Airlift Chaplain",
        "Gyruda, Doom of Depths",
        "The Cyber-Controller",
        "Shadow Kin",
        "Wasteful Harvest",
        "Monster Manual // Zoological Study",
        "Fateful Tempest",
        "Terra, Magical Adept // Esper Terra",
        "Garruk's Lost Wolf // Hey, Has Anyone Seen Garruk?",
        "Avatar Destiny",
        "The Ur-Sphinx",
    ] {
        // Every ability of the card is resolved against libraries of only Blightsteel
        // Colossus, each player taking any offer: the cards stay in the libraries.
        let mut t = game(&["Blightsteel Colossus"; 12]);
        set_library(&mut t, P0, &["Blightsteel Colossus"; 12]);
        let src = t.battlefield(P0, card);
        for a in t.obj_now(src).chars.abilities.clone() {
            let body = match &a.kind {
                AbilityKind::Triggered(x) => &x.body,
                AbilityKind::Activated(x) => &x.body,
                AbilityKind::Spell(x) => &x.body,
                _ => continue,
            };
            let mut ctx = mtg_engine::eval::Ctx::new(Some(src), P0);
            ctx.x = 3;
            ctx.targets = vec![vec![Entity::Player(P1)]; body.targets.len()];
            t.g.exec(&body.effect, &mut ctx);
        }
        let zones = |z: Zone| {
            t.g.objects
                .iter()
                .filter(|o| t.g.is_in_zone(o.id, z) && o.chars.name == "Blightsteel Colossus")
                .count()
        };
        assert_eq!(zones(Zone::Library(P0)), 12, "{card}");
        assert_eq!(zones(Zone::Library(P1)), 12, "{card}");
        let offered = t.asked().iter().any(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => candidates
                .iter()
                .filter_map(|e| e.object())
                .any(|o| t.g.obj(o).chars.name == "Blightsteel Colossus"),
            _ => false,
        });
        assert!(!offered, "{card} offers a card it can't find");
    }
}

/// "If the player doesn't, you mill three cards, then this creature deals damage to that
/// player equal to the total mana value of those cards."
#[test]
fn combustible_gearhulk_finds_no_mana_value_on_a_card_shuffled_back() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    set_library(
        &mut t,
        P0,
        &["Darksteel Colossus", "Hill Giant", "Craw Wurm"],
    );
    t.answer_yes(P1, false);
    t.enter(P0, "Combustible Gearhulk");
    t.resolve_all();
    assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (2, 1));
    // 4 + 6; Darksteel Colossus's 11 isn't found.
    assert_eq!(t.life(P1), 20 - 10);
}

/// "If that player doesn't, you mill X cards, where X is the number of influence counters on
/// Palantír of Orthanc, and that player loses life equal to the total mana value of those
/// cards."
#[test]
fn palantir_of_orthanc_finds_a_milled_cards_mana_value_only_in_a_public_zone() {
    cr!("701.17c", "616.1");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Hill Giant and Craw Wurm: 4 + 6. Darksteel Colossus: 11, if it's exiled by Rest in Peace's
    // effect, which its owner applies instead of its own; in the library it isn't found. Wheel of
    // Sun and Moon reveals all three and puts them on the bottom of the library.
    for (other, graveyard, exiled, lost) in [
        ("", 2, 0, 10),
        ("Rest in Peace", 0, 3, 21),
        ("Wheel of Sun and Moon", 0, 0, 0),
    ] {
        let mut t = TestGame::new(2);
        set_library(
            &mut t,
            P0,
            &["Darksteel Colossus", "Hill Giant", "Craw Wurm"],
        );
        let stone = t.battlefield(P0, "Palantír of Orthanc");
        t.g.add_counters(Entity::Object(stone), "influence", 2, None);
        match other {
            "" => {}
            "Rest in Peace" => {
                t.battlefield(P0, other);
                t.g.agents.0.lock().unwrap()[P0.idx()] =
                    Box::new(Prefers(|o| o.contains("Rest in Peace")));
            }
            _ => {
                let w = t.battlefield(P0, other);
                t.g.obj_mut(w).attached_to = Some(Entity::Player(P0));
                t.g.agents.0.lock().unwrap()[P0.idx()] =
                    Box::new(Prefers(|o| o.contains("bottom")));
            }
        }
        t.g.recompute();
        t.answer_yes(P1, false);
        t.set_step(P0, Step::PostcombatMain);
        crate::r506_common::go_to(&mut t, Step::End);
        t.resolve_all();
        assert_eq!(t.graveyard_size(P0), graveyard, "{other}");
        assert_eq!(t.g.exile.len(), exiled, "{other}");
        assert_eq!(t.library_size(P0), 3 - graveyard - exiled, "{other}");
        assert_eq!(t.life(P1), 20 - lost, "{other}");
    }
}

/// The other cards that ask a milled card for its mana value.
#[test]
fn the_mana_value_of_a_card_shuffled_back_is_nothing_for_every_card_that_asks() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    for (top, mana_value) in [("Darksteel Colossus", 0), ("Hill Giant", 4)] {
        // Mindshrieker: "{2}: Target player mills a card. This creature gets +X/+X until end of
        // turn, where X is the milled card's mana value."
        let mut t = game(&[top]);
        let bird = t.battlefield(P0, "Mindshrieker");
        t.lands(P0, "Wastes", 2);
        t.activate(P0, bird, 0, &[Entity::Player(P1)]).unwrap();
        t.resolve();
        assert_eq!(t.pt(bird), (1 + mana_value, 1 + mana_value), "{top}");
        // Infernal Genesis: "At the beginning of each player's upkeep, that player mills a card.
        // Then they create X 1/1 black Minion creature tokens, where X is the milled card's mana
        // value."
        let mut t = game(&[top, "Island"]);
        t.battlefield(P0, "Infernal Genesis");
        t.set_step(P0, Step::End);
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        let minions = t.named_on_battlefield("Minion Token").len();
        assert_eq!(minions as i32, mana_value, "{top}");
        // Fateful Tempest: "... each player votes for past or present. You mill a card for each
        // past vote, then Fateful Tempest deals damage to each opponent equal to the total mana
        // value of cards milled this way. ..." Both vote for past.
        let mut t = game(&[]);
        set_library(&mut t, P0, &[top, "Shock", "Island"]);
        let s = t.hand(P0, "Fateful Tempest");
        t.lands(P0, "Mountain", 3);
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.answer(P1, DecisionKind::Option, Answer::Index(0));
        t.cast(P0, s).go();
        t.resolve();
        // (The Colossus was shuffled in, so only the Shock and the Tempest are there.)
        let there = if mana_value == 0 { 2 } else { 3 };
        assert_eq!(t.graveyard_size(P0), there, "{top}");
        assert_eq!(t.life(P1), 20 - 1 - mana_value, "{top}");
    }
}

/// Rad counters: "mills that many cards. For each nonland card milled this way, that player
/// loses 1 life and removes one rad counter from themselves."
#[test]
fn rad_counters_count_a_nonland_card_shuffled_back() {
    cr!("729.1", "608.2i");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    let mut t = TestGame::new(2);
    set_library(&mut t, P0, &["Darksteel Colossus", "Island", "Shock"]);
    t.g.add_counters(Entity::Player(P0), "rad", 3, None);
    t.set_step(P0, Step::Draw);
    let ok =
        t.g.run_until(10_000, |g| g.turn.step == Step::BeginningOfCombat);
    assert!(ok);
    assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (2, 1));
    assert_eq!(t.life(P0), 18);
    assert_eq!(t.g.player(P0).counters.get("rad").copied().unwrap_or(0), 1);
}

/// "Whenever [cards] are milled" and "whenever a player mills [cards]" ask what was milled,
/// not where it ended up: exiled instead, or revealed and shuffled into the library.
#[test]
fn abilities_that_trigger_on_milling_count_a_card_shuffled_back() {
    cr!("701.17a", "701.17c", "608.2i");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    for (card, creature) in [("Darksteel Colossus", true), ("Nexus of Fate", false)] {
        // "Whenever one or more nonland cards are milled, draw a card, then put a +1/+1
        // counter on this creature."
        let mut t = game(&[card, "Island", "Island"]);
        let queen = t.battlefield(P0, "Mirelurk Queen");
        // "Whenever a player mills one or more creature cards, you create a 1/1 black Horror
        // creature token."
        t.battlefield(P0, "Zellix, Sanity Flayer");
        // "Whenever an opponent ... mills one or more cards, put a +1/+1 counter on each
        // Advisor you control."
        let advisors = t.battlefield(P0, "Lo and Li, Royal Advisors");
        t.library_top(P0, "Island");
        t.g.mill(P1, 1);
        t.resolve_all();
        assert_eq!((t.graveyard_size(P1), t.library_size(P1)), (0, 3));
        assert_eq!(t.counters(queen, "+1/+1"), 1, "{card}");
        assert_eq!(t.counters(advisors, "+1/+1"), 1, "{card}");
        let horrors = t.g.permanents().filter(|o| o.is_token()).count();
        assert_eq!(horrors, usize::from(creature), "{card}");
    }
}

/// The Wise Mothman: "... where X is the number of nonland cards milled this way."
#[test]
fn the_wise_mothman_counts_the_cards_shuffled_back_and_exiled() {
    cr!("701.17a", "608.2i");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    for exile in [false, true] {
        let mut t = game(&["Darksteel Colossus", "Shock", "Island", "Forest"]);
        let bears = [
            t.battlefield(P0, "Grizzly Bears"),
            t.battlefield(P0, "Grizzly Bears"),
            t.battlefield(P0, "Grizzly Bears"),
        ];
        t.battlefield(P0, "The Wise Mothman");
        if exile {
            t.battlefield(P0, "Rest in Peace");
        }
        t.answer_targets(P0, &bears.map(Entity::Object)[..2]);
        t.g.mill(P1, 3);
        t.resolve_all();
        let n: u32 = bears.iter().map(|b| t.counters(*b, "+1/+1")).sum();
        assert_eq!(n, 2, "exiled: {exile}");
    }
}

/// Grindstone (every two cards share a color with Painter's Servant) against a library with
/// two cards that shuffle themselves back, and an effect that would exile what is milled.
/// Their owner chooses the shuffle each time it's asked; also how often it was.
fn grindstone_against(exiler: &str) -> (TestGame, usize) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    set_library(
        &mut t,
        P1,
        &["Darksteel Colossus", "Island", "Progenitus", "Forest"],
    );
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(blue));
    t.enter(P0, "Painter's Servant");
    t.battlefield(P0, exiler);
    let stone = t.battlefield(P0, "Grindstone");
    t.lands(P0, "Wastes", 3);
    for _ in 0..5000 {
        t.answer(P1, DecisionKind::Replacement, Answer::Index(1));
    }
    t.activate(P0, stone, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    let asked: Vec<String> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseReplacement { options } => options.get(1).cloned(),
            _ => None,
        })
        .collect();
    let shuffles = asked.iter().filter(|o| o.contains("shuffle")).count();
    assert_eq!(
        shuffles,
        asked.len(),
        "option 1 is the shuffle: {:?}",
        asked.first()
    );
    (t, asked.len())
}

/// The loop goes on only by its owner's choices, so they must make another one in the end
/// (733.3), as for Helm of Obedience: at least one of the two cards is exiled. (Then they may
/// keep the other: one card alone doesn't share a color with another, and the process ends.)
#[test]
fn grindstone_exiles_one_of_two_cards_their_owner_keeps_shuffling_back() {
    cr!("733.3", "616.1");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    interp!("repeated-process-exiles-what-could-return-forever");
    for exiler in ["Leyline of the Void", "Rest in Peace"] {
        let (t, asked) = grindstone_against(exiler);
        let left = t.library_size(P1);
        assert!(
            left <= 1,
            "{exiler}: {left} cards left, asked {asked} times"
        );
    }
}

/// How many times a player was asked to choose between replacement effects.
fn replacement_questions(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseReplacement { .. }))
        .count()
}

/// P1 always chooses the option for which `f` is true, of the two effects that apply to a
/// milled card.
struct Prefers(fn(&str) -> bool);

impl mtg_engine::decision::Agent for Prefers {
    fn decide(&mut self, _: &mtg_engine::game::Game, _: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::ChooseReplacement { options } => {
                Answer::Index(options.iter().position(|o| (self.0)(o)).unwrap_or(0))
            }
            _ => Answer::Default,
        }
    }
}

/// P1 shuffles both cards back in the first pass, then only the card named, and counts the
/// questions.
struct Keeps(
    Option<&'static str>,
    std::sync::Arc<std::sync::Mutex<usize>>,
);

impl mtg_engine::decision::Agent for Keeps {
    fn decide(&mut self, _: &mtg_engine::game::Game, _: PlayerId, d: &Decision) -> Answer {
        let Decision::ChooseReplacement { options } = d else {
            return Answer::Default;
        };
        let mut asked = self.1.lock().unwrap();
        *asked += 1;
        let back = *asked <= 2 || self.0.is_none_or(|k| options.iter().any(|o| o.contains(k)));
        let shuffles = options.iter().position(|o| o.contains("shuffle"));
        let away = options.iter().position(|o| o.contains("Rest in Peace"));
        Answer::Index(if back { shuffles } else { away }.unwrap())
    }
}

/// The owner isn't asked over and over: the first pass brings the library back to what it
/// was, so in the second one card goes. Which one is the owner's choice, whichever order the
/// cards are asked about in.
#[test]
fn the_owner_chooses_which_card_grindstone_exiles() {
    cr!("733.3", "616.1");
    interp!("repeated-process-exiles-what-could-return-forever");
    for keep in [Some("Progenitus"), Some("Darksteel Colossus"), None] {
        let mut t = game(&["Darksteel Colossus", "Progenitus"]);
        let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
        t.answer(P0, DecisionKind::Option, Answer::Index(blue));
        t.enter(P0, "Painter's Servant");
        t.battlefield(P0, "Rest in Peace");
        let stone = t.battlefield(P0, "Grindstone");
        t.lands(P0, "Wastes", 3);
        let asked: std::sync::Arc<std::sync::Mutex<usize>> = Default::default();
        t.g.agents.0.lock().unwrap()[P1.idx()] = Box::new(Keeps(keep, asked.clone()));
        t.activate(P0, stone, 0, &[Entity::Player(P1)]).unwrap();
        t.resolve_all();
        let left = library_names(&t, P1);
        assert_eq!(left.len(), 1, "{keep:?}");
        match keep {
            Some(k) => assert_eq!(left, [k]),
            // Both in the first pass, the first in the second (the other has no choice left),
            // and the one kept once more when it's milled alone.
            None => assert_eq!(*asked.lock().unwrap(), 4),
        }
    }
}

/// Two blue cards without Painter's Servant: "If Nexus of Fate would be put into a graveyard
/// from anywhere, reveal Nexus of Fate and shuffle it into its owner's library instead."
#[test]
fn progenitus_and_nexus_of_fate_dont_need_painters_servant() {
    cr!("733.3");
    interp!("repeated-process-exiles-what-could-return-forever");
    for card in ["Grindstone", "Sphinx's Tutelage"] {
        let mut t = game(&["Progenitus", "Nexus of Fate"]);
        t.battlefield(P0, "Leyline of the Void");
        let src = t.battlefield(P0, card);
        t.lands(P0, "Wastes", 3);
        t.g.agents.0.lock().unwrap()[P1.idx()] = Box::new(Prefers(|o| o.contains("shuffle")));
        if card == "Grindstone" {
            t.activate(P0, src, 0, &[Entity::Player(P1)]).unwrap();
        } else {
            // "Whenever you draw a card, target opponent mills two cards."
            t.library_top(P0, "Island");
            t.answer_targets(P0, &[Entity::Player(P1)]);
            t.g.draw_cards(P0, 1);
            t.g.flush_events();
        }
        t.resolve_all();
        assert_eq!(t.library_size(P1), 1, "{card}");
        assert_eq!(t.g.exile.len(), 1, "{card}");
        assert!(t.g.result.is_none());
    }
}

/// Wheel of Sun and Moon puts the cards on the bottom without a shuffle: the library comes
/// back to the same order, its owner choosing that each time over Rest in Peace's exile.
#[test]
fn a_library_its_owner_keeps_putting_on_the_bottom_is_exiled_in_the_end() {
    cr!("733.3");
    interp!("repeated-process-exiles-what-could-return-forever");
    for n in [2, 5, 60] {
        let mut t = game(&vec!["Shock"; n]);
        let w = t.battlefield(P0, "Wheel of Sun and Moon");
        t.g.obj_mut(w).attached_to = Some(Entity::Player(P1));
        t.battlefield(P0, "Rest in Peace");
        let stone = t.battlefield(P0, "Grindstone");
        t.lands(P0, "Wastes", 3);
        // (The first option, and the default answer, is the Wheel's.)
        t.activate(P0, stone, 0, &[Entity::Player(P1)]).unwrap();
        t.resolve_all();
        // The last Shock is milled alone.
        assert_eq!(t.library_size(P1), 1, "of {n}");
        assert_eq!(t.g.exile.len(), n - 1);
        // For each card exiled the library goes around a few times at most.
        let asked = replacement_questions(&t);
        assert!((n..=4 * n * n).contains(&asked), "of {n}: {asked}");
    }
}

/// The order matters without a shuffle: every card has come back once, but the process
/// hasn't been in the same state, and it ends by itself.
#[test]
fn the_owner_may_put_cards_on_the_bottom_until_the_order_repeats() {
    cr!("733.3");
    interp!("repeated-process-exiles-what-could-return-forever");
    // Red-red, green-green, red-red, and then the last red with a green.
    let mut t = game(&["Shock", "Shock", "Giant Growth", "Giant Growth", "Shock"]);
    let w = t.battlefield(P0, "Wheel of Sun and Moon");
    t.g.obj_mut(w).attached_to = Some(Entity::Player(P1));
    t.battlefield(P0, "Rest in Peace");
    let stone = t.battlefield(P0, "Grindstone");
    t.lands(P0, "Wastes", 3);
    t.g.agents.0.lock().unwrap()[P1.idx()] = Box::new(Prefers(|o| o.contains("bottom")));
    t.activate(P0, stone, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.library_size(P1), 5);
    assert_eq!(t.g.exile.len(), 0);
}

/// "Mill two cards. If two cards that share a card type were milled this way, draw a card and
/// repeat this process.": each pass draws a card, so nothing repeats and no one is made to
/// choose anything.
#[test]
fn the_tale_of_tamiyo_never_comes_back_to_the_same_state() {
    cr!("733.3");
    interp!("repeated-process-exiles-what-could-return-forever");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let three = ["Darksteel Colossus", "Progenitus", "Blightsteel Colossus"];
    set_library(&mut t, P0, &three);
    t.battlefield(P1, "Leyline of the Void");
    t.g.agents.0.lock().unwrap()[P0.idx()] = Box::new(Prefers(|o| o.contains("shuffle")));
    let hand = t.hand_size(P0);
    t.enter(P0, "The Tale of Tamiyo");
    t.resolve_all();
    // Two passes with two cards to mill, then one card that shares a type with nothing.
    assert_eq!(t.hand_size(P0) - hand, 2);
    assert_eq!(t.library_size(P0), 1);
    assert_eq!(t.g.exile.len(), 0);
}

/// Grist, the Hunger Tide: "Create a 1/1 black and green Insect creature token, then mill a
/// card. If an Insect card was milled this way, put a loyalty counter on Grist and repeat
/// this process." Each pass does more than bring the card back, so its owner may go on many
/// times, but not forever.
#[test]
fn a_process_that_gets_something_done_each_time_goes_on_longer() {
    cr!("733.3");
    interp!("repeated-process-exiles-what-could-return-forever");
    let mut t = game(&["Plains"]);
    set_library(&mut t, P0, &["Darksteel Colossus"]);
    // "The same is true for ... creature cards you own that aren't on the battlefield."
    t.battlefield(P0, "Maskwood Nexus");
    t.battlefield(P0, "Rest in Peace");
    t.g.agents.0.lock().unwrap()[P0.idx()] = Box::new(Prefers(|o| o.contains("shuffle")));
    let grist = t.battlefield(P0, "Grist, the Hunger Tide");
    t.g.add_counters(Entity::Object(grist), "loyalty", 3, None);
    t.g.recompute();
    t.activate(P0, grist, 0, &[]).unwrap();
    t.resolve_all();
    let tokens = t.named_on_battlefield("Insect Token").len();
    assert!((100..=600).contains(&tokens), "{tokens}");
    assert_eq!((t.library_size(P0), t.g.exile.len()), (0, 1));
}
