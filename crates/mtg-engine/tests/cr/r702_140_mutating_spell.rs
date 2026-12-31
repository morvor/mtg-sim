//! CR 702.140f: any effect that refers to or modifies a mutating creature spell refers to or
//! modifies the mutated permanent it merges with as it resolves. (More in
//! `tests/keywords/k702_140_mutate_effects.rs`.)

use crate::r105_util::card_from_text;
use crate::r614_audit_common::{cast, obj, supported};
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::*;
use mtg_engine::stickers::{self, StickerKind};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const MUTATE: CastMethod = CastMethod::Keyword(KeywordKind::Mutate);

/// P0's Grizzly Bears, and P0's Gemrazer (4/4, green) cast to mutate onto them.
fn mutating(t: &mut TestGame) -> (ObjectId, ObjectId) {
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    let gemrazer = t.hand(P0, "Gemrazer");
    let pool = &mut t.g.players[P0.idx()].mana_pool;
    pool.add_type(ManaType::G, 3);
    (
        bears,
        t.cast(P0, gemrazer).method(MUTATE).target(bears).go(),
    )
}

/// The spell resolves; `p`, its controller, puts it on top of the creature or under it.
fn merges(t: &mut TestGame, p: PlayerId, on_top: bool) {
    t.answer(p, DecisionKind::Option, Answer::Index(usize::from(!on_top)));
    t.resolve_all();
}

fn attacks(t: &mut TestGame, creature: ObjectId) {
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(creature, Entity::Player(P1))], &[]);
    t.advance_to_step(Step::EndOfCombat);
}

#[test]
fn a_prevention_effect_about_a_mutating_spell_is_about_the_creature() {
    cr!("400.7c", "609.7a", "702.140f");
    // In response P1 prevents what it would deal: "Tap two untapped Wizards you control: Prevent
    // all damage target spell would deal this turn." (Shieldmage Elder), or "{1}: The next time a
    // green source of your choice would deal damage to you this turn, prevent that damage."
    for on_top in [true, false] {
        for shield in [
            None,
            Some("Shieldmage Elder"),
            Some("Circle of Protection: Green"),
        ] {
            let mut t = TestGame::new(2);
            let (bears, spell) = mutating(&mut t);
            t.g.turn.priority = Some(P1);
            match shield {
                Some("Shieldmage Elder") => {
                    let elder = t.battlefield(P1, "Shieldmage Elder");
                    t.battlefield(P1, "Fugitive Wizard");
                    t.activate(P1, elder, 1, &[obj(spell)]).expect("prevent");
                    t.resolve();
                }
                Some(circle) => {
                    let circle = t.battlefield(P1, circle);
                    t.lands(P1, "Plains", 1);
                    t.answer_choose(P1, &[obj(spell)]);
                    t.activate(P1, circle, 0, &[]).expect("prevent");
                    t.resolve();
                }
                None => {}
            }
            merges(&mut t, P0, on_top);
            assert!(t.g.is_live(bears) && t.g.current(spell) == bears);
            attacks(&mut t, bears);
            let power = if on_top { 4 } else { 2 };
            let dealt = if shield.is_some() { 0 } else { power };
            assert_eq!(
                t.life(P1),
                20 - dealt,
                "{shield:?} {on_top}: {}",
                t.dump_log()
            );
        }
    }
}

#[test]
fn who_gained_control_of_a_mutating_spell_controls_the_creature() {
    cr!("400.7a", "702.140c", "702.140f");
    // Aethersnatch: "Gain control of target spell. You may choose new targets for it." The
    // spell's controller chooses whether it's put on top.
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let (bears, spell) = mutating(&mut t);
        t.g.turn.priority = Some(P1);
        cast(&mut t, P1, "Aethersnatch", &[obj(spell)]);
        t.answer_yes(P1, false);
        t.resolve();
        assert_eq!(t.obj(spell).controller, P1);
        merges(&mut t, P1, on_top);
        let name = if on_top { "Gemrazer" } else { "Grizzly Bears" };
        assert_eq!(t.obj(bears).chars.name, name);
        assert_eq!(t.obj(bears).controller, P1, "{on_top}");
        assert_eq!(t.obj(bears).owner, P0);
        // Both cards are P0's when it dies.
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(t.graveyard_size(P0), 2);
    }
}

#[test]
fn haste_given_to_a_mutating_spell_is_the_creatures() {
    cr!("702.140f");
    // Generator Servant: "{T}, Sacrifice this creature: Add {C}{C}. If any of that mana is spent on
    // a creature spell, it gains haste until end of turn."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.enter(P0, "Grizzly Bears");
        let servant = t.battlefield(P0, "Generator Servant");
        t.activate(P0, servant, 0, &[]).expect("mana");
        t.g.players[P0.idx()].mana_pool.add_type(ManaType::R, 2);
        // Cloudpiercer: "Mutate {3}{R}".
        let cloudpiercer = t.hand(P0, "Cloudpiercer");
        assert!(!t.g.can_attack(bears));
        t.cast(P0, cloudpiercer).method(MUTATE).target(bears).go();
        merges(&mut t, P0, on_top);
        let has = t.obj(bears).chars.has_keyword(KeywordKind::Haste);
        assert!(has, "{on_top}: {}", t.dump_log());
        t.set_step(P0, Step::End);
        t.advance_to(P1, Step::Upkeep);
        assert!(!t.obj(bears).chars.has_keyword(KeywordKind::Haste));
    }
}

#[test]
fn an_ability_for_casting_the_mutating_spell_isnt_the_creatures() {
    cr!("400.7b", "702.140f");
    // Eirdu, Carrier of Dawn: "Creature spells you cast have convoke."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Eirdu, Carrier of Dawn");
    let (bears, spell) = mutating(&mut t);
    assert!(t.obj(spell).chars.has_keyword(KeywordKind::Convoke));
    merges(&mut t, P0, true);
    assert_eq!(t.g.current(spell), bears);
    assert!(!t.obj(bears).chars.has_keyword(KeywordKind::Convoke));
    // As with a creature spell that becomes a permanent.
    let elves = t.hand(P0, "Llanowar Elves");
    t.lands(P0, "Forest", 1);
    let spell = t.cast(P0, elves).go();
    assert!(t.obj(spell).chars.has_keyword(KeywordKind::Convoke));
    t.resolve_all();
    let elves = t.g.current(spell);
    assert!(t.g.is_live(elves) && !t.obj(elves).chars.has_keyword(KeywordKind::Convoke));
}

#[test]
fn a_restriction_on_the_mutating_spell_is_on_the_creature() {
    cr!("702.140f");
    let text = "Target creature spell can't attack this turn.";
    for restricted in [false, true] {
        let mut t = TestGame::new(2);
        let (bears, spell) = mutating(&mut t);
        if restricted {
            let instant = card_from_text("Held Back", "{0}", "Instant", None, text);
            assert!(instant.unsupported_text().is_empty());
            let instant = t.custom(P1, instant, Zone::Hand(P1));
            t.g.turn.priority = Some(P1);
            t.cast(P1, instant).target(spell).go();
            t.resolve();
        }
        merges(&mut t, P0, true);
        t.set_step(P0, Step::BeginningOfCombat);
        t.advance_to_step(Step::DeclareAttackers);
        assert_eq!(t.g.can_attack(bears), !restricted);
    }
}

#[test]
fn a_sticker_on_the_mutating_spell_is_newer_than_those_on_the_creature() {
    cr!("123.5b", "613.7k");
    // Gemrazer has a power and toughness sticker, then the Bears get another; Gemrazer is cast
    // from exile, where the sticker stayed on it.
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let gemrazer = t.battlefield(P0, "Gemrazer");
        let bears = t.battlefield(P0, "Grizzly Bears");
        stickers::put_sticker(&mut t.g, P0, gemrazer, StickerKind::PowerToughness(9, 9));
        stickers::put_sticker(&mut t.g, P0, bears, StickerKind::PowerToughness(1, 7));
        let exiled =
            t.g.move_object(gemrazer, Zone::Exile, events::MoveCause::Effect, Some(P0));
        let exiled = exiled.expect("exiled");
        t.g.recompute();
        assert_eq!(t.pt(bears), (1, 7));
        casting::grant_play_permission(
            &mut t.g,
            P0,
            vec![exiled],
            ability::Duration::EndOfTurn,
            false,
            None,
        );
        t.g.players[P0.idx()].mana_pool.add_type(ManaType::G, 3);
        t.cast(P0, exiled).method(MUTATE).target(bears).go();
        merges(&mut t, P0, on_top);
        assert_eq!(stickers::stickers_on(&t.g, bears).len(), 2);
        assert_eq!(t.pt(bears), (9, 9), "{on_top}");
    }
}

#[test]
fn a_mutating_spell_has_resolved_though_it_didnt_enter() {
    cr!("608.3", "608.3d", "702.140c");
    let mut t = TestGame::new(2);
    let (bears, spell) = mutating(&mut t);
    let (from, there) = (t.g.turn_events.len(), t.g.battlefield.len());
    merges(&mut t, P0, true);
    let since = &t.g.turn_events[from..];
    let resolved = |e: &&Event| matches!(e, Event::SpellResolved { spell: s } if *s == spell);
    assert_eq!(since.iter().filter(resolved).count(), 1);
    let entered = |e: &Event| {
        matches!(
            e,
            Event::ZoneChange {
                to: Zone::Battlefield,
                ..
            }
        )
    };
    assert!(!since.iter().any(entered));
    assert!(t.g.is_live(bears) && t.g.battlefield.len() == there);
}

#[test]
fn a_copy_of_a_legendary_mutating_spell_that_isnt_legendary_makes_a_creature_that_isnt() {
    cr!("702.140c", "702.140e", "707.9b", "707.10f", "731.2a", "731.2d");
    supported("Double Major");
    // Double Major: "Copy target creature spell you control, except it isn't legendary if the spell
    // is legendary." The copy of a mutating Vadrok, Apex of Thunder merges with the creature
    // first, on top; then the original does, on top of it or under it.
    let vadrok = "Vadrok, Apex of Thunder";
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.set_step(P0, Step::PrecombatMain);
        let spell = t.hand(P0, vadrok);
        let pool = &mut t.g.players[P0.idx()].mana_pool;
        pool.add_type(ManaType::R, 3);
        pool.add_type(ManaType::W, 1);
        let spell = t.cast(P0, spell).method(MUTATE).target(bears).go();
        cast(&mut t, P0, "Double Major", &[obj(spell)]);
        t.resolve();
        let is_legendary = |t: &TestGame| {
            let supertypes = t.obj(bears).chars.supertypes;
            supertypes.contains(Supertype::Legendary)
        };
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.resolve();
        assert_eq!(t.obj(bears).chars.name, vadrok, "{}", t.dump_log());
        assert!(t.obj(bears).is_token(), "{}", t.dump_log());
        assert!(!is_legendary(&t), "{}", t.dump_log());
        merges(&mut t, P0, on_top);
        assert_eq!(merge::represented_by(&t.g, bears).len(), 3);
        assert_eq!(t.obj(bears).is_token(), !on_top);
        assert_eq!(is_legendary(&t), on_top);
    }
}
