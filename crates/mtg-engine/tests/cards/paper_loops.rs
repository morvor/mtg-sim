//! Repeated processes, "the other" and per-player exchanges in older Oracle wordings
//! (cards4-paper-effects, families `repeat-loops`, `referents`, `player-actions`).

use crate::combat2_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn helm_setup(x: i64, leyline: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let helm = t.battlefield(P0, "Helm of Obedience");
    if leyline {
        t.battlefield(P0, "Leyline of the Void");
    }
    t.lands(P0, "Plains", x as usize);
    // Library from the top: Island, Forest, Grizzly Bears, Mountain.
    for c in ["Mountain", "Grizzly Bears", "Forest", "Island"] {
        t.library_top(P1, c);
    }
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    t.activate(P0, helm, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve();
    (t, helm)
}

#[test]
fn helm_of_obedience_mills_until_a_creature_and_takes_it() {
    cr!("701.17a", "608.2c");
    ruling!(
        "Helm of Obedience",
        "You put the creature card onto the battlefield even if you can’t sacrifice Helm of Obedience"
    );
    supported("Helm of Obedience");
    let (t, helm) = helm_setup(5, false);
    assert!(t.in_graveyard(P1, "Island"));
    assert!(t.in_graveyard(P1, "Forest"));
    assert!(!t.in_graveyard(P1, "Mountain"));
    let bears = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(bears.len(), 1);
    assert_eq!(t.obj_now(bears[0]).controller, P0);
    assert!(!t.on_battlefield(helm));
}

#[test]
fn helm_of_obedience_stops_after_x_cards() {
    cr!("701.17a");
    interp!("mill-until-stops-when-nothing-moves");
    let (t, helm) = helm_setup(2, false);
    assert!(t.in_graveyard(P1, "Island"));
    assert!(t.in_graveyard(P1, "Forest"));
    assert!(!t.in_graveyard(P1, "Grizzly Bears"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert!(t.on_battlefield(helm));
}

#[test]
fn helm_of_obedience_mills_the_whole_library_against_leyline_of_the_void() {
    cr!("701.17a", "614.1a");
    interp!("mill-until-stops-when-nothing-moves");
    ruling!(
        "Helm of Obedience",
        "If an effect like that of Leyline of the Void prevents cards from being put into your opponent’s graveyard, the process described in the first sentence of Helm of Obedience’s effect will never stop. Your opponent’s entire library will be exiled, even if X is 1."
    );
    let (t, helm) = helm_setup(1, true);
    assert_eq!(t.library_size(P1), 0);
    assert!(t.in_exile("Grizzly Bears"));
    assert!(t.in_exile("Mountain"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert!(t.on_battlefield(helm));
}

/// Helm of Obedience activated for `x` against P1, whose library is `library` from the top
/// (on top of the harness's fillers); also P1's library from the top before it resolved.
fn helm_against(x: i64, library: &[&str], wheel: bool) -> (TestGame, ObjectId, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let helm = t.battlefield(P0, "Helm of Obedience");
    if wheel {
        // Wheel of Sun and Moon enchanting P1: "If a card would be put into enchanted
        // player's graveyard from anywhere, instead that card is revealed and put on the
        // bottom of that player's library."
        let w = t.battlefield(P0, "Wheel of Sun and Moon");
        t.g.obj_mut(w).attached_to = Some(Entity::Player(P1));
    }
    t.lands(P0, "Plains", x as usize);
    for c in library.iter().rev() {
        t.library_top(P1, c);
    }
    let before = t.g.player(P1).library.iter().rev().copied().collect();
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    t.activate(P0, helm, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve();
    (t, helm, before)
}

#[test]
fn helm_of_obedience_goes_on_past_a_card_shuffled_back_into_the_library() {
    // Darksteel Colossus: "If Darksteel Colossus would be put into a graveyard from
    // anywhere, reveal Darksteel Colossus and shuffle it into its owner's library
    // instead." It is never put into the graveyard, so it neither counts toward X nor
    // stops the process as a creature card; Helm goes on with the next card.
    cr!("701.17a", "614.1a", "608.2c");
    interp!("mill-until-stops-when-nothing-moves");
    supported("Helm of Obedience");
    supported("Darksteel Colossus");
    let lib = [
        "Darksteel Colossus",
        "Island",
        "Forest",
        "Mountain",
        "Swamp",
        "Plains",
    ];
    let (t, helm, _) = helm_against(3, &lib, false);
    // The shuffle randomizes which cards follow; three of them are put into the graveyard.
    assert_eq!(t.graveyard_size(P1), 3);
    assert!(!t.in_graveyard(P1, "Darksteel Colossus"));
    assert_eq!(
        t.g.player(P1)
            .library
            .iter()
            .filter(|c| t.obj(**c).chars.name == "Darksteel Colossus")
            .count(),
        1
    );
    assert!(t.named_on_battlefield("Darksteel Colossus").is_empty());
    assert!(t.on_battlefield(helm));
}

/// Helm of Obedience with X = 1 against P1, whose library is the named cards from the bottom
/// (the harness's fillers removed), with `others` on P0's battlefield (Wheel of Sun and Moon
/// enchants P1). P1 chooses the replacement effect at position `pick` each time it's asked;
/// also how often it was, and the text of the effect it chose.
fn helm_with_choice(library: &[&str], others: &[&str], pick: usize) -> (TestGame, usize, String) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let helm = t.battlefield(P0, "Helm of Obedience");
    for c in others {
        let o = t.battlefield(P0, c);
        if *c == "Wheel of Sun and Moon" {
            t.g.obj_mut(o).attached_to = Some(Entity::Player(P1));
        }
    }
    t.lands(P0, "Plains", 1);
    t.g.player_mut(P1).library.clear();
    for c in library {
        t.library_top(P1, c);
    }
    for _ in 0..1000 {
        t.answer(P1, DecisionKind::Replacement, Answer::Index(pick));
    }
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    t.activate(P0, helm, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve();
    let chosen: Vec<String> = t
        .asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseReplacement { options } if *p == P1 => Some(options[pick].clone()),
            _ => None,
        })
        .collect();
    let first = chosen.first().cloned().unwrap_or_default();
    (t, chosen.len(), first)
}

#[test]
fn helm_of_obedience_exiles_even_a_card_its_owner_keeps_shuffling_back() {
    // Darksteel Colossus's own effect and Leyline of the Void's (or Rest in Peace's) both
    // apply to it, and its owner chooses one each time. Once only cards already milled are
    // left, choosing the shuffle again would repeat the process forever, so they must make
    // the other choice.
    cr!("701.17a", "616.1", "733.3");
    interp!("mill-until-exiles-what-could-return-forever");
    for exiler in ["Leyline of the Void", "Rest in Peace"] {
        supported(exiler);
        let mut shuffled = 0;
        for pick in [0, 1] {
            for library in [
                &["Island", "Forest", "Darksteel Colossus", "Mountain"][..],
                &["Progenitus", "Darksteel Colossus"][..],
            ] {
                let (t, asked, chosen) = helm_with_choice(library, &[exiler], pick);
                assert_eq!(t.library_size(P1), 0, "{exiler} {chosen}");
                assert_eq!(t.graveyard_size(P1), 0);
                for c in library {
                    assert!(t.in_exile(c), "{exiler} {chosen} {c}");
                }
                assert!(t.g.result.is_none());
                assert!(asked > 0, "the owner chooses while the process can go on");
                shuffled += usize::from(chosen.contains("shuffle"));
            }
        }
        assert_eq!(
            shuffled, 2,
            "each library was played with the shuffle chosen"
        );
    }
}

#[test]
fn helm_of_obedience_exiles_a_library_its_owner_keeps_putting_on_the_bottom() {
    // Wheel of Sun and Moon on P1 with Rest in Peace: P1 may put each milled card on the
    // bottom instead of exiling it, but not forever.
    cr!("701.17a", "616.1", "733.3");
    interp!("mill-until-exiles-what-could-return-forever");
    let library = ["Island", "Forest", "Grizzly Bears"];
    let others = ["Rest in Peace", "Wheel of Sun and Moon"];
    let mut bottomed = 0;
    for pick in [0, 1] {
        let (t, asked, chosen) = helm_with_choice(&library, &others, pick);
        assert_eq!(t.library_size(P1), 0, "{chosen}");
        assert_eq!(t.graveyard_size(P1), 0);
        assert!(library.iter().all(|c| t.in_exile(c)));
        assert_eq!(asked, 3, "once for each card");
        bottomed += usize::from(chosen.contains("bottom"));
    }
    assert_eq!(bottomed, 1);
}

#[test]
fn helm_of_obedience_against_wheel_of_sun_and_moon_ends_after_one_pass_a_known_deviation() {
    // Every milled card goes to the bottom of the library instead, so no card is ever put
    // into the graveyard and the process would repeat forever: CR 104.4b makes that a
    // draw. The engine ends the process once every card left in the library has been
    // milled by it, and the game goes on (a known deviation pending the loops work).
    cr!("701.17a", "614.1a");
    interp!("mill-until-stops-when-nothing-moves");
    supported("Wheel of Sun and Moon");
    let lib = ["Island", "Forest", "Grizzly Bears", "Mountain"];
    let (t, helm, before) = helm_against(2, &lib, true);
    assert_eq!(t.graveyard_size(P1), 0);
    // Each card was milled once and put on the bottom once, in order: every card of the
    // library is what the card there became when the process moved it (its `next`), which
    // hasn't moved again, and the library is back as it was.
    let now: Vec<ObjectId> = t.g.player(P1).library.iter().rev().copied().collect();
    assert_eq!(now.len(), before.len());
    for (old, new) in before.iter().zip(&now) {
        assert_eq!(t.g.obj(*old).next, Some(*new));
        assert_eq!(t.g.obj(*new).next, None);
    }
    let names: Vec<&str> = now.iter().map(|c| t.obj(*c).chars.name.as_str()).collect();
    assert_eq!(names[..4], lib);
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    assert!(t.on_battlefield(helm));
    assert!(t.g.result.is_none(), "not a draw (the deviation)");
}

#[test]
fn forgotten_lore_the_opponent_chooses_again_while_you_pay() {
    cr!("608.2c", "608.2d");
    ruling!(
        "Forgotten Lore",
        "As soon as you decline to pay {G}, the last card that was chosen by the opponent is put into your hand."
    );
    supported("Forgotten Lore");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Forgotten Lore");
    t.lands(P0, "Forest", 2);
    let bolt = t.graveyard(P0, "Lightning Bolt");
    let cs = t.graveyard(P0, "Counterspell");
    t.graveyard(P0, "Dark Ritual");
    t.answer_choose(P1, &[Entity::Object(bolt)]);
    t.answer_yes(P0, true);
    // Bolt was chosen already: the second choice must be another card.
    t.answer_choose(P1, &[Entity::Object(cs)]);
    t.answer_yes(P0, false);
    t.cast(P0, spell).target(Entity::Player(P1)).go();
    t.resolve();
    assert!(t.in_hand(P0, "Counterspell"));
    assert!(t.in_graveyard(P0, "Lightning Bolt"));
    assert!(t.in_graveyard(P0, "Dark Ritual"));
    // The second choice didn't offer Lightning Bolt.
    let asked = t.asked();
    let offers: Vec<&Vec<Entity>> = asked
        .iter()
        .filter(|(p, _)| *p == P1)
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(offers.len(), 2);
    assert!(offers[0].contains(&Entity::Object(bolt)));
    assert!(!offers[1].contains(&Entity::Object(bolt)));
}

#[test]
fn cannibalize_exiles_the_chosen_one_and_grows_the_other() {
    cr!("608.2d", "115.1");
    ruling!(
        "Cannibalize",
        "You choose the two target creatures during announcement. You choose which gets the counters and which is to get exiled on resolution."
    );
    supported("Cannibalize");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Cannibalize");
    t.lands(P0, "Swamp", 2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.cast(P0, spell)
        .targets(&[Entity::Object(bears), Entity::Object(giant)])
        .go();
    t.resolve();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(t.counters(giant, "+1/+1"), 2);
}

#[test]
fn juxtapose_exchanges_each_players_greatest_creature_and_artifact() {
    cr!("701.12a", "701.12b");
    ruling!(
        "Juxtapose",
        "If one of the players doesn't control a creature at the time the exchange would be made, that part of the effect does nothing, but the exchange of artifacts will still happen."
    );
    supported("Juxtapose");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Juxtapose");
    t.lands(P0, "Island", 5);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let elves = t.battlefield(P1, "Llanowar Elves");
    let thopter = t.battlefield(P0, "Ornithopter");
    let ring = t.battlefield(P1, "Sol Ring");
    t.cast(P0, spell).target(Entity::Player(P1)).go();
    t.resolve();
    assert_eq!(t.obj_now(giant).controller, P1);
    assert_eq!(t.obj_now(wurm).controller, P0);
    assert_eq!(t.obj_now(bears).controller, P0);
    assert_eq!(t.obj_now(elves).controller, P1);
    // Ornithopter is an artifact creature with the greatest (0) of P0's artifacts.
    assert_eq!(t.obj_now(thopter).controller, P1);
    assert_eq!(t.obj_now(ring).controller, P0);

    // No creature on one side: only the artifacts change hands.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Juxtapose");
    t.lands(P0, "Island", 5);
    let giant = t.battlefield(P0, "Hill Giant");
    let ring = t.battlefield(P1, "Sol Ring");
    let mox = t.battlefield(P0, "Mox Pearl");
    t.cast(P0, spell).target(Entity::Player(P1)).go();
    t.resolve();
    assert_eq!(t.obj_now(giant).controller, P0);
    assert_eq!(t.obj_now(ring).controller, P0);
    assert_eq!(t.obj_now(mox).controller, P1);
}
