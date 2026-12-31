//! Rulings item rulings-oct26-3 — triggered abilities: those that resolve before the spell
//! that caused them, "Whenever you attack while creatures you control have total power 8 or
//! greater", Neelix's "Whenever you gain life", intervening "if" clauses, last known
//! information, and reflexive abilities.

use crate::r_oct26_1_common::{e, named, plus1};
use crate::r_oct26_3_common::*;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s03_common::to_blockers;
use crate::r_s04_common::{add_mana, top_of_stack, untapped_lands};
use crate::r_s05_common::{enter, move_to, tokens_with_subtype};
use crate::r_s06_common::has_kw;
use crate::r_s08_common::is_tapped;
use crate::r_s21_common::legal_blocks;
use crate::r_s25_common::{abilities_from, cast_new, targets_of};
use crate::r_s29_common::put_counters;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// "Whenever ... casts ..." and "becomes the target": the ability resolves first.
// ---------------------------------------------------------------------------------------

/// How the spell or ability that caused a trigger leaves the stack in response to it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leaves {
    No,
    Countered,
    /// Returned to its owner's hand without being countered (a spell).
    Returned,
}

/// `source`'s ability has triggered from `cause` (a spell or an ability on the stack): it
/// resolves (`done` holds) with `cause` still on the stack, also when `cause` is countered in
/// response with `counter`, and when a spell is returned to its owner's hand with
/// Unsubstantiate (both by no spell or ability if `counter` is empty).
fn resolves_first(
    card: &str,
    counter: &str,
    setup: impl Fn(&mut TestGame) -> (ObjectId, ObjectId),
    done: impl Fn(&TestGame, ObjectId) -> bool,
) {
    supported(card);
    for leaves in [Leaves::No, Leaves::Countered, Leaves::Returned] {
        let mut t = TestGame::new(2);
        let (source, cause) = setup(&mut t);
        t.settle();
        assert_eq!(abilities_from(&t, source), vec![top_of_stack(&t)], "{card}");
        assert_eq!(t.stack_len(), 2, "{card}");
        assert!(!done(&t, source), "{card}");
        let is_spell = t.obj(cause).kind != ObjKind::StackAbility;
        match leaves {
            Leaves::No => {}
            Leaves::Countered if counter.is_empty() => {
                assert!(t.g.counter(cause, None));
                t.settle();
            }
            Leaves::Countered => {
                cast_new(&mut t, P1, counter, &[e(cause)]);
                t.resolve();
            }
            // "Return target spell or creature to its owner's hand."
            Leaves::Returned if is_spell => {
                let owner = t.obj(cause).owner;
                if counter.is_empty() {
                    move_to(&mut t, cause, Zone::Hand(owner));
                } else {
                    cast_new(&mut t, P1, "Unsubstantiate", &[e(cause)]);
                    t.resolve();
                }
                assert_eq!(t.zone(cause), Zone::Hand(owner), "{card}");
            }
            Leaves::Returned => continue,
        }
        let stays = leaves == Leaves::No;
        assert_eq!(t.g.stack.contains(&cause), stays, "{card}");
        assert_eq!(t.stack_len(), 1 + usize::from(stays), "{card}");
        t.resolve();
        assert!(done(&t, source), "{card}, {leaves:?}");
        assert_eq!(t.g.stack.contains(&cause), stays, "{card}");
        assert_eq!(t.stack_len(), usize::from(stays), "{card}");
    }
}

#[test]
fn cast_triggers_resolve_before_the_spell_even_if_its_countered() {
    cr!("601.2i", "603.3", "608.1");
    ruling!(
        "Lieutenant Commander Data",
        "Lieutenant Commander Data's first ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    // "Whenever a player casts a noncreature spell": yours or an opponent's (and the spell
    // that would counter it).
    for caster in [P0, P1] {
        resolves_first(
            "Lieutenant Commander Data",
            "",
            |t| {
                let data = t.battlefield(P0, "Lieutenant Commander Data");
                (data, cast_new(t, caster, "Lightning Bolt", &[FOE]))
            },
            |t, data| plus1(t, data) == 1 && t.pt(data) == (3, 3) && t.life(P1) == 20,
        );
    }
    ruling!(
        "Nyota Uhura, Communications",
        "Nyota Uhura's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    // "Whenever an opponent casts a spell with mana value equal to the chosen number".
    resolves_first(
        "Nyota Uhura, Communications",
        "Cancel",
        |t| {
            t.answer(P0, DecisionKind::Number, Answer::Number(1));
            let uhura = t.enter(P0, "Nyota Uhura, Communications");
            (uhura, cast_new(t, P1, "Lightning Bolt", &[YOU]))
        },
        |t, _| t.hand_size(P0) == 1 && t.life(P0) == 20,
    );
    ruling!(
        "Rutherford, Upgraded Ensign",
        "Rutherford's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    resolves_first(
        "Rutherford, Upgraded Ensign",
        "Cancel",
        |t| {
            let rutherford = t.battlefield(P0, "Rutherford, Upgraded Ensign");
            t.answer_targets(P0, &[e(rutherford)]);
            (rutherford, cast_new(t, P0, "Borg Scout Sphere", &[]))
        },
        |t, r| plus1(t, r) == 1 && named(t, P0, "Borg Scout Sphere").is_empty(),
    );
    ruling!(
        "Tal Shiar Analyst",
        "Tal Shiar Analyst's last ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving."
    );
    resolves_first(
        "Tal Shiar Analyst",
        "Cancel",
        |t| {
            let analyst = t.battlefield(P0, "Tal Shiar Analyst");
            t.activate(P0, analyst, 0, &[]).unwrap();
            t.resolve_all();
            assert!(is_tapped(t, analyst));
            assert_eq!(t.life(P1), 19);
            (analyst, cast_new(t, P0, "Lightning Bolt", &[FOE]))
        },
        |t, analyst| !is_tapped(t, analyst) && t.life(P1) == 19,
    );
}

#[test]
fn maco_strike_teams_token_comes_before_the_spell_or_ability_resolves() {
    cr!("603.3", "608.1", "701.6a");
    ruling!(
        "MACO Strike Team",
        "MACO Strike Team's ability resolves before the spell or ability that caused it to trigger. It resolves even if that spell or ability is countered or otherwise leaves the stack without resolving."
    );
    let officer = |t: &TestGame, _: ObjectId| {
        let made = tokens(t, P0);
        made.len() == 1 && is_tapped(t, made[0]) && t.pt(made[0]) == (1, 1)
    };
    // A spell.
    resolves_first(
        "MACO Strike Team",
        "Cancel",
        |t| {
            let team = t.battlefield(P0, "MACO Strike Team");
            (team, cast_new(t, P1, "Lightning Bolt", &[e(team)]))
        },
        officer,
    );
    // An ability.
    resolves_first(
        "MACO Strike Team",
        "Stifle",
        |t| {
            let team = t.battlefield(P0, "MACO Strike Team");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let pinger = t.battlefield(P1, "Prodigal Pyromancer");
            t.activate(P1, pinger, 0, &[e(bears)]).unwrap();
            (team, top_of_stack(t))
        },
        officer,
    );
}

// ---------------------------------------------------------------------------------------
// "Whenever you attack while creatures you control have total power 8 or greater, ..."
// ---------------------------------------------------------------------------------------

/// P0 attacks with a creature (Grizzly Bears) while they control `card` and Craw Wurm (6/4):
/// total power 9 or more. Craw Wurm is returned to its owner's hand before the ability
/// resolves, which leaves less than 8. Returns the game with the ability resolved, `card`,
/// the attacker and an untapped Hill Giant of P1's. `target` is what the ability targets.
fn power_shrinks(
    card: &str,
    target: fn(ObjectId, ObjectId) -> Option<ObjectId>,
    tapped: bool,
) -> (TestGame, ObjectId, ObjectId, ObjectId) {
    supported(card);
    let mut t = TestGame::new(2);
    let source = t.battlefield(P0, card);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    if tapped {
        t.g.tap(source);
    }
    if let Some(target) = target(bears, giant) {
        t.answer_targets(P0, &[e(target)]);
    }
    attack_with(&mut t, &[(bears, FOE)]);
    assert_eq!(abilities_from(&t, source).len(), 1, "{card}");
    cast_new(&mut t, P1, "Unsummon", &[e(wurm)]);
    t.resolve();
    assert_eq!(t.zone(wurm), Zone::Hand(P0));
    assert!(t.pt(source).0 + t.pt(bears).0 < 8, "{card}");
    assert_eq!(abilities_from(&t, source).len(), 1, "{card}");
    t.resolve();
    assert_eq!(t.stack_len(), 0);
    (t, source, bears, giant)
}

#[test]
fn the_total_power_is_checked_only_as_you_attack() {
    cr!("508.3d", "603.2", "608.2h");
    ruling!(
        "La'An Noonien-Singh, Security",
        "it doesn't matter what the total power of creatures you control is when La'An Noonien-Singh's ability resolves. The target creature still won't be able to block this turn."
    );
    let (mut t, _, bears, giant) = power_shrinks(
        "La'An Noonien-Singh, Security",
        |_, giant| Some(giant),
        false,
    );
    let other = t.battlefield(P1, "Hill Giant");
    assert!(!legal_blocks(&mut t, P1, &[(giant, bears)]));
    assert!(legal_blocks(&mut t, P1, &[(other, bears)]));

    ruling!(
        "Tactical Officer",
        "it doesn't matter what the total power of creatures you control is when Tactical Officer's ability resolves. You'll still put a +1/+1 counter on Tactical Officer and untap it."
    );
    let (t, officer, ..) = power_shrinks("Tactical Officer", |_, _| None, true);
    assert_eq!(plus1(&t, officer), 1);
    assert!(!is_tapped(&t, officer));

    ruling!(
        "Una Chin-Riley, Number One",
        "it doesn't matter what the total power of creatures you control is when Una Chin-Riley's ability resolves. The target attacking creature will still get +2/+0 and gain first strike until end of turn."
    );
    let (mut t, _, bears, _) =
        power_shrinks("Una Chin-Riley, Number One", |bears, _| Some(bears), false);
    assert_eq!(t.pt(bears), (4, 2));
    assert!(has_kw(&t, bears, KeywordKind::FirstStrike));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(bears), (2, 2));
    assert!(!has_kw(&t, bears, KeywordKind::FirstStrike));

    ruling!(
        "Worf, Honor-Bound Warrior",
        "it doesn't matter what the total power of creatures you control is when Worf's first ability resolves. You'll still double Worf's power until end of turn."
    );
    let (mut t, worf, ..) = power_shrinks("Worf, Honor-Bound Warrior", |_, _| None, false);
    assert_eq!(t.pt(worf), (2, 1));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(worf), (1, 1));
}

#[test]
fn the_total_power_counts_whats_true_once_attackers_are_declared() {
    // "... at the time you finished declaring attackers" (the rulings above).
    cr!("508.1k", "508.3d", "107.1b");
    for (card, others, makes_8) in [
        // La'An (4) and a Hill Giant (3): 7.
        ("La'An Noonien-Singh, Security", "Hill Giant", "Craw Wurm"),
        ("Una Chin-Riley, Number One", "Hill Giant", "Craw Wurm"),
        // Tactical Officer (2) and Gurmag Angler (5): 7.
        ("Tactical Officer", "Gurmag Angler", "Craw Wurm"),
        // Worf (1) and Craw Wurm (6): 7.
        ("Worf, Honor-Bound Warrior", "Craw Wurm", "Craw Wurm"),
    ] {
        // "with 7": no trigger, though a creature that comes later makes it 13. With Orcish
        // Oriflamme ("Attacking creatures you control get +1/+0."), the attacker makes it 8.
        for oriflamme in [false, true] {
            let mut t = TestGame::new(2);
            let source = t.battlefield(P0, card);
            let other = t.battlefield(P0, others);
            let total = t.pt(source).0 + t.pt(other).0;
            assert_eq!(total, 7, "{card}");
            t.battlefield(P1, "Grizzly Bears");
            if oriflamme {
                t.battlefield(P0, "Orcish Oriflamme");
            }
            attack_with(&mut t, &[(other, FOE)]);
            assert_eq!(
                abilities_from(&t, source).len(),
                usize::from(oriflamme),
                "{card}"
            );
            enter(&mut t, P0, makes_8);
            assert_eq!(
                abilities_from(&t, source).len(),
                usize::from(oriflamme),
                "{card}"
            );
        }
        // A negative power counts as what it is (CR 107.1b): with a Grizzly Bears whose power
        // is -3 besides, the total is 7 + 4 (another creature) - 3.
        for (shrunk, triggers) in [(false, true), (true, true), (true, false)] {
            let mut t = TestGame::new(2);
            let source = t.battlefield(P0, card);
            let other = t.battlefield(P0, others);
            if triggers {
                t.battlefield(P0, "Serra Angel");
            } else {
                t.battlefield(P0, "Hill Giant");
            }
            t.battlefield(P1, "Grizzly Bears");
            let bears = t.battlefield(P0, "Grizzly Bears");
            if shrunk {
                cast_new(&mut t, P1, "Hydrosurge", &[e(bears)]);
                t.resolve_all();
                assert_eq!(t.pt(bears).0, -3);
            }
            attack_with(&mut t, &[(other, FOE)]);
            assert_eq!(
                abilities_from(&t, source).len(),
                usize::from(triggers),
                "{card}, {shrunk}"
            );
        }
    }
}

#[test]
fn doubling_worfs_negative_power_lowers_it() {
    cr!("701.10a", "701.10b", "701.10c");
    // In response Worf (1/1) gets -5/-0 from Hydrosurge: his power is -4 as the ability
    // resolves, so he gets -4/-0 more.
    let mut t = TestGame::new(2);
    let worf = t.battlefield(P0, "Worf, Honor-Bound Warrior");
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.battlefield(P0, "Craw Wurm");
    attack_with(&mut t, &[(wurm, FOE)]);
    assert_eq!(abilities_from(&t, worf).len(), 1);
    cast_new(&mut t, P1, "Hydrosurge", &[e(worf)]);
    t.resolve();
    assert_eq!(t.pt(worf), (-4, 1));
    t.resolve();
    assert_eq!(t.pt(worf), (-8, 1));
}

#[test]
fn worfs_last_ability_taps_any_untapped_artifacts_and_creatures() {
    cr!("302.6", "602.5a", "701.26a");
    ruling!(
        "Worf, Honor-Bound Warrior",
        "You can tap any untapped artifacts and/or creatures you control to activate Worf's last ability, including Worf himself and ones you haven't controlled continuously since the beginning of your most recent turn."
    );
    supported("Worf, Honor-Bound Warrior");
    // Worf himself and a creature, both of which came this turn; two artifacts; one of each.
    for pair in [
        ["Worf, Honor-Bound Warrior", "Grizzly Bears"],
        ["Darksteel Ingot", "Bonesplitter"],
        ["Darksteel Ingot", "Grizzly Bears"],
    ] {
        let mut t = TestGame::new(2);
        let worf = t.battlefield_sick(P0, "Worf, Honor-Bound Warrior");
        let ids: Vec<ObjectId> = pair
            .iter()
            .map(|n| {
                if n.starts_with("Worf") {
                    worf
                } else {
                    t.battlefield_sick(P0, n)
                }
            })
            .collect();
        // A third one that isn't chosen.
        let spare = t.battlefield(P0, "Hill Giant");
        t.answer_choose(P0, &[e(ids[0]), e(ids[1])]);
        t.activate(P0, worf, 0, &[]).unwrap();
        assert!(ids.iter().all(|i| is_tapped(&t, *i)), "{pair:?}");
        assert!(!is_tapped(&t, spare));
        t.resolve_all();
        assert_eq!(plus1(&t, worf), 1);
    }
    // One untapped permanent that qualifies isn't enough; a land or an opponent's doesn't.
    let mut t = TestGame::new(2);
    let worf = t.battlefield(P0, "Worf, Honor-Bound Warrior");
    let ingot = t.battlefield(P0, "Darksteel Ingot");
    t.g.tap(ingot);
    t.battlefield(P0, "Forest");
    t.battlefield(P1, "Grizzly Bears");
    assert!(t.activate(P0, worf, 0, &[]).is_err());
}

// ---------------------------------------------------------------------------------------
// Neelix, Moral Support: "Whenever you gain life, put a +1/+1 counter on Neelix."
// ---------------------------------------------------------------------------------------

#[test]
fn neelix_triggers_once_for_each_creature_with_lifelink() {
    cr!("510.2", "702.15e", "119.9");
    ruling!(
        "Neelix, Moral Support",
        "Each creature with lifelink dealing combat damage causes a separate life-gaining event. For example, if two creatures you control with lifelink deal combat damage at the same time, Neelix's second ability will trigger twice. However, if a single creature you control with lifelink deals combat damage to multiple creatures, players, planeswalkers, and/or battles at the same time"
    );
    supported("Neelix, Moral Support");
    // Two creatures with lifelink.
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    let hawk = t.battlefield(P0, "Healer's Hawk");
    let child = t.battlefield(P0, "Child of Night");
    attack_with(&mut t, &[(hawk, FOE), (child, FOE)]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!((t.life(P0), t.life(P1)), (23, 17));
    assert_eq!(abilities_from(&t, neelix).len(), 2);
    t.resolve_all();
    assert_eq!(t.pt(neelix), (3, 3));
    // One (a 6/6 trampler with lifelink) that deals damage to two blockers and the player.
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    let dreadmaw = t.battlefield(P0, "Colossal Dreadmaw");
    crate::r_s06_common::attach_new(&mut t, P0, "Lifelink", e(dreadmaw));
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    to_blockers(&mut t, &[(dreadmaw, FOE)], &[(a, dreadmaw), (b, dreadmaw)]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    // 2 to each blocker and 2 to the player.
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
    assert_eq!((t.life(P0), t.life(P1)), (26, 18));
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    t.resolve_all();
    assert_eq!(t.pt(neelix), (2, 2));
}

#[test]
fn neelix_dies_before_the_counter_comes() {
    cr!("704.3", "704.5g", "603.3");
    ruling!(
        "Neelix, Moral Support",
        "If Neelix is dealt lethal damage at the same time that you gain life, he will die before his second ability would resolve."
    );
    // Neelix (1/1) blocks a Memnite while Child of Night (lifelink) blocks another.
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    let child = t.battlefield(P0, "Child of Night");
    let m1 = t.battlefield(P1, "Memnite");
    let m2 = t.battlefield(P1, "Memnite");
    t.set_step(P1, Step::PrecombatMain);
    to_blockers(
        &mut t,
        &[(m1, YOU), (m2, YOU)],
        &[(neelix, m1), (child, m2)],
    );
    t.advance_to(P1, Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.zone(neelix), Zone::Graveyard(P0));
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    t.resolve_all();
    assert_eq!(t.zone(neelix), Zone::Graveyard(P0));
    assert_eq!(plus1(&t, neelix), 0);
}

#[test]
fn neelix_triggers_once_for_life_gained_for_each_of_something() {
    cr!("119.9", "603.2c");
    ruling!(
        "Neelix, Moral Support",
        "If you gain an amount of life \"for each\" of something or \"equal to the number\" of something, that life is gained as one event and Neelix's second ability triggers only once."
    );
    // Congregate: "Target player gains 2 life for each creature on the battlefield."
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Hill Giant");
    cast_new(&mut t, P0, "Congregate", &[YOU]);
    t.resolve();
    assert_eq!(t.life(P0), 26);
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, neelix), 1);
    // Species 8472: "you gain life equal to the number of differently named lands you
    // control".
    differently_named_lands(&mut t, P0, 6);
    let lands =
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.is(CardType::Land))
            .map(|o| o.chars.name.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .len() as i32;
    assert_eq!(lands, 6);
    enter(&mut t, P0, "Species 8472");
    t.resolve();
    assert_eq!(t.life(P0), 26 + lands);
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, neelix), 2);
}

#[test]
fn neelix_ignores_life_a_teammate_gains() {
    cr!("810.9", "119.9");
    ruling!(
        "Neelix, Moral Support",
        "In a Two-Headed Giant game, life gained by your teammate won't cause Neelix's second ability to trigger, even though it caused your team's life total to increase."
    );
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    let before = t.life(P0);
    gain(&mut t, P1, 3);
    assert_eq!((t.life(P0), t.life(P1)), (before + 3, before + 3));
    assert!(abilities_from(&t, neelix).is_empty());
    gain(&mut t, P0, 3);
    assert_eq!((t.life(P0), t.life(P1)), (before + 6, before + 6));
    assert_eq!(abilities_from(&t, neelix).len(), 1);
}

#[test]
fn neelix_triggers_once_for_each_event_whatever_the_amount() {
    cr!("119.9", "603.2");
    ruling!(
        "Neelix, Moral Support",
        "Neelix's second ability triggers just once for each life-gaining event, whether it's 1 life from Jake Sisko, War Correspondent or 2 life from Elim Garak, Simple Tailor."
    );
    let mut t = TestGame::new(2);
    let neelix = t.battlefield(P0, "Neelix, Moral Support");
    // Jake Sisko: "Landfall — Whenever a land you control enters, you gain 1 life."
    t.battlefield(P0, "Jake Sisko, War Correspondent");
    enter(&mut t, P0, "Forest");
    t.resolve();
    assert_eq!(t.life(P0), 21);
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    t.resolve_all();
    assert_eq!(plus1(&t, neelix), 1);
    // Elim Garak: "Whenever you face a dilemma, each opponent loses 2 life and you gain 2
    // life." Test of Conviction's first mode puts a +1/+1 counter on each creature.
    t.battlefield(P0, "Elim Garak, Simple Tailor");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    let test = cast_new(&mut t, P0, "Test of Conviction", &[]);
    t.resolve();
    assert_eq!((t.life(P0), t.life(P1)), (23, 18));
    assert!(t.g.stack.contains(&test));
    assert_eq!(abilities_from(&t, neelix).len(), 1);
    t.resolve();
    assert_eq!(plus1(&t, neelix), 2);
    assert_eq!(t.g.stack, vec![test]);
}

// ---------------------------------------------------------------------------------------
// "The value of X is calculated only once, as the ability resolves."
// ---------------------------------------------------------------------------------------

#[test]
fn x_is_counted_once_as_the_ability_resolves() {
    cr!("608.2h", "611.2c");
    ruling!(
        "Pah-Wraith",
        "The value of X is calculated only once, as Pah-Wraith's last ability resolves."
    );
    supported("Pah-Wraith");
    // Two different names as it attacks, three as the ability resolves, five later.
    let mut t = TestGame::new(2);
    let wraith = t.battlefield(P0, "Pah-Wraith");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    t.battlefield(P0, "Island");
    attack_with(&mut t, &[(wraith, FOE)]);
    assert_eq!(abilities_from(&t, wraith).len(), 1);
    t.battlefield(P0, "Swamp");
    t.resolve_all();
    assert_eq!((t.pt(wraith), t.pt(bears)), ((7, 4), (5, 2)));
    t.battlefield(P0, "Plains");
    t.battlefield(P0, "Mountain");
    t.g.recompute();
    assert_eq!((t.pt(wraith), t.pt(bears)), ((7, 4), (5, 2)));

    ruling!(
        "Saavik, Stoic Student",
        "The value of X is calculated only once, as Saavik's last ability resolves."
    );
    supported("Saavik, Stoic Student");
    // A Vulcan Advisor; then a Bear, and a Borg, which doesn't count.
    let mut t = TestGame::new(2);
    let dreadmaw = t.battlefield(P1, "Colossal Dreadmaw");
    t.set_step(P1, Step::PrecombatMain);
    attack_with(&mut t, &[(dreadmaw, YOU)]);
    t.answer_targets(P0, &[e(dreadmaw)]);
    let saavik = enter(&mut t, P0, "Saavik, Stoic Student");
    assert_eq!(targets_of(&t, top_of_stack(&t)), vec![e(dreadmaw)]);
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Organic Avulsion Unit");
    t.resolve_all();
    assert_eq!(t.obj(dreadmaw).damage, 3);
    t.battlefield(P0, "Hill Giant");
    t.settle();
    assert_eq!(t.obj(dreadmaw).damage, 3);
    assert_eq!(t.pt(saavik), (2, 2));

    ruling!(
        "Sickbay",
        "The value of X is calculated only once, as Sickbay's last ability resolves."
    );
    supported("Sickbay");
    // 2 life gained before combat and 1 with the ability on the stack: X is 1 plus 3.
    let mut t = TestGame::new(2);
    let sickbay = t.battlefield(P0, "Sickbay");
    let bears = t.battlefield(P0, "Grizzly Bears");
    gain(&mut t, P0, 2);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer_targets(P0, &[e(bears)]);
    t.settle();
    assert_eq!(abilities_from(&t, sickbay).len(), 1);
    gain(&mut t, P0, 1);
    t.resolve_all();
    assert_eq!(counter_events(&t, bears), vec![4]);
    gain(&mut t, P0, 5);
    assert_eq!(plus1(&t, bears), 4);
}

#[test]
fn picards_power_is_checked_as_the_ability_resolves() {
    cr!("113.7a", "608.2h");
    ruling!(
        "Picard, Leading by Example",
        "The value of X is calculated only once, as Picard's ability resolves. If Picard is no longer on the battlefield at that time, use his power as he last existed on the battlefield to determine the value of X."
    );
    supported("Picard, Leading by Example");
    for leaves in [false, true] {
        let mut t = TestGame::new(2);
        let picard = t.battlefield(P0, "Picard, Leading by Example");
        let bears = t.battlefield(P0, "Grizzly Bears");
        add_mana(&mut t, P0, ManaType::C, 1);
        t.activate(P0, picard, 0, &[e(bears)]).unwrap();
        // Picard's power is 2 as the ability is activated, and becomes 5 in response.
        cast_new(&mut t, P0, "Giant Growth", &[e(picard)]);
        t.resolve();
        assert_eq!(t.pt(picard), (5, 5));
        if leaves {
            cast_new(&mut t, P1, "Unsummon", &[e(picard)]);
            t.resolve();
            assert_eq!(t.zone(picard), Zone::Hand(P0));
        }
        t.resolve_all();
        assert_eq!(t.pt(bears), (7, 7), "leaves: {leaves}");
        // Later changes don't matter.
        if !leaves {
            put_counters(&mut t, picard, counters::PLUS1, 1);
            assert_eq!(t.pt(bears), (7, 7));
        }
    }
}

// ---------------------------------------------------------------------------------------
// Counting once, looking back at the turn, and last known information.
// ---------------------------------------------------------------------------------------

#[test]
fn sela_triggers_once_for_cards_that_leave_together() {
    cr!("603.2c", "603.10a");
    ruling!(
        "Sela, Tal Shiar Paradox",
        "If multiple cards leave your graveyard at the same time, Sela's last ability will trigger only once."
    );
    supported("Sela, Tal Shiar Paradox");
    let mut t = TestGame::new(2);
    let sela = t.battlefield(P0, "Sela, Tal Shiar Paradox");
    for card in ["Grizzly Bears", "Forest", "Shock"] {
        t.graveyard(P0, card);
    }
    // P1 exiles P0's graveyard with Tormod's Crypt.
    let crypt = t.battlefield(P1, "Tormod's Crypt");
    t.activate(P1, crypt, 0, &[YOU]).unwrap();
    t.resolve();
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(abilities_from(&t, sela).len(), 1);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(t.pt(made[0]), (2, 2));
    assert!(is_tapped(&t, made[0]));
    // One after the other, they each make it trigger. An opponent's card doesn't.
    let a = t.graveyard(P0, "Forest");
    let b = t.graveyard(P0, "Forest");
    let theirs = t.graveyard(P1, "Forest");
    for (card, n) in [(a, 2), (theirs, 2), (b, 3)] {
        move_to(&mut t, card, Zone::Exile);
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), n);
    }
}

#[test]
fn sulu_checks_what_entered_as_he_becomes_tapped() {
    cr!("603.4", "608.2i");
    ruling!(
        "Sulu, Space Swashbuckler",
        "Sulu's last ability will check at the moment he becomes tapped to see if an Equipment or Spacecraft entered the battlefield under your control this turn. If at least one has, the ability will trigger. It doesn't matter if any such Equipment or Spacecraft are still on the battlefield or under your control."
    );
    supported("Sulu, Space Swashbuckler");
    // What entered this turn, for whom, and whether Sulu's ability triggers.
    for (card, p, triggers) in [
        ("Bonesplitter", P0, true),
        ("Borg Scout Sphere", P0, true),
        ("Bonesplitter", P1, false),
        ("Mind Stone", P0, false),
    ] {
        // Still there; put into a graveyard; under an opponent's control.
        for then in 0..3 {
            let mut t = TestGame::new(2);
            let sulu = t.battlefield(P0, "Sulu, Space Swashbuckler");
            let thing = enter(&mut t, p, card);
            t.resolve_all();
            match then {
                1 => dies(&mut t, thing),
                2 if p == P0 => crate::r_s06_common::give_control(&mut t, thing, P1),
                2 => crate::r_s06_common::give_control(&mut t, thing, P0),
                _ => {}
            }
            let hand = t.hand_size(P0);
            attack_with(&mut t, &[(sulu, FOE)]);
            assert!(is_tapped(&t, sulu));
            let n = usize::from(triggers);
            assert_eq!(abilities_from(&t, sulu).len(), n, "{card} {p} {then}");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + n, "{card} {p} {then}");
        }
    }
    // What it was as it entered counts, not what it has become since (CR 608.2i).
    for (enters, becomes, n) in [
        ("Mind Stone", "Bonesplitter", 0),
        ("Bonesplitter", "Mind Stone", 1),
    ] {
        let mut t = TestGame::new(2);
        let sulu = t.battlefield(P0, "Sulu, Space Swashbuckler");
        let of = t.battlefield(P1, becomes);
        let thing = enter(&mut t, P0, enters);
        crate::r_s17_common::become_copy(&mut t, thing, of);
        attack_with(&mut t, &[(sulu, FOE)]);
        assert_eq!(abilities_from(&t, sulu).len(), n, "{enters}");
    }
    // One that enters once Sulu is tapped is too late; so is one that entered before.
    let mut t = TestGame::new(2);
    let sulu = t.battlefield(P0, "Sulu, Space Swashbuckler");
    t.battlefield(P0, "Bonesplitter");
    t.g.tap(sulu);
    t.g.flush_events();
    enter(&mut t, P0, "Bonesplitter");
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn support_missions_counters_are_looked_up_if_its_gone() {
    cr!("113.7a", "608.2h");
    ruling!(
        "Support Mission",
        "If Support Mission isn't on the battlefield as its ability resolves, use the number of quest counters it had on it before it left the battlefield to determine whether or not you put two +1/+1 counters on the creature, noting that you won't be able to put another quest counter on Support Mission for that time the ability resolves."
    );
    supported("Support Mission");
    // Quest counters before; whether it leaves in response; the +1/+1 counters.
    for (quests, leaves, n) in [
        (3, false, 1),
        (4, false, 2),
        (4, true, 1),
        (5, true, 2),
        (7, true, 2),
    ] {
        let mut t = TestGame::new(2);
        let mission = t.battlefield(P0, "Support Mission");
        put_counters(&mut t, mission, "quest", quests);
        let bears = enter(&mut t, P0, "Grizzly Bears");
        assert_eq!(abilities_from(&t, mission).len(), 1);
        if leaves {
            dies(&mut t, mission);
        }
        if quests == 7 {
            // It comes back, a new object, which gets no counter.
            move_to(&mut t, mission, Zone::Battlefield);
        }
        t.resolve_all();
        if quests == 7 {
            assert!(t.on_battlefield(mission));
            assert_eq!(t.counters(mission, "quest"), 0);
        }
        // "instead": one event with all of the counters.
        assert_eq!(counter_events(&t, bears), vec![n], "{quests} {leaves}");
        assert_eq!(plus1(&t, bears), n);
        if !leaves {
            assert_eq!(t.counters(mission, "quest"), quests + 1);
        }
    }
}

#[test]
fn vengeance_missions_counters_are_looked_up_if_its_gone() {
    cr!("113.7a", "608.2h");
    ruling!(
        "Vengeance Mission",
        "If Vengeance Mission isn't on the battlefield as its ability resolves, use the number of quest counters it had on it before it left the battlefield to determine whether or not the opponent loses 2 life, noting that you won't be able to put another quest counter on it for that time the ability resolves."
    );
    supported("Vengeance Mission");
    for (quests, leaves, lost) in [
        (5, false, 1),
        (6, false, 2),
        (6, true, 1),
        (7, true, 2),
        (9, true, 2),
    ] {
        let mut t = TestGame::new(2);
        let mission = t.battlefield(P0, "Vengeance Mission");
        put_counters(&mut t, mission, "quest", quests);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[FOE]);
        dies(&mut t, bears);
        assert_eq!(abilities_from(&t, mission).len(), 1);
        if leaves {
            dies(&mut t, mission);
        }
        if quests == 9 {
            // It comes back, a new object, which gets no counter.
            move_to(&mut t, mission, Zone::Battlefield);
        }
        t.resolve_all();
        if quests == 9 {
            assert!(t.on_battlefield(mission));
            assert_eq!(t.counters(mission, "quest"), 0);
        }
        assert_eq!(t.life(P1), 20 - lost, "{quests} {leaves}");
        assert_eq!(t.life(P0), 20);
        if !leaves {
            assert_eq!(t.counters(mission, "quest"), quests + 1);
        }
    }
}

#[test]
fn a_source_that_phased_out_is_looked_up_as_it_last_was() {
    // A phased-out permanent is treated as though it doesn't exist: its abilities use its
    // last known information as if it had left (register `phased-out-source-still-acts`).
    cr!("702.26b", "608.2h");
    interp!("phased-out-source-still-acts");
    let phase_out = |t: &mut TestGame, id: ObjectId| {
        cast_new(t, P1, "Reality Ripple", &[e(id)]);
        t.resolve();
        assert!(!phased_in(t, id));
    };
    // Reality Ripple's target is an "artifact, creature, or land": Mycosynth Lattice makes
    // the Missions artifacts.
    for (quests, n) in [(4, 1), (5, 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Mycosynth Lattice");
        let mission = t.battlefield(P0, "Support Mission");
        put_counters(&mut t, mission, "quest", quests);
        let bears = enter(&mut t, P0, "Grizzly Bears");
        phase_out(&mut t, mission);
        t.resolve_all();
        assert_eq!(plus1(&t, bears), n);
        // It got no quest counter.
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        assert!(phased_in(&t, mission));
        assert_eq!(t.counters(mission, "quest"), quests);
    }
    // Picard is a 4/4 with a counter under Glorious Anthem, which doesn't affect him any more
    // while he's phased out: his power as he last existed is 4, not 3.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glorious Anthem");
    let picard = t.battlefield(P0, "Picard, Leading by Example");
    let bears = t.battlefield(P0, "Grizzly Bears");
    put_counters(&mut t, picard, counters::PLUS1, 1);
    assert_eq!((t.pt(picard), t.pt(bears)), ((4, 4), (3, 3)));
    add_mana(&mut t, P0, ManaType::C, 1);
    t.activate(P0, picard, 0, &[e(bears)]).unwrap();
    phase_out(&mut t, picard);
    t.resolve_all();
    assert_eq!(t.pt(bears), (7, 7));
}

#[test]
fn the_holodeck_exiles_nothing_if_it_leaves_first() {
    cr!("610.3", "610.3b");
    ruling!(
        "Malfunctioning Holodeck",
        "If Malfunctioning Holodeck leaves the battlefield before its triggered ability resolves, the target permanent won't be exiled."
    );
    supported("Malfunctioning Holodeck");
    for leaves_first in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        let holodeck = enter(&mut t, P0, "Malfunctioning Holodeck");
        assert_eq!(targets_of(&t, top_of_stack(&t)), vec![e(bears)]);
        if leaves_first {
            dies(&mut t, holodeck);
            t.resolve_all();
            // The same object, which never left.
            assert_eq!(t.g.current(bears), bears);
            assert!(t.on_battlefield(bears));
        } else {
            t.resolve_all();
            assert_eq!(t.zone(bears), Zone::Exile);
            dies(&mut t, holodeck);
            assert!(t.on_battlefield(bears));
            assert_ne!(t.g.current(bears), bears);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Targets: a reflexive ability, and "choose two" without two legal modes.
// ---------------------------------------------------------------------------------------

#[test]
fn sylvia_tilly_targets_once_the_cost_is_paid() {
    cr!("603.12", "603.3d");
    ruling!(
        "Sylvia Tilly, Joy of Discovery",
        "You don't choose a target for Sylvia Tilly's last ability at the time it triggers. Rather, a second \"reflexive\" ability triggers when you pay {1} and exile a card from your graveyard this way. You choose a target for that ability as it goes on the stack. Each player may respond to this triggered ability as normal."
    );
    supported("Sylvia Tilly, Joy of Discovery");
    for respond in [false, true] {
        let mut t = TestGame::new(2);
        let tilly = t.battlefield(P0, "Sylvia Tilly, Joy of Discovery");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let shock = t.graveyard(P0, "Shock");
        t.battlefield(P0, "Forest");
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        let first = abilities_from(&t, tilly);
        assert_eq!(first.len(), 1);
        assert!(targets_of(&t, first[0]).is_empty());
        // A creature that comes with the first ability on the stack can still be the target.
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(shock)]);
        t.answer_targets(P0, &[e(giant)]);
        t.resolve();
        assert_eq!(t.zone(shock), Zone::Exile);
        let second = abilities_from(&t, tilly);
        assert_eq!(second.len(), 1);
        assert_ne!(second, first);
        assert_eq!(targets_of(&t, second[0]), vec![e(giant)]);
        assert_eq!(plus1(&t, giant), 0);
        if respond {
            // "Each player may respond": both get priority with it on the stack.
            cast_new(&mut t, P1, "Unsummon", &[e(giant)]);
            t.resolve();
        }
        t.resolve_all();
        assert_eq!(plus1(&t, giant), u32::from(!respond));
        assert_eq!(plus1(&t, bears) + plus1(&t, tilly), 0);
    }
    // Not paid, or nothing to exile: nothing more.
    for (pay, card) in [(false, true), (true, false)] {
        let mut t = TestGame::new(2);
        let tilly = t.battlefield(P0, "Sylvia Tilly, Joy of Discovery");
        t.battlefield(P0, "Forest");
        if card {
            t.graveyard(P0, "Shock");
        }
        t.advance_to(P0, Step::BeginningOfCombat);
        t.answer_yes(P0, pay);
        t.resolve_all();
        assert_eq!(plus1(&t, tilly), 0);
        assert_eq!(t.graveyard_size(P0), usize::from(card));
        assert_eq!(untapped_lands(&t, P0), 1);
    }
}

#[test]
fn wesley_crushers_ability_needs_two_legal_modes() {
    cr!("603.3c", "700.2b", "700.2d");
    ruling!(
        "Wesley Crusher, Starfleet Cadet",
        "In some unusual cases, you may not be able to legally choose two modes. In those cases, the ability will be removed from the stack with no effect. You can't choose only one mode."
    );
    supported("Wesley Crusher, Starfleet Cadet");
    // Two Curses of Death's Hold ("Creatures enchanted player controls get -1/-1.") on P0:
    // Wesley Crusher (2/2) dies before his ability goes on the stack.
    for other_creature in [false, true] {
        let mut t = TestGame::new(2);
        for _ in 0..2 {
            crate::r_s06_common::attach_new(&mut t, P1, "Curse of Death's Hold", YOU);
        }
        let giant = other_creature.then(|| t.battlefield(P1, "Craw Wurm"));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2, 3]));
        if let Some(giant) = giant {
            t.answer_targets(P0, &[e(giant)]);
        }
        t.answer_targets(P0, &[YOU]);
        let library = t.library_size(P0);
        let wesley = enter(&mut t, P0, "Wesley Crusher, Starfleet Cadet");
        assert_eq!(t.zone(wesley), Zone::Graveyard(P0));
        // Without a creature, only "Target player draws two cards, then discards two cards."
        // has a target: one mode isn't enough.
        assert_eq!(
            abilities_from(&t, wesley).len(),
            usize::from(other_creature)
        );
        t.resolve_all();
        assert_eq!(
            t.library_size(P0),
            library - if other_creature { 2 } else { 0 }
        );
    }
    // With Wesley Crusher there, he is a target himself, for "can't be blocked": his mana value
    // is more than 2, and there's no noncreature spell to counter.
    let mut t = TestGame::new(2);
    let from = t.asked().len();
    let wesley = enter(&mut t, P0, "Wesley Crusher, Starfleet Cadet");
    assert_eq!(abilities_from(&t, wesley).len(), 1);
    let modes: Vec<_> = t
        .offered_since(from)
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                ..
            } if *p == P0 => Some((*min, *max, available.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(modes, [(2, 2, vec![2, 3])]);
}

#[test]
fn the_doctor_puts_no_counters_with_an_illegal_target() {
    cr!("608.2b");
    ruling!(
        "The Doctor, EMH",
        "If the target of The Doctor's ability is illegal as it tries to resolve, it won't resolve and none of its effects will happen. You won't put any counters on any creatures."
    );
    supported("The Doctor, EMH");
    for illegal in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        put_counters(&mut t, giant, counters::PLUS1, 1);
        t.answer_targets(P0, &[e(bears)]);
        let doctor = enter(&mut t, P0, "The Doctor, EMH");
        if illegal {
            cast_new(&mut t, P1, "Unsummon", &[e(bears)]);
            t.resolve();
        }
        t.resolve_all();
        // Otherwise: one on the Bears, and then one more on it and one on the Giant.
        let expected = if illegal { (0, 1) } else { (2, 2) };
        assert_eq!((plus1(&t, bears), plus1(&t, giant)), expected);
        assert_eq!(plus1(&t, doctor), 0);
    }
}

// ---------------------------------------------------------------------------------------
// The Measure of a Man
// ---------------------------------------------------------------------------------------

#[test]
fn the_measure_of_a_man_returns_every_card_its_first_chapter_exiled() {
    cr!("607.2a", "607.3", "707.10", "715.2b");
    ruling!(
        "The Measure of a Man",
        "If The Measure of a Man's first chapter ability exiled more than one permanent (usually because the ability was copied), its third chapter ability will return all of the exiled cards to the battlefield under their owners' control."
    );
    supported("The Measure of a Man");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let ingot = t.battlefield(P0, "Darksteel Ingot");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let elsewhere = t.exile(P0, "Hill Giant");
    t.answer_targets(P0, &[e(bears)]);
    let saga = enter(&mut t, P0, "The Measure of a Man");
    let chapter = top_of_stack(&t);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, resonator, 0, &[e(chapter)]).unwrap();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(ingot)]);
    t.resolve_all();
    t.clear_answers();
    assert_eq!((t.zone(bears), t.zone(ingot)), (Zone::Exile, Zone::Exile));
    crate::r_s19_common::add_lore(&mut t, saga, 1);
    t.resolve_all();
    assert_eq!(tokens_with_subtype(&t, P0, "Clue").len(), 1);
    crate::r_s19_common::add_lore(&mut t, saga, 1);
    t.resolve_all();
    for (card, owner) in [(bears, P1), (ingot, P0)] {
        assert!(t.on_battlefield(card));
        assert_eq!(t.obj_now(card).controller, owner);
    }
    assert_eq!(t.zone(elsewhere), Zone::Exile);
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.zone(saga), Zone::Graveyard(P0));
}

#[test]
fn the_measure_of_a_man_gains_life_with_no_exiled_card() {
    cr!("101.3", "608.2c");
    ruling!(
        "The Measure of a Man",
        "If The Measure of a Man's third chapter ability resolves but there are no exiled cards, you'll still gain 2 life."
    );
    // No target chosen; or the exiled card has left exile since.
    for target in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let chosen = [e(bears)];
        t.answer_targets(P0, if target { &chosen } else { &[] });
        let saga = enter(&mut t, P0, "The Measure of a Man");
        t.resolve_all();
        assert_eq!(t.zone(bears) == Zone::Exile, target);
        if target {
            move_to(&mut t, bears, Zone::Graveyard(P1));
        }
        for _ in 0..2 {
            crate::r_s19_common::add_lore(&mut t, saga, 1);
            t.resolve_all();
        }
        assert_eq!(t.life(P0), 22, "{target}");
        assert_eq!(t.on_battlefield(bears), !target);
    }
}
