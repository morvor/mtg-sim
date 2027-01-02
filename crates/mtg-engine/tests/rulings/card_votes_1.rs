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

use crate::r_s01_common::{stack_library, supported};
use crate::r_s03_common::respond;
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use mtg_engine::decision::{Answer, Decision};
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
