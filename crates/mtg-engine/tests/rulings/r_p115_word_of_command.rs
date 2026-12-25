//! Rulings batch P115 — Word of Command: controlling another player while they play the
//! chosen card (CR 724), which cards can be chosen, and what "play" means (CR 305).

use crate::r_p115_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts Word of Command targeting P1 (choosing `chosen`, if any, as it resolves);
/// both players pass, so it resolves through the priority loop.
fn word_of_command(t: &mut TestGame, chosen: Option<ObjectId>) -> ObjectId {
    t.lands(P0, "Swamp", 2);
    let woc = t.hand(P0, "Word of Command");
    if let Some(c) = chosen {
        t.answer_choose(P0, &[obj(c)]);
    }
    let spell = t.cast(P0, woc).target(pl(P1)).go();
    t.g.turn.passes = 0;
    t.g.pass_priority(P0);
    t.g.pass_priority(P1);
    spell
}

#[test]
fn word_of_command_can_be_responded_to_and_chooses_on_resolution() {
    cr!("608.2d", "117.1a");
    ruling!(
        "Word of Command",
        "Since this spell is an instant, your opponent gets a chance to respond to it as normal. Once this spell resolves, you look at your opponent's hand and choose a card."
    );
    supported("Word of Command");
    // P1 responds by casting the Shock in their hand; Word of Command then finds only
    // Grizzly Bears in it.
    let mut t = TestGame::new(2);
    t.hand(P1, "Shock");
    t.hand(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 2);
    t.lands(P1, "Forest", 2);
    let woc = t.hand(P0, "Word of Command");
    t.cast(P0, woc).target(pl(P1)).go();
    let shock = t.g.player(P1).hand[0];
    lots(&mut t, P1);
    t.answer_targets(P1, &[pl(P0)]);
    t.g.turn.priority = Some(P1);
    t.g.cast_spell(P1, shock, mtg_engine::object::CastMethod::Normal)
        .expect("respond");
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
    let offered: Vec<Vec<Entity>> = asked_since(&t, from)
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if p == P0 && prompt.contains("that player's hand") => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0].len(), 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn word_of_command_chooses_only_from_the_hand() {
    cr!("724.7");
    ruling!(
        "Word of Command",
        "Word of Command can't be used to force a player to play a card that isn't in their hand."
    );
    // Think Twice in P1's graveyard (flashback) isn't offered; only the hand's cards.
    let mut t = TestGame::new(2);
    let twice = t.graveyard(P1, "Think Twice");
    let bears = t.hand(P1, "Grizzly Bears");
    let from = t.asked().len();
    word_of_command(&mut t, None);
    let offered: Vec<Vec<Entity>> = asked_since(&t, from)
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt.contains("that player's hand") => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(offered, vec![vec![obj(bears)]]);
    assert!(!offered[0].contains(&obj(twice)));
}

#[test]
fn word_of_command_can_make_the_player_play_a_land() {
    cr!("305.2b", "305.3", "724.7");
    ruling!(
        "Word of Command",
        "To \"play a card\" is to either cast a spell or to put a land onto the battlefield using the main phase special action."
    );
    ruling!(
        "Word of Command",
        "You may Command your opponent to play a land (if they have not already done so this turn)."
    );
    // On P1's turn (Word of Command cast at instant speed), P1 plays the chosen land.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::Upkeep);
    let forest = t.hand(P1, "Forest");
    word_of_command(&mut t, Some(forest));
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert_eq!(t.g.player(P1).lands_played_this_turn, 1);
    // If P1 already played a land this turn, it stays in their hand.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::Upkeep);
    t.g.players[P1.idx()].lands_played_this_turn = 1;
    let forest = t.hand(P1, "Forest");
    word_of_command(&mut t, Some(forest));
    assert_eq!(t.zone(forest), Zone::Hand(P1));
    // On P0's turn, P1 can't play a land at all.
    let mut t = TestGame::new(2);
    let forest = t.hand(P1, "Forest");
    word_of_command(&mut t, Some(forest));
    assert_eq!(t.zone(forest), Zone::Hand(P1));
}

#[test]
fn word_of_command_lets_the_player_counter_the_forced_spell() {
    cr!("724.2", "117.3d");
    ruling!(
        "Word of Command",
        "Your opponent can't counter the Word of Command after letting you look at their hand, but they can attempt to counter the spell you force them to cast."
    );
    let mut t = TestGame::new(2);
    let bears = t.hand(P1, "Grizzly Bears");
    t.lands(P1, "Forest", 2);
    // P1's priority decisions while Word of Command is on the stack, and P0's choice of
    // the card, in the order they happened.
    let prio = watch(
        &mut t,
        P1,
        |d| matches!(d, Decision::Priority { .. }),
        |g| {
            (
                next_seq(),
                g.stack
                    .iter()
                    .any(|s| g.obj(*s).chars.name == "Word of Command"),
            )
        },
    );
    let choice = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.contains("that player's hand")),
        |_| next_seq(),
    );
    t.lands(P0, "Swamp", 2);
    let woc = t.hand(P0, "Word of Command");
    t.answer_choose(P0, &[obj(bears)]);
    t.cast(P0, woc).target(pl(P1)).go();
    // Run the priority loop until Word of Command has resolved.
    assert!(t.g.run_until(1000, |g| g
        .stack
        .iter()
        .all(|s| g.obj(*s).chars.name != "Word of Command")));
    assert!(t.in_graveyard(P0, "Word of Command"));
    assert_eq!(t.stack_len(), 1);
    let chose = choice.lock().unwrap()[0];
    let prio = prio.lock().unwrap().clone();
    assert!(prio.iter().any(|(_, woc)| *woc), "P1 could respond before");
    assert!(
        prio.iter().all(|(seq, woc)| !woc || *seq < chose),
        "{prio:?}"
    );
    // P1 counters their own creature spell.
    let spell = t.g.stack[0];
    cast_at(&mut t, P1, "Counterspell", &[obj(spell)]);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
}

#[test]
fn word_of_command_controller_makes_the_forced_spells_search() {
    cr!("724.5", "724.4", "701.23a");
    ruling!(
        "Word of Command",
        "If that player is required to search their library as part of playing the card or as part of its resolution if it's cast as a spell, then you can see the cards in that player's library as well."
    );
    // Demonic Tutor forced: P0 makes P1's search choice (Hill Giant, not the Lions P1
    // would pick), seeing P1's library.
    let mut t = TestGame::new(2);
    let tutor = t.hand(P1, "Demonic Tutor");
    t.lands(P1, "Swamp", 2);
    let giant = t.library_top(P1, "Hill Giant");
    let lions = t.library_top(P1, "Savannah Lions");
    t.answer_choose(P1, &[obj(lions)]);
    // P0's choices: first the card from P1's hand, then the card found (the watch
    // records the decisions P0's agent gets other than the first).
    let seen = watch(
        &mut t,
        P0,
        |d| {
            matches!(d, Decision::ChooseEntities { prompt, .. }
            if !prompt.contains("that player's hand") && !prompt.contains("land to tap"))
        },
        |_| (),
    );
    t.answer_choose(P0, &[obj(tutor)]);
    // No land chosen to tap: P1's Swamps pay automatically.
    t.answer_choose(P0, &[]);
    t.answer_choose(P0, &[obj(giant)]);
    word_of_command(&mut t, None);
    t.resolve_all();
    assert!(t.in_hand(P1, "Hill Giant"));
    assert!(!t.in_hand(P1, "Savannah Lions"));
    // P0's agent was asked the search, offered the cards in P1's library.
    assert_eq!(seen.lock().unwrap().len(), 1);
    let offered = t.offered().into_iter().any(|(p, d)| {
        p == P1
            && matches!(&d, Decision::ChooseEntities { candidates, .. }
                if candidates.contains(&obj(giant)) && candidates.contains(&obj(lions)))
    });
    assert!(offered);
}

#[test]
fn word_of_command_can_require_a_pitch_spells_alternative_cost() {
    cr!("724.5", "118.9");
    ruling!(
        "Word of Command",
        "If there is a non-mana way to cast a spell, as with Pitch Spells, you may require that way to be used if it is possible to do so."
    );
    supported("Fireblast");
    // P1 has six Mountains: Fireblast could be cast for its mana cost; P0 chooses the
    // alternative cost, sacrificing two Mountains.
    let mut t = TestGame::new(2);
    let blast = t.hand(P1, "Fireblast");
    t.lands(P1, "Mountain", 6);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.answer_targets(P0, &[pl(P1)]);
    word_of_command(&mut t, Some(blast));
    t.resolve_all();
    let mountains =
        t.g.permanents()
            .filter(|o| o.controller == P1 && o.chars.name == "Mountain")
            .count();
    assert_eq!(mountains, 4);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn word_of_commands_controller_chooses_the_lands_and_their_mana_abilities() {
    cr!("724.5", "601.2g", "605.3a");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    ruling!(
        "Word of Command",
        "You do get to choose which lands get tapped. You can make them choose an optional mana generating ability of the land that they tap, such as making them tap and sacrifice the land instead of just tap it."
    );
    supported("Crystal Vein");
    // P1 has Crystal Vein ("{T}: Add {C}." / "{T}, Sacrifice this land: Add {C}{C}.") and
    // a Forest; P0 makes P1 cast Grizzly Bears ({1}{G}) and has them sacrifice the Vein.
    let mut t = TestGame::new(2);
    let vein = t.battlefield(P1, "Crystal Vein");
    let forest = t.battlefield(P1, "Forest");
    let bears = t.hand(P1, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    t.answer_choose(P0, &[obj(vein)]);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.answer_choose(P0, &[obj(forest)]);
    t.answer_choose(P0, &[]);
    word_of_command(&mut t, None);
    assert!(t.in_graveyard(P1, "Crystal Vein"), "{}", t.dump_log());
    assert!(t.g.obj(forest).tapped);
    let spell = t.g.current(bears);
    assert_eq!(t.g.obj(spell).zone, Zone::Stack, "{}", t.dump_log());
    // P1's decisions, answered from P0's script (CR 724.5): the Vein, then the Forest
    // (none left after it).
    let asked_lands = t
        .asked()
        .iter()
        .filter(|(_, d)| {
            matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.contains("land to tap"))
        })
        .count();
    assert_eq!(asked_lands, 2);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn word_of_commands_controller_choosing_no_land_leaves_the_payment_automatic() {
    cr!("601.2g", "724.7");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    // P0 picks none: the automatic payment taps P1's lands, never sacrificing the Vein.
    let mut t = TestGame::new(2);
    let vein = t.battlefield(P1, "Crystal Vein");
    let forest = t.battlefield(P1, "Forest");
    let bears = t.hand(P1, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    t.answer_choose(P0, &[]);
    word_of_command(&mut t, None);
    assert!(t.on_battlefield(vein));
    assert!(t.g.obj(vein).tapped && t.g.obj(forest).tapped);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn word_of_commands_controller_cant_make_the_card_unplayable_by_the_lands_it_taps() {
    cr!("724.7", "601.2", "734.1");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    ruling!(
        "Word of Command",
        "You must order your opponent to play the chosen card if it is possible to do so."
    );
    supported("Karplusan Forest");
    // P1 has Karplusan Forest ("{T}: Add {C}." / "{T}: Add {R} or {G}. ...") and a Mountain;
    // P0 makes P1 cast Grizzly Bears ({1}{G}) and has them tap the Forest for {C} and the
    // Mountain for {R}, which can't pay {G}. "The player plays that card if able": the
    // activations are reversed with the cast (CR 734.1) and the Bears are cast anyway,
    // paid automatically.
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P1, "Karplusan Forest");
    let mountain = t.battlefield(P1, "Mountain");
    let bears = t.hand(P1, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    t.answer_choose(P0, &[obj(forest)]);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.answer_choose(P0, &[obj(mountain)]);
    word_of_command(&mut t, None);
    // Both lands were offered and the Forest's abilities asked: the activations happened.
    let asked_lands = t
        .asked()
        .iter()
        .filter(|(_, d)| {
            matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.contains("land to tap"))
        })
        .count();
    assert_eq!(asked_lands, 2);
    let spell = t.g.current(bears);
    assert_eq!(t.g.obj(spell).zone, Zone::Stack, "{}", t.dump_log());
    assert!(t.g.obj(forest).tapped && t.g.obj(mountain).tapped);
    assert!(t.g.player(P1).mana_pool.mana.is_empty());
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

/// How often a land to tap was asked for, and the lands offered the last time.
fn lands_offered(t: &TestGame) -> (usize, Vec<Entity>) {
    let asked: Vec<Vec<Entity>> = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt.contains("land to tap") => Some(candidates),
            _ => None,
        })
        .collect();
    (asked.len(), asked.last().cloned().unwrap_or_default())
}

fn tapped(t: &TestGame, lands: &[ObjectId]) -> usize {
    lands.iter().filter(|l| t.g.obj(**l).tapped).count()
}

fn on_stack(t: &TestGame, card: ObjectId) -> bool {
    t.g.obj(t.g.current(card)).zone == Zone::Stack
}

/// "... only if mana they produce is spent to activate other mana abilities of lands the
/// player controls and/or to play that card."
#[test]
fn word_of_command_offers_no_land_whose_mana_couldnt_be_spent() {
    cr!("724.7", "601.2g");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    // Four Forests for Grizzly Bears ({1}{G}): the third isn't offered.
    let mut t = TestGame::new(2);
    let forests = t.lands(P1, "Forest", 4);
    let bears = t.hand(P1, "Grizzly Bears");
    t.answer_choose(P0, &[obj(bears)]);
    for f in &forests {
        t.answer_choose(P0, &[obj(*f)]);
    }
    word_of_command(&mut t, None);
    assert_eq!(lands_offered(&t).0, 2, "{}", t.dump_log());
    assert!(on_stack(&t, bears));
    assert_eq!(tapped(&t, &forests), 2);
    assert!(t.g.player(P1).mana_pool.mana.is_empty());
}

/// Adipose Offspring ({3}{W}, "Emerge {5}{W}") cast for its emerge cost takes six mana if the
/// creature sacrificed is a Memnite, whatever a Hill Giant would take off it.
#[test]
fn word_of_command_offers_lands_for_the_most_an_emerge_cost_could_take() {
    cr!("724.5", "724.7", "702.119a", "702.119c");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    ruling!(
        "Crabomination",
        "with a mana value of 0, such as a Food token, to cast Crabomination for its emerge cost. You'll just pay the full emerge cost with no reduction."
    );
    supported("Adipose Offspring");
    let mut t = TestGame::new(2);
    let plains = t.lands(P1, "Plains", 7);
    let memnite = t.battlefield(P1, "Memnite");
    t.battlefield(P1, "Hill Giant");
    let offspring = t.hand(P1, "Adipose Offspring");
    t.answer_choose(P0, &[obj(offspring)]);
    for land in &plains[..6] {
        t.answer_choose(P0, &[obj(*land)]);
    }
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.answer_choose(P0, &[obj(memnite)]);
    word_of_command(&mut t, None);
    assert_eq!(lands_offered(&t).0, 6, "{}", t.dump_log());
    assert!(on_stack(&t, offspring));
    assert_eq!(tapped(&t, &plains), 6);
    assert!(t.in_graveyard(P1, "Memnite") && !t.in_graveyard(P1, "Hill Giant"));
}

/// None for a card that takes no mana: other lands' mana abilities could take the mana of the
/// first lands tapped (Cabal Coffers' "{2}, {T}: ..."), but nothing that of the last.
#[test]
fn word_of_command_offers_no_land_for_a_card_that_costs_nothing() {
    cr!("724.7");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    supported("Cabal Coffers");
    let mut t = TestGame::new(2);
    let swamps = t.lands(P1, "Swamp", 3);
    let coffers = t.battlefield(P1, "Cabal Coffers");
    let memnite = t.hand(P1, "Memnite");
    t.answer_choose(P0, &[obj(memnite)]);
    word_of_command(&mut t, None);
    assert_eq!(lands_offered(&t).0, 0, "{}", t.dump_log());
    assert!(on_stack(&t, memnite));
    assert_eq!(tapped(&t, &swamps), 0);
    assert!(!t.g.obj(coffers).tapped);
}

/// Callum Milne, Rules NetRep, May 13, 2015
/// (https://apps.magicjudges.org/forum/topic/17851/), case 1: "it is legal for your opponent
/// to decide to tap two Mountains, spend the red mana produced by the Mountains on Blood
/// Knight, and leave the mana produced by the Gauntlet floating."
#[test]
fn word_of_command_can_have_two_mountains_tapped_under_gauntlet_of_might() {
    cr!("724.5", "724.7");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    ruling!(
        "Word of Command",
        "You do get to choose which lands get tapped."
    );
    supported("Gauntlet of Might");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Gauntlet of Might");
    let mountains = t.lands(P1, "Mountain", 3);
    let knight = t.hand(P1, "Blood Knight");
    t.answer_choose(P0, &[obj(knight)]);
    for m in &mountains {
        t.answer_choose(P0, &[obj(*m)]);
    }
    word_of_command(&mut t, None);
    assert!(on_stack(&t, knight), "{}", t.dump_log());
    // Not the third: {R}{R} takes mana from two at most.
    assert_eq!(tapped(&t, &mountains), 2);
    // The Gauntlet's {R}{R} is left: it wasn't produced by the lands' mana abilities.
    let gauntlet = t.named_on_battlefield("Gauntlet of Might")[0];
    let left: Vec<_> =
        t.g.player(P1)
            .mana_pool
            .mana
            .iter()
            .map(|m| m.source)
            .collect();
    assert_eq!(left, vec![Some(gauntlet); 2]);
}

/// The same answer's case 2: "it's legal for them to decide to tap their Swamps, spend the
/// mana they produce to activate the Quarry, spend the {B} produced by the Quarry to cast
/// Duress, and leave {W}{U}{R}{G} floating."
#[test]
fn word_of_command_can_have_swamps_pay_for_crystal_quarry() {
    cr!("724.5", "724.7");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    supported("Crystal Quarry");
    let mut t = TestGame::new(2);
    let swamps = t.lands(P1, "Swamp", 6);
    let quarry = t.battlefield(P1, "Crystal Quarry");
    let duress = t.hand(P1, "Duress");
    t.answer_choose(P0, &[obj(duress)]);
    for s in &swamps[..5] {
        t.answer_choose(P0, &[obj(*s)]);
    }
    t.answer_choose(P0, &[obj(quarry)]);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    word_of_command(&mut t, None);
    assert!(on_stack(&t, duress), "{}", t.dump_log());
    // With five Swamps' mana to spend, the sixth isn't offered: only the Quarry.
    assert_eq!(lands_offered(&t), (6, vec![obj(quarry)]));
    assert_eq!(tapped(&t, &swamps), 5);
    assert!(t.g.obj(quarry).tapped);
    let mut left: Vec<ManaType> = t.g.player(P1).mana_pool.mana.iter().map(|m| m.ty).collect();
    left.sort();
    let mut others = vec![ManaType::W, ManaType::U, ManaType::R, ManaType::G];
    others.sort();
    assert_eq!(left, others);
}

/// Each chosen land's mana is spent if the cost lets it: Dimir Aqueduct's {U}{B} could pay
/// for Coral Merfolk ({1}{U}) alone, but the Island was tapped too.
#[test]
fn word_of_command_payment_spends_mana_of_each_chosen_land() {
    cr!("724.7", "601.2h");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    let mut t = TestGame::new(2);
    let aqueduct = t.battlefield(P1, "Dimir Aqueduct");
    let island = t.battlefield(P1, "Island");
    let merfolk = t.hand(P1, "Coral Merfolk");
    t.answer_choose(P0, &[obj(merfolk)]);
    t.answer_choose(P0, &[obj(aqueduct)]);
    t.answer_choose(P0, &[obj(island)]);
    word_of_command(&mut t, None);
    assert!(on_stack(&t, merfolk), "{}", t.dump_log());
    assert_eq!(tapped(&t, &[aqueduct, island]), 2);
    let left = &t.g.player(P1).mana_pool.mana;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].source, Some(aqueduct));
}

/// Lands whose mana turns out not to be spent weren't allowed to be tapped: those
/// activations are reversed, the others kept.
#[test]
fn word_of_command_reverses_the_lands_whose_mana_isnt_spent() {
    cr!("724.7", "734.1");
    interp!("word-of-command-lands-chosen-before-the-card-is-played");
    // The Plains can't pay for Blood Knight ({R}{R}) at all.
    let mut t = TestGame::new(2);
    let plains = t.battlefield(P1, "Plains");
    let mountains = t.lands(P1, "Mountain", 3);
    let knight = t.hand(P1, "Blood Knight");
    t.answer_choose(P0, &[obj(knight)]);
    t.answer_choose(P0, &[obj(plains)]);
    t.answer_choose(P0, &[obj(mountains[2])]);
    word_of_command(&mut t, None);
    assert!(on_stack(&t, knight), "{}", t.dump_log());
    assert!(!t.g.obj(plains).tapped);
    assert_eq!(tapped(&t, &mountains), 2);
    assert!(t.g.player(P1).mana_pool.mana.is_empty());

    // Burst Lightning ({R}, kicker {4}): how much mana it takes isn't known before it's cast.
    // It isn't kicked, so one of the three chosen Mountains stays tapped.
    let mut t = TestGame::new(2);
    let mountains = t.lands(P1, "Mountain", 5);
    let burst = t.hand(P1, "Burst Lightning");
    t.answer_choose(P0, &[obj(burst)]);
    for m in &mountains[1..4] {
        t.answer_choose(P0, &[obj(*m)]);
    }
    t.answer_choose(P0, &[]);
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_targets(P0, &[pl(P1)]);
    word_of_command(&mut t, None);
    assert_eq!(lands_offered(&t).0, 4);
    assert!(on_stack(&t, burst), "{}", t.dump_log());
    assert_eq!(tapped(&t, &mountains), 1);
    assert_eq!(tapped(&t, &mountains[1..4]), 1);
    assert!(t.g.player(P1).mana_pool.mana.is_empty());
}
