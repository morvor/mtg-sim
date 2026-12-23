//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that pump one
//! target creature and grant it keywords, untap, regenerate or steal it, or do more if it
//! has a quality — and the activated pump of Forsworn Paladin — each alone keeping a
//! round-trip card from being verified. Each case checks the offered targets, a creature
//! that isn't the target, every rider with its condition true and false, and that the
//! effect ends with the turn.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_spell_pumps::{crack, pts, two_treasures, untapped_lands, use_clue, yes_nos};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

/// Keywords that a wrong reading of a pump could grant.
const KEYWORDS: [K; 10] = [
    K::Flying,
    K::FirstStrike,
    K::DoubleStrike,
    K::Trample,
    K::Haste,
    K::Lifelink,
    K::Indestructible,
    K::Horsemanship,
    K::Shroud,
    K::Vigilance,
];

/// Asserts that `id` has exactly `ks` among [`KEYWORDS`].
#[track_caller]
pub fn kws(t: &mut TestGame, id: ObjectId, ks: &[K]) {
    for k in KEYWORDS {
        assert_eq!(kw(t, id, k), ks.contains(&k), "{k:?}");
    }
}

/// "Target creature gets +dp/+dt and gains `ks` until end of turn": P0 casts `n` at P1's
/// tapped Hill Giant. Each player's creatures may be targeted, a noncreature artifact and
/// players may not; the other creature is unaffected; the keywords do what they say; the
/// effect ends with the turn. `untaps`: whether the spell untaps the target.
fn target_pump(t: &mut TestGame, n: &str, d: (i32, i32), ks: &[K], untaps: bool) {
    let mine = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let ring = t.battlefield(P1, "Sol Ring");
    t.g.tap(mine);
    t.g.tap(giant);
    cast_resolve(t, P0, n, &[obj(giant)]);
    offers(t, &[obj(mine), obj(giant)], &[obj(ring), pl(P0), pl(P1)]);
    pts(
        t,
        &[(giant, (3 + d.0, 3 + d.1)), (mine, (2, 2))],
        "the target",
    );
    kws(t, giant, ks);
    kws(t, mine, &[]);
    works(t, giant, ks);
    assert_eq!(tapped(t, giant), !untaps);
    assert!(tapped(t, mine));
    after_turn(t);
    pts(t, &[(giant, (3, 3))], "until end of turn");
    kws(t, giant, &[]);
}

#[test]
fn target_creature_gains_keywords() {
    cr!("115.1a", "611.2a", "613.4c", "514.2");
    cases(&[
        // "Target creature gets +1/+0 and gains first strike and haste until end of turn."
        ("Fervent Strike", |t, n| {
            cr!("702.10b");
            target_pump(t, n, (1, 0), &[K::FirstStrike, K::Haste], false);
            // Haste: a creature that came under your control this turn can attack.
            *t = TestGame::new(2);
            let a = t.battlefield_sick(P0, "Hill Giant");
            let b = t.battlefield_sick(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!t.g.can_attack(b), "summoning sick");
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 16);
        }),
        // "Target creature gets +2/+0 and gains first strike and trample until end of turn."
        ("Whirling Strike", |t, n| {
            target_pump(t, n, (2, 0), &[K::FirstStrike, K::Trample], false);
        }),
        // "Target creature gets +1/+0 and gains flying and first strike until end of turn."
        // (Replicate {U}{R}: each copy may have a new target.)
        ("Leap of Flame", |t, n| {
            target_pump(t, n, (1, 0), &[K::Flying, K::FirstStrike], false);
            cr!("702.56a");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            t.lands(P0, "Volcanic Island", 4);
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::OptionalCost, decision::Answer::Number(1));
            t.cast(P0, c).target(a).go();
            assert_eq!(untapped_lands(t, P0), 0, "{{U}}{{R}} twice");
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(b)]);
            t.resolve_all();
            pts(t, &[(a, (3, 2)), (b, (4, 3))], "the spell and its copy");
            assert!(kw(t, b, K::Flying) && kw(t, b, K::FirstStrike));
        }),
        // "Target creature gets +3/+0 and gains trample until end of turn."
        ("Fanatical Fever", |t, n| {
            target_pump(t, n, (3, 0), &[K::Trample], false);
        }),
        // "Target creature gets +3/+3 and gains horsemanship until end of turn."
        ("Riding Red Hare", |t, n| {
            cr!("702.31b");
            target_pump(t, n, (3, 3), &[K::Horsemanship], false);
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let on_foot = t.battlefield(P1, "Grizzly Bears");
            let rider = t.battlefield(P1, "Shu Cavalry");
            cast_resolve(t, P0, n, &[obj(a)]);
            declared(t, &[a, b]);
            assert!(!t.g.can_block(on_foot, a) && t.g.can_block(rider, a));
            assert!(t.g.can_block(on_foot, b), "no horsemanship");
        }),
        // "Target creature gets +2/+2 and gains first strike until end of turn. Untap it."
        ("Riverguard's Reflexes", |t, n| {
            cr!("701.26b");
            target_pump(t, n, (2, 2), &[K::FirstStrike], true);
        }),
        // "Target creature gets +2/+2 and gains trample until end of turn. Untap it."
        ("Bull's Strength", |t, n| {
            cr!("701.26b");
            target_pump(t, n, (2, 2), &[K::Trample], true);
        }),
        // "Target creature gets +3/+0 and gains first strike until end of turn. Investigate."
        ("The Chase Is On", |t, n| {
            cr!("701.16a", "608.2b");
            target_pump(t, n, (3, 0), &[K::FirstStrike], false);
            *t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            use_clue(t);
            ruling!(
                "The Chase Is On",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't create any Clue tokens."
            );
            *t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            cast_losing_target(t, n, g);
            assert!(all_tokens(t, P0).is_empty(), "no Clue");
        }),
        // "Target creature gets +1/+0 and gains first strike until end of turn. If it's a
        // Goblin or Orc, it also gains haste until end of turn."
        ("Rush the Room", |t, n| {
            target_pump(t, n, (1, 0), &[K::FirstStrike], false);
            for (name, pt, haste) in [
                ("Goblin Piker", (3, 1), true),
                ("Ironclaw Orcs", (3, 2), true),
                ("Oreskos Swiftclaw", (4, 1), false),
            ] {
                *t = TestGame::new(2);
                let c = t.battlefield_sick(P0, name);
                let gob = t.battlefield_sick(P0, "Mons's Goblin Raiders");
                assert!(!t.g.can_attack(c), "summoning sick");
                cast_resolve(t, P0, n, &[obj(c)]);
                pts(t, &[(c, pt)], "+1/+0");
                assert!(kw(t, c, K::FirstStrike));
                assert_eq!(kw(t, c, K::Haste), haste, "{name}");
                assert_eq!(t.g.can_attack(c), haste, "{name}");
                assert!(!kw(t, gob, K::Haste), "not the target");
                after_turn(t);
                kws(t, c, &[]);
            }
        }),
        // "Split second. Target creature gets +5/+5 and gains shroud until end of turn."
        ("Stonewood Invocation", |t, n| {
            cr!("702.18a", "702.61a");
            target_pump(t, n, (5, 5), &[K::Shroud], false);
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Mountain");
            let shock = t.hand(P1, "Shock");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(a).go();
            assert!(
                t.cast(P1, shock).target(a).try_go().is_err(),
                "split second"
            );
            t.clear_answers();
            t.resolve_all();
            // Shroud: neither player can target it.
            t.cast(P1, shock).target(b).go();
            let o = target_choices(t, P1).pop().unwrap();
            assert!(o.contains(&obj(b)) && !o.contains(&obj(a)));
            t.resolve_all();
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            offers(t, &[pl(P1)], &[obj(a)]);
            pts(t, &[(a, (8, 8))], "+5/+5");
        }),
        // "Target creature gets +3/+0 and gains lifelink until end of turn. Regenerate it."
        ("Butcher's Glee", |t, n| {
            cr!("702.15b", "701.19a");
            target_pump(t, n, (3, 0), &[K::Lifelink], false);
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(a)]);
            attack_p1(t, &[a, b]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 11), "lifelink: 6");
            regenerates(t, n);
        }),
        // "Devoid. Target creature gets +2/+0 until end of turn. Regenerate it."
        ("Unnatural Endurance", |t, n| {
            cr!("701.19a", "702.114a");
            target_pump(t, n, (2, 0), &[], false);
            regenerates(t, n);
            // Devoid: a colorless spell, so protection from black doesn't stop it.
            *t = TestGame::new(2);
            let knight = t.battlefield(P1, "White Knight");
            assert!(kw(t, knight, K::Protection));
            cast_resolve(t, P0, n, &[obj(knight)]);
            pts(t, &[(knight, (4, 2))], "+2/+0");
        }),
        // "Target creature gets +2/+6 until end of turn and can block any number of creatures
        // this turn."
        ("Give No Ground", |t, n| {
            cr!("509.1b");
            target_pump(t, n, (2, 6), &[], false);
            /// P1 attacks P0 with `attackers`, all of which `b` is declared to block;
            /// returns how many it blocks.
            fn blocks(t: &mut TestGame, attackers: &[ObjectId], b: ObjectId) -> usize {
                let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
                declare(t, &a);
                let bl: Vec<_> = attackers.iter().map(|c| (b, *c)).collect();
                block(t, P0, &bl);
                t.advance_to(P1, Step::DeclareBlockers);
                assert_eq!(t.g.attackers().len(), attackers.len(), "all attack");
                let n = t.g.combat.as_ref().unwrap().blocking(b).len();
                t.clear_answers();
                n
            }
            // The target blocks all three attackers; another creature can't, nor can the
            // target in a later turn.
            for (target_blocks, later) in [(true, false), (false, false), (true, true)] {
                *t = TestGame::new(2);
                let target = t.battlefield(P0, "Hill Giant");
                let other = t.battlefield(P0, "Hill Giant");
                let xs = t.lands(P1, "Craw Wurm", 3);
                if !later {
                    t.set_step(P1, Step::PrecombatMain);
                }
                cast_resolve(t, P0, n, &[obj(target)]);
                if later {
                    t.advance_to(P1, Step::PrecombatMain);
                }
                let b = if target_blocks { target } else { other };
                let blocked = blocks(t, &xs, b);
                if target_blocks && !later {
                    assert_eq!(blocked, 3, "any number of creatures");
                } else {
                    assert!(blocked <= 1, "{blocked} blocked; later turn: {later}");
                }
            }
        }),
    ]);
}

/// The regeneration shield of `n` ("Regenerate it."): the target survives being destroyed
/// once, and is tapped; another creature isn't protected; the shield ends with the turn.
fn regenerates(t: &mut TestGame, n: &str) {
    *t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Hill Giant");
    cast_resolve(t, P0, n, &[obj(a)]);
    kill(t, b);
    assert!(!t.on_battlefield(b), "not the target");
    assert!(!tapped(t, a));
    kill(t, a);
    assert!(t.on_battlefield(a) && tapped(t, a), "regenerated");
    kill(t, a);
    assert!(!t.on_battlefield(a), "only the next time");
    *t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    cast_resolve(t, P0, n, &[obj(a)]);
    after_turn(t);
    kill(t, a);
    assert!(!t.on_battlefield(a), "the shield lasted this turn");
}

/// Enters `n` prepared, and casts the copy of its prepare spell from exile (paid with
/// `lands`) at `target`; returns the permanent.
fn cast_prepared(t: &mut TestGame, n: &str, lands: &[&str], target: ObjectId) -> ObjectId {
    let c = etb(t, P0, n);
    let copy = t.obj_now(c).prepared.expect("it enters prepared");
    assert_eq!(t.zone(copy), Zone::Exile);
    for l in lands {
        t.battlefield(P0, l);
    }
    t.cast(P0, copy).target(target).go();
    assert_eq!(untapped_lands(t, P0), 0, "its mana cost is paid");
    assert!(t.obj_now(c).prepared.is_none(), "casting it unprepares it");
    t.resolve_all();
    c
}

#[test]
fn prepare_spells() {
    cr!("723.3a", "723.3c", "115.1a", "514.2");
    cases(&[
        // Twofold Intent ({1}{W}): "Target creature gets +1/+0 and gains double strike until
        // end of turn."
        ("Quill-Blade Laureate // Twofold Intent", |t, n| {
            cr!("702.4b");
            ruling!(
                "Quill-Blade Laureate // Twofold Intent",
                "As they cast it, that creature stops being prepared."
            );
            let a = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            let c = cast_prepared(t, n, &["Plains", "Wastes"], a);
            offers(
                t,
                &[obj(a), obj(theirs), obj(c)],
                &[obj(ring), pl(P0), pl(P1)],
            );
            pts(t, &[(a, (4, 3)), (theirs, (3, 3)), (c, (1, 1))], "+1/+0");
            kws(t, a, &[K::DoubleStrike]);
            kws(t, theirs, &[]);
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 12, "4 damage twice");
            after_turn(t);
            pts(t, &[(a, (3, 3))], "until end of turn");
            kws(t, a, &[]);
        }),
        // Forum's Favor ({W}): "Target creature gets +1/+0 and gains flying until end of
        // turn."
        ("Honorbound Page // Forum's Favor", |t, n| {
            cr!("702.9b");
            let a = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            let c = cast_prepared(t, n, &["Plains"], a);
            offers(
                t,
                &[obj(a), obj(theirs), obj(c)],
                &[obj(ring), pl(P0), pl(P1)],
            );
            pts(t, &[(a, (4, 3)), (theirs, (6, 4)), (c, (3, 3))], "+1/+0");
            kws(t, a, &[K::Flying]);
            let other = t.battlefield(P0, "Hill Giant");
            declared(t, &[a, other]);
            assert!(!t.g.can_block(theirs, a) && t.g.can_block(theirs, other));
            after_turn(t);
            pts(t, &[(a, (3, 3))], "until end of turn");
            kws(t, a, &[]);
        }),
    ]);
}

#[test]
fn more_if_the_target_has_a_quality() {
    cr!("608.2c", "115.1a", "514.2");
    cases(&[
        // "Target creature gets +2/+2 until end of turn. If it's a Human, instead it gets
        // +3/+3 and gains indestructible until end of turn."
        ("Flare of Faith", |t, n| {
            cr!("702.12b");
            target_pump(t, n, (2, 2), &[], false);
            *t = TestGame::new(2);
            let h = t.battlefield(P1, "Elite Vanguard");
            let other = t.battlefield(P0, "Elite Vanguard");
            cast_resolve(t, P0, n, &[obj(h)]);
            pts(t, &[(h, (5, 4)), (other, (2, 1))], "+3/+3 instead");
            kws(t, h, &[K::Indestructible]);
            kill(t, h);
            kill(t, other);
            assert!(t.on_battlefield(h) && !t.on_battlefield(other));
            after_turn(t);
            pts(t, &[(h, (2, 1))], "until end of turn");
            kws(t, h, &[]);
        }),
        // "Target creature gets +4/+4 until end of turn. If it's a Spirit, it gains trample
        // until end of turn."
        ("Unchecked Growth", |t, n| {
            target_pump(t, n, (4, 4), &[], false);
            *t = TestGame::new(2);
            let s = t.battlefield(P1, "Gnarled Mass");
            let other = t.battlefield(P0, "Gnarled Mass");
            cast_resolve(t, P0, n, &[obj(s)]);
            pts(t, &[(s, (7, 7)), (other, (3, 3))], "a Spirit");
            kws(t, s, &[K::Trample]);
            works(t, s, &[K::Trample]);
            kws(t, other, &[]);
            after_turn(t);
            pts(t, &[(s, (3, 3))], "until end of turn");
            kws(t, s, &[]);
        }),
        // "Target creature gets +2/+1 until end of turn. If it's legendary, it also gains
        // lifelink until end of turn."
        ("Blessing of Belzenlok", |t, n| {
            cr!("702.15b");
            target_pump(t, n, (2, 1), &[], false);
            *t = TestGame::new(2);
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let other = t.battlefield(P0, "Jedit Ojanen");
            cast_resolve(t, P0, n, &[obj(dog)]);
            pts(t, &[(dog, (4, 3)), (other, (5, 5))], "legendary");
            kws(t, dog, &[K::Lifelink]);
            kws(t, other, &[]);
            attack_p1(t, &[dog]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 16));
            after_turn(t);
            pts(t, &[(dog, (2, 2))], "until end of turn");
            kws(t, dog, &[]);
        }),
        // "Target creature gets -4/-1 until end of turn. If that creature is white, it gets
        // -4/-4 until end of turn instead."
        ("Ray of Enfeeblement", |t, n| {
            cr!("105.2");
            target_pump(t, n, (-4, -1), &[], false);
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Kami of Old Stone");
            let other = t.battlefield(P0, "Kami of Old Stone");
            cast_resolve(t, P0, n, &[obj(w)]);
            pts(t, &[(w, (-3, 3)), (other, (1, 7))], "white: -4/-4 instead");
            after_turn(t);
            pts(t, &[(w, (1, 7))], "until end of turn");
            // Green and white: it is white.
            *t = TestGame::new(2);
            let gw = with_p1p1(t, P1, "Watchwolf", 3);
            cast_resolve(t, P0, n, &[obj(gw)]);
            pts(t, &[(gw, (2, 2))], "multicolored, white among its colors");
        }),
        // "Target creature gets +2/+2 until end of turn. If it's a Warrior, you may attach an
        // Equipment you control to it."
        ("Resolute Strike", |t, n| {
            cr!("701.3a");
            // Not a Warrior: nothing to attach.
            let bears = t.battlefield(P0, "Grizzly Bears");
            let axe = t.battlefield(P0, "Bonesplitter");
            t.answer_yes(P0, true);
            cast_resolve(t, P0, n, &[obj(bears)]);
            offers(t, &[obj(bears)], &[obj(axe), pl(P0)]);
            pts(t, &[(bears, (4, 4))], "+2/+2 only");
            assert_eq!(yes_nos(t, P0), 0, "not a Warrior");
            assert!(t.obj_now(axe).attached_to.is_none());
            after_turn(t);
            pts(t, &[(bears, (2, 2))], "until end of turn");
            for attach in [true, false] {
                *t = TestGame::new(2);
                let w = t.battlefield(P0, "Oreskos Swiftclaw");
                let other = t.battlefield(P0, "Grizzly Bears");
                let axe = on(t, "Bonesplitter", other);
                let blade = t.battlefield(P0, "Leonin Scimitar");
                let rock = t.battlefield(P0, "Mind Stone");
                let theirs = t.battlefield(P1, "Bonesplitter");
                t.answer_yes(P0, attach);
                if attach {
                    t.answer_choose(P0, &[obj(axe)]);
                }
                cast_resolve(t, P0, n, &[obj(w)]);
                if attach {
                    let o = last_offered(t);
                    assert!(o.contains(&obj(axe)) && o.contains(&obj(blade)));
                    assert!(!o.contains(&obj(theirs)) && !o.contains(&obj(rock)));
                    assert_eq!(t.obj_now(axe).attached_to, Some(obj(w)));
                    pts(t, &[(w, (7, 3)), (other, (2, 2))], "+2/+2 and Bonesplitter");
                } else {
                    assert!(yes_nos(t, P0) == 1, "asked");
                    assert_eq!(t.obj_now(axe).attached_to, Some(obj(other)));
                    pts(t, &[(w, (5, 3)), (other, (4, 2))], "+2/+2 only");
                }
                assert!(t.obj_now(blade).attached_to.is_none());
                assert!(t.obj_now(theirs).attached_to.is_none());
                after_turn(t);
                let want = if attach { (5, 1) } else { (3, 1) };
                pts(t, &[(w, want)], "the Equipment stays attached");
            }
        }),
        // "Radiance — Target creature and each other creature that shares a color with it get
        // +1/+1 until end of turn."
        ("Wojek Siren", |t, n| {
            cr!("105.2", "105.2c", "115.10");
            // Green and white: shares a color with each green and each white creature.
            let wolf = t.battlefield(P0, "Watchwolf");
            let green = t.battlefield(P1, "Grizzly Bears");
            let white = t.battlefield(P0, "Savannah Lions");
            let red = t.battlefield(P0, "Hill Giant");
            let thopter = t.battlefield(P1, "Steel Wall");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(wolf)]);
            offers(
                t,
                &[obj(wolf), obj(green), obj(red), obj(thopter)],
                &[obj(ring), pl(P0)],
            );
            pts(
                t,
                &[(wolf, (4, 4)), (green, (3, 3)), (white, (3, 2))],
                "share a color",
            );
            pts(t, &[(red, (3, 3)), (thopter, (0, 4))], "red; colorless");
            after_turn(t);
            pts(t, &[(wolf, (3, 3)), (green, (2, 2))], "until end of turn");
            // A colorless target shares no color, not even with another colorless creature.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Ornithopter");
            let b = t.battlefield(P0, "Steel Wall");
            let c = t.battlefield(P0, "Savannah Lions");
            cast_resolve(t, P0, n, &[obj(a)]);
            pts(
                t,
                &[(a, (1, 3)), (b, (0, 4)), (c, (2, 1))],
                "only the target",
            );
        }),
    ]);
}

#[test]
fn more_if_something_else_is_true() {
    cr!("608.2c", "608.2h", "115.1a", "514.2");
    cases(&[
        // "Target creature gains trample until end of turn. It also gets +1/+0 until end of
        // turn if you control a Mouse. / Draw a card."
        ("Might of the Meek", |t, n| {
            for mouse in [false, true] {
                *t = TestGame::new(2);
                t.battlefield(P1, "Canyon Jerboa");
                t.graveyard(P0, "Canyon Jerboa");
                let m = mouse.then(|| t.battlefield(P0, "Canyon Jerboa"));
                target_pump(t, n, (i32::from(mouse), 0), &[K::Trample], false);
                if let Some(m) = m {
                    pts(t, &[(m, (1, 2))], "not the target");
                }
            }
            *t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            ruling!(
                "Might of the Meek",
                "it won’t resolve and none of its effects will happen. You won’t draw a card."
            );
            *t = TestGame::new(2);
            let g = t.battlefield(P1, "Hill Giant");
            cast_losing_target(t, n, g);
            assert_eq!(t.hand_size(P0), 0);
        }),
        // "Target creature gets +3/+1 until end of turn. If it's your turn, that creature
        // gains trample until end of turn. Otherwise, it gains first strike until end of
        // turn."
        ("Stolen Vitality", |t, n| {
            target_pump(t, n, (3, 1), &[K::Trample], false);
            *t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            pts(t, &[(g, (6, 4))], "+3/+1");
            kws(t, g, &[K::FirstStrike]);
            works(t, g, &[K::FirstStrike]);
            t.advance_to(P0, Step::Upkeep);
            pts(t, &[(g, (3, 3))], "until end of turn");
            kws(t, g, &[]);
        }),
        // "Target creature gets -1/-0 until end of turn. It gets -4/-0 until end of turn
        // instead if you control an outlaw. / Draw a card."
        ("Take the Fall", |t, n| {
            cr!("700.12", "700.12a");
            ruling!(
                "Take the Fall",
                "is an outlaw if it has the Assassin, Mercenary, Pirate, Rogue, or Warlock creature type"
            );
            t.battlefield(P1, "Swab Goblin");
            t.battlefield(P0, "Goblin Piker");
            t.graveyard(P0, "Swab Goblin");
            target_pump(t, n, (-1, 0), &[], false);
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            for x in [
                "Kraul Stinger",
                "Misshapen Fiend",
                "Swab Goblin",
                "Triton Shorethief",
                "Leech Fanatic",
            ] {
                *t = TestGame::new(2);
                let o = t.battlefield(P0, x);
                let g = t.battlefield(P1, "Hill Giant");
                let pt = t.pt(o);
                cast_resolve(t, P0, n, &[obj(g)]);
                pts(t, &[(g, (-1, 3)), (o, pt)], x);
                assert_eq!(t.hand_size(P0), 1, "draws a card");
                after_turn(t);
                pts(t, &[(g, (3, 3))], "until end of turn");
            }
        }),
        // "Target creature gets -2/-2 until end of turn. Void — That creature gets -10/-10
        // until end of turn instead if a nonland permanent left the battlefield this turn or
        // a spell was warped this turn."
        ("Tragic Trajectory", |t, n| {
            cr!("702.185c");
            #[derive(Clone, Copy, Debug, PartialEq)]
            enum Before {
                Nothing,
                Land,
                Nonland,
                Warped,
                CastForItsManaCost,
                NonlandLastTurn,
            }
            use Before::*;
            for (before, void) in [
                (Nothing, false),
                (Land, false),
                (Nonland, true),
                (Warped, true),
                (CastForItsManaCost, false),
                (NonlandLastTurn, false),
            ] {
                *t = TestGame::new(2);
                let foe = with_p1p1(t, P1, "Craw Wurm", 10);
                let other = t.battlefield(P0, "Grizzly Bears");
                let ring = t.battlefield(P1, "Sol Ring");
                match before {
                    Nothing => {}
                    Land => {
                        let f = t.battlefield(P1, "Forest");
                        kill(t, f);
                        assert!(!t.on_battlefield(f));
                    }
                    Nonland | NonlandLastTurn => {
                        let r = t.battlefield(P1, "Mind Stone");
                        kill(t, r);
                        assert!(!t.on_battlefield(r));
                    }
                    Warped | CastForItsManaCost => {
                        let warp = before == Warped;
                        t.lands(P0, "Wastes", if warp { 3 } else { 9 });
                        let c = t.hand(P0, "Bygone Colossus");
                        let m = if warp {
                            object::CastMethod::Keyword(K::Warp)
                        } else {
                            object::CastMethod::Normal
                        };
                        t.cast(P0, c).method(m).go();
                        t.resolve_all();
                        assert!(t.on_battlefield(c), "still on the battlefield");
                    }
                }
                if before == NonlandLastTurn {
                    t.advance_to(P1, Step::PrecombatMain);
                    t.advance_to(P0, Step::PrecombatMain);
                }
                cast_resolve(t, P0, n, &[obj(foe)]);
                offers(t, &[obj(foe), obj(other)], &[obj(ring), pl(P1)]);
                let want = if void { (6, 4) } else { (14, 12) };
                pts(t, &[(foe, want), (other, (2, 2))], &format!("{before:?}"));
                after_turn(t);
                pts(t, &[(foe, (16, 14))], "until end of turn");
            }
        }),
        // "Target creature gets +2/+2 until end of turn. Metalcraft — That creature gets +4/+4
        // until end of turn instead if you control three or more artifacts."
        ("Mirran Mettle", |t, n| {
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P1, "Mind Stone");
            target_pump(t, n, (2, 2), &[], false);
            *t = TestGame::new(2);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Mind Stone");
            target_pump(t, n, (4, 4), &[], false);
        }),
        // "Target creature gets -3/-3 until end of turn. Hellbent — That creature gets
        // -13/-13 until end of turn instead if you have no cards in hand."
        ("Tragic Fall", |t, n| {
            for in_hand in [1, 0] {
                *t = TestGame::new(2);
                let foe = with_p1p1(t, P1, "Craw Wurm", 12);
                let other = t.battlefield(P0, "Grizzly Bears");
                let ring = t.battlefield(P1, "Sol Ring");
                // An opponent's hand doesn't matter.
                t.hand(if in_hand == 1 { P0 } else { P1 }, "Shock");
                cast_resolve(t, P0, n, &[obj(foe)]);
                offers(t, &[obj(foe), obj(other)], &[obj(ring), pl(P1)]);
                assert_eq!(t.hand_size(P0), in_hand);
                let want = if in_hand == 1 { (15, 13) } else { (5, 3) };
                pts(t, &[(foe, want), (other, (2, 2))], "hellbent or not");
                after_turn(t);
                pts(t, &[(foe, (18, 16))], "until end of turn");
            }
        }),
    ]);
}

#[test]
fn mana_from_a_treasure() {
    cr!("608.2c", "115.1", "514.2");
    cases(&[
        // "{2}{B}: Target creature gets +2/+0 until end of turn. If mana from a Treasure was
        // spent to activate this ability, that creature also gains deathtouch until end of
        // turn."
        ("Forsworn Paladin", |t, n| {
            cr!("602.2b", "702.2b");
            let p = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P0, "Kraken Hatchling");
            let tr = two_treasures(t);
            let ring = t.battlefield(P0, "Sol Ring");
            // Mana from a Sol Ring and a Swamp: an artifact's, not a Treasure's.
            t.battlefield(P0, "Swamp");
            act(t, P0, ring, "add {c}{c}", &[]).expect("Sol Ring");
            act(t, P0, p, "+2/+0", &[obj(a)]).unwrap();
            offers(t, &[obj(p), obj(a), obj(b)], &[obj(ring), pl(P0), pl(P1)]);
            t.resolve_all();
            assert!(t.on_battlefield(tr[0]) && t.on_battlefield(tr[1]));
            pts(t, &[(a, (5, 3)), (b, (3, 3)), (p, (1, 1))], "+2/+0");
            assert!(!kw(t, a, K::Deathtouch), "no Treasure mana");
            // With one mana of a Treasure's.
            t.battlefield(P0, "Swamp");
            t.battlefield(P0, "Wastes");
            crack(t, tr[0]);
            act(t, P0, p, "+2/+0", &[obj(b)]).unwrap();
            assert!(t.on_battlefield(tr[1]), "one Treasure was enough");
            t.resolve_all();
            pts(t, &[(b, (5, 3)), (a, (5, 3))], "+2/+0");
            assert!(!kw(t, a, K::Deathtouch));
            assert!(!kw(t, p, K::Deathtouch), "that creature, not the Paladin");
            works(t, b, &[K::Deathtouch]);
            // Treasure mana spent on an earlier activation doesn't count.
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 2);
            act(t, P0, p, "+2/+0", &[obj(c)]).unwrap();
            assert_eq!(untapped_lands(t, P0), 0, "{{2}}{{B}} paid");
            t.resolve_all();
            pts(t, &[(c, (2, 4))], "+2/+0");
            assert!(!kw(t, c, K::Deathtouch));
            after_turn(t);
            pts(
                t,
                &[(a, (3, 3)), (b, (3, 3)), (c, (0, 4))],
                "until end of turn",
            );
            assert!(!kw(t, b, K::Deathtouch));
            // It costs {2}{B}.
            *t = TestGame::new(2);
            let p = t.battlefield(P0, n);
            t.battlefield(P0, "Swamp");
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, p, "+2/+0", &[obj(p)]).is_err(), "two mana");
        }),
        // "Gain control of target creature until end of turn. Untap that creature. It gains
        // haste until end of turn. If mana from a Treasure was spent to cast this spell, that
        // creature gets +2/+0 until end of turn."
        ("Price of Loyalty", |t, n| {
            cr!("702.10b", "613.1b", "701.26b");
            for treasure in [false, true] {
                *t = TestGame::new(2);
                let mine = t.battlefield(P0, "Grizzly Bears");
                let foe = t.battlefield(P1, "Hill Giant");
                let other = t.battlefield(P1, "Craw Wurm");
                let stone = t.battlefield(P0, "Mind Stone");
                let tr = two_treasures(t);
                t.g.tap(foe);
                t.g.tap(other);
                t.battlefield(P0, "Mountain");
                t.battlefield(P0, "Wastes");
                // The third mana comes from a Treasure or from another artifact.
                if treasure {
                    crack(t, tr[0]);
                    t.g.tap(stone);
                } else {
                    act(t, P0, stone, "add {c}", &[]).expect("Mind Stone");
                }
                let c = t.hand(P0, n);
                t.cast(P0, c).target(foe).go();
                assert_eq!(untapped_lands(t, P0), 0);
                assert!(t.on_battlefield(tr[1]), "only the mana in the pool");
                offers(t, &[obj(foe), obj(other), obj(mine)], &[obj(stone), pl(P1)]);
                t.resolve_all();
                assert_eq!(t.obj_now(foe).controller, P0);
                assert_eq!(t.obj_now(other).controller, P1);
                assert!(!tapped(t, foe) && tapped(t, other));
                kws(t, foe, &[K::Haste]);
                let p = if treasure { 5 } else { 3 };
                pts(
                    t,
                    &[(foe, (p, 3)), (other, (6, 4))],
                    "+2/+0 if a Treasure's",
                );
                attack_p1(t, &[foe]);
                assert_eq!(t.life(P1), 20 - p, "it can attack this turn");
                after_turn(t);
                assert_eq!(t.obj_now(foe).controller, P1, "until end of turn");
                pts(t, &[(foe, (3, 3))], "until end of turn");
                kws(t, foe, &[]);
            }
        }),
    ]);
}
