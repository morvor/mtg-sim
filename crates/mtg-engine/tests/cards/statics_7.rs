//! cards7-statics: static abilities, "enters with" and replacement effects
//! (`oracle/patterns/statics_7.rs`), each card played.

use super::structure_seed_common::supported;
use mtg_engine::ability::AbilityKind;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::oracle::{self, CompileContext};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use smol_str::SmolStr;
use std::sync::Arc;

const P1P1: &str = "+1/+1";

fn custom_card(name: &str, type_line: &str, pt: Option<(i32, i32)>, text: &str) -> CardDef {
    let tl = TypeLine::parse(type_line);
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    CardDef::custom(Characteristics {
        name: SmolStr::new(name),
        mana_cost: mtg_engine::mana::ManaCost::parse("{B}"),
        card_types: tl.card_types,
        subtypes: tl.subtypes.into_iter().collect(),
        abilities: compiled.abilities,
        power: pt.map(|x| x.0),
        toughness: pt.map(|x| x.1),
        rules_text: Arc::from(text),
        ..Default::default()
    })
}

/// Casts `name` from `p`'s hand with plenty of mana of every color, and resolves it.
fn cast_from_hand(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    rich(t, p);
    let c = t.hand(p, name);
    let id = t.cast(p, c).go();
    t.resolve_all();
    t.g.current(id)
}

fn cast_at(t: &mut TestGame, p: PlayerId, name: &str, target: impl Into<Entity>) {
    rich(t, p);
    let c = t.hand(p, name);
    t.cast(p, c).target(target).go();
    t.resolve_all();
}

fn rich(t: &mut TestGame, p: PlayerId) {
    for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(p, l, 3);
    }
}

fn hits(t: &mut TestGame, victim: ObjectId) {
    cast_at(t, P1, "Lightning Bolt", victim);
}

/// What `id` is attacking.
fn attacked_by(t: &TestGame, id: ObjectId) -> Option<Entity> {
    t.g.combat.as_ref().and_then(|c| c.attack_target(id))
}

/// Declares attackers and stops in the declare attackers step.
fn declare(t: &mut TestGame, attackers: &[(ObjectId, Entity)]) {
    super::structure_seed_common::declare(t, attackers);
    t.advance_to_step(Step::DeclareAttackers);
}

// --- Counters -------------------------------------------------------------------------

#[test]
fn dr_mbenga_doubles_each_kind_of_counter() {
    cr!("122.6", "122.6a", "614.1a", "614.16", "702.11b");
    ruling!(
        "Dr. Joseph M'Benga",
        "If the effect doesn't specify a player, the object's controller puts those counters on it."
    );
    supported("Dr. Joseph M'Benga");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dr. Joseph M'Benga");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Hill Giant");
    // Your own effect: two instead of one, and the counter gives it hexproof.
    cast_at(&mut t, P0, "Battlegrowth", bears);
    assert_eq!(t.counters(bears, P1P1), 2);
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Hexproof));
    // On another player's creature: not doubled.
    cast_at(&mut t, P0, "Battlegrowth", theirs);
    assert_eq!(t.counters(theirs, P1P1), 1);
    // Another player putting counters on yours: "if you would put".
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dr. Joseph M'Benga");
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_at(&mut t, P1, "Battlegrowth", bears);
    assert_eq!(t.counters(bears, P1P1), 1);
    // Entering with counters: you put them on it.
    let hydra = t.enter(P0, "Triskelion");
    assert_eq!(t.counters(hydra, P1P1), 6);
    // An artifact that isn't a creature.
    let sphere = t.enter(P0, "Serrated Arrows");
    assert_eq!(t.counters(sphere, "arrowhead"), 3);
}

#[test]
fn dr_mbenga_with_another_modification_you_choose_the_order() {
    cr!("616.1", "616.1e");
    ruling!(
        "Dr. Joseph M'Benga",
        "you choose the order to apply those effects, no matter who controls the sources of those effects."
    );
    // Hardened Scales: (1 + 1) x 2 or 1 x 2 + 1.
    let mut seen = Vec::new();
    for first in [0usize, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Dr. Joseph M'Benga");
        t.battlefield(P0, "Hardened Scales");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        cast_at(&mut t, P0, "Battlegrowth", bears);
        seen.push(t.counters(bears, P1P1));
    }
    seen.sort();
    assert_eq!(seen, [3, 4]);
}

#[test]
fn la_forge_doubles_charge_counters_on_your_artifacts() {
    cr!("122.6a", "616.1", "702.184a");
    ruling!(
        "Lt. Cmdr. Geordi La Forge",
        "If the effect doesn't specify a player, the object's controller puts those counters on it."
    );
    ruling!(
        "Lt. Cmdr. Geordi La Forge",
        "you choose the order to apply those effects, no matter who controls the sources of those effects."
    );
    supported("Lt. Cmdr. Geordi La Forge");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lt. Cmdr. Geordi La Forge");
    let ship = t.battlefield(P0, "Wurmwall Sweeper");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[bears.into()]);
    t.activate(P0, ship, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(ship, "charge"), 4);
    // It enters with charge counters: you put them on it.
    let core = t.enter(P0, "Darksteel Reactor");
    assert_eq!(t.counters(core, "charge"), 0);
    let bankbuster = t.enter(P0, "Reckoner Bankbuster");
    assert_eq!(t.counters(bankbuster, "charge"), 6);
    let theirs = t.enter(P1, "Reckoner Bankbuster");
    assert_eq!(t.counters(theirs, "charge"), 3);
    // Other counters, and +1/+1 counters on an artifact creature.
    let arrows = t.enter(P0, "Serrated Arrows");
    assert_eq!(t.counters(arrows, "arrowhead"), 3);
    let triskelion = t.enter(P0, "Triskelion");
    assert_eq!(t.counters(triskelion, P1P1), 3);
}

// --- Entering --------------------------------------------------------------------------

#[test]
fn zefram_cochrane_gives_spacecraft_two_charge_counters() {
    cr!("614.1c", "614.12", "205.3g");
    ruling!(
        "Zefram Cochrane, Warp Pioneer",
        "You pay all costs and follow all timing rules for spells cast from the top of your library this way."
    );
    supported("Zefram Cochrane, Warp Pioneer");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zefram Cochrane, Warp Pioneer");
    // Cast from the top of the library.
    let top = t.library_top(P0, "Wurmwall Sweeper");
    rich(&mut t, P0);
    t.cast(P0, top).go();
    t.resolve_all();
    let ship = t.named_on_battlefield("Wurmwall Sweeper")[0];
    assert_eq!(t.counters(ship, "charge"), 2);
    // Only once each turn.
    let next = t.library_top(P0, "Sol Ring");
    assert!(t.cast(P0, next).try_go().is_err());
    // Another artifact, and an opponent's Spacecraft.
    let ring = t.enter(P0, "Sol Ring");
    assert_eq!(t.counters(ring, "charge"), 0);
    let theirs = t.enter(P1, "Wurmwall Sweeper");
    assert_eq!(t.counters(theirs, "charge"), 0);
}

#[test]
fn venser_counts_only_a_cast_from_your_hand() {
    cr!("614.1c", "614.12", "122.6a");
    release_note!("Venser, Visionary Traveler", "dd8fd8c2");
    supported("Venser, Visionary Traveler");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Venser, Visionary Traveler");
    // Cast from your hand: nothing.
    let bears = cast_from_hand(&mut t, P0, "Grizzly Bears");
    assert_eq!(t.counters(bears, P1P1), 0);
    // Without being cast at all.
    let giant = t.enter(P0, "Hill Giant");
    assert_eq!(t.counters(giant, P1P1), 2);
    // Cast from the graveyard.
    let skaab = t.graveyard(P0, "Gravecrawler");
    t.battlefield(P0, "Walking Corpse");
    t.cast(P0, skaab).go();
    t.resolve_all();
    let crawler = t.named_on_battlefield("Gravecrawler")[0];
    assert_eq!(t.counters(crawler, P1P1), 2);
    // A noncreature permanent, a token, and an opponent's creature.
    let ring = t.enter(P0, "Sol Ring");
    assert_eq!(t.counters(ring, P1P1), 0);
    let theirs = t.enter(P1, "Hill Giant");
    assert_eq!(t.counters(theirs, P1P1), 0);
    cast_from_hand(&mut t, P0, "Raise the Alarm");
    for s in t.named_on_battlefield("Soldier Token") {
        assert_eq!(t.counters(s, P1P1), 0);
    }
    assert_eq!(t.named_on_battlefield("Soldier Token").len(), 2);
}

#[test]
fn venser_looks_at_whose_hand_it_was_cast_from() {
    cr!("400.3", "614.1c", "616.1b");
    // Silent-Blade Oni: "Whenever this creature deals combat damage to a player, look at
    // that player's hand. You may cast a spell from among those cards without paying its
    // mana cost."
    let oni = |theirs: bool| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Venser, Visionary Traveler");
        let (attacker, victim) = if theirs { (P1, P0) } else { (P0, P1) };
        let blade = t.battlefield(attacker, "Silent-Blade Oni");
        let bears = t.hand(victim, "Grizzly Bears");
        if theirs {
            t.advance_to(P1, Step::PrecombatMain);
        }
        t.answer_yes(attacker, true);
        t.answer_choose(attacker, &[bears.into()]);
        declare(&mut t, &[(blade, victim.into())]);
        t.advance_to_step(Step::CombatDamage);
        t.resolve();
        assert_eq!(t.stack_len(), 1, "the Bears are being cast");
        (t, bears)
    };
    // Cast from your hand by an opponent, and it enters under your control (Gather
    // Specimens): no counters.
    let (mut t, bears) = oni(true);
    let specimens = t.hand(P0, "Gather Specimens");
    rich(&mut t, P0);
    t.cast(P0, specimens).go();
    t.resolve_all();
    let o = t.obj_now(bears);
    assert_eq!((o.zone, o.controller), (Zone::Battlefield, P0));
    assert_eq!(t.counters(bears, P1P1), 0);
    // Cast by you from an opponent's hand: two.
    let (mut t, bears) = oni(false);
    t.resolve_all();
    let o = t.obj_now(bears);
    assert_eq!((o.zone, o.controller), (Zone::Battlefield, P0));
    assert_eq!(t.counters(bears, P1P1), 2);
}

#[test]
fn venser_counts_what_enters_as_a_creature() {
    cr!("614.12", "701.40a", "702.37c", "305.1", "616.1c");
    // Manifested: a creature that wasn't cast.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Venser, Visionary Traveler");
    t.library_top(P0, "Sol Ring");
    cast_from_hand(&mut t, P0, "Soul Summons");
    let manifested: Vec<ObjectId> =
        t.g.permanents()
            .filter(|o| o.face_down)
            .map(|o| o.id)
            .collect();
    assert_eq!(manifested.len(), 1);
    assert_eq!(t.counters(manifested[0], P1P1), 2);
    // Cast face down from your hand.
    let morph = t.hand(P0, "Battering Craghorn");
    t.cast(P0, morph)
        .method(mtg_engine::object::CastMethod::FaceDown(KeywordKind::Morph))
        .go();
    t.resolve_all();
    assert!(t.on_battlefield(morph));
    assert_eq!(t.counters(morph, P1P1), 0);
    // A land that's a creature is played, not cast.
    let arbor = t.hand(P0, "Dryad Arbor");
    t.play_land(P0, arbor).unwrap();
    assert_eq!(t.counters(arbor, P1P1), 2);
    // An artifact is a creature as it enters with March of the Machines.
    t.battlefield(P1, "March of the Machines");
    let heart = t.enter(P0, "Coldsteel Heart");
    assert_eq!(t.counters(heart, P1P1), 2);
    // A creature card that enters as a copy of a noncreature artifact isn't a creature.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Venser, Visionary Traveler");
    let ring = t.battlefield(P0, "Sol Ring");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ring.into()]);
    let metamorph = t.enter(P0, "Phyrexian Metamorph");
    assert_eq!(t.obj_now(metamorph).chars.name, "Sol Ring");
    assert_eq!(t.counters(metamorph, P1P1), 0);
}

#[test]
fn venser_returns_the_exiled_card_at_the_next_end_step() {
    cr!("603.7b", "400.7", "513.1");
    release_note!("Venser, Visionary Traveler", "59095b56");
    // The creature returns even though Venser is gone (and then gets no counters).
    for venser_stays in [true, false] {
        let mut t = TestGame::new(2);
        let venser = t.battlefield(P0, "Venser, Visionary Traveler");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.activate(P0, venser, 0, &[bears.into()]).unwrap();
        t.resolve_all();
        assert_eq!(t.zone(bears), Zone::Exile);
        if !venser_stays {
            cast_at(&mut t, P0, "Vindicate", venser);
            assert!(!t.on_battlefield(venser));
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        let back = t.named_on_battlefield("Grizzly Bears");
        assert_eq!(back.len(), 1);
        assert_eq!(
            t.counters(back[0], P1P1),
            if venser_stays { 2 } else { 0 },
            "it wasn't cast from your hand"
        );
    }
}

#[test]
fn venser_returns_one_permanent_of_each_opponent() {
    cr!("601.2c", "602.2b", "606.4", "400.3");
    let mut t = TestGame::new(3);
    let venser = t.battlefield(P0, "Venser, Visionary Traveler");
    let loyalty = t.counters(venser, "loyalty");
    // P1 controls a creature of yours: it goes to its owner's hand.
    let stolen = t.battlefield(P0, "Grizzly Bears");
    cast_at(&mut t, P1, "Ray of Command", stolen);
    assert_eq!(t.obj_now(stolen).controller, P1);
    let [elves, ring] = ["Llanowar Elves", "Sol Ring"].map(|n| t.battlefield(P2, n));
    t.answer_targets(P0, &[stolen.into()]);
    t.answer_targets(P0, &[ring.into()]);
    t.activate(P0, venser, 1, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears") && t.in_hand(P2, "Sol Ring"));
    assert!(t.on_battlefield(elves));
    assert_eq!(t.counters(venser, "loyalty"), loyalty - 2);
    // "Up to one": neither a second permanent of one opponent nor a land.
    let mut t = TestGame::new(3);
    let venser = t.battlefield(P0, "Venser, Visionary Traveler");
    let two = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P1, n));
    let forest = t.battlefield(P2, "Forest");
    t.battlefield(P2, "Llanowar Elves");
    t.answer_targets(P0, &two.map(Entity::from));
    t.answer_targets(P0, &[forest.into()]);
    t.activate(P0, venser, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!((t.hand_size(P1), t.hand_size(P2)), (0, 0));
}

#[test]
fn dominion_saboteur_enters_with_the_copied_permanents_counters() {
    cr!("707.5", "707.9e", "122.6a", "614.1c");
    ruling!(
        "Dominion Saboteur",
        "Dominion Saboteur copies exactly what was printed on the original permanent and nothing else, with the listed exception"
    );
    supported("Dominion Saboteur");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.obj_mut(bears).counters.insert(P1P1.into(), 2);
    t.g.obj_mut(bears).counters.insert("flying".into(), 1);
    t.g.obj_mut(bears).counters.insert("charge".into(), 3);
    t.g.dirty = true;
    t.g.tap(bears);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[bears.into()]);
    let copy = t.enter(P0, "Dominion Saboteur");
    let o = t.obj_now(copy);
    assert_eq!(o.chars.name, "Grizzly Bears");
    assert!(!o.tapped);
    assert!(o.has_keyword(KeywordKind::Flying));
    assert_eq!(t.pt(copy), (4, 4));
    for (k, n) in [(P1P1, 2), ("flying", 1), ("charge", 3)] {
        assert_eq!(t.counters(copy, k), n, "{k}");
        assert_eq!(t.counters(bears, k), n, "the original keeps its counters");
    }
    // Not as a copy: no counters.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.obj_mut(bears).counters.insert(P1P1.into(), 2);
    t.g.dirty = true;
    t.answer_yes(P0, false);
    let itself = t.enter(P0, "Dominion Saboteur");
    assert_eq!(t.obj_now(itself).chars.name, "Dominion Saboteur");
    assert_eq!(t.counters(itself, P1P1), 0);
}

#[test]
fn dominion_saboteur_copies_what_enters_with_counters_and_isnt_legendary() {
    cr!("707.5", "707.9", "107.3m", "704.5j");
    ruling!(
        "Dominion Saboteur",
        "Any \"As [this permanent] enters\" or \"[This permanent] enters with\" abilities of the chosen permanent will also work."
    );
    ruling!(
        "Dominion Saboteur",
        "If the copied permanent has {X} in its mana cost, X is 0."
    );
    // Triskelion with two of its counters left: three of its own and the two.
    let mut t = TestGame::new(2);
    let trike = t.battlefield(P0, "Triskelion");
    t.g.obj_mut(trike).counters.insert(P1P1.into(), 2);
    t.g.dirty = true;
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[trike.into()]);
    let copy = t.enter(P0, "Dominion Saboteur");
    assert_eq!(t.counters(copy, P1P1), 5);
    // A noncreature artifact, legendary, with X in its cost.
    let mut t = TestGame::new(2);
    let engine = t.battlefield(P0, "Astral Cornucopia");
    t.g.obj_mut(engine).counters.insert("charge".into(), 4);
    let voyager = t.battlefield(P0, "U.S.S. Voyager, Lone Wanderer");
    t.g.obj_mut(voyager).counters.insert("charge".into(), 2);
    t.g.dirty = true;
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[engine.into()]);
    let copy = t.enter(P0, "Dominion Saboteur");
    assert_eq!(t.counters(copy, "charge"), 4, "X is 0, and the four");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[voyager.into()]);
    let copy = t.enter(P0, "Dominion Saboteur");
    t.settle();
    assert!(t.on_battlefield(copy) && t.on_battlefield(voyager));
    assert!(!t
        .obj_now(copy)
        .chars
        .supertypes
        .contains(Supertype::Legendary));
    assert_eq!(t.counters(copy, "charge"), 2);
}

#[test]
fn dominion_saboteur_copying_a_copy_or_a_token() {
    cr!("707.2", "707.3", "707.9e");
    ruling!(
        "Dominion Saboteur",
        "If the copied permanent is copying something else, then Dominion Saboteur enters as a copy of whatever that permanent copied, with the listed exception."
    );
    ruling!(
        "Dominion Saboteur",
        "If the copied permanent is a token, then Dominion Saboteur copies the original characteristics of that token"
    );
    ruling!(
        "Dominion Saboteur",
        "Any \"When [this permanent] enters\" abilities of the copied permanent will trigger when Dominion Saboteur enters."
    );
    let mut t = TestGame::new(2);
    let visionary = t.battlefield(P0, "Elvish Visionary");
    t.library_top(P0, "Forest");
    t.library_top(P0, "Forest");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[visionary.into()]);
    let clone = t.enter(P0, "Clone");
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    t.g.obj_mut(clone).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[clone.into()]);
    let copy = t.enter(P0, "Dominion Saboteur");
    t.resolve_all();
    assert_eq!(t.obj_now(copy).chars.name, "Elvish Visionary");
    assert_eq!((t.pt(copy), t.hand_size(P0)), ((2, 2), 2));
    // A token.
    cast_from_hand(&mut t, P0, "Raise the Alarm");
    let soldier = t.named_on_battlefield("Soldier Token")[0];
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[soldier.into()]);
    let copy = t.enter(P0, "Dominion Saboteur");
    assert_eq!(t.obj_now(copy).chars.name, "Soldier Token");
    assert_eq!(t.pt(copy), (1, 1));
}

#[test]
fn dominion_saboteur_copying_planeswalkers_sagas_and_spacecraft() {
    cr!("306.5b", "715.3a", "715.2b", "122.6a", "707.5", "616.1");
    ruling!(
        "Dominion Saboteur",
        "Any \"As [this permanent] enters\" or \"[This permanent] enters with\" abilities of the chosen permanent will also work."
    );
    let copy_of = |t: &mut TestGame, what: ObjectId| {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[what.into()]);
        t.enter(P0, "Dominion Saboteur")
    };
    // Gideon Blackblade, a creature during his controller's turn: his own four loyalty
    // counters and the six.
    let mut t = TestGame::new(2);
    let gideon = t.battlefield(P0, "Gideon Blackblade");
    t.g.obj_mut(gideon).counters.insert("loyalty".into(), 6);
    t.g.dirty = true;
    let copy = copy_of(&mut t, gideon);
    assert_eq!(t.counters(copy, "loyalty"), 10);
    // A creature Saga with a lore counter: its own first one and the copied one, so the
    // abilities of chapters I and II trigger.
    let mut t = TestGame::new(2);
    let shiva = t.battlefield(P1, "Summon: Shiva");
    t.g.obj_mut(shiva).counters.insert("lore".into(), 1);
    t.g.dirty = true;
    let copy = copy_of(&mut t, shiva);
    t.settle();
    assert_eq!((t.counters(copy, "lore"), t.stack_len()), (2, 2));
    // A Spacecraft's charge counters, and Zefram's two for a Spacecraft you control.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zefram Cochrane, Warp Pioneer");
    let ship = t.battlefield(P1, "Debris Field Crusher");
    t.g.obj_mut(ship).counters.insert("charge".into(), 5);
    t.g.dirty = true;
    let copy = copy_of(&mut t, ship);
    assert_eq!(t.counters(copy, "charge"), 7);
    // Effects that change how many counters it enters with count these, kind by kind:
    // Hardened Scales adds a +1/+1 counter, Dr. M'Benga doubles both kinds.
    for (modifier, n) in [("Hardened Scales", (3, 1)), ("Dr. Joseph M'Benga", (4, 2))] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, modifier);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.obj_mut(bears).counters.insert(P1P1.into(), 2);
        t.g.obj_mut(bears).counters.insert("flying".into(), 1);
        t.g.dirty = true;
        let copy = copy_of(&mut t, bears);
        assert_eq!(
            (t.counters(copy, P1P1), t.counters(copy, "flying")),
            n,
            "{modifier}"
        );
    }
}

#[test]
fn dominion_saboteurs_counters_are_lost_to_a_later_copy_effect() {
    cr!("707.9e", "616.1c");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    // It enters as a copy of a Clone that copied nothing, which has two +1/+1 counters, and
    // the Clone's ability has it enter as a copy of a Hill Giant.
    let mut t = TestGame::new(2);
    t.answer_yes(P1, false);
    let clone = t.battlefield(P1, "Clone");
    t.g.obj_mut(clone).counters.insert(P1P1.into(), 2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.obj_mut(giant).counters.insert("flying".into(), 1);
    t.g.dirty = true;
    for what in [clone, giant] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[what.into()]);
    }
    let copy = t.enter(P0, "Dominion Saboteur");
    let o = t.obj_now(copy);
    assert_eq!(o.chars.name, "Hill Giant");
    assert!(o.counters.values().all(|n| *n == 0), "{:?}", o.counters);
    // A Saboteur that copied nothing, instead of the Clone: the copied ability's own
    // counters are those of the Giant.
    let mut t = TestGame::new(2);
    let first = t.battlefield(P1, "Dominion Saboteur");
    t.g.obj_mut(first).counters.insert(P1P1.into(), 2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.obj_mut(giant).counters.insert("flying".into(), 1);
    t.g.dirty = true;
    for what in [first, giant] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[what.into()]);
    }
    let copy = t.enter(P0, "Dominion Saboteur");
    assert_eq!(t.obj_now(copy).chars.name, "Hill Giant");
    assert_eq!((t.counters(copy, P1P1), t.counters(copy, "flying")), (0, 1));
}

#[test]
fn kira_nerys_puts_creatures_into_the_attack() {
    cr!("508.4", "508.4c", "614.12", "614.12a");
    ruling!(
        "Kira Nerys, Firebrand",
        "you choose which opponent, planeswalker, or battle it's attacking as it enters."
    );
    ruling!(
        "Kira Nerys, Firebrand",
        "Abilities that trigger whenever a creature attacks won't trigger when those creatures enter attacking."
    );
    supported("Kira Nerys, Firebrand");
    let mut t = TestGame::new(3);
    let kira = t.battlefield(P0, "Kira Nerys, Firebrand");
    // Not while nothing attacks.
    let early = t.enter(P0, "Grizzly Bears");
    t.resolve_all();
    assert!(!t.obj_now(early).tapped);
    declare(&mut t, &[(kira, P1.into())]);
    // Hero of Bladehold's own attack trigger would show an attack.
    t.answer_choose(P0, &[P2.into()]);
    let hero = t.enter(P0, "Hero of Bladehold");
    t.resolve_all();
    assert!(t.obj_now(hero).tapped);
    assert_eq!(attacked_by(&t, hero), Some(P2.into()));
    assert!(t.named_on_battlefield("Soldier Token").is_empty());
    assert_eq!(t.pt(hero), (4, 5));
    // A noncreature permanent, and an opponent's creature.
    let ring = t.enter(P0, "Sol Ring");
    let theirs = t.enter(P1, "Hill Giant");
    t.resolve_all();
    assert!(!t.obj_now(ring).tapped && !t.obj_now(theirs).tapped);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!((t.life(P1), t.life(P2)), (16, 16));
    // After combat no creature is attacking.
    let late = t.enter(P0, "Grizzly Bears");
    assert!(!t.obj_now(late).tapped);
}

#[test]
fn kira_nerys_lets_an_effect_say_what_is_attacked() {
    cr!("508.4e", "702.116a");
    ruling!(
        "Kira Nerys, Firebrand",
        "In those cases, the creature will enter attacking that player or permanent and you won't get to choose."
    );
    // A myriad token attacks the player its ability names.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Kira Nerys, Firebrand");
    let myriad = t.battlefield(P0, "Herald of the Host");
    declare(&mut t, &[(myriad, P1.into())]);
    t.answer_yes(P0, true);
    t.resolve_all();
    let copies: Vec<ObjectId> = t
        .named_on_battlefield("Herald of the Host")
        .into_iter()
        .filter(|h| *h != myriad)
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(attacked_by(&t, copies[0]), Some(P2.into()));
    assert!(t.obj_now(copies[0]).tapped);
}

#[test]
fn kira_nerys_looks_at_creatures_as_they_would_enter() {
    cr!("614.12", "616.1b", "616.1c", "506.3a");
    let start = || {
        let mut t = TestGame::new(2);
        let kira = t.battlefield(P0, "Kira Nerys, Firebrand");
        (t, kira)
    };
    // An opponent's creature that enters under your control instead (Gather Specimens).
    let (mut t, kira) = start();
    declare(&mut t, &[(kira, P1.into())]);
    cast_from_hand(&mut t, P0, "Gather Specimens");
    let giant = t.enter(P1, "Hill Giant");
    let o = t.obj_now(giant);
    assert_eq!((o.controller, o.tapped), (P0, true));
    assert_eq!(attacked_by(&t, giant), Some(P1.into()));
    // An artifact that's a creature as it enters.
    let (mut t, kira) = start();
    t.battlefield(P1, "March of the Machines");
    declare(&mut t, &[(kira, P1.into())]);
    let heart = t.enter(P0, "Coldsteel Heart");
    assert_eq!(attacked_by(&t, heart), Some(P1.into()));
    // A creature card that enters as a copy of an artifact, and of a creature.
    for (copied, attacks) in [("Sol Ring", false), ("Grizzly Bears", true)] {
        let (mut t, kira) = start();
        let what = t.battlefield(P1, copied);
        declare(&mut t, &[(kira, P1.into())]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[what.into()]);
        let copy = t.enter(P0, "Phyrexian Metamorph");
        let o = t.obj_now(copy);
        assert_eq!((o.chars.name.as_str(), o.tapped), (copied, attacks));
        assert_eq!(attacked_by(&t, copy).is_some(), attacks);
    }
    // Kira herself: her ability isn't about only her.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    declare(&mut t, &[(bears, P1.into())]);
    let kira = t.enter(P0, "Kira Nerys, Firebrand");
    assert!(!t.obj_now(kira).tapped);
    assert_eq!(attacked_by(&t, kira), None);
}

#[test]
fn kira_nerys_needs_an_attacking_creature_you_control() {
    cr!("506.4", "508.4d", "511.3");
    // The attacking creature has left the battlefield.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kira Nerys, Firebrand");
    let bears = t.battlefield(P0, "Grizzly Bears");
    declare(&mut t, &[(bears, P1.into())]);
    cast_at(&mut t, P1, "Murder", bears);
    let late = t.enter(P0, "Hill Giant");
    assert!(!t.obj_now(late).tapped);
    // After blockers: an unblocked creature. In the end of combat step it's still attacking.
    let mut t = TestGame::new(2);
    let kira = t.battlefield(P0, "Kira Nerys, Firebrand");
    let wall = t.battlefield(P1, "Wall of Stone");
    declare(&mut t, &[(kira, P1.into())]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(wall, kira)]),
    );
    t.advance_to_step(Step::DeclareBlockers);
    let giant = t.enter(P0, "Hill Giant");
    t.advance_to_step(Step::EndOfCombat);
    // (Kira gave it +1/+1 as it entered.)
    assert_eq!((t.life(P1), attacked_by(&t, giant)), (16, Some(P1.into())));
    let last = t.enter(P0, "Hill Giant");
    assert_eq!(attacked_by(&t, last), Some(P1.into()));
    // A teammate's attacking creature isn't one you control.
    let mut t = TestGame::with_config(
        4,
        GameConfig {
            variant: Variant::TwoHeadedGiant,
            teams: Some(vec![0, 0, 1, 1]),
            ..Default::default()
        },
    );
    t.battlefield(P0, "Kira Nerys, Firebrand");
    let bears = t.battlefield(P1, "Grizzly Bears");
    for p in [P0, P1] {
        let attack = Answer::Attackers(vec![(bears, P2.into())]);
        t.answer(p, DecisionKind::Attackers, attack);
    }
    t.advance_to_step(Step::DeclareAttackers);
    assert_eq!(attacked_by(&t, bears), Some(P2.into()));
    let mine = t.enter(P0, "Hill Giant");
    assert!(!t.obj_now(mine).tapped);
}

#[test]
fn kira_nerys_chooses_for_each_creature() {
    cr!("508.4", "614.12a", "616.1", "614.5");
    ruling!(
        "Kira Nerys, Firebrand",
        "you choose which opponent, planeswalker, or battle it's attacking as it enters."
    );
    // Two tokens created at once, with two Kiras: one attacks a planeswalker, the other
    // another player.
    let mut t = TestGame::new(3);
    let kira = t.battlefield(P0, "Kira Nerys, Firebrand");
    let mut other = (*card("Kira Nerys, Firebrand")).clone();
    other.faces[0].chars.supertypes = Default::default();
    t.place_def(P0, Arc::new(other), Zone::Battlefield);
    let jace = t.battlefield(P1, "Jace Beleren");
    declare(&mut t, &[(kira, P1.into())]);
    t.answer_choose(P0, &[jace.into()]);
    t.answer_choose(P0, &[P2.into()]);
    cast_from_hand(&mut t, P0, "Raise the Alarm");
    let soldiers = t.named_on_battlefield("Soldier Token");
    let mut attacked: Vec<Option<Entity>> = soldiers.iter().map(|s| attacked_by(&t, *s)).collect();
    attacked.sort_by_key(|e| *e != Some(jace.into()));
    assert_eq!(attacked, [Some(jace.into()), Some(P2.into())]);
    // Archelos: "As long as Archelos is untapped, other permanents enter untapped." The
    // creature's controller chooses the order; attacking stays.
    let mut tapped = Vec::new();
    for first in [0usize, 1] {
        let mut t = TestGame::new(2);
        let kira = t.battlefield(P0, "Kira Nerys, Firebrand");
        t.battlefield(P1, "Archelos, Lagoon Mystic");
        declare(&mut t, &[(kira, P1.into())]);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        let giant = t.enter(P0, "Hill Giant");
        assert_eq!(attacked_by(&t, giant), Some(P1.into()));
        tapped.push(t.obj_now(giant).tapped);
    }
    tapped.sort();
    assert_eq!(tapped, [false, true]);
}

#[test]
fn overflow_submatrix_casts_from_the_graveyard_with_a_finality_counter() {
    cr!("122.1h", "614.1c", "601.3");
    ruling!(
        "Overflow Submatrix",
        "You pay all costs and follow all timing restrictions for spells cast this way."
    );
    ruling!(
        "Overflow Submatrix",
        "if a permanent with a finality counter on it would be put into its owner's hand from the battlefield, it does so normally."
    );
    supported("Overflow Submatrix");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Overflow Submatrix");
    let trike = t.graveyard(P0, "Triskelion");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let ring = t.graveyard(P0, "Sol Ring");
    let second = t.graveyard(P0, "Ornithopter");
    rich(&mut t, P0);
    for no in [bears, ring] {
        assert!(t.cast(P0, no).try_go().is_err());
    }
    t.cast(P0, trike).go();
    t.resolve_all();
    let trike = t.named_on_battlefield("Triskelion")[0];
    assert_eq!(
        (t.counters(trike, "finality"), t.counters(trike, P1P1)),
        (1, 3)
    );
    // Once during each of your turns.
    assert!(t.cast(P0, second).try_go().is_err());
    // It would die: exiled instead.
    cast_at(&mut t, P0, "Murder", trike);
    assert!(t.in_exile("Triskelion"));
    // Cast from your hand: none.
    let thopter = cast_from_hand(&mut t, P0, "Ornithopter");
    assert_eq!(t.counters(thopter, "finality"), 0);
    // Returned to its owner's hand normally.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Overflow Submatrix");
    let thopter = t.graveyard(P0, "Ornithopter");
    t.cast(P0, thopter).go();
    t.resolve_all();
    let thopter = t.named_on_battlefield("Ornithopter")[0];
    assert_eq!(t.counters(thopter, "finality"), 1);
    cast_at(&mut t, P0, "Unsummon", thopter);
    assert!(t.in_hand(P0, "Ornithopter"));
}

#[test]
fn overflow_submatrix_finality_counters_work_without_abilities_and_on_noncreatures() {
    cr!("122.1h", "614.1a");
    ruling!(
        "Overflow Submatrix",
        "Finality counters work on any permanent, not only creatures."
    );
    ruling!(
        "Overflow Submatrix",
        "Multiple finality counters on a single permanent are redundant."
    );
    ruling!(
        "Overflow Submatrix",
        "If that permanent loses its abilities and then would go to a graveyard, it will still be exiled instead."
    );
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P0, "Sol Ring");
    t.g.obj_mut(ring).counters.insert("finality".into(), 2);
    let bears = t.battlefield(P1, "Serra Angel");
    t.g.obj_mut(bears).counters.insert("finality".into(), 1);
    t.g.dirty = true;
    t.battlefield(P0, "Humility");
    cast_at(&mut t, P0, "Disenchant", ring);
    assert!(t.in_exile("Sol Ring"));
    cast_at(&mut t, P0, "Murder", bears);
    assert!(t.in_exile("Serra Angel"));
}

#[test]
fn overflow_submatrix_leaves_before_the_spell_resolves() {
    cr!("614.1c", "601.3");
    let mut t = TestGame::new(2);
    let submatrix = t.battlefield(P0, "Overflow Submatrix");
    let myr = t.graveyard(P0, "Darksteel Myr");
    rich(&mut t, P0);
    t.cast(P0, myr).go();
    cast_at(&mut t, P1, "Murder", submatrix);
    assert!(!t.on_battlefield(submatrix));
    assert!(t.on_battlefield(myr));
    assert_eq!(t.counters(myr, "finality"), 1);
    // Another effect that lets you cast it from there: no counter.
    let mut t = TestGame::new(2);
    let submatrix = t.battlefield(P0, "Overflow Submatrix");
    let lurrus = t.battlefield(P0, "Lurrus of the Dream-Den");
    let memnite = t.graveyard(P0, "Memnite");
    let thopter = t.graveyard(P0, "Ornithopter");
    t.answer_choose(P0, &[lurrus.into()]);
    t.cast(P0, memnite).go();
    t.resolve_all();
    assert_eq!(t.counters(memnite, "finality"), 0);
    t.cast(P0, thopter).go();
    t.resolve_all();
    assert_eq!(t.counters(thopter, "finality"), 1);
    let _ = submatrix;
    // Not during another player's turn.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Overflow Submatrix");
    t.battlefield(P0, "Leyline of Anticipation");
    let memnite = t.graveyard(P0, "Memnite");
    t.set_step(P1, Step::PrecombatMain);
    t.g.turn.priority = Some(P0);
    assert!(t.cast(P0, memnite).try_go().is_err());
}

// --- Triggers again --------------------------------------------------------------------

#[test]
fn dr_crusher_counts_each_life_gaining_event() {
    cr!("119.9", "603.2d", "510.2", "702.15b");
    ruling!(
        "Dr. Beverly Crusher",
        "Each creature with lifelink dealing combat damage causes a separate life-gaining event."
    );
    ruling!(
        "Dr. Beverly Crusher",
        "Dr. Crusher's second ability naturally triggers just once for each life-gaining event"
    );
    supported("Dr. Beverly Crusher");
    // Life gained at once.
    let mut t = TestGame::new(2);
    let crusher = t.battlefield(P0, "Dr. Beverly Crusher");
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!((t.life(P0), t.counters(crusher, P1P1)), (27, 2));
    // An opponent's life isn't yours.
    rich(&mut t, P1);
    let mercy = t.hand(P1, "Healing Salve");
    t.cast(P1, mercy).modes(&[0]).target(P1).go();
    t.resolve_all();
    assert_eq!((t.life(P1), t.counters(crusher, P1P1)), (23, 2));
    // Two creatures with lifelink: two events, four triggers.
    let mut t = TestGame::new(2);
    let crusher = t.battlefield(P0, "Dr. Beverly Crusher");
    let a = t.battlefield(P0, "Ajani's Sunstriker");
    let b = t.battlefield(P0, "Ajani's Sunstriker");
    t.attack(&[(a, P1.into()), (b, P1.into())], &[]);
    assert_eq!((t.life(P0), t.counters(crusher, P1P1)), (24, 4));
    // One creature with lifelink dealing damage to two blockers at once: one event.
    let mut t = TestGame::new(2);
    let crusher = t.battlefield(P0, "Dr. Beverly Crusher");
    let a = t.battlefield(P0, "Ajani's Sunstriker");
    let x = t.battlefield(P1, "Memnite");
    let y = t.battlefield(P1, "Memnite");
    t.attack(&[(a, P1.into())], &[(x, a), (y, a)]);
    assert_eq!((t.life(P0), t.counters(crusher, P1P1)), (22, 2));
}

#[test]
fn dr_crusher_life_for_each_is_one_event() {
    cr!("119.9", "119.3");
    ruling!(
        "Dr. Beverly Crusher",
        "that life is gained as one event and Dr. Crusher's second ability naturally triggers only once"
    );
    let mut t = TestGame::new(2);
    let crusher = t.battlefield(P0, "Dr. Beverly Crusher");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    // Congregate: 2 life for each creature on the battlefield.
    cast_at(&mut t, P0, "Congregate", P0);
    assert_eq!((t.life(P0), t.counters(crusher, P1P1)), (26, 2));
}

#[test]
fn dr_crusher_doubles_others_triggers_with_separate_choices() {
    cr!("603.2d", "603.3d", "603.2");
    ruling!(
        "Dr. Beverly Crusher",
        "Any choices made as you put the ability onto the stack, such as modes and targets, are made separately for each instance of the ability."
    );
    ruling!(
        "Dr. Beverly Crusher",
        "Some keyword abilities are triggered abilities and will have \"when,\" \"whenever,\" or \"at\" in their reminder text."
    );
    // Sanguine Bond: "Whenever you gain life, target opponent loses that much life."
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Dr. Beverly Crusher");
    t.battlefield(P0, "Sanguine Bond");
    t.answer_targets(P0, &[P1.into()]);
    t.answer_targets(P0, &[P2.into()]);
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!((t.life(P1), t.life(P2)), (13, 13));
    // An opponent's permanent, and an ability another event triggers.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dr. Beverly Crusher");
    let visionary = t.hand(P0, "Elvish Visionary");
    t.library_top(P0, "Forest");
    t.library_top(P0, "Forest");
    rich(&mut t, P0);
    t.cast(P0, visionary).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    // An opponent's permanent, as they gain life.
    let theirs = t.battlefield(P1, "Ajani's Pridemate");
    rich(&mut t, P1);
    let salve = t.hand(P1, "Healing Salve");
    t.cast(P1, salve).modes(&[0]).target(P1).go();
    t.resolve_all();
    assert_eq!(t.counters(theirs, P1P1), 1);
}

#[test]
fn dr_crusher_is_about_the_life_you_gain() {
    cr!("603.2d", "119.9");
    // Your permanents' abilities that an opponent gaining life causes to trigger do so once.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dr. Beverly Crusher");
    let kavu = t.battlefield(P0, "Kavu Predator");
    let meter = custom_card(
        "Test Meter",
        "Enchantment",
        None,
        "Whenever a player gains life, put a charge counter on this enchantment.",
    );
    let meter = t.custom(P0, meter, Zone::Battlefield);
    cast_from_hand(&mut t, P1, "Angel's Mercy");
    assert_eq!(
        (t.counters(kavu, P1P1), t.counters(meter, "charge")),
        (7, 1)
    );
    // And you gaining life, twice.
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!(
        (t.counters(kavu, P1P1), t.counters(meter, "charge")),
        (7, 3)
    );
}

#[test]
fn dr_crusher_dies_to_lethal_damage_dealt_as_you_gain_life() {
    cr!("704.5g", "704.3", "603.3");
    ruling!(
        "Dr. Beverly Crusher",
        "If Dr. Crusher is dealt lethal damage at the same time that you gain life, she will die before her second ability would resolve."
    );
    let mut t = TestGame::new(2);
    let crusher = t.battlefield(P0, "Dr. Beverly Crusher");
    let link = t.battlefield(P0, "Ajani's Sunstriker");
    let giant = t.battlefield(P1, "Hill Giant");
    t.attack(
        &[(crusher, P1.into()), (link, P1.into())],
        &[(giant, crusher)],
    );
    assert_eq!(t.life(P0), 22);
    assert!(t.in_graveyard(P0, "Dr. Beverly Crusher"));
}

#[test]
fn dr_crusher_ignores_a_teammates_life_gain() {
    cr!("810.9", "119.9");
    ruling!(
        "Dr. Beverly Crusher",
        "In a Two-Headed Giant game, life gained by your teammate won't cause Dr. Crusher's second ability to trigger, even though it caused your team's life total to increase."
    );
    let mut t = TestGame::with_config(
        4,
        GameConfig {
            variant: Variant::TwoHeadedGiant,
            teams: Some(vec![0, 0, 1, 1]),
            ..Default::default()
        },
    );
    let crusher = t.battlefield(P0, "Dr. Beverly Crusher");
    let before = t.life(P0);
    cast_from_hand(&mut t, P1, "Angel's Mercy");
    assert_eq!(t.life(P0), before + 7);
    assert_eq!(t.counters(crusher, P1P1), 0);
}

#[test]
fn lwaxana_troi_makes_a_creatures_abilities_trigger_again() {
    cr!("603.2d", "611.2b", "502.3");
    ruling!(
        "Lwaxana Troi, Charming Guest",
        "Lwaxana Troi's ability doesn't copy the triggered ability; it just causes the ability to trigger an additional time."
    );
    ruling!(
        "Lwaxana Troi, Charming Guest",
        "Triggered abilities use the word \"when,\" \"whenever,\" or \"at.\""
    );
    supported("Lwaxana Troi, Charming Guest");
    let mut t = TestGame::new(2);
    let troi = t.battlefield(P0, "Lwaxana Troi, Charming Guest");
    let mate = t.battlefield(P0, "Ajani's Pridemate");
    let other = t.battlefield(P0, "Ajani's Pridemate");
    rich(&mut t, P0);
    t.activate(P0, troi, 0, &[mate.into()]).unwrap();
    t.resolve_all();
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!((t.counters(mate, P1P1), t.counters(other, P1P1)), (2, 1));
    // It lasts while she stays tapped, over your untap step if you choose.
    t.advance_to(P1, Step::Upkeep);
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(t.obj_now(troi).tapped);
    let before = t.counters(mate, P1P1);
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!(t.counters(mate, P1P1), before + 2);
    // Untapped: over, even once she's tapped again.
    t.g.untap(troi);
    let before = t.counters(mate, P1P1);
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!(t.counters(mate, P1P1), before + 1);
    t.g.tap(troi);
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!(t.counters(mate, P1P1), before + 2);
}

#[test]
fn lwaxana_troi_untapped_before_the_ability_resolves() {
    cr!("611.2b", "603.2d");
    ruling!(
        "Lwaxana Troi, Charming Guest",
        "If Lwaxana Troi becomes untapped before her last ability resolves, the ability will still resolve, but it won't cause triggered abilities of the target creature to trigger an additional time."
    );
    let mut t = TestGame::new(2);
    let troi = t.battlefield(P0, "Lwaxana Troi, Charming Guest");
    let mate = t.battlefield(P0, "Ajani's Pridemate");
    rich(&mut t, P0);
    t.activate(P0, troi, 0, &[mate.into()]).unwrap();
    t.g.untap(troi);
    t.resolve_all();
    t.g.tap(troi);
    cast_from_hand(&mut t, P0, "Angel's Mercy");
    assert_eq!(t.counters(mate, P1P1), 1);
}

#[test]
fn lwaxana_troi_and_a_creature_that_dies() {
    cr!("603.2d", "603.10a", "611.2b", "603.6c");
    let start = || {
        let mut t = TestGame::new(2);
        let troi = t.battlefield(P0, "Lwaxana Troi, Charming Guest");
        let traveler = t.battlefield(P0, "Doomed Traveler");
        rich(&mut t, P0);
        t.activate(P0, troi, 0, &[traveler.into()]).unwrap();
        t.resolve_all();
        (t, troi, traveler)
    };
    let spirits = |t: &TestGame| t.named_on_battlefield("Spirit Token").len();
    // "When this creature dies, create a 1/1 white Spirit creature token with flying."
    let (mut t, _, traveler) = start();
    cast_at(&mut t, P1, "Murder", traveler);
    assert_eq!(spirits(&t), 2);
    // Both die at once: she was tapped as it died.
    let (mut t, ..) = start();
    t.set_step(P1, Step::PrecombatMain);
    cast_from_hand(&mut t, P1, "Wrath of God");
    assert_eq!(spirits(&t), 2);
    // She dies first.
    let (mut t, troi, traveler) = start();
    cast_at(&mut t, P1, "Murder", troi);
    cast_at(&mut t, P1, "Murder", traveler);
    assert_eq!(spirits(&t), 1);
}

#[test]
fn lwaxana_troi_and_changes_of_control() {
    cr!("603.2d", "611.2b", "611.2c");
    let gain = |t: &mut TestGame, p: PlayerId| {
        cast_from_hand(t, p, "Angel's Mercy");
    };
    // Two of her ("an additional time" each), and the creature under another player's
    // control: its abilities still trigger additional times.
    let mut t = TestGame::new(2);
    let troi = t.battlefield(P0, "Lwaxana Troi, Charming Guest");
    let mut second = (*card("Lwaxana Troi, Charming Guest")).clone();
    second.faces[0].chars.supertypes = Default::default();
    let second = t.place_def(P0, Arc::new(second), Zone::Battlefield);
    let mate = t.battlefield(P0, "Ajani's Pridemate");
    rich(&mut t, P0);
    for her in [troi, second] {
        t.activate(P0, her, 0, &[mate.into()]).unwrap();
        t.resolve_all();
    }
    gain(&mut t, P0);
    assert_eq!(t.counters(mate, P1P1), 3);
    t.set_step(P1, Step::PrecombatMain);
    cast_at(&mut t, P1, "Control Magic", mate);
    gain(&mut t, P1);
    assert_eq!(t.counters(mate, P1P1), 6);
    // Another player controls her, still tapped.
    let mut t = TestGame::new(2);
    let troi = t.battlefield(P0, "Lwaxana Troi, Charming Guest");
    let mate = t.battlefield(P0, "Ajani's Pridemate");
    rich(&mut t, P0);
    t.activate(P0, troi, 0, &[mate.into()]).unwrap();
    t.resolve_all();
    t.set_step(P1, Step::PrecombatMain);
    cast_at(&mut t, P1, "Control Magic", troi);
    assert_eq!(t.obj_now(troi).controller, P1);
    t.set_step(P0, Step::PrecombatMain);
    gain(&mut t, P0);
    assert_eq!(t.counters(mate, P1P1), 2);
}

// --- Other replacements ----------------------------------------------------------------

#[test]
fn dr_mccoy_heals_instead_of_destruction() {
    cr!("614.1a", "701.69a", "701.8b", "704.5g");
    ruling!(
        "Dr. McCoy, Surly Surgeon",
        "Dr. McCoy's replacement effect applies whether the creature would be destroyed due to lethal damage or any other reason."
    );
    supported("Dr. McCoy, Surly Surgeon");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[bears.into()]);
    t.enter(P0, "Dr. McCoy, Surly Surgeon");
    t.resolve_all();
    assert_eq!(t.counters(bears, P1P1), 1);
    // Lethal damage (3 on a 3/3): no counters, no damage, untapped.
    hits(&mut t, bears);
    assert!(t.on_battlefield(bears));
    let o = t.obj_now(bears);
    assert_eq!((o.damage, o.tapped), (0, false));
    assert_eq!((t.counters(bears, P1P1), t.pt(bears)), (0, (2, 2)));
    // Without a counter, it dies.
    hits(&mut t, bears);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    // "Destroy": the same, with every counter removed at once.
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.obj_mut(giant).counters.insert(P1P1.into(), 3);
    t.g.obj_mut(giant).counters.insert("flying".into(), 1);
    t.g.dirty = true;
    cast_at(&mut t, P1, "Murder", giant);
    assert!(t.on_battlefield(giant));
    assert_eq!(
        (t.counters(giant, P1P1), t.counters(giant, "flying")),
        (0, 1)
    );
    // It isn't regeneration: "It can't be regenerated" doesn't matter, and an attacking
    // creature stays in combat.
    t.g.obj_mut(giant).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    cast_at(&mut t, P1, "Terminate", giant);
    assert!(t.on_battlefield(giant));
    t.g.obj_mut(giant).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    declare(&mut t, &[(giant, P1.into())]);
    cast_at(&mut t, P1, "Murder", giant);
    assert_eq!(attacked_by(&t, giant), Some(P1.into()));
    assert_eq!(t.counters(giant, P1P1), 0);
}

#[test]
fn dr_mccoy_doesnt_replace_sacrifice_or_no_toughness() {
    cr!("701.21a", "704.5f", "704.5h");
    ruling!(
        "Dr. McCoy, Surly Surgeon",
        "It doesn't replace effects or costs that require you to sacrifice a creature with a +1/+1 counter on it or reduce the toughness of a creature with a +1/+1 counter on it to 0 or less."
    );
    let board = || {
        let mut t = TestGame::new(2);
        let mccoy = t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.obj_mut(bears).counters.insert(P1P1.into(), 1);
        t.g.obj_mut(mccoy).counters.insert(P1P1.into(), 1);
        t.g.dirty = true;
        (t, mccoy, bears)
    };
    // Last Gasp: -3/-3.
    let (mut t, ..) = board();
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    cast_at(&mut t, P1, "Last Gasp", bears);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    let (mut t, _, bears) = board();
    let altar = t.battlefield(P0, "Ashnod's Altar");
    t.answer_choose(P0, &[bears.into()]);
    t.activate(P0, altar, 0, &[]).unwrap();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    // McCoy himself isn't "another creature", and an opponent's creature isn't yours.
    let (mut t, mccoy, _) = board();
    cast_at(&mut t, P1, "Murder", mccoy);
    assert!(t.in_graveyard(P0, "Dr. McCoy, Surly Surgeon"));
    let (mut t, ..) = board();
    let theirs = t.battlefield(P1, "Hill Giant");
    t.g.obj_mut(theirs).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    cast_at(&mut t, P0, "Murder", theirs);
    assert!(t.in_graveyard(P1, "Hill Giant"));
    // Damage from a source with deathtouch, once.
    let (mut t, _, bears) = board();
    let snake = t.battlefield(P1, "Typhoid Rats");
    t.attack(&[(bears, P1.into())], &[(snake, bears)]);
    assert!(t.on_battlefield(bears));
    assert_eq!((t.counters(bears, P1P1), t.obj_now(bears).damage), (0, 0));
}

#[test]
fn dr_mccoy_and_creatures_destroyed_together() {
    cr!("614.4", "614.6", "704.3", "704.5g", "701.8b");
    // Wrath of God destroys him too: his effect applies to the others' destruction.
    let mut t = TestGame::new(2);
    let mccoy = t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.obj_mut(bears).counters.insert(P1P1.into(), 2);
    t.g.obj_mut(mccoy).counters.insert(P1P1.into(), 1);
    t.g.obj_mut(giant).counters.insert("flying".into(), 1);
    t.g.dirty = true;
    t.set_step(P1, Step::PrecombatMain);
    cast_from_hand(&mut t, P1, "Wrath of God");
    assert!(!t.on_battlefield(mccoy) && !t.on_battlefield(giant));
    assert!(t.on_battlefield(bears));
    assert_eq!(t.counters(bears, P1P1), 0);
    // Lethal damage to both at once.
    let mut t = TestGame::new(2);
    let mccoy = t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.obj_mut(bears).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    t.set_step(P1, Step::PrecombatMain);
    cast_from_hand(&mut t, P1, "Anger of the Gods");
    assert!(!t.on_battlefield(mccoy) && t.on_battlefield(bears));
    assert_eq!((t.obj_now(bears).damage, t.pt(bears)), (0, (2, 2)));
    // Two of him, each "another creature" for the other.
    let mut t = TestGame::new(2);
    let first = t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
    let mut other = (*card("Dr. McCoy, Surly Surgeon")).clone();
    other.faces[0].chars.supertypes = Default::default();
    let second = t.place_def(P0, Arc::new(other), Zone::Battlefield);
    for c in [first, second] {
        t.g.obj_mut(c).counters.insert(P1P1.into(), 1);
    }
    t.g.dirty = true;
    t.set_step(P1, Step::PrecombatMain);
    cast_from_hand(&mut t, P1, "Wrath of God");
    for c in [first, second] {
        assert!(t.on_battlefield(c));
        assert_eq!(t.counters(c, P1P1), 0);
    }
}

#[test]
fn dr_mccoy_with_regeneration_indestructible_and_a_new_controller() {
    cr!("616.1", "701.19a", "702.12b", "701.69a");
    // A regeneration shield: the creature's controller chooses which effect applies.
    let mut seen = Vec::new();
    for first in [0usize, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
        let boa = t.battlefield(P0, "River Boa");
        t.g.obj_mut(boa).counters.insert(P1P1.into(), 1);
        t.g.dirty = true;
        rich(&mut t, P0);
        t.activate(P0, boa, 0, &[]).unwrap();
        t.resolve_all();
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        cast_at(&mut t, P1, "Murder", boa);
        assert!(t.on_battlefield(boa));
        seen.push((t.obj_now(boa).tapped, t.counters(boa, P1P1)));
    }
    seen.sort();
    assert_eq!(seen, [(false, 0), (true, 1)]);
    // Indestructible: it wouldn't be destroyed, so it keeps its counters.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
    let myr = t.battlefield(P0, "Darksteel Myr");
    t.g.obj_mut(myr).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    cast_at(&mut t, P1, "Murder", myr);
    assert_eq!(t.counters(myr, P1P1), 1);
    // An opponent's creature while you control it. The damage healed counts no more for the
    // rest of the turn: 2 more on a 2/2.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dr. McCoy, Surly Surgeon");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.obj_mut(bears).counters.insert(P1P1.into(), 1);
    t.g.dirty = true;
    cast_at(&mut t, P0, "Act of Treason", bears);
    cast_at(&mut t, P1, "Lightning Bolt", bears);
    assert!(t.on_battlefield(bears));
    assert_eq!((t.obj_now(bears).damage, t.pt(bears)), (0, (2, 2)));
    cast_at(&mut t, P1, "Shock", bears);
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
}

#[test]
fn flitwing_makes_clues_instead() {
    cr!("111.10f", "614.1a", "616.1e");
    release_note!("Flitwing, Lyev Detective", "1d9bdadd");
    release_note!("Flitwing, Lyev Detective", "5bbbd8fc");
    supported("Flitwing, Lyev Detective");
    for yes in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Flitwing, Lyev Detective");
        t.answer_yes(P0, yes);
        cast_from_hand(&mut t, P0, "Raise the Alarm");
        let clues = t.named_on_battlefield("Clue Token");
        let soldiers = t.named_on_battlefield("Soldier Token");
        assert_eq!(
            (clues.len(), soldiers.len()),
            if yes { (2, 0) } else { (0, 2) }
        );
        if yes {
            let o = t.obj_now(clues[0]);
            assert!(!o.is(CardType::Creature) && o.chars.colors.is_colorless());
        }
    }
    // Hero of Bladehold: two tapped Clues, not attacking.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Flitwing, Lyev Detective");
    let hero = t.battlefield(P0, "Hero of Bladehold");
    t.answer_yes(P0, true);
    declare(&mut t, &[(hero, P1.into())]);
    t.resolve_all();
    let clues = t.named_on_battlefield("Clue Token");
    assert_eq!(clues.len(), 2);
    for c in clues {
        assert!(t.obj_now(c).tapped);
        assert_eq!(attacked_by(&t, c), None);
    }
    // An opponent's tokens aren't yours.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Flitwing, Lyev Detective");
    cast_from_hand(&mut t, P1, "Raise the Alarm");
    assert_eq!(t.named_on_battlefield("Soldier Token").len(), 2);
}

#[test]
fn one_choice_for_all_the_tokens_of_a_creation() {
    cr!("614.5", "616.1f");
    interp!("for-each-tokens-counters-life-one-event");
    // Bestial Menace: "Create a 1/1 green Snake creature token, a 2/2 green Wolf creature
    // token, and a 3/3 green Elephant creature token."
    let menace = |with: &str, yes: bool, setup: &dyn Fn(&mut TestGame)| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        setup(&mut t);
        t.answer_yes(P0, yes);
        // (A second question would be answered the other way.)
        t.answer_yes(P0, !yes);
        cast_from_hand(&mut t, P0, "Bestial Menace");
        let asked = |f: fn(&Decision) -> bool| t.asked().iter().filter(|(_, d)| f(d)).count();
        let questions = asked(|d| matches!(d, Decision::YesNo { .. }));
        assert_eq!(questions, 1, "{with}");
        let mut names: Vec<String> =
            t.g.permanents()
                .filter(|o| o.is_token())
                .map(|o| o.chars.name.to_string())
                .collect();
        names.sort();
        names
    };
    let as_it_was = ["Elephant Token", "Snake Token", "Wolf Token"];
    for with in ["Flitwing, Lyev Detective", "Jinnie Fay, Jetmir's Second"] {
        assert_eq!(menace(with, false, &|_| ()), as_it_was, "{with}");
    }
    let flitwing = "Flitwing, Lyev Detective";
    assert_eq!(menace(flitwing, true, &|_| ()), ["Clue Token"; 3]);
    // Jinnie Fay: "that many 2/2 green Cat creature tokens with haste or that many 3/1
    // green Dog creature tokens with vigilance."
    let dogs = menace("Jinnie Fay, Jetmir's Second", true, &|t| {
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
    });
    assert_eq!(dogs, ["Dog Token"; 3]);
    // Esix: "The first time you would create one or more tokens during each of your turns,
    // you may instead choose a creature other than Esix and create that many tokens that
    // are copies of that creature."
    let copies = menace("Esix, Fractal Bloom", true, &|t| {
        for what in ["Hill Giant", "Grizzly Bears"] {
            let c = t.battlefield(P1, what);
            t.answer_choose(P0, &[c.into()]);
        }
    });
    assert_eq!(copies, ["Hill Giant"; 3]);
}

#[test]
fn one_order_of_the_effects_on_a_creation_of_tokens() {
    cr!("616.1", "614.5");
    interp!("for-each-tokens-counters-life-one-event");
    // Academy Manufactor: "If you would create a Clue, Food, or Treasure token, instead create
    // one of each." Applied before Flitwing, two of each become six Clues; after her, it makes
    // one of each of the two Clues.
    let mut seen = Vec::new();
    for first in [0usize, 1] {
        let snack = custom_card(
            "Test Snack",
            "Sorcery",
            None,
            "Create a Food token and a Treasure token.",
        );
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Flitwing, Lyev Detective");
        t.battlefield(P0, "Academy Manufactor");
        rich(&mut t, P0);
        let c = t.custom(P0, snack, Zone::Hand(P0));
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        // (A second question would be answered the other way.)
        t.answer(P0, DecisionKind::Replacement, Answer::Index(1 - first));
        t.answer_yes(P0, true);
        t.answer_yes(P0, false);
        t.cast(P0, c).go();
        t.resolve_all();
        seen.push(
            ["Clue Token", "Food Token", "Treasure Token"]
                .map(|name| t.named_on_battlefield(name).len()),
        );
    }
    seen.sort();
    assert_eq!(seen, [[2, 2, 2], [6, 0, 0]]);
}

#[test]
fn a_choice_for_each_creation_of_tokens() {
    cr!("614.5", "608.2c", "608.2f");
    interp!("create-verbs-of-one-sentence-separate-instructions");
    interp!("for-each-tokens-counters-life-one-event");
    // Frost Fair Lure Fish: "create two 1/1 blue Fish creature tokens and create two tapped
    // Treasure tokens".
    let card = custom_card(
        "Test Catch",
        "Sorcery",
        None,
        "Create two 1/1 blue Fish creature tokens and create two tapped Treasure tokens.",
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Flitwing, Lyev Detective");
    rich(&mut t, P0);
    let c = t.custom(P0, card, Zone::Hand(P0));
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.cast(P0, c).go();
    t.resolve_all();
    let n = |name: &str| t.named_on_battlefield(name).len();
    assert_eq!(
        (n("Fish Token"), n("Treasure Token"), n("Clue Token")),
        (2, 0, 2)
    );
    assert!(t
        .named_on_battlefield("Clue Token")
        .iter()
        .all(|c| t.obj_now(*c).tapped));
    // Furygale Flocking: "For each opponent, create two 3/3 blue and red Elemental creature
    // tokens with flying that attack that opponent this turn if able." Each opponent's are a
    // creation of their own, though made at the same time as the others'.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Flitwing, Lyev Detective");
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    cast_from_hand(&mut t, P0, "Furygale Flocking");
    let n = |name: &str| t.named_on_battlefield(name).len();
    assert_eq!((n("Elemental Token"), n("Clue Token")), (2, 2));
}

// --- Anthems ---------------------------------------------------------------------------

#[test]
fn hemmer_protects_spacecraft_during_your_turn() {
    cr!("702.11b", "115.4");
    supported("Hemmer, Fixing What Is Broken");
    let mut t = TestGame::new(2);
    let hemmer = t.battlefield(P0, "Hemmer, Fixing What Is Broken");
    let ship = t.battlefield(P0, "Wurmwall Sweeper");
    let ring = t.battlefield(P0, "Sol Ring");
    let theirs = t.battlefield(P1, "Wurmwall Sweeper");
    let hexproof = |t: &mut TestGame, id: ObjectId| {
        t.g.recompute();
        t.obj_now(id).has_keyword(KeywordKind::Hexproof)
    };
    assert!(hexproof(&mut t, ship));
    assert!(!hexproof(&mut t, ring) && !hexproof(&mut t, theirs));
    // Nothing to target but a Spacecraft with hexproof, and on their own turn it has none.
    for (whose, ok) in [(P0, false), (P1, true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Hemmer, Fixing What Is Broken");
        let ship = t.battlefield(P0, "Wurmwall Sweeper");
        t.advance_to(whose, Step::PrecombatMain);
        rich(&mut t, P1);
        let disenchant = t.hand(P1, "Disenchant");
        let cast = t.cast(P1, disenchant).target(ship).try_go();
        assert_eq!(cast.is_ok(), ok);
    }
    // He becomes tapped: a loot.
    t.library_top(P0, "Forest");
    t.g.tap(hemmer);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (0, 1));
    // Not during another player's turn.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!hexproof(&mut t, ship));
}

#[test]
fn meatsqueak_counts_foods_by_sevens() {
    cr!("611.3a", "613.4c");
    release_note!("Meatsqueak, Hoard Lord", "164f1cc5");
    supported("Meatsqueak, Hoard Lord");
    let mut t = TestGame::new(2);
    let lord = t.battlefield(P0, "Meatsqueak, Hoard Lord");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let mine = t.battlefield(P0, "Ravenous Squirrel");
    let theirs = t.battlefield(P1, "Ravenous Squirrel");
    t.battlefield(P1, "Gingerbrute");
    for n in 1..=14 {
        t.battlefield(P0, "Gingerbrute");
        t.g.recompute();
        let k = 3 * (n / 7);
        assert_eq!(t.pt(lord), (2 + k, 3 + k), "{n} Foods");
        assert_eq!(t.pt(mine), (1 + k, 1 + k), "{n} Foods");
    }
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(t.pt(theirs), (1, 1), "not a Squirrel you control");
}

#[test]
fn meatsqueak_makes_one_food_a_turn() {
    cr!("603.2", "111.10b", "603.10a");
    let foods = |t: &TestGame| t.named_on_battlefield("Food Token").len();
    let mut t = TestGame::new(2);
    let lord = t.battlefield(P0, "Meatsqueak, Hoard Lord");
    // Any other creature, an opponent's too; no second one the same turn.
    for (p, creature) in [(P1, "Hill Giant"), (P0, "Grizzly Bears")] {
        let c = t.battlefield(p, creature);
        cast_at(&mut t, P0, "Murder", c);
        assert_eq!(foods(&t), 1, "{creature}");
    }
    // Two at once on the next turn, he among them: once for the other.
    t.advance_to(P1, Step::PrecombatMain);
    t.battlefield(P1, "Hill Giant");
    cast_from_hand(&mut t, P1, "Wrath of God");
    assert!(!t.on_battlefield(lord));
    assert_eq!(foods(&t), 2);
    // Dying alone, he makes none.
    let mut t = TestGame::new(2);
    let lord = t.battlefield(P0, "Meatsqueak, Hoard Lord");
    cast_at(&mut t, P1, "Murder", lord);
    assert!(!t.on_battlefield(lord));
    assert_eq!(foods(&t), 0);
}

#[test]
fn nephilim_epochal_leads_the_nephilim() {
    cr!("509.1b", "613.4c", "105.2");
    supported("Nephilim Epochal");
    let mut t = TestGame::new(2);
    let card = t.library_top(P0, "Glint-Eye Nephilim");
    let epochal = t.enter(P0, "Nephilim Epochal");
    t.answer_choose(P0, &[card.into()]);
    t.resolve_all();
    assert!(t.in_hand(P0, "Glint-Eye Nephilim"));
    assert_eq!(t.pt(epochal), (4, 4));
    let witch = t.battlefield(P0, "Witch-Maw Nephilim");
    let ink = t.battlefield(P0, "Ink-Treader Nephilim");
    let theirs = t.battlefield(P1, "Dune-Brood Nephilim");
    t.g.recompute();
    assert_eq!(t.pt(epochal), (6, 6));
    assert_eq!((t.pt(witch), t.pt(ink)), ((3, 3), (5, 5)));
    assert_eq!(t.pt(theirs), (3, 3));
    // One color can't block them; no color and two colors can.
    let green = t.battlefield(P1, "Grizzly Bears");
    let colorless = t.battlefield(P1, "Memnite");
    let two = t.battlefield(P1, "Watchwolf");
    let other = t.battlefield(P0, "Hill Giant");
    declare(&mut t, &[(witch, P1.into()), (other, P1.into())]);
    for (b, ok) in [(green, false), (colorless, true), (two, true)] {
        assert_eq!(t.g.can_block(b, witch), ok);
        assert!(t.g.can_block(b, other));
    }
}

#[test]
fn extraction_integrant_weakens_each_blocker() {
    cr!("509.3b", "702.111b", "603.2");
    ruling!(
        "Extraction Integrant",
        "If an artifact creature you control is blocked by more than one creature, the triggered ability granted by Extraction Integrant will trigger once for each of those creatures."
    );
    supported("Extraction Integrant");
    let mut t = TestGame::new(2);
    let borg = t.battlefield(P0, "Extraction Integrant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let a = t.battlefield(P1, "Memnite");
    let b = t.battlefield(P1, "Hill Giant");
    let c = t.battlefield(P1, "Serra Angel");
    t.g.recompute();
    assert!(t.obj_now(borg).has_keyword(KeywordKind::Menace));
    assert!(!t.obj_now(bears).has_keyword(KeywordKind::Menace));
    t.attack(
        &[(borg, P1.into()), (bears, P1.into())],
        &[(a, borg), (b, borg), (c, bears)],
    );
    // The 1/1 died of the trigger, the giant is a 2/2, and the Angel that blocked the Bears
    // is as it was.
    assert!(t.in_graveyard(P1, "Memnite"));
    assert_eq!(t.pt(b), (2, 2));
    assert_eq!(t.pt(c), (4, 4));
    // Another artifact creature of yours has it too, not an opponent's.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Extraction Integrant");
    let frog = t.battlefield(P0, "Frogmite");
    let x = t.battlefield(P1, "Serra Angel");
    let y = t.battlefield(P1, "Serra Angel");
    t.attack(&[(frog, P1.into())], &[(x, frog), (y, frog)]);
    assert_eq!((t.pt(x), t.pt(y)), ((3, 3), (3, 3)));
}

#[test]
fn extraction_integrant_ignores_a_creature_put_onto_the_battlefield_blocking() {
    cr!("509.3b", "509.4");
    // Flash Foliage: "Create a 1/1 green Saproling creature token that's blocking target
    // creature attacking you."
    let foliage = |t: &mut TestGame, attacker: ObjectId| {
        declare(t, &[(attacker, P1.into())]);
        t.advance_to_step(Step::DeclareBlockers);
        cast_at(t, P1, "Flash Foliage", attacker);
        let saproling = t.named_on_battlefield("Saproling Token");
        assert_eq!(saproling.len(), 1);
        assert!(t.g.is_blocking(saproling[0]));
        saproling[0]
    };
    let mut t = TestGame::new(2);
    let borg = t.battlefield(P0, "Extraction Integrant");
    let saproling = foliage(&mut t, borg);
    assert_eq!(t.pt(saproling), (1, 1));
}

#[test]
fn the_muckslinger_gang_grows_creatures_everywhere() {
    cr!("109.2a", "109.2b", "400.11", "611.3a", "613.4c", "208.3");
    release_note!("The Muckslinger Gang", "a795172a");
    supported("The Muckslinger Gang");
    let mut t = TestGame::new(2);
    let gang = t.battlefield(P0, "The Muckslinger Gang");
    let field = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let mut cards = vec![
        t.hand(P0, "Grizzly Bears"),
        t.graveyard(P0, "Grizzly Bears"),
        t.library_top(P0, "Grizzly Bears"),
        t.exile(P0, "Grizzly Bears"),
        t.command(P0, "Grizzly Bears"),
    ];
    let their_card = t.graveyard(P1, "Grizzly Bears");
    t.g.recompute();
    assert_eq!(
        (t.pt(gang), t.pt(field), t.pt(theirs)),
        ((3, 3), (5, 5), (2, 2))
    );
    for c in &cards {
        assert_eq!(t.pt(*c), (5, 5), "{:?}", t.zone(*c));
    }
    assert_eq!(t.pt(their_card), (2, 2));
    // The spell, yours and not an opponent's.
    rich(&mut t, P0);
    let spell = t.cast(P0, cards.remove(0)).go();
    t.g.recompute();
    assert_eq!(t.pt(spell), (5, 5));
    t.resolve_all();
    // Attacking and blocking creatures lose the bonus.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Muckslinger Gang");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    declare(&mut t, &[(a, P1.into())]);
    t.g.recompute();
    assert_eq!((t.pt(a), t.pt(b)), ((2, 2), (6, 6)));
    t.advance_to(P0, Step::PostcombatMain);
    t.g.recompute();
    assert_eq!((t.pt(a), t.life(P1)), ((5, 5), 18));
}

// --- Restrictions ----------------------------------------------------------------------

#[test]
fn quark_keeps_his_treasure() {
    cr!("101.2", "701.21a", "118.3", "601.2h");
    ruling!(
        "Quark, Humble Proprietor",
        "You can't sacrifice them to pay any cost that requires you to sacrifice an artifact or to pay the cost of their own abilities."
    );
    ruling!(
        "Quark, Humble Proprietor",
        "You can't try to sacrifice a Treasure token, fail, and therefore ignore the effect."
    );
    supported("Quark, Humble Proprietor");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Quark, Humble Proprietor");
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    let treasure = t.named_on_battlefield("Treasure Token")[0];
    assert_eq!(t.obj_now(treasure).controller, P0);
    // Not for its own mana ability, nor to pay another cost: Atog's "Sacrifice an artifact"
    // needs another artifact.
    assert!(t.activate(P0, treasure, 0, &[]).is_err());
    let atog = t.battlefield(P0, "Atog");
    assert!(t.activate(P0, atog, 0, &[]).is_err());
    t.battlefield(P0, "Sol Ring");
    t.answer_choose(P0, &[treasure.into()]);
    t.activate(P0, atog, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(treasure) && t.in_graveyard(P0, "Sol Ring"));
    // An opponent sacrifices theirs.
    t.set_step(P1, Step::PrecombatMain);
    cast_from_hand(&mut t, P1, "Strike It Rich");
    let theirs = t
        .named_on_battlefield("Treasure Token")
        .into_iter()
        .find(|c| t.obj_now(*c).controller == P1)
        .unwrap();
    t.activate(P1, theirs, 0, &[]).unwrap();
    assert!(!t.on_battlefield(theirs));
}

#[test]
fn quarks_treasure_isnt_sacrificed_to_an_edict() {
    cr!("101.2", "701.21a", "608.2d");
    ruling!(
        "Quark, Humble Proprietor",
        "If an effect instructs you to sacrifice a Treasure token, you can't and that token remains on the battlefield."
    );
    ruling!(
        "Quark, Humble Proprietor",
        "If an effect instructs you to sacrifice an artifact and you control any artifacts that aren't Treasure tokens, you must sacrifice one of those other artifacts."
    );
    // "Target player sacrifices an artifact."
    let edict = |with_ring: bool| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Quark, Humble Proprietor");
        t.advance_to(P0, Step::PrecombatMain);
        let treasure = {
            t.advance_to(P1, Step::PrecombatMain);
            t.resolve_all();
            t.named_on_battlefield("Treasure Token")[0]
        };
        if with_ring {
            t.battlefield(P0, "Sol Ring");
        }
        let edict = custom_card(
            "Test Edict",
            "Sorcery",
            None,
            "Target player sacrifices an artifact of their choice.",
        );
        let c = t.custom(P1, edict, Zone::Hand(P1));
        t.answer_choose(P0, &[treasure.into()]);
        rich(&mut t, P1);
        t.cast(P1, c).target(P0).go();
        t.resolve_all();
        (t.on_battlefield(treasure), t.in_graveyard(P0, "Sol Ring"))
    };
    assert_eq!(edict(true), (true, true));
    assert_eq!(edict(false), (true, false));
}

#[test]
fn jace_taxes_attacks_on_jaces() {
    cr!("508.1c", "611.2c", "507.1");
    supported("Jace, Multiverse Architect");
    // P1's turn: they pay, or don't.
    let start = |pay: bool| {
        let mut t = TestGame::new(2);
        let jace = t.battlefield(P0, "Jace, Multiverse Architect");
        let chandra = t.battlefield(P0, "Chandra, Pyromaster");
        let giant = t.battlefield(P1, "Hill Giant");
        t.lands(P1, "Mountain", 2);
        t.advance_to(P1, Step::PrecombatMain);
        t.answer_yes(P1, pay);
        t.advance_to(P1, Step::BeginningOfCombat);
        t.resolve_all();
        t.clear_answers();
        (t, jace, chandra, giant)
    };
    let (t, jace, chandra, giant) = start(false);
    for (what, ok) in [
        (Entity::from(jace), false),
        (chandra.into(), true),
        (P0.into(), true),
    ] {
        assert_eq!(t.g.can_attack_target(giant, what), ok, "{what:?}");
    }
    let (t, jace, _, giant) = start(true);
    assert!(t.g.can_attack_target(giant, jace.into()));
    // A Jace that comes later, and a creature they get later, this turn; not the next.
    let (mut t, jace, _, giant) = start(false);
    let mind = t.battlefield(P0, "Jace Beleren");
    let late = t.battlefield(P1, "Raging Goblin");
    t.g.recompute();
    for a in [giant, late] {
        for j in [jace, mind] {
            assert!(!t.g.can_attack_target(a, j.into()));
        }
    }
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P1, "Forest", 1);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.g.can_attack_target(giant, jace.into()));
}

#[test]
fn jace_exchanges_a_permanent_for_the_next_one_in_the_library() {
    cr!("701.13a", "608.2b", "602.2b", "306.5b");
    // "Exile another target planeswalker or creature you control. Reveal cards from the top
    // of your library until you reveal a creature or planeswalker card. ..."
    let start = |top: &str| {
        let mut t = TestGame::new(2);
        let jace = t.battlefield(P0, "Jace, Multiverse Architect");
        let giant = t.battlefield(P0, "Hill Giant");
        let next = t.library_top(P0, top);
        let revealed = ["Shock", "Forest"].map(|n| t.library_top(P0, n));
        (t, jace, giant, next, revealed)
    };
    let bottom = |t: &TestGame, cards: &[ObjectId]| {
        let library = &t.g.player(P0).library;
        cards.iter().all(|c| {
            let at = library.iter().position(|o| *o == t.g.current(*c));
            // The top of the library is its end.
            at.is_some_and(|at| at < cards.len())
        })
    };
    for (top, loyalty) in [("Serra Angel", 0), ("Chandra, Pyromaster", 4)] {
        let (mut t, jace, giant, next, revealed) = start(top);
        let (before, size) = (t.counters(jace, "loyalty"), t.library_size(P0));
        t.activate(P0, jace, 1, &[giant.into()]).unwrap();
        t.resolve_all();
        assert_eq!(t.zone(giant), Zone::Exile);
        let o = t.obj_now(next);
        assert_eq!((o.zone, o.controller), (Zone::Battlefield, P0), "{top}");
        assert_eq!(t.counters(next, "loyalty"), loyalty, "{top}");
        assert!(bottom(&t, &revealed));
        assert_eq!(t.library_size(P0), size - 1);
        assert_eq!(t.counters(jace, "loyalty"), before - 3);
    }
    // Its only target gone, the ability does nothing.
    let (mut t, jace, giant, next, _) = start("Serra Angel");
    t.activate(P0, jace, 1, &[giant.into()]).unwrap();
    cast_at(&mut t, P1, "Murder", giant);
    t.resolve_all();
    assert_eq!(t.zone(next), Zone::Library(P0));
    // Neither Jace himself nor an opponent's creature.
    let mut t = TestGame::new(2);
    let jace = t.battlefield(P0, "Jace, Multiverse Architect");
    let theirs = t.battlefield(P1, "Hill Giant");
    for target in [jace, theirs] {
        assert!(t.activate(P0, jace, 1, &[target.into()]).is_err());
    }
    // No such card: all of them are revealed and put on the bottom.
    let bears = t.battlefield(P0, "Grizzly Bears");
    let size = t.library_size(P0);
    t.activate(P0, jace, 1, &[bears.into()]).unwrap();
    t.resolve_all();
    assert_eq!((t.zone(bears), t.library_size(P0)), (Zone::Exile, size));
}

#[test]
fn jace_asks_each_opponent_of_a_team() {
    cr!("805.4d", "508.1c");
    // "They may pay {2}": once for each opponent whose turn it is, about their own creatures.
    let mut t = TestGame::with_config(
        4,
        GameConfig {
            variant: Variant::TwoHeadedGiant,
            teams: Some(vec![0, 0, 1, 1]),
            ..Default::default()
        },
    );
    let jace = t.battlefield(P0, "Jace, Multiverse Architect");
    let theirs = [P2, P3].map(|p| {
        t.lands(p, "Mountain", 2);
        t.battlefield(p, "Hill Giant")
    });
    t.advance_to(P2, Step::PrecombatMain);
    t.answer_yes(P2, true);
    t.answer_yes(P3, false);
    t.advance_to(P2, Step::BeginningOfCombat);
    t.resolve_all();
    let can = theirs.map(|c| t.g.can_attack_target(c, jace.into()));
    assert_eq!(can, [true, false]);
}

#[test]
fn sulu_is_three_times_the_pilot() {
    cr!("702.122a", "702.184a", "702.184c", "613.11");
    supported("Sulu, Heroic Helmsman");
    // Station: 6 charge counters for his power 2.
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Sulu, Heroic Helmsman");
    let ship = t.battlefield(P0, "Wurmwall Sweeper");
    t.answer_choose(P0, &[sulu.into()]);
    t.activate(P0, ship, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(ship, "charge"), 6);
    assert_eq!(t.pt(sulu), (2, 2), "his power doesn't change");
    // A Planet isn't a Spacecraft.
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Sulu, Heroic Helmsman");
    let planet = t.battlefield(P0, "Evendo, Waking Haven");
    t.answer_choose(P0, &[sulu.into()]);
    let i = station_index(&t, planet);
    t.activate(P0, planet, i, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(planet, "charge"), 2);
    // Crew 6 alone; a creature with power 2 can't.
    for (who, ok) in [("Sulu, Heroic Helmsman", true), ("Grizzly Bears", false)] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, who);
        let ship = t.custom(
            P0,
            custom_card("Test Barge", "Artifact — Vehicle", Some((4, 4)), "Crew 6"),
            Zone::Battlefield,
        );
        t.answer_choose(P0, &[c.into()]);
        assert_eq!(t.activate(P0, ship, 0, &[]).is_ok(), ok, "{who}");
    }
}

/// The index of the station ability among the activated abilities of `id`.
fn station_index(t: &TestGame, id: ObjectId) -> usize {
    let abilities = t.obj_now(id).chars.abilities.iter();
    abilities
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .position(|a| a.text.to_lowercase().contains("station"))
        .expect("no station ability")
}

#[test]
fn sulu_leaving_before_the_station_ability_resolves() {
    cr!("604.2", "702.184a", "702.184c");
    interp!("stationing-creatures-own-ability-ends-as-it-leaves");
    ruling!(
        "Tapestry Warden",
        "but you no longer control Tapestry Warden at the time that ability resolves, use the power of the creature tapped"
    );
    let sulu = "Sulu, Heroic Helmsman";
    let warden = "Tapestry Warden";
    for (name, response, n) in [
        // His ability's effect ended as he left; his power was 2.
        (sulu, Some("Murder"), 2),
        // Still there, under an opponent's control.
        (sulu, Some("Ray of Command"), 6),
        // A 1/1 without abilities.
        (sulu, Some("Turn to Frog"), 1),
        // The Warden, a 3/4, is a creature you control, until it's gone with its ability.
        (warden, None, 4),
        (warden, Some("Murder"), 3),
    ] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, name);
        let ship = t.battlefield(P0, "Wurmwall Sweeper");
        t.answer_choose(P0, &[c.into()]);
        t.activate(P0, ship, 0, &[]).unwrap();
        if let Some(r) = response {
            cast_at(&mut t, P1, r, c);
        }
        t.resolve_all();
        assert_eq!(t.counters(ship, "charge"), n, "{name}, {response:?}");
    }
}

#[test]
fn sulus_multiplied_power_and_two_greater() {
    cr!("613.11", "613.7a", "702.184c", "702.122a");
    // Stoic Star-Captain: "Each creature you control crews Vehicles and stations permanents
    // as though its power were 2 greater." Coming after Sulu, 2 x 3 + 2; before him,
    // (2 + 2) x 3.
    for (captain_first, n) in [(false, 8), (true, 12)] {
        let mut t = TestGame::new(2);
        let names = ["Sulu, Heroic Helmsman", "Stoic Star-Captain"];
        let (sulu, _) = if captain_first {
            let c = t.battlefield(P0, names[1]);
            (t.battlefield(P0, names[0]), c)
        } else {
            (t.battlefield(P0, names[0]), t.battlefield(P0, names[1]))
        };
        let ship = t.battlefield(P0, "Wurmwall Sweeper");
        t.answer_choose(P0, &[sulu.into()]);
        t.activate(P0, ship, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(ship, "charge"), n);
    }
}

#[test]
fn sulus_toughness_isnt_multiplied() {
    cr!("702.184c");
    interp!("toughness-rather-than-power-as-though-greater");
    // Tapestry Warden: "Each creature you control with toughness greater than its power
    // stations permanents using its toughness rather than its power."
    assert_eq!(
        stationed_with_warden("Sulu, Heroic Helmsman", &[("+0/+1", 1)]),
        3
    );
    assert_eq!(stationed_with_warden("Sulu, Heroic Helmsman", &[]), 6);
}

#[test]
fn tapestry_warden_looks_at_a_creatures_final_power_and_toughness() {
    cr!("613.11", "613.4c", "702.184c");
    // Grizzly Bears with a +0/+1 counter is a 2/3: its toughness counts.
    assert_eq!(stationed_with_warden("Grizzly Bears", &[("+0/+1", 1)]), 3);
    assert_eq!(stationed_with_warden("Grizzly Bears", &[]), 2);
    // Horned Turtle, a 1/4, with four +1/+0 counters is a 5/4: its power counts.
    assert_eq!(stationed_with_warden("Horned Turtle", &[("+1/+0", 4)]), 5);
}

/// The charge counters `name`, with `counters` on it, puts on a Spacecraft beside a
/// Tapestry Warden.
fn stationed_with_warden(name: &str, counters: &[(&str, u32)]) -> u32 {
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, name);
    t.battlefield(P0, "Tapestry Warden");
    for (k, n) in counters {
        t.g.obj_mut(c).counters.insert((*k).into(), *n);
    }
    t.g.dirty = true;
    let ship = t.battlefield(P0, "Wurmwall Sweeper");
    t.answer_choose(P0, &[c.into()]);
    t.activate(P0, ship, 0, &[]).unwrap();
    t.resolve_all();
    t.counters(ship, "charge")
}
