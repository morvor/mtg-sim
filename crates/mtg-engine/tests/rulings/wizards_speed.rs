//! Speed, max speed abilities and exhaust abilities: what Wizards' rules team answered on
//! Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::destroy;
use crate::r_s06_common::activate_containing;
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgbj4uze522r (Matt Tabak, Jan 21, 2025):
/// setting the speed to 1 isn't the triggered ability that triggers only once each turn.
#[test]
fn speed_rises_again_on_the_turn_it_became_1() {
    cr!("702.179a", "702.179d");
    supported("Hazoret, Godseeker");
    let mut t = game_of(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_new(&mut t, P0, "Hazoret, Godseeker", &[]);
    t.resolve_all();
    assert_eq!(speed(&t, P0), Some(1));
    attack_with(&mut t, &[(bears, pl(P1))]);
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    assert_eq!(speed(&t, P0), Some(2));
    // Only once each turn.
    cast_new(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
    t.resolve_all();
    assert_eq!((t.life(P1), speed(&t, P0)), (15, Some(2)));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgcilq62f223 (Matt Tabak, Jan 22, 2025),
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgyntv2qes2i (Jan 30, 2025): speed uses no
/// counters.
#[test]
fn proliferating_doesnt_raise_your_speed() {
    cr!("702.179b", "701.34a", "122.1");
    supported("Contentious Plan");
    let mut t = game_of(2);
    islands_on_top(&mut t, P0, 3);
    set_speed(&mut t, P0, 2);
    // P0 has an energy counter too, so they can be chosen.
    t.g.add_counters(pl(P0), "energy", 1, None);
    t.answer_choose(P0, &[pl(P0)]);
    cast_new(&mut t, P0, "Contentious Plan", &[]);
    t.resolve_all();
    assert_eq!(t.g.player(P0).counters.get("energy").copied(), Some(2));
    assert_eq!(speed(&t, P0), Some(2));
    // Nor does it go down by itself.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(speed(&t, P0), Some(2));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lggsj2ctjs2l (Matt Tabak, Jan 23, 2025):
/// you control the inherent ability, and a copy of it works as usual, up to 4.
#[test]
fn a_copy_of_the_speed_ability_raises_your_speed_once_more() {
    cr!("702.179d", "707.10");
    supported("Strionic Resonator");
    for (before, after) in [(1, 3), (2, 4), (3, 4)] {
        let mut t = game_of(2);
        set_speed(&mut t, P0, before);
        let resonator = t.battlefield(P0, "Strionic Resonator");
        t.lands(P0, "Wastes", 2);
        cast_new(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
        t.resolve();
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let trigger = *t.g.stack.last().unwrap();
        assert_eq!(t.g.obj(trigger).controller, P0);
        t.activate(P0, resonator, 0, &[obj(trigger)])
            .expect("the ability is P0's");
        t.resolve();
        assert_eq!(t.stack_len(), 2);
        t.resolve_all();
        assert_eq!(speed(&t, P0), Some(after), "from {before}");
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgyea6frrc2y (Matt Tabak, Jan 30, 2025):
/// "If your opponent has max speed and you gain control of its creature with a max speed
/// ability, it won’t have it if you don’t also have max speed."
#[test]
fn a_max_speed_ability_looks_at_its_controllers_speed() {
    cr!("702.178a", "702.179e", "109.5");
    supported("Endrider Catalyzer");
    let mut t = game_of(2);
    set_speed(&mut t, P1, 4);
    // "Max speed — {T}: Add {R}{R}."
    let catalyzer = t.battlefield(P1, "Endrider Catalyzer");
    assert!(has_activated(&mut t, catalyzer, "Add {R}{R}"));
    cast_new(&mut t, P0, "Act of Treason", &[obj(catalyzer)]);
    t.resolve_all();
    assert_eq!(t.obj_now(catalyzer).controller, P0);
    assert!(!has_activated(&mut t, catalyzer, "Add {R}{R}"));
    set_speed(&mut t, P0, 4);
    assert!(has_activated(&mut t, catalyzer, "Add {R}{R}"));
    activate_containing(&mut t, P0, catalyzer, "Add {R}{R}").unwrap();
    assert_eq!(mana(&t, P0), 2);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgy7gty7zs2y (Matt Tabak, Jan 30, 2025):
/// the object doesn't have the activated ability below max speed. So an effect that gives the
/// activated abilities of your creatures has nothing to give. (The static ability itself is
/// there all the time: no bonus from Muraganda Petroglyphs.)
#[test]
fn a_max_speed_activated_ability_is_there_only_at_max_speed() {
    cr!("702.178a", "613.1f");
    supported("Marvin, Murderous Mimic");
    supported("Muraganda Petroglyphs");
    let mut t = game_of(2);
    t.battlefield(P0, "Muraganda Petroglyphs");
    let marvin = t.battlefield(P0, "Marvin, Murderous Mimic");
    let catalyzer = t.battlefield(P0, "Endrider Catalyzer");
    let bears = t.battlefield(P0, "Grizzly Bears");
    for (n, has) in [(3, false), (4, true)] {
        set_speed(&mut t, P0, n);
        assert_eq!(has_activated(&mut t, catalyzer, "Add {R}{R}"), has);
        assert_eq!(has_activated(&mut t, marvin, "Add {R}{R}"), has);
        assert_eq!((t.pt(catalyzer), t.pt(bears)), ((3, 1), (4, 4)));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3li3epn3xcs26 (Matt Tabak, Feb 13, 2025),
/// taking back their answers of Jan 30: a max speed ability functions only on the battlefield,
/// unless the ability it grants functions elsewhere.
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lnyf5hzods2h (Apr 29, 2025): "there’s no
/// activated ability for Dark Impostor to gain."
#[test]
fn an_exiled_card_has_no_max_speed_ability_to_give() {
    cr!("702.178a", "702.178b", "113.6");
    supported("Agatha's Soul Cauldron");
    supported("Dark Impostor");
    supported("Howlsquad Heavy");
    // Llanowar Elves' ability, unlike the Heavy's, is given.
    for (name, given) in [("Howlsquad Heavy", false), ("Llanowar Elves", true)] {
        let mut t = game_of(2);
        set_speed(&mut t, P0, 4);
        set_speed(&mut t, P1, 4);
        let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let card = t.graveyard(P1, name);
        t.answer_targets(P0, &[obj(card)]);
        t.answer_targets(P0, &[obj(bears)]);
        t.activate(P0, cauldron, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(bears, "+1/+1"), 1);
        assert!(t.in_exile(name));
        assert_eq!(has_activated(&mut t, bears, "Add {"), given, "{name}");

        let mut t = game_of(2);
        set_speed(&mut t, P0, 4);
        set_speed(&mut t, P1, 4);
        let impostor = t.battlefield(P0, "Dark Impostor");
        let theirs = t.battlefield(P1, name);
        rich(&mut t, P0);
        t.activate(P0, impostor, 0, &[obj(theirs)]).unwrap();
        t.resolve_all();
        assert!(t.in_exile(name));
        assert_eq!(has_activated(&mut t, impostor, "Add {"), given, "{name}");
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mbrq4pli2s2d (Matt Tabak, Jan 6, 2026): "A
/// “Goblin you control” is a permanent with the creature type Goblin, be it a creature or a
/// kindred."
#[test]
fn howlsquad_heavy_counts_a_kindred_goblin() {
    cr!("109.2", "308.2");
    supported("Howlsquad Heavy");
    supported("Boggart Mischief");
    let mut t = game_of(2);
    set_speed(&mut t, P0, 4);
    let heavy = t.battlefield(P0, "Howlsquad Heavy");
    t.battlefield(P0, "Raging Goblin");
    t.battlefield(P0, "Boggart Mischief");
    t.battlefield(P1, "Raging Goblin");
    activate_containing(&mut t, P0, heavy, "Add {R}").unwrap();
    assert_eq!(mana(&t, P0), 3);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgjlm3v4c22l (Matt Tabak, Jan 24, 2025):
/// "If something gains an exhaust ability, that ability also can be activated only once."
#[test]
fn a_gained_exhaust_ability_can_be_activated_only_once() {
    cr!("702.177a", "602.5b");
    supported("Greenbelt Guardian");
    let mut t = game_of(2);
    let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card = t.graveyard(P0, "Greenbelt Guardian");
    t.answer_targets(P0, &[obj(card)]);
    t.answer_targets(P0, &[obj(bears)]);
    t.activate(P0, cauldron, 0, &[]).unwrap();
    t.resolve_all();
    // "Exhaust — {3}{G}: Put three +1/+1 counters on this creature."
    rich(&mut t, P0);
    activate_containing(&mut t, P0, bears, "Put three +1/+1").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 4);
    assert!(activate_containing(&mut t, P0, bears, "Put three +1/+1").is_err());
    // Nor on a later turn; the other ability it gained isn't an exhaust ability.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    rich(&mut t, P0);
    assert!(activate_containing(&mut t, P0, bears, "Put three +1/+1").is_err());
    for _ in 0..2 {
        activate_containing(&mut t, P0, bears, "gains trample")
            .map(|_| ())
            .unwrap_or_else(|e| panic!("{e:?}"));
        t.resolve_all();
    }
    // Another creature with a +1/+1 counter has an ability of its own.
    let giant = t.battlefield(P0, "Hill Giant");
    put_counters(&mut t, giant, "+1/+1", 1);
    activate_containing(&mut t, P0, giant, "Put three +1/+1").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(giant, "+1/+1"), 4);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lgygpv72kk2y (Matt Tabak, Jan 30, 2025):
/// becoming a copy of the same card again gives a new exhaust ability; "It’s same interaction as
/// “activate only once each turn” abilities." (The rulings on those: Volrath, the Shapestealer,
/// 2019-08-23, and Lazav, the Multifarious, 2018-10-05.)
#[test]
fn becoming_a_copy_again_gives_a_new_exhaust_ability() {
    cr!("702.177a", "707.4");
    supported("Mimeoplasm, Revered One");
    supported("Prowcatcher Specialist");
    let mut t = game_of(2);
    let specialist = t.graveyard(P0, "Prowcatcher Specialist");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let card = t.hand(P0, "Mimeoplasm, Revered One");
    rich(&mut t, P0);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &[obj(specialist), obj(bears)]);
    let ooze = t.cast(P0, card).go();
    t.resolve_all();
    let (specialist, bears) = (t.g.current(specialist), t.g.current(bears));
    let ooze = t.g.current(ooze);
    assert_eq!(t.counters(ooze, "+1/+1"), 6);
    let copy = |t: &mut TestGame, what: ObjectId| {
        t.answer_targets(P0, &[obj(what)]);
        activate_containing(t, P0, ooze, "becomes a copy").unwrap();
        t.resolve_all();
        assert_eq!(t.obj_now(ooze).chars.name, t.g.obj(what).chars.name);
    };
    // "Exhaust — {3}{R}: Put two +1/+1 counters on this creature."
    let exhaust = |t: &mut TestGame| {
        let r = activate_containing(t, P0, ooze, "Put two +1/+1").is_ok();
        t.resolve_all();
        r
    };
    copy(&mut t, specialist);
    assert!(exhaust(&mut t));
    assert!(!exhaust(&mut t));
    assert_eq!(t.counters(ooze, "+1/+1"), 8);
    copy(&mut t, bears);
    assert!(!has_activated(&mut t, ooze, "Put two +1/+1"));
    copy(&mut t, specialist);
    assert!(exhaust(&mut t));
    assert!(!exhaust(&mut t));
    assert_eq!(t.counters(ooze, "+1/+1"), 10);
    destroy(&mut t, ooze);
    assert!(t.in_graveyard(P0, "Mimeoplasm, Revered One"));
}
