//! Additional combat phases, blocking creatures with shadow, a draw that can't be replaced by a
//! search, and values counted once: what Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::destroy;
use crate::r_s06_common::{attach_new, has_kw};
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::decision::{Action, Decision, SpecialAction};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;

/// The step that follows the present one in which a player gets priority.
fn next_step(t: &mut TestGame) -> Step {
    let (turn, step) = (t.g.turn.number, t.g.turn.step);
    let ok = t.g.run_until(10_000, |g| {
        (g.turn.number, g.turn.step) != (turn, step) && g.turn.stage == Stage::Priority
    });
    assert!(ok);
    t.g.turn.step
}

/// Raphael, Tag Team Tough attacks each of `victims` in one combat phase after another, as long as
/// there's another one. How many combat phases there were.
fn raphaels_combats(victims: &[PlayerId], double_strike: bool) -> usize {
    supported("Raphael, Tag Team Tough");
    let mut t = game_of(3);
    let raphael = t.battlefield(P0, "Raphael, Tag Team Tough");
    if double_strike {
        supported("Fireshrieker");
        attach_new(&mut t, P0, "Fireshrieker", raphael);
    }
    for (i, v) in victims.iter().enumerate() {
        t.attack(&[(raphael, pl(*v))], &[]);
        assert!(t.life(*v) < 20);
        if next_step(&mut t) != Step::BeginningOfCombat {
            return i + 1;
        }
        // "... untap all attacking creatures."
        assert!(!t.obj_now(raphael).tapped);
    }
    usize::MAX
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mgbhek6yis2a (Matt Tabak, Mar 4, 2026), on
/// whether Raphael ("Whenever Raphael deals combat damage to a player for the first time each turn,
/// untap all attacking creatures. After this combat phase, there is an additional combat phase.")
/// triggers again when he damages another player: "He does." Once for each player.
#[test]
fn raphael_triggers_once_each_turn_for_each_player() {
    cr!("603.2", "510.3a", "500.8");
    interp!("damage-to-a-player-for-the-first-time-is-by-player");
    assert_eq!(raphaels_combats(&[P1, P2, P1], false), 3);
    assert_eq!(raphaels_combats(&[P1, P1], false), 2);
    // Twice in one combat, with double strike: one additional combat phase.
    assert_eq!(raphaels_combats(&[P1, P1], true), 2);
}

/// Valiant is another wording: "for the first time each turn" there is about the creature (Heartfire
/// Hero: "Whenever this creature becomes the target of a spell or ability you control for the first
/// time each turn, put a +1/+1 counter on it.").
#[test]
fn valiant_triggers_once_each_turn() {
    cr!("603.2");
    supported("Heartfire Hero");
    let mut t = game_of(3);
    let hero = t.battlefield(P0, "Heartfire Hero");
    for _ in 0..2 {
        cast_new(&mut t, P0, "Giant Growth", &[obj(hero)]);
        t.resolve_all();
    }
    assert_eq!(t.counters(hero, "+1/+1"), 1);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lwdfnkck7k2q (Matt Tabak, Aug 14, 2025): Savage
/// Beating ("... Untap all creatures you control. After this phase, there is an additional combat
/// phase."), delayed by Ertai's Meddling to its controller's next upkeep, ought to do nothing there.
/// Its words say otherwise: the phase it resolves in is the beginning phase.
#[test]
fn savage_beating_in_an_upkeep_adds_a_combat_phase_after_the_beginning_phase() {
    cr!("500.8", "500.1");
    interp!("additional-phase-after-this-phase-is-after-any-phase");
    supported("Savage Beating");
    supported("Ertai's Meddling");
    let mut t = game_of(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    rich(&mut t, P0);
    rich(&mut t, P1);
    let beating = t.hand(P0, "Savage Beating");
    let spell = t.cast(P0, beating).modes(&[1]).go();
    let meddling = t.hand(P1, "Ertai's Meddling");
    t.cast(P1, meddling).x(1).target(spell).go();
    t.resolve_all();
    assert!(t.in_exile("Savage Beating"));
    assert_eq!(t.g.turn.combat_phases, 1);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.g.objects[bears.0 as usize].tapped = true;
    t.resolve_all();
    assert!(!t.obj_now(bears).tapped, "{}", t.dump_log());
    assert_eq!(next_step(&mut t), Step::Draw);
    assert_eq!(next_step(&mut t), Step::BeginningOfCombat);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(next_step(&mut t), Step::PrecombatMain);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lku3wcriqk2y (Matt Tabak, Mar 21, 2025) and
/// .../post/3ller74mmuc2k (Mar 27, 2025): Heartwood Dryad ("can block creatures with shadow as though
/// it had shadow") with Aether Web ("can block creatures with shadow as though they didn't have
/// shadow") can't block them: as though it had shadow and they didn't.
#[test]
fn heartwood_dryad_with_aether_web_cant_block_creatures_with_shadow() {
    cr!("609.4", "609.4a", "702.28b");
    interp!("both-ways-of-ignoring-shadow-cancel-out");
    for name in ["Heartwood Dryad", "Wall of Diffusion", "Aether Web"] {
        supported(name);
    }
    // (blocker, with Aether Web, can block a creature with shadow, one without)
    for (name, web, shadow, other) in [
        ("Heartwood Dryad", true, false, true),
        ("Wall of Diffusion", true, false, true),
        ("Heartwood Dryad", false, true, true),
        ("Grizzly Bears", true, true, true),
        ("Grizzly Bears", false, false, true),
        ("Soltari Foot Soldier", true, false, false),
        ("Soltari Foot Soldier", false, true, false),
    ] {
        let mut t = game_of(2);
        let soldier = t.battlefield(P0, "Soltari Foot Soldier");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let blocker = t.battlefield(P1, name);
        if web {
            attach_new(&mut t, P1, "Aether Web", blocker);
        }
        attack_with(&mut t, &[(soldier, pl(P1)), (bears, pl(P1))]);
        let can = |a| t.g.can_block(blocker, a);
        assert_eq!((can(soldier), can(bears)), (shadow, other), "{name} {web}");
    }
}

/// P0 controls Archmage Ascension with six quest counters ("... if you would draw a card, you may
/// instead search your library for a card, put that card into your hand, then shuffle.").
fn ascension() -> TestGame {
    supported("Archmage Ascension");
    let mut t = game_of(2);
    let a = t.battlefield(P0, "Archmage Ascension");
    put_counters(&mut t, a, "quest", 6);
    t
}

/// P0 would draw a card, and replaces that if they may. Whether they were asked, and how many cards
/// they drew and how often their library was shuffled.
fn draw(t: &mut TestGame) -> (bool, usize, usize) {
    let before = drawn(t, P0);
    let shuffles = |t: &TestGame| {
        let all = t.g.turn_events.iter();
        all.filter(|e| matches!(e, Event::Shuffled { player: P0 }))
            .count()
    };
    let shuffled = shuffles(t);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.g.draw_cards(P0, 1);
    t.g.flush_events();
    t.settle();
    let asked = t.asked()[from..]
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }));
    (asked, drawn(t, P0) - before, shuffles(t) - shuffled)
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3mfdd6vejtk24 (Jess Dunks, Feb 21, 2026), on
/// Archmage Ascension with an opponent's Stranglehold: "That seems like an oversight to me that we
/// should fix." For searches, Stranglehold's ruling says as much of any effect.
#[test]
fn a_draw_isnt_replaced_by_a_search_that_cant_be_made() {
    cr!("101.2", "614.11", "701.23");
    interp!("replacement-by-a-forbidden-search-not-offered");
    ruling!("Stranglehold", "your opponents can't choose to search");
    for (name, controller, offered) in [
        ("Stranglehold", P1, false),
        ("Stranglehold", P0, true),
        ("Ashiok, Dream Render", P1, false),
        ("Ashiok, Dream Render", P0, true),
        ("Aven Mindcensor", P1, true),
    ] {
        supported(name);
        let mut t = ascension();
        t.battlefield(controller, name);
        let result = if offered { (true, 0, 1) } else { (false, 1, 0) };
        assert_eq!(draw(&mut t), result, "{name} of {controller:?}");
    }
    // With an empty library the draw is a draw from an empty library.
    let mut t = ascension();
    t.battlefield(P1, "Stranglehold");
    t.g.players[0].library.clear();
    draw(&mut t);
    assert!(t.has_lost(P0));
}

/// The same with Leonin Arbiter ("Players can't search libraries. Any player may pay {2} for that
/// player to ignore this effect until end of turn."), until that is paid.
#[test]
fn a_draw_can_be_replaced_by_a_search_once_leonin_arbiter_is_paid() {
    cr!("116.2d", "101.2", "701.23");
    interp!("replacement-by-a-forbidden-search-not-offered");
    let mut t = ascension();
    let arbiter = t.battlefield(P1, "Leonin Arbiter");
    assert_eq!(draw(&mut t), (false, 1, 0));
    rich(&mut t, P0);
    t.g.turn.priority = Some(P0);
    let pay = (t.g.legal_actions(P0).into_iter())
        .find(|a| {
            matches!(a, Action::Special(SpecialAction::Static { source, .. }) if *source == arbiter)
        })
        .expect("the special action");
    t.take_action(P0, pay);
    assert_eq!(draw(&mut t), (true, 0, 1));
}

/// A replacement effect that puts counters can be chosen though none can be put (rulings on
/// Solemnity, Suncleanser and others), so the register's reading is about searches alone: Pursuit of
/// Knowledge ("If you would draw a card, you may put a study counter on this enchantment instead.").
#[test]
fn a_draw_can_be_replaced_by_a_counter_that_cant_be_put() {
    cr!("614.17c", "614.6");
    interp!("replacement-by-a-forbidden-search-not-offered");
    ruling!(
        "Solemnity",
        "If a replacement effect allows a player to modify or replace an event by putting counters"
    );
    supported("Pursuit of Knowledge");
    let mut t = game_of(2);
    let pursuit = t.battlefield(P0, "Pursuit of Knowledge");
    t.battlefield(P1, "Solemnity");
    assert_eq!(draw(&mut t), (true, 0, 0));
    assert_eq!(t.counters(pursuit, "study"), 0);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lxxaevmxqk2w and .../post/3lxxnwoj76k2w (Matt
/// Tabak, Sept 3, 2025) would count the creature cards again for the life loss of Corpse Augur ("When
/// this creature dies, you draw X cards and you lose X life, where X is the number of creature cards
/// in target player's graveyard."). The engine has one X (CR 107.3i, 608.2h).
#[test]
fn corpse_augur_counts_x_once_though_dredge_mills_creature_cards() {
    cr!("107.3i", "608.2h", "702.52a");
    interp!("x-of-one-instruction-is-counted-once");
    supported("Corpse Augur");
    supported("Golgari Grave-Troll");
    let mut t = game_of(2);
    let augur = t.battlefield(P0, "Corpse Augur");
    let troll = t.graveyard(P0, "Golgari Grave-Troll");
    for _ in 0..7 {
        t.library_top(P0, "Grizzly Bears");
    }
    t.answer_targets(P0, &[pl(P0)]);
    destroy(&mut t, augur);
    assert_eq!(t.stack_len(), 1);
    // Dredge 6 replaces the first of the two draws.
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(
        t.zone(t.g.current(troll)),
        Zone::Hand(P0),
        "{}",
        t.dump_log()
    );
    let creatures = (t.g.player(P0).graveyard.iter())
        .filter(|c| t.obj(**c).is(CardType::Creature))
        .count();
    assert_eq!((creatures, drawn(&t, P0), t.life(P0)), (7, 1, 18));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m6v2eggsek2v (Matt Tabak, Nov 30, 2025): under
/// Damping Sphere ("If a land is tapped for two or more mana, it produces {C} instead of any other type
/// and amount.") "I'm sure the intent is for riders and restrictions to still apply" to the {C}. Arena
/// of Glory: "{R}, {T}, Exert this land: Add {R}{R}. If any of that mana is spent on a creature spell,
/// it gains haste until end of turn."
#[test]
fn riders_and_restrictions_of_mana_hold_under_damping_sphere() {
    cr!("106.6", "106.12b", "614.6");
    interp!("replaced-mana-keeps-its-riders-and-restrictions");
    supported("Arena of Glory");
    supported("Eldrazi Temple");
    supported("Damping Sphere");
    let mut t = game_of(2);
    t.battlefield(P1, "Damping Sphere");
    let arena = t.battlefield(P0, "Arena of Glory");
    let mountain = t.battlefield(P0, "Mountain");
    t.activate(P0, mountain, 0, &[]).unwrap();
    t.activate(P0, arena, 1, &[]).unwrap();
    assert_eq!(mana(&t, P0), 1);
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 1);
    t.battlefield(P0, "Forest");
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    t.resolve_all();
    let bears = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(bears.len(), 1);
    assert!(has_kw(&t, bears[0], KeywordKind::Haste));

    // "{T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells or activate abilities of
    // colorless Eldrazi."
    for (name, castable) in [("Eldrazi Mimic", true), ("Bronze Sable", false)] {
        supported(name);
        let mut t = game_of(2);
        t.battlefield(P1, "Damping Sphere");
        let temple = t.battlefield(P0, "Eldrazi Temple");
        t.activate(P0, temple, 1, &[]).unwrap();
        assert_eq!(mana(&t, P0), 1);
        crate::r_s04_common::add_mana(&mut t, P0, ManaType::R, 1);
        // Either costs {2}.
        let card = t.hand(P0, name);
        let r = t.cast(P0, card).method(CastMethod::Normal).try_go();
        assert_eq!(r.is_ok(), castable, "{name}");
    }
}
