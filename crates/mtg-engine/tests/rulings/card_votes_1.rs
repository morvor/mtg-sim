//! Work item card-votes-1 (our compiled cards beside Forge's, mtgish's, Parun's and
//! phase.rs's structured ones): misreadings of ours that unrelated sources disagreed with,
//! each decided from the Oracle text and the rules (`docs/agents/reports/card-votes-1.md`).
//!
//! * "equipped creature" / "enchanted artifact" without an article, in a trigger, a cost or
//!   a cost modifier, is what this permanent is attached to, not any creature with some
//!   Equipment (CR 301.5f, 303.4m).
//! * "target creature and all white Auras you own attached to it": "you own" describes the
//!   Auras, not the creature.
//! * "When this creature leaves the battlefield this turn, sacrifice that creature.": "that
//!   creature" is the one named before, not the one that left.
//! * "a creature card milled this way", "a land card discarded this way": wherever the card
//!   went, if that's a public zone, not only in a graveyard (CR 400.7j, 701.17c).
//! * "Destroy all lands or all creatures. Creatures destroyed this way can't be
//!   regenerated.": the lands can be.
//! * "Choose target permanent ... Search that player's library for a card with the same
//!   name": the name of that permanent, not any name.
//! * "... return target creature to its owner's hand. If you win, you may put that creature
//!   on top of its owner's library instead.": whoever declines the option still returns it.
//! * "if none of those creatures attacked you", "if any of those creatures have power or
//!   toughness equal to the chosen number": also of one that has left the battlefield since
//!   (CR 608.2h-i).
//! * "exile this artifact, all creatures and planeswalkers with mana value less than or equal
//!   to the number of void counters on it": the counters are on the artifact, not on each
//!   creature.
//! * "All damage that would be dealt to target creature this turn by a source of your choice":
//!   that source's damage only.
//! * "If you do, choose a land you control. Then search your library for ... the chosen land,
//!   ..., then shuffle.": nothing is searched or shuffled if you don't.
//! * "You may cast that card ... if the spell's mana value is less than ...", "... if it's an
//!   instant or sorcery spell": the spell's, which an Adventure has though the creature card
//!   doesn't (CR 601.3e).
//! * "Exile target creature card from a graveyard. When you do, ... where X is the exiled
//!   card's toughness.": the card exiled this time, not also those exiled by earlier
//!   activations.
//! * "Choose a creature card and/or a land card from among them": one of them can be left.
//! * "If a white creature dies this way": white as it last existed on the battlefield, not
//!   as the card in the graveyard.
//! * "Create a Treasure token if .... Otherwise, you may pay {X}. When you do, ~ deals X damage
//!   to any target.": paying is what "you do" asks about, not creating the Treasure.
//! * "Each Skeleton you control has trample ... and gets +X/+0, where X is the number of other
//!   Skeletons you control.": other than that Skeleton, not than the enchantment.

use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s03_common::respond;
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 attacks P1 with a creature equipped with Short Sword while the named Equipment is on
/// a creature that stays home (`worn` false) or with the creature wearing it.
fn attacks_alone(equipment: &str, worn: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let home = t.battlefield(P0, "Hill Giant");
    let attacker = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Short Sword", attacker);
    attach_new(&mut t, P0, equipment, if worn { attacker } else { home });
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(attacker, Entity::Player(P1))], &[]);
    (t, attacker)
}

#[test]
fn equipped_creature_attacking_alone_is_the_one_this_equipment_is_attached_to() {
    cr!("301.5a", "301.5f", "506.5");
    ruling!(
        "Sigil of Valor",
        "A creature attacks alone if it's the only creature declared as an attacker during the declare attackers step"
    );
    // Bilbo's Ring: "Whenever equipped creature attacks alone, you draw a card and you lose
    // 1 life."
    for (worn, life) in [(true, 19), (false, 20)] {
        let (t, _) = attacks_alone("Bilbo's Ring", worn);
        assert_eq!(t.life(P0), life, "worn: {worn}");
        assert_eq!(t.hand_size(P0), (20 - life) as usize, "worn: {worn}");
    }
    // Sigil of Valor: "..., it gets +1/+1 until end of turn for each other creature you
    // control." Short Sword gives +1/+1 already.
    for (worn, pt) in [(true, (4, 4)), (false, (3, 3))] {
        let (t, attacker) = attacks_alone("Sigil of Valor", worn);
        assert_eq!(t.pt(attacker), pt, "worn: {worn}");
    }
    // Attacking with another creature that's then removed from combat isn't attacking alone.
    let mut t = TestGame::new(2);
    let other = t.battlefield(P0, "Hill Giant");
    let attacker = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Sigil of Valor", attacker);
    t.lands(P0, "Island", 1);
    let unsummon = t.hand(P0, "Unsummon");
    t.set_step(P0, Step::BeginningOfCombat);
    let p1 = Entity::Player(P1);
    t.attack(&[(attacker, p1), (other, p1)], &[]);
    t.cast(P0, unsummon).target(other).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant"));
    assert_eq!(t.pt(attacker), (2, 2));
}

#[test]
fn equipped_creature_becoming_blocked_is_the_one_this_equipment_is_attached_to() {
    cr!("301.5f", "509.3d");
    ruling!(
        "Infiltration Lens",
        "If the equipped creature becomes blocked by multiple creatures"
    );
    // "Whenever equipped creature becomes blocked by a creature, you may draw two cards."
    for (worn, cards) in [(true, 4), (false, 0)] {
        let mut t = TestGame::new(2);
        let home = t.battlefield(P0, "Hill Giant");
        let attacker = t.battlefield(P0, "Grizzly Bears");
        let blockers = [0, 1].map(|_| t.battlefield(P1, "Wall of Wood"));
        attach_new(&mut t, P0, "Short Sword", attacker);
        let on = if worn { attacker } else { home };
        attach_new(&mut t, P0, "Infiltration Lens", on);
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer_yes(P0, true).answer_yes(P0, true);
        t.attack(
            &[(attacker, Entity::Player(P1))],
            &blockers.map(|b| (b, attacker)),
        );
        assert_eq!(t.hand_size(P0), cards, "worn: {worn}");
    }
}

#[test]
fn enchanted_artifacts_abilities_are_those_of_the_one_this_aura_is_attached_to() {
    cr!("303.4b", "303.4m", "601.2f", "602.2b");
    // "Enchanted artifact's activated abilities cost {2} less to activate." Basalt
    // Monolith's "{3}: Untap this artifact" costs {1} under Power Artifact, and still {3}
    // when it's only under another Aura while Power Artifact is on another artifact.
    for on_monolith in [true, false] {
        let mut t = TestGame::new(2);
        let monolith = t.battlefield(P0, "Basalt Monolith");
        let other = t.battlefield(P0, "Ornithopter");
        attach_new(&mut t, P0, "Relic Ward", monolith);
        let on = if on_monolith { monolith } else { other };
        attach_new(&mut t, P0, "Power Artifact", on);
        t.lands(P0, "Island", 1);
        t.set_step(P0, Step::PrecombatMain);
        t.g.obj_mut(monolith).tapped = true;
        t.g.dirty = true;
        let r = t.activate(P0, monolith, 1, &[]);
        assert_eq!(r.is_ok(), on_monolith, "{r:?}");
    }
}

#[test]
fn sacrificing_enchanted_creature_is_sacrificing_the_one_this_aura_is_attached_to() {
    cr!("303.4m", "602.2b");
    ruling!("Betrothed of Fire", "no one can activate the last ability");
    // "Sacrifice enchanted creature: Creatures you control get +2/+0 until end of turn."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    attach_new(&mut t, P0, "Holy Strength", giant);
    let betrothed = attach_new(&mut t, P0, "Betrothed of Fire", bears);
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.activate(P0, betrothed, 1, &[]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert!(t.on_battlefield(giant));
    assert_eq!(t.pt(giant), (6, 5), "Holy Strength and the ability");
    // On an opponent's creature nobody can activate it, whatever else its controller has.
    let mut t = TestGame::new(2);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    attach_new(&mut t, P0, "Holy Strength", giant);
    let betrothed = attach_new(&mut t, P0, "Betrothed of Fire", theirs);
    t.set_step(P0, Step::PrecombatMain);
    assert!(t.activate(P0, betrothed, 1, &[]).is_err());
    t.g.turn.priority = Some(P1);
    assert!(t.activate(P1, betrothed, 1, &[]).is_err());
    assert!(t.on_battlefield(theirs));
}

/// An Aura of this text, as no supported card has it as an effect ("Last Voyage of the
/// _____" does, with name stickers).
fn leaving_sacrifices_enchanted_creature() -> CardDef {
    let def = CardDef::from_scryfall(&mtg_data::scryfall::ScryfallCard {
        name: "Test Aura".into(),
        layout: "normal".into(),
        mana_cost: Some("{B}".into()),
        type_line: Some("Enchantment — Aura".into()),
        oracle_text: Some(
            "Enchant creature\nWhen this Aura leaves the battlefield, sacrifice enchanted creature."
                .into(),
        ),
        ..Default::default()
    });
    assert!(def.is_fully_supported(), "{:?}", def.unsupported_text());
    def
}

#[test]
fn an_aura_sacrifices_the_creature_it_was_attached_to_if_its_controller_controls_it() {
    cr!("303.4m", "603.10a", "701.21a");
    for yours in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        attach_new(&mut t, P0, "Holy Strength", giant);
        let aura = t.custom(
            P0,
            leaving_sacrifices_enchanted_creature(),
            Zone::Battlefield,
        );
        assert!(t.g.attach(aura, Entity::Object(bears)));
        if !yours {
            give_control(&mut t, bears, P1);
        }
        t.lands(P0, "Plains", 2);
        let disenchant = t.hand(P0, "Disenchant");
        t.set_step(P0, Step::PrecombatMain);
        t.cast(P0, disenchant).target(aura).go();
        t.resolve_all();
        assert!(!t.on_battlefield(aura));
        assert_eq!(t.on_battlefield(bears), !yours, "yours: {yours}");
        assert!(t.on_battlefield(giant));
    }
}

#[test]
fn restrictions_on_enchanted_creatures_abilities_are_on_the_one_this_aura_is_attached_to() {
    cr!("303.4m", "601.2f", "602.2b", "602.5");
    // Serra Bestiary: "Enchanted creature can't attack or block, and its activated abilities
    // with {T} in their costs can't be activated." Oppressive Rays: "Activated abilities of
    // enchanted creature cost {3} more to activate." Llanowar Elves under another Aura can
    // still be tapped for mana.
    for (aura, mana) in [("Serra Bestiary", "{T}"), ("Oppressive Rays", "{3} more")] {
        for on_elves in [true, false] {
            let mut t = TestGame::new(2);
            let elves = t.battlefield(P0, "Llanowar Elves");
            let other = t.battlefield(P0, "Hill Giant");
            attach_new(&mut t, P0, "Holy Strength", elves);
            let on = if on_elves { elves } else { other };
            attach_new(&mut t, P0, aura, on);
            t.set_step(P0, Step::PrecombatMain);
            let r = t.activate(P0, elves, 0, &[]);
            assert_eq!(r.is_ok(), !on_elves, "{aura} ({mana}): {r:?}");
        }
    }
}

#[test]
fn strong_back_cheapens_equip_abilities_that_target_its_own_creature_only() {
    cr!("303.4m", "601.2f", "702.6a");
    ruling!(
        "Strong Back",
        "reduce only the amount of generic mana in equip abilities that target the enchanted creature"
    );
    for own in [true, false] {
        let mut t = TestGame::new(2);
        let strong = t.battlefield(P0, "Grizzly Bears");
        let holy = t.battlefield(P0, "Hill Giant");
        attach_new(&mut t, P0, "Strong Back", strong);
        attach_new(&mut t, P0, "Holy Strength", holy);
        // Equip {3}.
        let gear = t.battlefield(P0, "Vulshok Battlegear");
        t.set_step(P0, Step::PrecombatMain);
        let target = if own { strong } else { holy };
        let r = t.activate(P0, gear, 0, &[Entity::Object(target)]);
        assert_eq!(r.is_ok(), own, "{r:?}");
        t.resolve_all();
        // "Aura spells you cast that target enchanted creature cost {3} less to cast."
        // Animal Friend costs {1}{G}.
        t.lands(P0, "Forest", 1);
        let friend = t.hand(P0, "Animal Friend");
        let r = t.cast(P0, friend).target(target).try_go();
        assert_eq!(r.is_ok(), own, "{r:?}");
    }
}

#[test]
fn word_of_undoing_returns_any_creature_with_the_white_auras_you_own() {
    cr!("108.3", "115.1a", "400.3");
    // "Return target creature and all white Auras you own attached to it to their owners'
    // hands.": the creature may be an opponent's; of the Auras, only white ones its caster
    // owns go to a hand.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    attach_new(&mut t, P0, "Pacifism", bears);
    attach_new(&mut t, P0, "Unholy Strength", bears);
    attach_new(&mut t, P1, "Holy Strength", bears);
    t.lands(P0, "Island", 1);
    let word = t.hand(P0, "Word of Undoing");
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, word).target(bears).go();
    t.resolve_all();
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert!(t.in_hand(P0, "Pacifism"));
    assert!(t.in_graveyard(P0, "Unholy Strength"), "not white");
    assert!(t.in_graveyard(P1, "Holy Strength"), "not its caster's");
}

#[test]
fn vizier_of_deferment_leaves_a_creature_that_didnt_attack_alone_at_the_end_step() {
    cr!("400.7", "603.7c", "608.2c");
    ruling!(
        "Vizier of Deferment",
        "it will affect a creature only if that creature was declared as an attacker or blocker"
    );
    // "You may exile target creature if it attacked or blocked this turn. Return that card
    // ...": a creature that wasn't exiled isn't returned either, so it stays the same object.
    for (attacked, exile) in [(false, true), (true, false)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        if attacked {
            t.set_step(P1, Step::BeginningOfCombat);
            t.attack(&[(bears, Entity::Player(P0))], &[]);
        } else {
            t.set_step(P1, Step::PrecombatMain);
        }
        t.lands(P0, "Plains", 3);
        let vizier = t.hand(P0, "Vizier of Deferment");
        t.g.turn.priority = Some(P0);
        t.cast(P0, vizier).go();
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.answer_yes(P0, exile);
        t.resolve_all();
        assert!(t.on_battlefield(bears));
        t.advance_to(P1, Step::End);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Grizzly Bears"), vec![bears]);
    }
}

/// Phantasmal Mount's ability has resolved, targeting Grizzly Bears: "Target creature you
/// control with toughness 2 or less gets +1/+1 and gains flying until end of turn. When this
/// creature leaves the battlefield this turn, sacrifice that creature. When the creature
/// leaves the battlefield this turn, sacrifice this creature."
fn phantasmal_mount() -> (TestGame, ObjectId, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let mount = t.battlefield(P0, "Phantasmal Mount");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Island", 1);
    let unsummon = t.hand(P0, "Unsummon");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    activate_containing(&mut t, P0, mount, "toughness 2 or less").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 3));
    (t, mount, bears, unsummon)
}

#[test]
fn when_this_creature_leaves_that_creature_is_the_one_named_before() {
    cr!("400.7", "603.7c", "701.21a");
    // The Mount leaves: its controller sacrifices the Bears, and only them.
    let (mut t, mount, bears, unsummon) = phantasmal_mount();
    let giant = t.battlefield(P0, "Hill Giant");
    t.cast(P0, unsummon).target(mount).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Phantasmal Mount"));
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(!t.on_battlefield(bears));
    assert!(t.on_battlefield(giant));
    // Not if another player controls the Bears by then.
    let (mut t, mount, bears, unsummon) = phantasmal_mount();
    give_control(&mut t, bears, P1);
    t.cast(P0, unsummon).target(mount).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Phantasmal Mount"));
    assert!(t.on_battlefield(bears));
    // The Bears leave: the Mount is sacrificed.
    let (mut t, mount, bears, unsummon) = phantasmal_mount();
    t.cast(P0, unsummon).target(bears).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    assert!(t.in_graveyard(P0, "Phantasmal Mount"));
    assert!(!t.on_battlefield(mount));
    // Both only "this turn".
    let (mut t, mount, bears, unsummon) = phantasmal_mount();
    t.advance_to(P1, Step::PrecombatMain);
    t.g.turn.priority = Some(P0);
    t.cast(P0, unsummon).target(mount).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Phantasmal Mount"));
    assert!(t.on_battlefield(bears));
}

/// A game with P1's Rest in Peace ("If a card or token would be put into a graveyard from
/// anywhere, exile it instead."), the lands to cast anything, and this card in P0's hand. P0
/// takes the first object offered whenever asked to choose among some.
fn graveyards_are_exile(card: &str) -> (TestGame, ObjectId) {
    fn take_first(_g: &mtg_engine::game::Game, d: &Decision) -> Option<Answer> {
        match d {
            Decision::ChooseEntities { candidates, .. } => Some(Answer::Entities(
                candidates.iter().take(1).copied().collect(),
            )),
            _ => None,
        }
    }
    supported(card);
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rest in Peace");
    for land in ["Island", "Swamp", "Mountain", "Forest"] {
        t.lands(P0, land, 3);
    }
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, card);
    respond(&mut t, P0, take_first);
    (t, card)
}

#[test]
fn a_card_milled_into_exile_is_still_one_milled_this_way() {
    cr!("400.7j", "701.17c");
    // The rulings of Wasteful Harvest and Ravenous Gigamole say so of those cards
    // (`r_s11_mill.rs`, `r_p219_mill_replacements.rs`).
    // Zoological Study: "Mill five cards, then return a creature card milled this way to
    // your hand."
    let (mut t, study) = graveyards_are_exile("Monster Manual // Zoological Study");
    let top = ["Forest", "Hill Giant", "Shock", "Forest", "Shock"];
    stack_library(&mut t, P0, &top);
    t.cast(P0, study).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant"));
    assert_eq!(t.g.exile.len(), 5, "four milled cards and the Study itself");
    // Random Encounter: "Shuffle your library, then mill four cards. Put each creature card
    // milled this way onto the battlefield."
    let (mut t, encounter) = graveyards_are_exile("Random Encounter");
    t.g.players[0].library.clear();
    stack_library(
        &mut t,
        P0,
        &["Hill Giant", "Forest", "Grizzly Bears", "Shock"],
    );
    t.cast(P0, encounter).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    // Terra: "When Terra enters, mill five cards. Put up to one enchantment card milled this
    // way into your hand."
    let (mut t, terra) = graveyards_are_exile("Terra, Magical Adept // Esper Terra");
    let top = ["Forest", "Pacifism", "Shock", "Forest", "Shock"];
    stack_library(&mut t, P0, &top);
    t.cast(P0, terra).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Pacifism"));
    // The Cyber-Controller: "..., each opponent mills X cards. Put all creature cards milled
    // this way onto the battlefield face down under your control."
    let (mut t, controller) = graveyards_are_exile("The Cyber-Controller");
    let bears = stack_library(&mut t, P1, &["Grizzly Bears", "Forest"])[0];
    t.cast(P0, controller).x(2).go();
    t.resolve_all();
    let bears = t.g.current(bears);
    assert!(t.on_battlefield(bears));
    assert_eq!(t.obj_now(bears).controller, P0);
    assert!(t.obj_now(bears).face_down);
    // Grub's Command: "Target player mills five cards, then puts each Goblin card milled
    // this way into their hand."
    let (mut t, command) = graveyards_are_exile("Grub's Command");
    let giant = t.battlefield(P1, "Hill Giant");
    stack_library(
        &mut t,
        P1,
        &["Goblin Guide", "Forest", "Goblin Bushwhacker"],
    );
    t.cast(P0, command)
        .modes(&[2, 3])
        .target(giant)
        .target(P1)
        .go();
    t.resolve_all();
    assert!(t.in_hand(P1, "Goblin Guide") && t.in_hand(P1, "Goblin Bushwhacker"));
    // Vivien on the Hunt: "+1: Mill five cards, then put any number of creature cards milled
    // this way into your hand."
    let (mut t, _) = graveyards_are_exile("Vivien on the Hunt");
    let vivien = t.battlefield(P0, "Vivien on the Hunt");
    stack_library(&mut t, P0, &["Forest", "Hill Giant", "Shock"]);
    activate_containing(&mut t, P0, vivien, "Mill five cards").unwrap();
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant"));
    // Summons of Saruman: "Amass Orcs X. Mill X cards. You may cast an instant or sorcery
    // spell with mana value X or less from among them without paying its mana cost."
    let (mut t, summons) = graveyards_are_exile("Summons of Saruman");
    stack_library(&mut t, P0, &["Lava Spike"]);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.cast(P0, summons).x(1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn avatar_destiny_finds_a_creature_card_milled_into_exile() {
    cr!("400.7f", "400.7j", "701.17c");
    // "When enchanted creature dies, mill cards equal to its power. Return this card to its
    // owner's hand and up to one creature card milled this way to the battlefield under your
    // control." P1's Leyline of the Void: "If a card would be put into an opponent's
    // graveyard from anywhere, exile it instead." The enchanted creature is P1's card, so it
    // does die; the Aura is exiled, where the ability can't find it.
    supported("Avatar Destiny");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Leyline of the Void");
    let bears = t.battlefield(P1, "Grizzly Bears");
    give_control(&mut t, bears, P0);
    let aura = attach_new(&mut t, P0, "Avatar Destiny", bears);
    let angel = stack_library(&mut t, P0, &["Forest", "Serra Angel"])[1];
    t.lands(P0, "Swamp", 2);
    let blade = t.hand(P0, "Doom Blade");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose_moved(P0, &[Entity::Object(angel)]);
    t.cast(P0, blade).target(bears).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    let angel = t.g.current(angel);
    assert!(t.on_battlefield(angel), "{}", t.dump_log());
    assert_eq!(t.obj_now(angel).controller, P0);
    assert_eq!(t.zone(t.g.current(aura)), Zone::Exile);
}

#[test]
fn a_card_discarded_into_exile_is_still_one_discarded_this_way() {
    cr!("400.7j", "701.9a");
    // Mind Roots: "Target player discards two cards. Put up to one land card discarded this
    // way onto the battlefield tapped under your control."
    let (mut t, roots) = graveyards_are_exile("Mind Roots");
    let forest = t.hand(P1, "Forest");
    t.hand(P1, "Shock");
    t.cast(P0, roots).target(P1).go();
    t.resolve_all();
    let forest = t.g.current(forest);
    assert!(t.on_battlefield(forest));
    assert_eq!(t.obj_now(forest).controller, P0);
    assert!(t.obj_now(forest).tapped);
    assert!(t.in_exile("Shock"));
}

#[test]
fn a_card_milled_into_exile_wasnt_put_into_a_graveyard_this_way() {
    cr!("614.6", "701.17c");
    // Stitcher Geralf: "{2}{U}, {T}: Each player mills three cards. Exile up to two creature
    // cards put into graveyards this way. Create an X/X blue Zombie creature token, where X
    // is the total power of the cards exiled this way."
    for peace in [false, true] {
        let mut t = TestGame::new(2);
        if peace {
            t.battlefield(P1, "Rest in Peace");
        }
        let geralf = t.battlefield(P0, "Stitcher Geralf");
        t.lands(P0, "Island", 3);
        let giant = stack_library(&mut t, P0, &["Forest", "Hill Giant", "Shock"])[1];
        t.set_step(P0, Step::PrecombatMain);
        t.answer_choose_moved(P0, &[Entity::Object(giant)]);
        activate_containing(&mut t, P0, geralf, "mills three cards").unwrap();
        t.resolve_all();
        assert_eq!(t.zone(t.g.current(giant)), Zone::Exile, "peace: {peace}");
        let zombies = t.named_on_battlefield("Zombie Token");
        // A 0/0 token is put into the graveyard at once (here: ceases to exist).
        assert_eq!(zombies.len(), !peace as usize, "peace: {peace}");
        if let Some(z) = zombies.first() {
            assert_eq!(t.pt(*z), (3, 3));
        }
    }
}

#[test]
fn catastrophes_lands_can_be_regenerated_but_creatures_cant() {
    cr!("608.2c", "608.2d", "701.19c");
    ruling!(
        "Catastrophe",
        "You choose land or creatures when the spell resolves."
    );
    // "Destroy all lands or all creatures. Creatures destroyed this way can't be
    // regenerated." Seat of the Synod (an artifact land) has Welding Jar's regeneration
    // shield, Dryad Arbor (a land creature) and Hill Giant have Death Ward's.
    for lands in [true, false] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Plains", 8);
        let seat = t.battlefield(P0, "Seat of the Synod");
        let arbor = t.battlefield(P0, "Dryad Arbor");
        let giant = t.battlefield(P0, "Hill Giant");
        let jar = t.battlefield(P0, "Welding Jar");
        t.set_step(P0, Step::PrecombatMain);
        t.activate(P0, jar, 0, &[Entity::Object(seat)]).unwrap();
        t.resolve_all();
        for creature in [arbor, giant] {
            let ward = t.hand(P0, "Death Ward");
            t.cast(P0, ward).target(creature).go();
            t.resolve_all();
        }
        t.lands(P0, "Plains", 6);
        let catastrophe = t.hand(P0, "Catastrophe");
        t.answer(P0, DecisionKind::Option, Answer::Index(!lands as usize));
        t.cast(P0, catastrophe).go();
        t.resolve_all();
        assert!(!t.on_battlefield(arbor), "lands: {lands}");
        assert_eq!(t.on_battlefield(giant), lands);
        assert!(t.on_battlefield(seat), "lands: {lands}");
        assert_eq!(t.obj_now(seat).tapped, lands, "regenerated");
        assert_eq!(t.named_on_battlefield("Plains").is_empty(), lands);
    }
}

#[test]
fn a_card_with_the_same_name_is_one_named_like_the_permanent_chosen() {
    cr!("201.2a", "608.2c", "701.23a", "701.23b");
    // Mimeofacture: "Choose target permanent an opponent controls. Search that player's
    // library for a card with the same name and put it onto the battlefield under your
    // control. Then that player shuffles."
    supported("Mimeofacture");
    let mut t = TestGame::new(2);
    let chosen = t.battlefield(P1, "Grizzly Bears");
    let library = stack_library(&mut t, P1, &["Hill Giant", "Grizzly Bears", "Forest"]);
    let bears = library[1];
    t.lands(P0, "Island", 4);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "Mimeofacture");
    t.answer_choose_moved(P0, &[Entity::Object(bears)]);
    let before = t.asked().len();
    t.cast(P0, spell).target(chosen).go();
    t.resolve_all();
    let searched: Vec<Vec<Entity>> = (t.offered_since(before).into_iter())
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(searched, [vec![Entity::Object(bears)]]);
    let bears = t.g.current(bears);
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    assert_eq!(t.obj_now(bears).controller, P0);
}

/// "Return a creature card exiled with ~ to the battlefield under your control. Return each
/// other card exiled with ~ to its owner's hand.": the card chosen isn't one of the others, nor
/// when Containment Priest exiles it instead (a new object, not exiled with the land).
#[test]
fn each_other_card_exiled_with_it_leaves_out_the_one_chosen_before() {
    use crate::r_p151_common::{act, obj};
    cr!("406.7", "607.2a", "608.2c");
    supported("Northampton Farm");
    supported("Containment Priest");
    for priest in [false, true] {
        let mut t = TestGame::new(2);
        let farm = t.battlefield(P0, "Northampton Farm");
        let cards = ["Grizzly Bears", "Hill Giant", "Balduvian Bears"];
        let cards = cards.map(|c| t.battlefield(P0, c));
        t.lands(P0, "Wastes", 5);
        for c in cards {
            act(&mut t, P0, farm, "Exile target creature you own", &[obj(c)]).expect("exile");
            t.resolve_all();
            t.g.untap(farm);
        }
        if priest {
            t.battlefield(P1, "Containment Priest");
        }
        let chosen = t.g.current(cards[1]);
        t.answer_choose_moved(P0, &[Entity::Object(chosen)]);
        act(&mut t, P0, farm, "Return a creature card", &[]).expect("return");
        t.resolve_all();
        let chosen = t.g.current(chosen);
        assert_eq!(t.on_battlefield(chosen), !priest, "{}", t.dump_log());
        assert_eq!(t.g.obj(chosen).zone == Zone::Exile, priest);
        for other in [cards[0], cards[2]] {
            assert_eq!(t.zone(other), Zone::Hand(P0), "priest: {priest}");
        }
        assert_eq!(t.hand_size(P0), 2, "priest: {priest}");
    }
}

#[test]
fn declining_the_alternative_after_a_won_clash_does_the_original() {
    cr!("701.30d", "608.2c", "614.15");
    ruling!(
        "Whirlpool Whelm",
        "If you win the clash, you choose whether the creature goes to its owner's hand or the top of its owner's library."
    );
    // Whirlpool Whelm: "Clash with an opponent, then return target creature to its owner's
    // hand. If you win, you may put that creature on top of its owner's library instead."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 2);
        t.library_top(P0, "Colossal Dreadmaw");
        t.library_top(P1, "Forest");
        let bear = t.battlefield(P1, "Grizzly Bears");
        let whelm = t.hand(P0, "Whirlpool Whelm");
        t.cast(P0, whelm).target(bear).go();
        t.answer_yes(P0, false); // P0's clash card stays on top
        t.answer_yes(P1, false); // and P1's
        t.answer_yes(P0, on_top);
        t.resolve_all();
        let now = t.g.current(bear);
        if on_top {
            assert_eq!(t.g.player(P1).library.last(), Some(&now));
        } else {
            assert_eq!(t.zone(now), Zone::Hand(P1), "{}", t.dump_log());
        }
        // Either way each of them clashed once.
        let clashed = |e: &&Event| matches!(e, Event::Custom { name, .. } if name == "clash");
        assert_eq!(t.g.turn_events.iter().filter(clashed).count(), 2);
    }
}

#[test]
fn a_creature_that_attacked_you_did_so_even_if_it_has_left_since() {
    cr!("508.6", "608.2i");
    ruling!(
        "Firemane Commando",
        "once the ability triggers, it doesn't matter what happens to the attacking creatures in response"
    );
    // Firemane Commando: "Whenever another player attacks with two or more creatures, they
    // draw a card if none of those creatures attacked you."
    for (attacks_p0, dies) in [(true, false), (true, true), (false, true)] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Firemane Commando");
        let giant = t.battlefield(P1, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.advance_to(P1, Step::PrecombatMain);
        let hand = t.hand_size(P1);
        let second = if attacks_p0 { P0 } else { P2 };
        attack_with(
            &mut t,
            &[(giant, Entity::Player(P2)), (bears, Entity::Player(second))],
        );
        assert_eq!(t.stack_len(), 1);
        if dies {
            t.g.destroy(bears, None);
            t.settle();
            assert!(t.in_graveyard(P1, "Grizzly Bears"));
        }
        t.resolve_all();
        let drawn = t.hand_size(P1) - hand;
        assert_eq!(drawn, usize::from(!attacks_p0), "dies: {dies}");
    }
    // Those creatures, in that attack: what the Bears attacked earlier in the turn doesn't
    // matter.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Firemane Commando");
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P1, "Mountain", 4);
    t.advance_to(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(bears, Entity::Player(P0))]);
    t.advance_to(P1, Step::PostcombatMain);
    let again = t.hand(P1, "Relentless Assault");
    t.cast(P1, again).go();
    t.resolve_all();
    let hand = t.hand_size(P1);
    t.advance_to(P1, Step::BeginningOfCombat);
    let p2 = Entity::Player(P2);
    attack_with(&mut t, &[(giant, p2), (bears, p2)]);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 1);
}

#[test]
fn an_attacker_that_has_died_counts_as_it_last_existed() {
    cr!("603.4", "608.2h");
    ruling!(
        "Squall, Gunblade Duelist",
        "If any of those creatures have left the battlefield since the first time the ability checked their power and toughness, use their power and toughness as they last existed on the battlefield."
    );
    // Squall, Gunblade Duelist (3/2): "Whenever one or more creatures attack one of your
    // opponents, if any of those creatures have power or toughness equal to the chosen
    // number, Squall deals damage equal to its power to defending player."
    for grows in [false, true] {
        for dies in [false, true] {
            let mut t = TestGame::new(2);
            let squall = t.battlefield(P0, "Squall, Gunblade Duelist");
            t.g.objects[squall.0 as usize].choices.number = Some(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.advance_to(P0, Step::PrecombatMain);
            attack_with(&mut t, &[(bears, Entity::Player(P1))]);
            assert_eq!(t.stack_len(), 1);
            if grows {
                t.g.add_counters(Entity::Object(bears), counters::PLUS1, 1, None);
                t.settle();
            }
            if dies {
                t.g.destroy(bears, None);
                t.settle();
            }
            t.resolve_all();
            let life = if grows { 20 } else { 17 };
            assert_eq!(t.life(P1), life, "grows: {grows}, dies: {dies}");
        }
    }
}

#[test]
fn creatures_are_compared_with_the_void_counters_on_the_sphere() {
    cr!("608.2h");
    supported("Sphere of Annihilation");
    // Sphere of Annihilation ({X}{B}): "At the beginning of your upkeep, exile this artifact,
    // all creatures and planeswalkers with mana value less than or equal to the number of
    // void counters on it, and all creature and planeswalker cards in graveyards with mana
    // value less than or equal to the number of void counters on it."
    for left in [false, true] {
        let mut t = TestGame::new(2);
        let sphere = t.battlefield(P0, "Sphere of Annihilation");
        t.g.add_counters(Entity::Object(sphere), "void", 2, None);
        let exiled = [
            t.battlefield(P0, "Elvish Mystic"),
            t.battlefield(P1, "Grizzly Bears"),
            t.graveyard(P0, "Grizzly Bears"),
            t.graveyard(P1, "Elvish Mystic"),
        ];
        let stay = [
            t.battlefield(P1, "Centaur Courser"),
            t.battlefield(P0, "Jace, the Mind Sculptor"),
            t.battlefield(P1, "Sol Ring"),
            t.graveyard(P1, "Centaur Courser"),
            t.graveyard(P1, "Shock"),
        ];
        // How many counters a creature has itself doesn't matter.
        t.g.add_counters(Entity::Object(stay[0]), "void", 3, None);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if left {
            // As many as it had as it last existed on the battlefield.
            t.g.destroy(sphere, None);
            t.settle();
        }
        t.resolve_all();
        let zone = |id| t.g.obj(t.g.current(id)).zone;
        assert_eq!(zone(sphere) == Zone::Exile, !left);
        for id in exiled {
            assert_eq!(zone(id), Zone::Exile, "{}", t.dump_log());
        }
        for id in stay {
            assert_ne!(zone(id), Zone::Exile, "{}", t.dump_log());
        }
    }
}

#[test]
fn only_the_chosen_sources_damage_is_redirected() {
    cr!("609.7a", "614.9");
    // Oracle's Attendants (1/5): "{T}: All damage that would be dealt to target creature this
    // turn by a source of your choice is dealt to this creature instead."
    let mut t = TestGame::new(2);
    let attendants = t.battlefield(P0, "Oracle's Attendants");
    let courser = t.battlefield(P0, "Centaur Courser");
    let [chosen, other] = [0, 1].map(|_| t.battlefield(P1, "Prodigal Sorcerer"));
    t.answer_choose(P0, &[Entity::Object(chosen)]);
    t.activate(P0, attendants, 0, &[Entity::Object(courser)])
        .unwrap();
    t.resolve_all();
    let marked = |t: &TestGame| [courser, attendants].map(|c| t.obj_now(c).damage);
    // All of the chosen source's damage, and none of the other one's.
    for (source, after) in [(chosen, [0, 1]), (other, [1, 1]), (chosen, [1, 2])] {
        t.activate(P1, source, 0, &[Entity::Object(courser)])
            .unwrap();
        t.resolve_all();
        assert_eq!(marked(&t), after, "{}", t.dump_log());
        t.g.untap(source);
    }
}

#[test]
fn what_is_done_with_a_land_chosen_if_you_do_isnt_done_otherwise() {
    cr!("608.2c", "701.23a", "701.24a");
    // Canoptek Wraith (2/1, can't be blocked): "When this creature deals combat damage to a
    // player, you may pay {3} and sacrifice it. If you do, choose a land you control. Then
    // search your library for up to two basic land cards which have the same name as the
    // chosen land, put them onto the battlefield tapped, then shuffle."
    for pays in [true, false] {
        let mut t = TestGame::new(2);
        let wraith = t.battlefield(P0, "Canoptek Wraith");
        let island = t.battlefield(P0, "Island");
        t.lands(P0, "Plains", 3);
        t.library_top(P0, "Island");
        t.answer_yes(P0, pays);
        t.answer_choose(P0, &[Entity::Object(island)]);
        t.set_step(P0, Step::BeginningOfCombat);
        t.attack(&[(wraith, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert_eq!(t.life(P1), 18);
        assert_eq!(t.in_graveyard(P0, "Canoptek Wraith"), pays);
        assert_eq!(
            t.named_on_battlefield("Island").len(),
            1 + usize::from(pays)
        );
        let shuffled = |e: &&Event| matches!(e, Event::Shuffled { player } if *player == P0);
        let shuffles = t.g.turn_events.iter().filter(shuffled).count();
        assert_eq!(shuffles, usize::from(pays), "{}", t.dump_log());
    }
}

/// The spells P0 casts as the effect of `card` finds `found` on top of a library, saying yes
/// to every offer.
fn cast_when_found(card: &str, found: &str) -> Vec<String> {
    supported(card);
    let mut t = TestGame::new(2);
    let owner = if card == "Rashmi and Ragavan" { P1 } else { P0 };
    let found = t.library_top(owner, found);
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    let first_spell = |t: &mut TestGame, spell: &str| {
        t.set_step(P0, Step::PrecombatMain);
        let spell = t.hand(P0, spell);
        t.cast(P0, spell).go()
    };
    match card {
        "Solstice Revelations" => {
            t.lands(P0, "Mountain", 3);
            first_spell(&mut t, card);
        }
        "Rashmi, Eternities Crafter" => {
            t.battlefield(P0, card);
            t.lands(P0, "Forest", 3);
            first_spell(&mut t, "Centaur Courser");
        }
        // With the Treasure, three artifacts.
        "Rashmi and Ragavan" => {
            t.battlefield(P0, card);
            t.battlefield(P0, "Welding Jar");
            t.battlefield(P0, "Welding Jar");
            first_spell(&mut t, "Ornithopter");
        }
        "Bre of Clan Stoutarm" => {
            t.battlefield(P0, card);
            t.set_step(P0, Step::PostcombatMain);
            t.g.gain_life(P0, 2);
            t.advance_to(P0, Step::End);
        }
        "Beseech the Mirror" => {
            t.lands(P0, "Swamp", 4);
            let jar = t.battlefield(P0, "Welding Jar");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
            t.answer_choose(P0, &[Entity::Object(jar)]);
            t.answer_choose(P0, &[Entity::Object(found)]);
            first_spell(&mut t, card);
        }
        _ => {
            t.battlefield(P0, card);
            t.set_step(P0, Step::Untap);
            t.advance_to(P0, Step::Upkeep);
        }
    }
    let before = t.g.history.spells_cast.len();
    t.resolve_all();
    let cast = t.g.history.spells_cast[before..].iter();
    cast.map(|(p, s)| {
        assert_eq!(*p, P0);
        t.g.obj(*s).chars.name.to_string()
    })
    .collect()
}

#[test]
fn a_card_is_cast_as_the_spell_with_the_quality_asked_for() {
    cr!("601.3e", "608.2g", "716.3a");
    ruling!(
        "Bonecrusher Giant // Stomp",
        "If you cast an adventurer card as an Adventure, use only its alternative characteristics to determine whether it's legal to cast that spell."
    );
    // {2}{R} // {1}{R}, {1}{U} // {3}{U} and {4}{W} // {2}{W}.
    const GIANT: &str = "Bonecrusher Giant // Stomp";
    const FAE: &str = "Fae of Wishes // Granted";
    const UNICORN: &str = "Lonesome Unicorn // Rider in Need";
    // "... if the spell's mana value is less than the number of Mountains you control", "...
    // if it's a spell with lesser mana value" (than the spell cast), "... less than the number
    // of artifacts you control": less than 3 each time; "... less than or equal to the amount
    // of life you gained this turn": 2.
    for card in [
        "Solstice Revelations",
        "Rashmi, Eternities Crafter",
        "Rashmi and Ragavan",
        "Bre of Clan Stoutarm",
    ] {
        assert_eq!(cast_when_found(card, GIANT), ["Stomp"], "{card}");
        assert_eq!(cast_when_found(card, FAE), ["Fae of Wishes"], "{card}");
        assert!(
            cast_when_found(card, "Centaur Courser").is_empty(),
            "{card}"
        );
    }
    // "... if that spell's mana value is 4 or less."
    let card = "Beseech the Mirror";
    assert_eq!(cast_when_found(card, UNICORN), ["Rider in Need"]);
    assert!(cast_when_found(card, "Serra Angel").is_empty());
    // "You may cast it ... if it's an instant or sorcery spell."
    let card = "Galvanoth";
    assert_eq!(cast_when_found(card, GIANT), ["Stomp"]);
    assert_eq!(cast_when_found(card, FAE), ["Granted"]);
    assert!(cast_when_found(card, "Ornithopter").is_empty());
}

/// "The exiled card", asked for a value or a type: the one this resolution exiled.
#[test]
fn the_exiled_card_isnt_one_exiled_by_an_earlier_resolution() {
    cr!("400.7j", "603.12", "608.2h");
    interp!("the-card-an-ability-exiled-this-time");
    // Venom, Deadly Devourer: "{3}: Exile target creature card from a graveyard. When you do,
    // put X +1/+1 counters on target Symbiote, where X is the exiled card's toughness."
    supported("Venom, Deadly Devourer");
    let mut t = TestGame::new(2);
    let venom = t.battlefield(P0, "Venom, Deadly Devourer");
    t.lands(P0, "Swamp", 9);
    t.lands(P1, "Plains", 1);
    let mut counters = 0;
    for (name, toughness) in [("Hill Giant", 3), ("Grizzly Bears", 2), ("Serra Angel", 4)] {
        let card = t.graveyard(P1, name);
        t.activate(P0, venom, 0, &[Entity::Object(card)]).unwrap();
        t.resolve();
        assert_eq!(t.stack_len(), 1, "the reflexive ability");
        if name == "Serra Angel" {
            // It has left exile by then: as it last existed.
            let pull = t.hand(P1, "Pull from Eternity");
            let angel = t.g.current(card);
            t.cast(P1, pull).target(angel).go();
            t.resolve();
            assert!(t.in_graveyard(P1, "Serra Angel"));
        }
        t.resolve_all();
        counters += toughness;
        assert_eq!(t.counters(venom, counters::PLUS1), counters, "{name}");
    }

    // Cemetery Desecrator: "When this creature enters or dies, exile another card from a
    // graveyard. When you do, choose one — • Remove X counters from target permanent, where X
    // is the mana value of the exiled card. • Target creature an opponent controls gets -X/-X
    // until end of turn, where X is the mana value of the exiled card."
    supported("Cemetery Desecrator");
    let mut t = TestGame::new(2);
    let [giant, bears] = ["Hill Giant", "Grizzly Bears"].map(|c| t.graveyard(P1, c));
    let dreadmaw = t.battlefield(P1, "Colossal Dreadmaw");
    let exile_and_choose = |t: &mut TestGame, card, mode| {
        t.answer_choose(P0, &[Entity::Object(card)]);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![mode]));
        t.answer_targets(P0, &[Entity::Object(dreadmaw)]);
    };
    exile_and_choose(&mut t, giant, 0);
    let desecrator = t.enter(P0, "Cemetery Desecrator");
    t.resolve_all();
    exile_and_choose(&mut t, bears, 1);
    t.g.destroy(desecrator, None);
    t.resolve_all();
    assert_eq!(t.pt(dreadmaw), (4, 4), "{}", t.dump_log());

    // Resplendent Marshal: "When this creature enters or dies, you may exile another creature
    // card from your graveyard. When you do, put a +1/+1 counter on each creature you control
    // other than this creature that shares a creature type with the exiled card."
    supported("Resplendent Marshal");
    let mut t = TestGame::new(2);
    let [angel, bear] = ["Serra Angel", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
    let cards = ["Baneslayer Angel", "Runeclaw Bear"].map(|c| t.graveyard(P0, c));
    let exile = |t: &mut TestGame, card| {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(card)]);
    };
    exile(&mut t, cards[0]);
    let marshal = t.enter(P0, "Resplendent Marshal");
    t.resolve_all();
    exile(&mut t, cards[1]);
    t.g.destroy(marshal, None);
    t.resolve_all();
    for creature in [angel, bear] {
        assert_eq!(t.counters(creature, counters::PLUS1), 1, "{}", t.dump_log());
    }
}

/// "You may cast the exiled card": not one P0 declined to cast at an earlier resolution.
#[test]
fn a_card_exiled_and_not_cast_isnt_offered_again_later() {
    cr!("400.7j", "608.2g");
    interp!("the-card-an-ability-exiled-this-time");
    /// Whether P0 was offered to cast `name`, now `card`, since the log was `from` long.
    fn offered(t: &TestGame, from: usize, name: &str, card: ObjectId) -> bool {
        let card = Entity::Object(t.g.current(card));
        t.offered_since(from).iter().any(|(_, d)| match d {
            Decision::YesNo { prompt, .. } => prompt.contains(&format!("Cast {name} ")),
            Decision::ChooseEntities { candidates, .. } => candidates.contains(&card),
            _ => false,
        })
    }
    for source in [
        "Keldon Flamesage",
        "The Key to the Vault",
        "Rashmi and Ragavan",
    ] {
        supported(source);
        let mut t = TestGame::new(2);
        let rashmi = source == "Rashmi and Ragavan";
        let permanent = t.battlefield(P0, source);
        // With its Treasure, two artifacts, then three.
        t.battlefield(P0, "Welding Jar");
        let attacker = match source {
            "The Key to the Vault" => {
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.g.attach(permanent, Entity::Object(bears));
                bears
            }
            _ => permanent,
        };
        let mut exiled = Vec::new();
        for (name, cast) in [("Shock", false), ("Lightning Bolt", true)] {
            t.set_step(P0, Step::PrecombatMain);
            let card = t.library_top(if rashmi { P1 } else { P0 }, name);
            exiled.push(card);
            let from = t.asked().len();
            let one = [Entity::Player(P1)];
            if rashmi {
                let first = t.hand(P0, "Ornithopter");
                t.answer_targets(P0, &one);
                t.answer_yes(P0, cast).answer_targets(P0, &one);
                t.cast(P0, first).go();
            } else {
                t.answer_choose(P0, &[Entity::Object(card)]);
                t.answer_yes(P0, cast).answer_targets(P0, &one);
                t.attack(&[(attacker, Entity::Player(P1))], &[]);
            }
            t.resolve_all();
            assert!(offered(&t, from, name, card), "{source}: {name}");
            assert_eq!(t.g.obj(t.g.current(card)).zone == Zone::Exile, !cast);
            if cast {
                assert!(!offered(&t, from, "Shock", exiled[0]), "{source}");
                assert!(t.in_exile("Shock"), "{source}");
            }
            t.clear_answers();
            t.set_step(P1, Step::End);
            t.advance_to(P0, Step::Upkeep);
        }
    }

    // Duelist's Flame gives a creature such an ability: with double strike it triggers twice.
    supported("Duelist's Flame");
    let mut t = TestGame::new(2);
    let ace = t.battlefield(P0, "Fencing Ace");
    let wall = t.battlefield(P1, "Wall of Wood");
    t.lands(P0, "Mountain", 5);
    let cards = stack_library(&mut t, P0, &["Shock", "Lightning Bolt"]);
    attack_with(&mut t, &[(ace, Entity::Player(P1))]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(wall, ace)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    let flame = t.hand(P0, "Duelist's Flame");
    t.cast(P0, flame).x(3).target(ace).go();
    t.resolve_all();
    for (card, cast) in [(cards[0], false), (cards[1], true)] {
        t.answer_choose(P0, &[Entity::Object(card)]);
        t.answer_yes(P0, cast);
    }
    t.answer_targets(P0, &[Entity::Player(P1)]);
    // 1 and 4 combat damage, and 3 from the Bolt.
    t.advance_to(P0, Step::FirstStrikeDamage);
    t.resolve_all();
    assert!(t.in_exile("Shock"), "{}", t.dump_log());
    let from = t.asked().len();
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 12, "{}", t.dump_log());
    assert!(offered(&t, from, "Lightning Bolt", cards[1]));
    assert!(!offered(&t, from, "Shock", cards[0]));
    assert!(t.in_exile("Shock"));
}

/// "Exile a spell you control: ... a card with mana value equal to 1 plus the exiled spell's
/// mana value": the spell exiled for this activation.
#[test]
fn synthesis_pod_counts_the_spell_exiled_for_this_activation_only() {
    cr!("400.7j", "602.2b");
    interp!("token-copy-of-a-card-the-cost-exiled");
    ruling!(
        "Synthesis Pod",
        "The spell you exiled as part of the cost to activate Synthesis Pod's ability will remain in exile."
    );
    supported("Synthesis Pod");
    let mut t = TestGame::new(2);
    let pod = t.battlefield(P0, "Synthesis Pod");
    t.lands(P0, "Forest", 6);
    t.lands(P0, "Island", 2);
    for _ in 0..2 {
        // Mana values 6, 3, 4 and 2.
        let library = [
            "Craw Wurm",
            "Centaur Courser",
            "Hill Giant",
            "Grizzly Bears",
        ];
        let library = stack_library(&mut t, P1, &library);
        let mystic = t.hand(P0, "Elvish Mystic");
        let mystic = t.cast(P0, mystic).go();
        t.answer_choose(P0, &[Entity::Object(mystic)]);
        t.answer_yes(P0, true);
        t.activate(P0, pod, 0, &[Entity::Player(P1)]).unwrap();
        t.resolve_all();
        let bears = t.obj_now(library[3]);
        assert_eq!((bears.zone, bears.controller), (Zone::Battlefield, P0));
        assert!(t.in_exile("Elvish Mystic"));
        t.g.untap(pod);
    }
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 2);
}

/// "Return the exiled card to the battlefield under its owner's control at the beginning of
/// the next end step.": not also one left in exile because that delayed trigger was countered.
#[test]
fn identity_thief_returns_the_card_exiled_by_this_attack_only() {
    cr!("400.7j", "603.7c");
    interp!("the-card-an-ability-exiled-this-time");
    supported("Identity Thief");
    let mut t = TestGame::new(2);
    let thief = t.battlefield(P0, "Identity Thief");
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P1, c));
    t.lands(P1, "Island", 1);
    for (target, countered) in [(bears, true), (giant, false)] {
        t.set_step(P0, Step::PrecombatMain);
        t.answer_targets(P0, &[Entity::Object(target)]);
        t.answer_yes(P0, true);
        attack_with(&mut t, &[(thief, Entity::Player(P1))]);
        t.resolve_all();
        assert_eq!(t.zone(t.g.current(target)), Zone::Exile);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if countered {
            let stifle = t.hand(P1, "Stifle");
            let trigger = *t.g.stack.last().expect("the delayed trigger");
            t.cast(P1, stifle).target(trigger).go();
        }
        t.resolve_all();
        let zone = t.zone(t.g.current(target));
        assert_eq!(zone == Zone::Battlefield, !countered, "{}", t.dump_log());
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
    }
    assert!(t.in_exile("Grizzly Bears"), "{}", t.dump_log());
}

#[test]
fn a_creature_card_and_or_a_land_card_can_be_only_one_of_them() {
    cr!("608.2c", "608.2d");
    // Green Sun's Twilight: "Reveal the top X plus one cards of your library. Choose a creature
    // card and/or a land card from among them. Put those cards into your hand and the rest on
    // the bottom of your library in a random order."
    supported("Green Sun's Twilight");
    for (bears, island) in [(true, false), (false, true), (true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 3);
        let library = stack_library(&mut t, P0, &["Shock", "Grizzly Bears", "Island"]);
        let chosen = [(library[1], bears), (library[2], island)];
        let chosen = chosen.into_iter().filter(|c| c.1);
        let chosen: Vec<Entity> = chosen.map(|c| Entity::Object(c.0)).collect();
        let spell = t.hand(P0, "Green Sun's Twilight");
        t.answer_choose(P0, &chosen);
        t.cast(P0, spell).x(2).go();
        t.resolve_all();
        let taken = [t.in_hand(P0, "Grizzly Bears"), t.in_hand(P0, "Island")];
        if chosen.is_empty() {
            // At least one.
            assert_eq!(t.hand_size(P0), 1, "{taken:?}");
        } else {
            assert_eq!(taken, [bears, island]);
        }
        assert!(!t.in_hand(P0, "Shock"));
    }
}

#[test]
fn a_white_creature_dies_if_it_was_white_on_the_battlefield() {
    cr!("608.2h", "700.4");
    // Cinder Cloud: "Destroy target creature. If a white creature dies this way, Cinder Cloud
    // deals damage to that creature's controller equal to the creature's power."
    supported("Cinder Cloud");
    let cloud = |t: &mut TestGame, target: ObjectId| {
        t.lands(P0, "Mountain", 5);
        let spell = t.hand(P0, "Cinder Cloud");
        t.cast(P0, spell).target(target).go();
        t.resolve();
        assert!(!t.on_battlefield(target));
        t.life(P1)
    };
    // A 4/4 white and blue creature whose card is a colorless land.
    let mut t = TestGame::new(2);
    let colonnade = t.battlefield(P1, "Celestial Colonnade");
    t.lands(P1, "Plains", 5);
    t.lands(P1, "Island", 1);
    activate_containing(&mut t, P1, colonnade, "becomes a 4/4").unwrap();
    t.resolve();
    assert_eq!(cloud(&mut t, colonnade), 16);
    // A white card that was a blue creature.
    let mut t = TestGame::new(2);
    let lions = t.battlefield(P1, "Savannah Lions");
    t.lands(P0, "Island", 1);
    let wisps = t.hand(P0, "Cerulean Wisps");
    t.cast(P0, wisps).target(lions).go();
    t.resolve();
    assert_eq!(cloud(&mut t, lions), 20);
}

#[test]
fn when_you_do_after_otherwise_you_may_is_about_that_payment() {
    cr!("603.12", "608.2c");
    // Rose Room Treasurer: "Whenever another creature you control enters, create a Treasure
    // token if this is the first or second time this ability has resolved this turn.
    // Otherwise, you may pay {X}. When you do, Rose Room Treasurer deals X damage to any
    // target."
    supported("Rose Room Treasurer");
    for pays in [true, false] {
        let mut t = TestGame::new(2);
        t.advance_to(P0, Step::PrecombatMain);
        t.battlefield(P0, "Rose Room Treasurer");
        for treasures in 1..=2 {
            t.enter(P0, "Grizzly Bears");
            t.resolve();
            assert_eq!(t.named_on_battlefield("Treasure Token").len(), treasures);
            // Nothing triggered as the Treasure was created.
            assert!(t.g.stack.is_empty(), "{}", t.dump_log());
        }
        t.lands(P0, "Mountain", 2);
        t.enter(P0, "Grizzly Bears");
        t.answer_yes(P0, pays);
        if pays {
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            t.answer_targets(P0, &[Entity::Player(P1)]);
        }
        t.resolve();
        assert_eq!(t.g.stack.len(), usize::from(pays), "{}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.life(P1), if pays { 18 } else { 20 });
        assert_eq!(t.named_on_battlefield("Treasure Token").len(), 2);
    }
}

#[test]
fn each_skeleton_counts_the_others_not_itself() {
    cr!("611.3a", "613.4c");
    // Skeletal Swarming: "Each Skeleton you control has trample, attacks each combat if able,
    // and gets +X/+0, where X is the number of other Skeletons you control."
    supported("Skeletal Swarming");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Skeletal Swarming");
    let theirs = t.battlefield(P1, "Drudge Skeletons");
    let mut mine = vec![];
    for others in 0..3 {
        mine.push(t.battlefield(P0, "Drudge Skeletons"));
        t.settle();
        for skeleton in &mine {
            assert_eq!(t.pt(*skeleton), (1 + others, 1), "{others} others");
        }
    }
    assert_eq!(t.pt(theirs), (1, 1));
}
