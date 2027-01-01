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
const DRAWS: u32 = 9001;
const PUMPS: u32 = 9002;
const GAINS: u32 = 9003;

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
    assert_eq!(paid(&|t| t.abilities[0] = vec![123_456]), None);
    assert_eq!(paid(&|t| t.creatures[0].push(FLIER)), None);
    // Permanents whose payments the columns may not tell: extort, a card to turn face up.
    assert_eq!(paid(&|t| t.noncreatures[0] = vec![EXTORTS]), None);
    assert_eq!(paid(&|t| t.noncreatures[0] = vec![MORPH]), None);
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
    assert_eq!((samples, reached, unknown), (5, 2, 0));
    let [u] = &open[..] else { panic!("{open:?}") };
    assert_eq!((u.card, u.mana, u.n, u.there), (BEARS, 3, 3, 0));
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
    assert!(whys(&why.combat.blocks).contains(&(MENACE, "no way to block so is legal")));
    assert_eq!(whys(&block(MENACE, &[BEARS, WALL]).combat.blocks), vec![]);
}

#[test]
fn a_token_not_known_isnt_judged() {
    let r = fight(&[TOKEN], &[BEARS], |t| {
        t.attacked = vec![TOKEN];
        t.blocked = vec![TOKEN];
        t.blocking = vec![BEARS];
    });
    assert_eq!(whys(&r.combat.attacks), vec![(TOKEN, "unknown here")]);
    assert!(r.combat.blocks.of.is_empty());
}
