//! CR 701.17c: an effect can find a milled card only in a public zone it moved to. A card
//! whose replacement effect reveals it and puts it back into its owner's library (Darksteel
//! Colossus, Progenitus, Wheel of Sun and Moon) can't be found there to do anything with it,
//! but every player saw it: "if two cards that share a color were milled this way" asks
//! about it too (register `milled-card-revealed-into-a-hidden-zone-still-counts`).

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
fn the_name_and_mana_value_of_a_card_shuffled_back_count() {
    cr!("701.17c", "202.3");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Predict: "Choose a card name, then target player mills a card. If a card with the
    // chosen name was milled this way, you draw two cards. Otherwise, you draw a card."
    // Lammastide Weave: "... you gain life equal to its mana value. Draw a card ..."
    for (spell, draws, life) in [("Predict", 2, 20), ("Lammastide Weave", 1, 31)] {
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
fn values_of_the_milled_card_count_one_shuffled_back() {
    cr!("701.17c", "202.3");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Heretic's Punishment: "Choose any target, then mill three cards. This enchantment
    // deals damage to that permanent or player equal to the greatest mana value among the
    // milled cards." (Darksteel Colossus: 11.)
    let mut t = game(&["Plains"]);
    set_library(&mut t, P0, &["Darksteel Colossus", "Shock", "Island"]);
    let h = t.battlefield(P0, "Heretic's Punishment");
    t.lands(P0, "Mountain", 4);
    t.activate(P0, h, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 9);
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
    assert_eq!(t.hand_size(P0) - hand, 10);
}

#[test]
fn a_card_milled_as_a_cost_and_shuffled_back_gives_its_colors() {
    cr!("701.17c");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    // Charmed Pendant: "{T}, Mill a card: For each colored mana symbol in the milled card's
    // mana cost, add one mana of that color." Progenitus costs {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}.
    let mut t = game(&["Plains"]);
    set_library(&mut t, P0, &["Progenitus", "Island"]);
    let p = t.battlefield(P0, "Charmed Pendant");
    t.activate(P0, p, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.g.player(P0).mana_pool.total(), 10);
    assert_eq!(t.library_size(P0), 2);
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
fn combustible_gearhulk_counts_a_milled_card_shuffled_back() {
    cr!("701.17a", "608.2i");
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
    // 11 + 4 + 6
    assert_eq!(t.life(P1), 20 - 21);
}

/// "If that player doesn't, you mill X cards, where X is the number of influence counters on
/// Palantír of Orthanc, and that player loses life equal to the total mana value of those
/// cards."
#[test]
fn palantir_of_orthanc_counts_a_milled_card_shuffled_back() {
    cr!("701.17a", "608.2i");
    interp!("milled-card-revealed-into-a-hidden-zone-still-counts");
    let mut t = TestGame::new(2);
    set_library(
        &mut t,
        P0,
        &["Darksteel Colossus", "Hill Giant", "Craw Wurm"],
    );
    let stone = t.battlefield(P0, "Palantír of Orthanc");
    t.g.add_counters(Entity::Object(stone), "influence", 2, None);
    t.g.recompute();
    t.answer_yes(P1, false);
    t.set_step(P0, Step::PostcombatMain);
    crate::r506_common::go_to(&mut t, Step::End);
    t.resolve_all();
    assert_eq!((t.graveyard_size(P0), t.library_size(P0)), (2, 1));
    // 11 + 4 + 6
    assert_eq!(t.life(P1), 20 - 21);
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
