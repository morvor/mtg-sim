//! Cards that were misread, found by asking what the Oracle round trip can't see
//! (docs/ROUNDTRIP.md, "The mutations"): "other" in a spell, which can't mean other than the
//! spell itself, a second zone that cards come from, another object's owner, spells that are
//! no cards, and coin flips that nobody wins.

use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn compiles(name: &str) {
    let u = card(name).unsupported_text().join(" | ");
    assert!(u.is_empty(), "{name} has unsupported text: {u}");
}

fn destroy(t: &mut TestGame, id: ObjectId) {
    t.g.destroy_all(vec![id], None, false);
    t.settle();
}

// --- "Each other ..." in a spell --------------------------------------------------------

#[test]
fn command_the_stage_puts_no_counter_on_the_token_it_creates() {
    // "Create a ... Wizard Soldier creature token named Cadet, then put a +1/+1 counter on
    // each other Wizard token you control": other than the token just created.
    cr!("608.2c");
    compiles("Command the Stage");
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 9);
    let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
    t.set_step(P0, Step::PrecombatMain);
    for counters in [vec![0], vec![1, 0], vec![2, 1, 0]] {
        let spell = t.hand(P0, "Command the Stage");
        t.cast(P0, spell).go();
        t.resolve_all();
        let cadets = t.named_on_battlefield("Cadet");
        let have: Vec<u32> = cadets.iter().map(|c| t.counters(*c, "+1/+1")).collect();
        assert_eq!(have, counters, "the last one is new");
    }
    assert_eq!(t.counters(sorcerer, "+1/+1"), 0, "a Wizard, but no token");
}

#[test]
fn dark_dabbling_regenerates_its_target_only_once() {
    // "Regenerate target creature. ... also regenerate each other creature you control":
    // other than the target, which regenerates the next time it would be destroyed, and not
    // the time after that.
    cr!("608.2c", "701.19a");
    compiles("Dark Dabbling");
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Shock");
    t.graveyard(P0, "Shock");
    let target = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Savannah Lions");
    t.lands(P0, "Swamp", 3);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Dark Dabbling");
    t.cast(P0, spell).target(target).go();
    t.resolve_all();
    destroy(&mut t, theirs);
    assert!(!t.on_battlefield(theirs));
    for creature in [target, other] {
        destroy(&mut t, creature);
        assert!(t.on_battlefield(creature), "regenerated");
        destroy(&mut t, creature);
        assert!(!t.on_battlefield(creature), "regenerated twice");
    }
}

// --- "From your hand or from the command zone" -------------------------------------------

#[test]
fn next_of_kin_finds_a_creature_in_hand_or_in_the_command_zone() {
    // "When enchanted creature dies, you may put a creature card you own with lesser mana
    // value from your hand or from the command zone onto the battlefield. If you do, return
    // this card to the battlefield attached to that creature at the beginning of the next
    // end step."
    cr!("400.1", "603.7c");
    compiles("Next of Kin");
    for in_hand in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let giant = t.battlefield(P0, "Hill Giant");
        let aura = t.battlefield(P0, "Next of Kin");
        assert!(t.g.attach(aura, Entity::Object(giant)));
        let kin = if in_hand {
            t.hand(P0, "Grizzly Bears")
        } else {
            t.command(P0, "Isamaru, Hound of Konda")
        };
        // Not a lesser mana value, not a card you own, and not in one of the two zones.
        t.hand(P0, "Air Elemental");
        t.command(P1, "Isamaru, Hound of Konda");
        t.graveyard(P0, "Savannah Lions");
        destroy(&mut t, giant);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(t.on_battlefield(kin), "in hand: {in_hand}");
        // (With one card to choose, nothing is asked.)
        let offered: Vec<(PlayerId, Vec<Entity>)> = (t.offered().into_iter())
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some((p, candidates)),
                _ => None,
            })
            .collect();
        assert!(!offered.is_empty(), "in hand: {in_hand}");
        for choice in offered {
            assert_eq!(choice, (P0, vec![Entity::Object(kin)]));
        }
        assert!(t.in_graveyard(P0, "Next of Kin"));
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let aura = t.named_on_battlefield("Next of Kin");
        assert_eq!(aura.len(), 1);
        let kin = t.g.current(kin);
        assert_eq!(t.obj_now(aura[0]).attached_to, Some(Entity::Object(kin)));
    }
}

// --- "Return a creature card from its owner's graveyard" ----------------------------------

#[test]
fn reincarnation_looks_in_the_graveyard_the_creature_went_to() {
    // "When that creature dies this turn, return a creature card from its owner's graveyard
    // to the battlefield under the control of that creature's owner."
    cr!("603.7c");
    ruling!(
        "Reincarnation",
        "The player under whose control the chosen creature card enters is the player who owned the targeted creature"
    );
    compiles("Reincarnation");
    // P0 controls P1's Grizzly Bears, and has a creature card in their own graveyard too.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.objects[bears.0 as usize].base_controller = P0;
    t.g.dirty = true;
    t.graveyard(P0, "Serra Angel");
    t.graveyard(P1, "Hill Giant");
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Reincarnation");
    t.cast(P0, spell).target(bears).go();
    t.resolve_all();
    destroy(&mut t, bears);
    t.resolve_all();
    let choices: Vec<Vec<String>> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(
                candidates
                    .iter()
                    .filter_map(|c| match c {
                        Entity::Object(o) => Some(t.g.obj(*o).chars.name.to_string()),
                        Entity::Player(_) => None,
                    })
                    .collect(),
            ),
            _ => None,
        })
        .collect();
    let mut last = choices.last().expect("a card is chosen").clone();
    last.sort();
    assert_eq!(last, ["Grizzly Bears", "Hill Giant"], "from P1's graveyard");
    assert!(t.in_graveyard(P0, "Serra Angel"));
    let back: Vec<PlayerId> = t
        .permanents()
        .filter(|o| o.is_creature())
        .map(|o| o.controller)
        .collect();
    assert_eq!(back, [P1]);
}

// --- "Spells you cast have ..." -----------------------------------------------------------

/// Isochron Scepter with a Lightning Bolt: "{2}, {T}: You may copy the exiled card. If you
/// do, you may cast the copy without paying its mana cost."
fn scepter_with_a_bolt(t: &mut TestGame) -> ObjectId {
    let bolt = t.hand(P0, "Lightning Bolt");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bolt)]);
    let scepter = t.enter(P0, "Isochron Scepter");
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile);
    scepter
}

/// P0 casts the copy, targeting P1.
fn cast_the_copied_bolt(t: &mut TestGame, scepter: ObjectId) {
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.activate(P0, scepter, 0, &[]).unwrap();
}

#[test]
fn a_copy_that_is_cast_is_the_next_spell_you_cast() {
    // "The next noncreature spell you cast this turn has cascade": the copy is that spell,
    // so it has cascade, and the spell after it doesn't.
    cr!("112.1b", "702.85a");
    compiles("Dark Apostle");
    let mut t = TestGame::new(2);
    let scepter = scepter_with_a_bolt(&mut t);
    let apostle = t.battlefield(P0, "Dark Apostle");
    t.lands(P0, "Mountain", 6);
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P0, apostle, 0, &[]).unwrap();
    t.resolve_all();
    t.library_top(P0, "Ornithopter");
    cast_the_copied_bolt(&mut t, scepter);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert_eq!(t.named_on_battlefield("Ornithopter").len(), 1);
    let memnite = t.library_top(P0, "Memnite");
    let shock = t.hand(P0, "Shock");
    t.answer_yes(P0, true);
    t.cast(P0, shock).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    assert_eq!(t.zone(memnite), Zone::Library(P0));
}

#[test]
fn a_copy_that_is_cast_has_what_your_spells_have() {
    // "Each noncreature spell you cast has conspire."
    cr!("112.1b", "702.78a");
    compiles("Raiding Schemes");
    let mut t = TestGame::new(2);
    let scepter = scepter_with_a_bolt(&mut t);
    t.battlefield(P0, "Raiding Schemes");
    let goblins = ["Raging Goblin", "Raging Goblin"].map(|g| t.battlefield(P0, g));
    t.lands(P0, "Mountain", 2);
    t.set_step(P0, Step::PrecombatMain);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    cast_the_copied_bolt(&mut t, scepter);
    t.answer_choose(P0, &goblins.map(Entity::Object));
    t.resolve_all();
    assert!(goblins.iter().all(|g| t.obj_now(*g).tapped));
    assert_eq!(t.life(P1), 14, "the copy that was cast, and its copy");
}

// --- "The number of coins that came up heads" ---------------------------------------------

#[test]
fn ral_zareks_five_coins_have_no_winner() {
    // "Flip five coins. Target opponent skips their next X turns, where X is the number of
    // coins that came up heads": nobody wins a flip that only cares about heads, so "Whenever
    // you win a coin flip, create two Treasure tokens" doesn't trigger.
    cr!("705.2");
    compiles("Ral Zarek, Guest Lecturer");
    compiles("Tavern Scoundrel");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tavern Scoundrel");
    let ral = t.battlefield(P0, "Ral Zarek, Guest Lecturer");
    t.g.objects[ral.0 as usize]
        .counters
        .insert(counters::LOYALTY.into(), 7);
    t.set_step(P0, Step::PrecombatMain);
    t.g.dice
        .loaded_coins
        .extend([true, false, true, false, false]);
    t.activate(P0, ral, 3, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(t.permanents().all(|o| !o.chars.has_subtype("Treasure")));
    // Two came up heads: P0 takes the next three turns.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.turn.number, 4);
}

// --- Spells and creatures that are no cards, and cards that are no creatures --------------

#[test]
fn a_prepare_spell_is_cast_as_though_it_had_flash_too() {
    // "You may cast noncreature spells as though they had flash", "you may cast sorcery spells
    // as though they had flash": the copy of a card that a prepared creature's controller may
    // cast from exile is no card, but a noncreature spell and a sorcery spell.
    cr!("601.3b", "723.3c");
    for permits in [
        None,
        Some("Valley Floodcaller"),
        Some("Teferi, Time Raveler"),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", 1);
        let eater = t.enter(P0, "Adventurous Eater // Have a Bite");
        let bite = t.obj_now(eater).prepared.expect("prepared");
        t.set_step(P0, Step::PrecombatMain);
        if let Some(name) = permits {
            compiles(name);
            let permanent = t.battlefield(P0, name);
            if name.starts_with("Teferi") {
                t.activate(P0, permanent, 0, &[]).unwrap();
                t.resolve_all();
            }
        }
        t.advance_to(P1, Step::Upkeep);
        t.g.turn.priority = Some(P0);
        let eater = t.g.current(eater);
        t.answer_targets(P0, &[Entity::Object(eater)]);
        let cast = t.g.cast_spell(P0, bite, CastMethod::Normal);
        assert_eq!(cast.is_ok(), permits.is_some(), "{permits:?}: {cast:?}");
        t.resolve_all();
        let bitten = u32::from(permits.is_some());
        assert_eq!(t.counters(eater, "+1/+1"), bitten, "{permits:?}");
    }
}

#[test]
fn a_suspended_creature_card_is_no_creature_that_counters_are_put_on() {
    // "If one or more counters would be put on a creature, Spacecraft, or Planet you control,
    // twice that many of each of those kinds of counters are put on it instead": not the time
    // counters of a creature card in exile.
    cr!("122.6", "702.62a");
    for name in [
        "Loading Zone",
        "Winding Constrictor",
        "Dr. Joseph M'Benga",
        "Lae'zel, Vlaakith's Champion",
    ] {
        compiles(name);
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Mountain", 1);
        t.lands(P0, "Forest", 1);
        t.set_step(P0, Step::PrecombatMain);
        let growth = t.hand(P0, "Battlegrowth");
        t.cast(P0, growth).target(bears).go();
        t.resolve_all();
        assert_eq!(
            t.counters(bears, "+1/+1"),
            2,
            "{name}: one more or twice as many"
        );
        // Keldon Halberdier: "Suspend 4—{R}".
        let card = t.hand(P0, "Keldon Halberdier");
        t.g.turn.priority = Some(P0);
        t.g.perform_action(P0, Action::Special(SpecialAction::Suspend { card }))
            .expect("suspended");
        assert_eq!(t.zone(card), Zone::Exile);
        assert_eq!(t.counters(card, "time"), 4, "{name}");
    }
}

#[test]
fn breath_of_fury_gives_nothing_for_a_creature_that_cant_be_sacrificed() {
    // "Sacrifice it and attach this Aura to a creature you control. If you do, untap all
    // creatures you control and after this phase, there is an additional combat phase.": the
    // sacrifice, which can't be made, is part of what you have to do.
    cr!("118.12");
    ruling!(
        "Assault Suit",
        "If an effect instructs you to sacrifice it, you can't and it remains on the battlefield."
    );
    compiles("Breath of Fury");
    for suited in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let fury = t.battlefield(P0, "Breath of Fury");
        assert!(t.g.attach(fury, Entity::Object(bears)));
        if suited {
            let suit = t.battlefield(P0, "Assault Suit");
            assert!(t.g.attach(suit, Entity::Object(bears)));
        }
        t.g.tap(giant);
        t.answer_choose(P0, &[Entity::Object(giant)]);
        t.attack(&[(bears, Entity::Player(P1))], &[]);
        assert_eq!(t.life(P1), if suited { 16 } else { 18 });
        assert_eq!(t.on_battlefield(bears), suited);
        assert_eq!(t.obj_now(giant).tapped, suited, "untapped if you do");
        let again = t.g.turn.schedule.contains(&Step::DeclareAttackers);
        assert_eq!(again, !suited, "another combat phase if you do");
    }
}
