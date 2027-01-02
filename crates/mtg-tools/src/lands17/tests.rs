//! Rows, ids and abilities here are made up; the card names are real ones of our own data.

use super::board::World;
use super::ids::LandsCard;
use super::rows::{Game, HalfTurn};
use super::*;
use std::collections::BTreeSet;

const BEARS: u32 = 101;
const VISIONARY: u32 = 102;
const SHOCK: u32 = 103;
const LIGHTNING: u32 = 104;
const WALL: u32 = 105;
const GIANT: u32 = 106;
const STOMP: u32 = 107;
const LOOTING: u32 = 108;
const MENACE: u32 = 109;
const FLIER: u32 = 110;
const ATTACKER: u32 = 111;
const TITAN: u32 = 112;
const TOKEN: u32 = 113;
const FOREST: u32 = 114;
const UPKEEP: u32 = 115;
const ENDS: u32 = 116;
const RAIDER: u32 = 117;
const MAYHEM: u32 = 118;
const ANNUL: u32 = 119;
const PREPARED: u32 = 120;
const DEFEATED: u32 = 121;
const REDUCED: u32 = 122;
const CRIME: u32 = 123;
const PASS: u32 = 124;
const EXTORTS: u32 = 125;
const MORPH: u32 = 126;
const SNARE: u32 = 127;
const MAW: u32 = 128;
const RAPTOR: u32 = 129;
const WALL_OF_OMENS: u32 = 130;
const SANDS: u32 = 131;
const FORETOLD: u32 = 132;
const TRAVELER: u32 = 133;
const HEELCUTTER: u32 = 134;
const WELCOME: u32 = 135;
const ICE: u32 = 136;
const HAUNTING: u32 = 137;
const DRAWS: u32 = 9001;
const PUMPS: u32 = 9002;
const GAINS: u32 = 9003;
const MOBILIZES: u32 = 9007;
const DRAINS: u32 = 9008;
const WARDS: u32 = 9010;
const WELCOMES: u32 = 9013;
/// Not in Arena's list.
const NO_TEXT: u32 = 123_456;

fn world() -> World {
    let mut map = CardMap::default();
    for (id, name) in [
        (BEARS, "Grizzly Bears"),
        (VISIONARY, "Elvish Visionary"),
        (SHOCK, "Shock"),
        (LIGHTNING, "Burst Lightning"),
        (WALL, "Wall of Stone"),
        (GIANT, "Bonecrusher Giant"),
        (STOMP, "Stomp"),
        (LOOTING, "Faithless Looting"),
        (MENACE, "Alley Strangler"),
        (FLIER, "Wind Drake"),
        (ATTACKER, "Healer's Hawk"),
        (TITAN, "Attended Knight"),
        (FOREST, "Forest"),
        (UPKEEP, "Ravenous Giant"),
        (ENDS, "Troublesome Spirit"),
        (RAIDER, "Infectious Horror"),
        (MAYHEM, "Electro's Bolt"),
        (ANNUL, "Annul"),
        (PREPARED, "Vicious Verse"),
        (DEFEATED, "Awakened Skyclave"),
        (REDUCED, "Hollow Marauder"),
        (CRIME, "Seize the Secrets"),
        (PASS, "You Cannot Pass!"),
        (EXTORTS, "Syndic of Tithes"),
        (MORPH, "Abomination of Gudul"),
        (SNARE, "Static Snare"),
        (MAW, "Abundant Maw"),
        (RAPTOR, "Hulking Raptor"),
        (WALL_OF_OMENS, "Wall of Omens"),
        (SANDS, "Brave the Sands"),
        (FORETOLD, "Behold the Multiverse"),
        (TRAVELER, "Doomed Traveler"),
        (HEELCUTTER, "Goblin Heelcutter"),
        (WELCOME, "Ajani's Welcome"),
        (ICE, "Frozen in Ice"),
        (HAUNTING, "Emergent Haunting"),
    ] {
        let card = LandsCard {
            name: name.into(),
            set: "tst".into(),
            token: false,
            types: String::new(),
        };
        map.lands.insert(id, card);
    }
    let token = LandsCard {
        name: "No Such Token".into(),
        set: "tst".into(),
        token: true,
        types: "Creature - Nothing".into(),
    };
    map.lands.insert(TOKEN, token);
    for (id, text) in [
        (DRAWS, "When CARDNAME enters, draw a card."),
        (PUMPS, "{2}{G}: CARDNAME gets +1/+1 until end of turn."),
        (
            9004,
            "At the beginning of your upkeep, CARDNAME deals 1 damage to you.",
        ),
        (
            9005,
            "Whenever CARDNAME attacks, each opponent loses 2 life.",
        ),
        (
            9006,
            "At the beginning of your end step, tap all lands you control.",
        ),
        (
            GAINS,
            "When CARDNAME enters, create a 1/1 white Soldier creature token.",
        ),
        (MOBILIZES, "Mobilize 2"),
        (
            DRAINS,
            "When you cast this spell, target opponent loses 3 life and you gain 3 life.",
        ),
        (
            9009,
            "At the beginning of your first main phase, add {G}{G}.",
        ),
        (WARDS, "Ward {o2}"),
        (
            9011,
            "When CARDNAME dies, create a 1/1 white Spirit creature token with flying.",
        ),
        (
            9012,
            "Whenever CARDNAME attacks, target creature can't block this turn.",
        ),
        (
            WELCOMES,
            "Whenever a creature you control enters, you gain 1 life.",
        ),
        (9014, "When CARDNAME enters, tap enchanted creature."),
        (
            9015,
            "At the beginning of your end step, if you haven't cast a spell from your hand this \
             turn and CARDNAME isn't a creature, it becomes a 3/3 Spirit creature with flying in \
             addition to its other types.",
        ),
    ] {
        map.abilities.insert(id, text.into());
    }
    World::new(map)
}

fn args() -> Args {
    parse_args(&["x.csv".to_string()]).unwrap()
}

fn turn(active: usize) -> HalfTurn {
    HalfTurn {
        active,
        number: 1,
        life: [20.0, 20.0],
        ..Default::default()
    }
}

/// Checks the half-turns of a game, and one more in which nothing happens: the last one of
/// a game isn't asked for triggers.
fn play(w: &World, mut turns: Vec<HalfTurn>) -> Results {
    let mut out = Results::default();
    let mut end = turn(1 - turns.last().map_or(0, |t| t.active));
    if let Some(t) = turns.last() {
        end.number = t.number + 1;
        end.creatures = t.creatures.clone();
    }
    turns.push(end);
    check_game(w, &args(), "test #1", &Game { turns }, &mut out);
    assert!(out.panics.is_empty(), "{:?}", out.panics);
    out
}

#[test]
fn the_command_line() {
    let of = |s: &str| parse_args(&s.split_whitespace().map(String::from).collect::<Vec<_>>());
    let a = of("a.csv.gz b.csv.gz --check costs --every 3").unwrap();
    assert_eq!((a.files.len(), a.every), (2, 3));
    assert!(a.costs && !a.triggers && !a.combat);
    assert!(of("a.csv.gz").is_some_and(|a| a.costs && a.triggers && a.combat));
    assert!(of("").is_none());
    assert!(of("a.csv.gz --check mana").is_none());
    assert!(of("a.csv.gz --every 0").is_none());
}

#[test]
fn what_a_card_can_cost() {
    let w = world();
    let of =
        |id| -> BTreeSet<u32> { (costs::standard_amounts(&w.card(id), &[]).into_keys()).collect() };
    assert_eq!(of(SHOCK), BTreeSet::from([1]));
    // Kicker {4}.
    assert_eq!(of(LIGHTNING), BTreeSet::from([1, 5]));
    // Flashback {2}{R}.
    assert_eq!(of(LOOTING), BTreeSet::from([1, 3]));
    // Foretold, and cast for {1}{U} on a later turn.
    assert_eq!(of(FORETOLD), BTreeSet::from([2, 4]));
    // A creature and its Adventure have ids of their own.
    assert_eq!(of(GIANT), BTreeSet::from([3]));
    assert_eq!(of(STOMP), BTreeSet::from([2]));
    // Mayhem {1}{R}, for a card discarded this turn.
    assert_eq!(of(MAYHEM), BTreeSet::from([2, 3]));
    // An artifact or enchantment spell to counter.
    assert_eq!(of(ANNUL), BTreeSet::from([1]));
    // The spell of a prepared creature.
    assert_eq!(of(PREPARED), BTreeSet::from([1]));
    // A Siege's other face: cast for nothing, or listed for the Siege itself.
    assert_eq!(of(DEFEATED), BTreeSet::from([0, 4]));
    // {1} less for each creature card in the graveyard, which no column tells.
    assert_eq!(of(REDUCED), (1..=7).collect());
    // {1} less with a crime committed this turn.
    assert_eq!(of(CRIME), BTreeSet::from([2, 3]));
    // A creature blocked by a legendary one this turn.
    assert_eq!(of(PASS), BTreeSet::from([1]));
    // Face down for {3}, and turned face up for five mana in the same turn.
    let mut up = costs::standard_amounts(&w.card(MORPH), &[]);
    costs::with_special_actions(&w.card(MORPH), &mut up);
    assert_eq!(up.into_keys().collect::<Vec<_>>(), [3, 6, 8]);
}

#[test]
fn what_tells_a_cost() {
    let w = world();
    let paid = |f: &dyn Fn(&mut HalfTurn)| {
        let mut t = turn(0);
        t.creatures_cast = vec![BEARS];
        t.creatures[0] = vec![BEARS];
        t.mana[0] = 2.0;
        f(&mut t);
        // What was there when the turn began.
        let mut first = turn(1);
        first.noncreatures[0] = t.noncreatures[0].clone();
        let r = play(&w, vec![first, t]);
        r.paid
            .get(&BEARS)
            .map(|m| m.keys().copied().collect::<Vec<_>>())
    };
    assert_eq!(paid(&|_| ()), Some(vec![2]));
    // A second spell, an ability that takes mana, one that isn't known, a creature that
    // came without being listed as cast.
    assert_eq!(paid(&|t| t.instants_cast[0] = vec![SHOCK]), None);
    assert_eq!(paid(&|t| t.abilities[0] = vec![PUMPS]), None);
    assert_eq!(paid(&|t| t.abilities[0] = vec![NO_TEXT]), None);
    assert_eq!(paid(&|t| t.creatures[0].push(FLIER)), None);
    // Permanents whose payments the columns may not tell: extort, a card to turn face up.
    assert_eq!(paid(&|t| t.noncreatures[0] = vec![EXTORTS]), None);
    assert_eq!(paid(&|t| t.noncreatures[0] = vec![MORPH]), None);
    assert_eq!(paid(&|t| t.noncreatures[0] = vec![board::FACE_DOWN]), None);
    assert_eq!(paid(&|t| t.noncreatures[0] = vec![WALL]), Some(vec![2]));
    // What doesn't matter: an ability without mana, a token, what the other player did.
    assert_eq!(paid(&|t| t.abilities[0] = vec![DRAWS]), Some(vec![2]));
    assert_eq!(paid(&|t| t.creatures[0].push(TOKEN)), Some(vec![2]));
    assert_eq!(paid(&|t| t.instants_cast[1] = vec![SHOCK]), Some(vec![2]));
}

#[test]
fn an_amount_not_reached_is_reported() {
    let w = world();
    let mut out = Results::default();
    for mana in [2.0, 2.0, 3.0, 3.0, 3.0] {
        let mut t = turn(0);
        t.creatures_cast = vec![BEARS];
        t.mana[0] = mana;
        check_game(&w, &args(), "test", &Game { turns: vec![t] }, &mut out);
    }
    let (open, samples, reached, unknown) = report::judge_costs(&w, &out, 1, 3);
    assert_eq!((out.spells, samples, reached, unknown), (5, 5, 2, 0));
    let [u] = &open[..] else { panic!("{open:?}") };
    assert_eq!((u.card, u.mana, u.n, u.there), (BEARS, 3, 3, 0));
    assert!(!u.explained());
}

#[test]
fn every_attacker_counts_for_a_cost() {
    // {1} less for each attacker: three tokens with one id, or one and the two it mobilized.
    let w = world();
    for (attackers, listed) in [(3, vec![]), (1, vec![MOBILIZES])] {
        let mut out = Results::default();
        for _ in 0..3 {
            let mut t = turn(1);
            t.instants_cast[0] = vec![SNARE];
            t.mana[0] = 2.0;
            t.attacked = vec![TOKEN; attackers];
            t.unblocked = t.attacked.clone();
            t.abilities[1] = listed.clone();
            check_game(&w, &args(), "test", &Game { turns: vec![t] }, &mut out);
        }
        let (open, ..) = report::judge_costs(&w, &out, 1, 3);
        let [u] = &open[..] else { panic!("{open:?}") };
        assert_eq!((u.card, u.mana, u.there, u.kept), (SNARE, 2, 3, 3));
        assert!(u.explained());
    }
}

#[test]
fn the_ward_of_a_target_is_in_the_sum() {
    // {2} more than the spell costs, where a ward triggered.
    let w = world();
    for (listed, explained) in [(vec![WARDS], 3), (vec![], 0)] {
        let mut out = Results::default();
        for _ in 0..3 {
            let mut t = turn(0);
            t.instants_cast[0] = vec![SHOCK];
            t.mana[0] = 3.0;
            t.abilities[1] = listed.clone();
            check_game(&w, &args(), "test", &Game { turns: vec![t] }, &mut out);
        }
        let (open, ..) = report::judge_costs(&w, &out, 1, 3);
        let [u] = &open[..] else { panic!("{open:?}") };
        assert_eq!((u.card, u.mana, u.there), (SHOCK, 3, explained));
    }
}

#[test]
fn an_amount_seen_once_is_looked_for_when_all_are() {
    // Once in a hundred, on a board where it costs that.
    let w = world();
    let mut out = Results::default();
    for i in 0..100 {
        let mut t = turn(1);
        t.instants_cast[0] = vec![SNARE];
        t.mana[0] = if i == 0 { 2.0 } else { 5.0 };
        t.attacked = vec![TOKEN; 3];
        t.unblocked = t.attacked.clone();
        check_game(&w, &args(), "test", &Game { turns: vec![t] }, &mut out);
    }
    for (min, looked_for) in [(3, false), (1, true)] {
        let (open, ..) = report::judge_costs(&w, &out, 1, min);
        let [u] = &open[..] else { panic!("{open:?}") };
        assert_eq!((u.n, u.of, u.common), (1, 100, looked_for));
        assert_eq!(u.there, usize::from(looked_for));
    }
}

fn visionary(listed: bool) -> HalfTurn {
    let mut t = turn(0);
    t.creatures_cast = vec![VISIONARY];
    t.creatures[0] = vec![VISIONARY];
    t.mana[0] = 2.0;
    if listed {
        t.abilities[0] = vec![DRAWS];
    }
    t
}

#[test]
fn a_trigger_listed_or_missing() {
    let w = world();
    for listed in [true, false] {
        let r = play(&w, vec![visionary(listed)]);
        let (which, o) = r.triggers.ours.iter().next().unwrap();
        assert_eq!(which.0, VISIONARY);
        assert_eq!((o.due, o.listed), (1, listed as usize));
        assert_eq!(o.missing.n, !listed as usize);
        assert_eq!(o.at, BTreeSet::from([triggers::When::Cast]));
        assert!(r.triggers.theirs.values().all(|t| t.unexplained.n == 0));
    }
}

#[test]
fn triggers_of_steps_and_attacks() {
    let w = world();
    let due = |card: u32, attacks: bool, active: usize| {
        let mut a = turn(0);
        a.creatures[0] = vec![card];
        let mut b = turn(1);
        b.creatures[0] = vec![card];
        let mut c = turn(0);
        c.number = 2;
        c.creatures[0] = vec![card];
        if attacks {
            c.attacked = vec![card];
            c.unblocked = vec![card];
        }
        let turns = if active == 0 {
            vec![b.clone(), c]
        } else {
            vec![a, b]
        };
        let r = play(&w, turns);
        let ours = r.triggers.ours.into_iter();
        ours.flat_map(|(_, o)| o.at).collect::<Vec<_>>()
    };
    assert_eq!(due(UPKEEP, false, 0), [triggers::When::Upkeep]);
    assert_eq!(due(UPKEEP, false, 1), []);
    assert_eq!(due(ENDS, false, 0), [triggers::When::EndStep]);
    assert_eq!(due(RAIDER, true, 0), [triggers::When::Attack]);
    assert_eq!(due(RAIDER, false, 0), []);
}

#[test]
fn a_trigger_nothing_explains() {
    // Nothing entered, but the ability is listed.
    let w = world();
    let mut idle = turn(0);
    idle.number = 2;
    idle.creatures[0] = vec![VISIONARY];
    idle.attacked = vec![VISIONARY];
    idle.unblocked = vec![VISIONARY];
    idle.abilities[0] = vec![DRAWS];
    let mut between = turn(1);
    between.creatures[0] = vec![VISIONARY];
    let r = play(&w, vec![visionary(true), between, idle]);
    let t = r.triggers.theirs.values().next().unwrap();
    assert_eq!((t.listed, t.unexplained.n), (2, 1));
}

#[test]
fn a_spells_own_trigger_and_one_of_the_main_phase() {
    let w = world();
    // Listed as it is cast, and again as it only attacks.
    let mut cast = turn(0);
    cast.creatures_cast = vec![MAW];
    cast.creatures[0] = vec![MAW];
    cast.mana[0] = 8.0;
    cast.abilities[0] = vec![DRAINS];
    let mut between = turn(1);
    between.creatures[0] = vec![MAW];
    let mut later = turn(0);
    later.number = 2;
    later.creatures[0] = vec![MAW];
    later.attacked = vec![MAW];
    later.unblocked = vec![MAW];
    later.abilities[0] = vec![DRAINS];
    let r = play(&w, vec![cast, between, later]);
    let t = r.triggers.theirs.values().next().unwrap();
    assert_eq!((t.listed, t.unexplained.n), (2, 1));
    // The first main phase of its controller's turn only.
    for active in [0, 1] {
        let mut before = turn(1 - active);
        before.creatures[0] = vec![RAPTOR];
        let mut now = before.clone();
        now.active = active;
        let r = play(&w, vec![before, now]);
        let at: Vec<_> = r.triggers.ours.into_values().flat_map(|o| o.at).collect();
        let due = if active == 0 { 1 } else { 0 };
        assert_eq!(at, vec![triggers::When::FirstMain; due]);
    }
}

#[test]
fn an_ability_several_cards_have() {
    // Whichever of the two came may have triggered; neither can have where neither did.
    let w = world();
    for came in [Some(VISIONARY), Some(WALL_OF_OMENS), None] {
        let both = [VISIONARY, WALL_OF_OMENS];
        let mut before = turn(1);
        before.creatures[0] = both.into_iter().filter(|c| came != Some(*c)).collect();
        let mut now = turn(0);
        now.creatures_cast = vec![came.unwrap_or(BEARS)];
        now.creatures[0] = both.to_vec();
        now.attacked = vec![VISIONARY];
        now.unblocked = now.attacked.clone();
        now.abilities[0] = vec![DRAWS];
        let r = play(&w, vec![before, now]);
        let all = r.triggers.theirs.values();
        let n = all.fold((0, 0), |n, t| (n.0 + t.listed, n.1 + t.unexplained.n));
        assert_eq!(n, (1, usize::from(came.is_none())), "{came:?}");
    }
}

#[test]
fn a_spell_that_didnt_stay() {
    // It may have been countered: its trigger isn't due, and nothing is odd if it's listed.
    let w = world();
    let mut t = visionary(true);
    t.creatures[0] = vec![BEARS];
    let r = play(&w, vec![t]);
    assert!(r.triggers.ours.is_empty());
    let t = r.triggers.theirs.values().next().unwrap();
    assert_eq!((t.listed, t.unexplained.n), (1, 0));
}

#[test]
fn a_listed_ability_without_a_text_may_be_the_one() {
    let w = world();
    let mut t = visionary(false);
    t.abilities[0] = vec![NO_TEXT];
    let r = play(&w, vec![t]);
    let o = r.triggers.ours.values().next().unwrap();
    assert_eq!((o.due, o.listed, o.perhaps, o.missing.n), (1, 0, 1, 0));
}

#[test]
fn a_creature_that_died() {
    let w = world();
    for in_combat in [true, false] {
        let mut before = turn(1);
        before.creatures[0] = vec![TRAVELER];
        let mut now = turn(0);
        if in_combat {
            now.attacked = vec![TRAVELER];
            now.blocked = vec![TRAVELER];
            now.killed_combat[0] = vec![TRAVELER];
        } else {
            // What became of it isn't told.
            now.killed_other[0] = vec![TRAVELER];
        }
        let r = play(&w, vec![before, now]);
        let at: Vec<_> = r.triggers.ours.into_values().flat_map(|o| o.at).collect();
        let due = usize::from(in_combat);
        assert_eq!(at, vec![triggers::When::Death; due]);
    }
}

#[test]
fn what_an_ability_asks_and_what_it_does() {
    let w = world();
    let due = |card: u32, f: &dyn Fn(&mut HalfTurn)| {
        let mut before = turn(1);
        let mut now = turn(0);
        before.creatures[1] = vec![BEARS];
        now.creatures[1] = vec![BEARS];
        f(&mut now);
        if now.noncreatures_cast.is_empty() {
            before.creatures[0] = now.creatures[0].clone();
            before.noncreatures[0] = now.noncreatures[0].clone();
        }
        let t = play(&w, vec![before, now]).triggers;
        assert!(t.ours.keys().all(|which| which.0 == card));
        let n: usize = t.ours.values().map(|o| o.due).sum();
        (n, t.not_judged)
    };
    // "If you haven't cast a spell from your hand this turn": the order isn't told.
    let (n, not_judged) = due(HAUNTING, &|t| {
        t.noncreatures[0] = vec![HAUNTING];
        t.instants_cast[0] = vec![SHOCK];
    });
    assert_eq!(n, 0);
    let why = "due for what happened in the turn";
    assert_eq!(not_judged, BTreeMap::from([(why, (1, 0))]));
    // "Can't block this turn", "tap enchanted creature": what they do, not when.
    let attacks = |t: &mut HalfTurn| {
        t.creatures[0] = vec![HEELCUTTER];
        t.attacked = vec![HEELCUTTER];
        t.unblocked = vec![HEELCUTTER];
    };
    assert_eq!(due(HEELCUTTER, &attacks), (1, BTreeMap::new()));
    let enters = |t: &mut HalfTurn| {
        t.noncreatures_cast = vec![ICE];
        t.noncreatures[0] = vec![ICE];
    };
    assert_eq!(due(ICE, &enters), (1, BTreeMap::new()));
}

#[test]
fn what_isnt_judged_is_counted() {
    let w = world();
    let mut t = visionary(true);
    t.abilities[0].push(GAINS);
    let r = play(&w, vec![t]);
    let why = "listed that no card there has printed";
    assert_eq!(r.triggers.not_judged, BTreeMap::from([(why, (1, 0))]));
    // One of a kind that isn't played, which triggers here too as a creature comes.
    let of_others = "listed about events that aren't played";
    for came in [true, false] {
        let mut before = turn(1);
        let mut t = turn(0);
        if came {
            before.noncreatures[0] = vec![WELCOME];
            t = visionary(true);
        } else {
            t.noncreatures_cast = vec![WELCOME];
        }
        t.noncreatures[0] = vec![WELCOME];
        t.abilities[0].push(WELCOMES);
        let r = play(&w, vec![before, t]);
        let n = (1, usize::from(came));
        assert_eq!(r.triggers.not_judged, BTreeMap::from([(of_others, n)]));
    }
}

/// Two turns: `mine` and `theirs` come in the first ones, then `f` fights.
fn fight(mine: &[u32], theirs: &[u32], f: impl Fn(&mut HalfTurn)) -> Results {
    let mut a = turn(0);
    a.creatures[0] = mine.to_vec();
    let mut b = turn(1);
    b.creatures = [mine.to_vec(), theirs.to_vec()];
    let mut c = turn(0);
    c.number = 2;
    c.creatures = b.creatures.clone();
    f(&mut c);
    play(&world(), vec![a, b, c])
}

fn whys(t: &Tally) -> Vec<(u32, &str)> {
    (t.of.iter())
        .flat_map(|(id, (_, why))| why.keys().map(move |w| (*id, w.as_str())))
        .collect()
}

#[test]
fn attacks_we_refuse() {
    let r = fight(&[BEARS, WALL], &[], |t| t.attacked = vec![BEARS, WALL]);
    assert_eq!(whys(&r.combat.attacks), vec![(WALL, "defender")]);
    assert_eq!(r.combat.attacks.of[&BEARS].0, 1);
    let r = fight(&[], &[], |t| {
        t.creatures_cast = vec![BEARS];
        t.attacked = vec![BEARS];
    });
    assert_eq!(
        whys(&r.combat.attacks),
        vec![(BEARS, "came this turn, no haste")]
    );
}

#[test]
fn blocks_we_refuse() {
    let block = |attacker: u32, blockers: &[u32]| {
        fight(&[attacker], blockers, |t| {
            t.attacked = vec![attacker];
            t.blocked = vec![attacker];
            t.blocking = blockers.to_vec();
        })
    };
    assert_eq!(whys(&block(BEARS, &[WALL]).combat.blocks), vec![]);
    let why = block(FLIER, &[BEARS]);
    assert!(whys(&why.combat.blocks).contains(&(BEARS, "blocked what it can't block")));
    // One creature can't block a creature with menace; two can.
    let why = block(MENACE, &[BEARS]);
    let no_way = "no way to block so is legal";
    assert!(whys(&why.combat.blocks).contains(&(MENACE, no_way)));
    assert_eq!(whys(&block(MENACE, &[BEARS, WALL]).combat.blocks), vec![]);
    // Two creatures can block four only where each can block one more.
    let two_block_four = |theirs: &[u32]| {
        fight(&[BEARS; 4], theirs, |t| {
            t.attacked = vec![BEARS; 4];
            t.blocked = vec![BEARS; 4];
            t.blocking = vec![WALL; 2];
        })
    };
    let why = two_block_four(&[WALL, WALL]);
    assert_eq!(whys(&why.combat.blocks), [(BEARS, no_way), (WALL, no_way)]);
    let why = two_block_four(&[WALL, WALL, SANDS]);
    assert_eq!(whys(&why.combat.blocks), vec![]);
}

#[test]
fn a_face_down_creature_may_be_any_of_them() {
    for p in 0..2 {
        let r = fight(&[FLIER], &[BEARS], |t| {
            t.attacked = vec![FLIER];
            t.blocked = vec![FLIER];
            t.blocking = vec![BEARS];
            t.creatures[p].push(board::FACE_DOWN);
        });
        assert!(r.combat.blocks.of.is_empty());
        let not_judged = BTreeMap::from([("maybe face down", 2)]);
        assert_eq!(r.combat.not_judged, not_judged);
    }
}

#[test]
fn a_token_not_known_isnt_judged() {
    let block = |blocked: &[u32], unblocked: &[u32], blocking: &[u32], repeated: bool| {
        let attacking = [blocked, unblocked].concat();
        let r = fight(&attacking, blocking, |t| {
            t.attacked = attacking.clone();
            t.blocked = blocked.to_vec();
            t.unblocked = unblocked.to_vec();
            t.blocking = blocking.to_vec();
            t.repeated = repeated;
        });
        let left: Vec<_> = r.combat.not_judged.clone().into_iter().collect();
        (r, left)
    };
    let (r, left) = block(&[TOKEN], &[], &[BEARS], false);
    assert_eq!(whys(&r.combat.attacks), [(TOKEN, combat::UNKNOWN)]);
    assert!(r.combat.blocks.of.is_empty());
    assert_eq!(left, [("with one unknown here", 2)]);
    // What wasn't blocked doesn't matter.
    let flies = (FLIER, "was blocked by what can't block it");
    let (r, left) = block(&[FLIER], &[TOKEN], &[BEARS], false);
    let doesnt = (BEARS, "blocked what it can't block");
    assert_eq!(whys(&r.combat.blocks), [doesnt, flies]);
    assert_eq!(left, []);
    // Either blocker may have blocked the token, but neither the flier.
    let (r, left) = block(&[FLIER, TOKEN], &[], &[BEARS, VISIONARY], false);
    assert_eq!(whys(&r.combat.blocks), [flies]);
    assert_eq!(left, [("with one unknown here", 3)]);
    // Lists of more than one combat say nothing of who blocked whom.
    let (r, left) = block(&[FLIER], &[], &[BEARS], true);
    assert!(r.combat.blocks.of.is_empty());
    assert_eq!(left, [("of several combats or declarations", 2)]);
}
