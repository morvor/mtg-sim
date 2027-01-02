//! Rows, ids and abilities here are made up; the card names are real ones of our own data.

use super::board::World;
use super::ids::LandsCard;
use super::outcomes::Did;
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
const PINGER: u32 = 138;
const OFFSHOOT: u32 = 139;
const MATRON: u32 = 140;
const GOBLIN: u32 = 141;
const TREASURE: u32 = 142;
const ARC: u32 = 143;
const BRISTLEBACK: u32 = 144;
const ZOMBIFY: u32 = 145;
const GLASSWORKS: u32 = 146;
const DUAL_SHOT: u32 = 147;
const CONFLUENCE: u32 = 148;
const ASSASSINATE: u32 = 149;
const REWARD: u32 = 150;
const RING: u32 = 151;
const COMMAND: u32 = 152;
/// One half of that Room.
const YARD: u32 = 153;
const ICEBERG: u32 = 154;
const JACE: u32 = 155;
const BREAKER: u32 = 156;
const PRISON: u32 = 157;
/// The back of Sorin of House Markov.
const SORIN: u32 = 158;
const VOXMANCER: u32 = 159;
const REALMS: u32 = 160;
const HEAT: u32 = 161;
const EXPLOSION: u32 = 162;
const TORMENT: u32 = 163;
const ANNEX: u32 = 164;
const NURSE: u32 = 165;
const MONOLITH: u32 = 166;
const MIND_ROT: u32 = 167;
const BLADE: u32 = 168;
const TRAINER: u32 = 169;
const TALENT: u32 = 170;
const ENGINES: u32 = 171;
const SKELETON: u32 = 172;
const SOUL: u32 = 173;
const PROTECTION: u32 = 174;
const THRASHER: u32 = 175;
const DRAWS: u32 = 9001;
const PUMPS: u32 = 9002;
const GAINS: u32 = 9003;
const MOBILIZES: u32 = 9007;
const DRAINS: u32 = 9008;
const WARDS: u32 = 9010;
const WELCOMES: u32 = 9013;
const PINGS: u32 = 9016;
const CYCLES: u32 = 9017;
const EQUIPS: u32 = 9018;
const SURVEILS: u32 = 9019;
const DRAWS_ONE: u32 = 9020;
const CHAPTER: u32 = 9021;
const TAPS: u32 = 9022;
const EQUIPS_COLORED: u32 = 9023;
const LOSES_TWO: u32 = 9024;
const LEVEL_3: u32 = 9025;
const GAINS_SPEED: u32 = 9026;
const SOLVED: u32 = 9027;
const RETURNS: u32 = 9028;
const THRASHES: u32 = 9029;
const BURNS: u32 = 9004;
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
        (PINGER, "Prodigal Sorcerer"),
        (OFFSHOOT, "Jaddi Offshoot"),
        (MATRON, "Goblin Matron"),
        (GOBLIN, "Raging Goblin"),
        (ARC, "Arc Lightning"),
        (BRISTLEBACK, "Nurturing Bristleback"),
        (ZOMBIFY, "Zombify"),
        (GLASSWORKS, "Glassworks // Shattered Yard"),
        (DUAL_SHOT, "Dual Shot"),
        (CONFLUENCE, "Fiery Confluence"),
        (ASSASSINATE, "Assassinate"),
        (REWARD, "Faith's Reward"),
        (RING, "Lotus Ring"),
        (COMMAND, "Primal Command"),
        (YARD, "Shattered Yard"),
        (ICEBERG, "Inverted Iceberg"),
        (BREAKER, "Breaker of Creation"),
        (PRISON, "Static Prison"),
        (SORIN, "Sorin, Ravenous Neonate"),
        (VOXMANCER, "Stingerquill Voxmancer"),
        (REALMS, "Return to the Light Realms"),
        (HEAT, "Unholy Heat"),
        (EXPLOSION, "Erratic Explosion"),
        (TORMENT, "Chainer's Torment"),
        (ANNEX, "Unholy Annex // Ritual Chamber"),
        (NURSE, "Night Nurse, Healer of Heroes"),
        (MONOLITH, "Sinister Monolith"),
        (MIND_ROT, "Mind Rot"),
        (BLADE, "Dragonfire Blade"),
        (TRAINER, "Thundertrap Trainer"),
        (TALENT, "Bandit's Talent"),
        (ENGINES, "Momentum Breaker"),
        (SKELETON, "Case of the Stashed Skeleton"),
        (SOUL, "The Soul Stone"),
        (PROTECTION, "Witness Protection"),
        (THRASHER, "Party Thrasher"),
    ] {
        let card = LandsCard {
            name: name.into(),
            set: "tst".into(),
            token: false,
            types: String::new(),
        };
        map.lands.insert(id, card);
    }
    for (id, name, types) in [
        (TOKEN, "No Such Token", "Creature - Nothing"),
        (TREASURE, "Treasure", "Artifact - Treasure"),
        (JACE, "Jace", "Planeswalker - Jace"),
    ] {
        let token = LandsCard {
            name: name.into(),
            set: "tst".into(),
            token: true,
            types: types.into(),
        };
        map.lands.insert(id, token);
    }
    for (id, text) in [
        (DRAWS, "When CARDNAME enters, draw a card."),
        (PUMPS, "{2}{G}: CARDNAME gets +1/+1 until end of turn."),
        (
            BURNS,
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
        (SURVEILS, "Surveil 1."),
        (DRAWS_ONE, "Draw a card."),
        (TAPS, "{T}: Add {G}."),
        (
            CHAPTER,
            "CARDNAME deals 2 damage to each opponent and you gain 2 life.",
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
        (PINGS, "{T}: CARDNAME deals 1 damage to any target."),
        (CYCLES, "Forestcycling {2}"),
        (EQUIPS, "Equip {3}"),
        (
            EQUIPS_COLORED,
            "Equip {4}. This ability costs {1} less to activate for each color of the creature \
             it targets.",
        ),
        (
            LOSES_TWO,
            "At the beginning of each opponent's upkeep, if that player has one or fewer cards in \
             hand, they lose 2 life.",
        ),
        (LEVEL_3, "{3}{B}: Level 3"),
        (
            GAINS_SPEED,
            "{2}, Sacrifice CARDNAME: You gain life equal to your speed.",
        ),
        (
            SOLVED,
            "Solved — {1}{B}, Sacrifice CARDNAME: Search your library for a card, put it into \
             your hand, then shuffle. Activate only as a sorcery.",
        ),
        (
            RETURNS,
            "At the beginning of your upkeep, return target creature card from your graveyard to \
             the battlefield.",
        ),
        (
            THRASHES,
            "At the beginning of your first main phase, you may discard a card. If you do, exile \
             the top two cards of your library, then choose one of them. You may play that card \
             this turn.",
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

/// What the outcomes check makes of a user's turn after one of the opponent's: "same",
/// "impossible", or what none of our ways comes to.
fn outcome(did: Did, f: impl Fn(&mut HalfTurn, &mut HalfTurn)) -> Option<String> {
    let mut before = turn(1);
    before.lands[0] = vec![FOREST; 2];
    before.hand = vec![SHOCK];
    before.opponent_hand = 3.0;
    let mut now = before.clone();
    (now.active, now.number) = (0, 2);
    // (So that the first one isn't quiet.)
    before.mana[0] = 1.0;
    now.drawn = vec![FOREST];
    now.hand.push(FOREST);
    f(&mut before, &mut now);
    verdict(did, before, now)
}

fn verdict(did: Did, before: HalfTurn, now: HalfTurn) -> Option<String> {
    let found = play(&world(), vec![before, now]).outcomes.of.remove(&did)?;
    assert_eq!((found.quiet, found.unknown), (1, 0));
    Some(match (found.same, found.impossible.n) {
        (1, 0) => "same".to_string(),
        (0, 1) => "impossible".to_string(),
        _ => found.other.into_keys().next().unwrap(),
    })
}

#[test]
fn what_a_spell_comes_to() {
    let cast = |f: &dyn Fn(&mut HalfTurn)| {
        outcome(Did::Cast(VISIONARY), |before, now| {
            before.hand.push(VISIONARY);
            now.creatures_cast = vec![VISIONARY];
            now.creatures[0] = vec![VISIONARY];
            now.mana[0] = 2.0;
            // Its trigger draws one more.
            now.drawn.push(FOREST);
            now.hand.push(FOREST);
            f(now);
        })
        .unwrap()
    };
    assert_eq!(cast(&|_| ()), "same");
    assert_eq!(cast(&|t| t.hand.truncate(2)), "hands");
    assert_eq!(cast(&|t| t.life[0] = 21.0), "life");
    assert_eq!(cast(&|t| t.creatures[1] = vec![BEARS]), "the other's board");
    let nothing_there = |t: &mut HalfTurn| t.creatures[0].clear();
    assert_eq!(cast(&nothing_there), "the active player's board");
    assert_eq!(cast(&|t| t.mana[0] = 1.0), "impossible");
    assert_eq!(cast(&|t| t.mana[0] = 3.0), "impossible");
    for (left, what) in [(1.0, "same"), (2.0, "hands")] {
        let came_to = sorcery(MIND_ROT, 3.0, |_, now| now.opponent_hand = left);
        assert_eq!(came_to, what);
    }
    // 3 damage divided: 2 and 1 in one of three ways, never 2 and 2.
    for (life, what) in [(19.0, "same"), (18.0, "all at once")] {
        let came_to = sorcery(ARC, 3.0, |before, now| {
            before.creatures[1] = vec![BEARS];
            now.life[1] = life;
        });
        assert_eq!(came_to, what);
    }
}

/// What the outcomes check makes of a turn in which an instant or a sorcery was cast.
fn sorcery(x: u32, mana: f64, f: impl Fn(&mut HalfTurn, &mut HalfTurn)) -> String {
    outcome(Did::Cast(x), |before, now| {
        before.hand.push(x);
        now.instants_cast[0] = vec![x];
        now.mana[0] = mana;
        f(before, now);
    })
    .unwrap()
}

/// The same of a turn of the opponent's, who had three cards in hand.
fn opponents(did: Did, f: impl Fn(&mut HalfTurn)) -> String {
    let mut before = turn(0);
    (before.opponent_hand, before.mana[0]) = (3.0, 1.0);
    let mut now = before.clone();
    (now.active, now.mana) = (1, [0.0; 2]);
    f(&mut now);
    verdict(did, before, now).unwrap()
}

#[test]
fn which_way_a_spell_went_isnt_told() {
    // Damage to the first and the last of three creatures.
    let came_to = sorcery(DUAL_SHOT, 1.0, |before, now| {
        before.creatures[1] = vec![VISIONARY, FLIER, GOBLIN];
        now.creatures[1] = vec![FLIER];
    });
    assert_eq!(came_to, "same");
    // The same mode three times.
    for (life, what) in [(14.0, "same"), (13.0, "life")] {
        let came_to = sorcery(CONFLUENCE, 4.0, |_, now| now.life[1] = life);
        assert_eq!(came_to, what);
    }
    // Two of four modes, one of which has many targets and brings it nearer.
    let came_to = sorcery(COMMAND, 5.0, |before, now| {
        before.lands[1] = vec![FOREST, SANDS, WELCOME, HAUNTING];
        before.killed_other[0] = vec![BEARS];
        now.lands[1] = before.lands[1].clone();
        now.hand.push(BEARS);
    });
    assert_eq!(came_to, "same");
}

#[test]
fn what_was_where_isnt_told() {
    // A card nobody saw go to the graveyard came from there.
    let zombify = |now: &mut HalfTurn| now.creatures[0] = vec![BEARS];
    assert_eq!(sorcery(ZOMBIFY, 4.0, |_, now| zombify(now)), "same");
    // What attacked in the opponent's turn is tapped.
    for (attacked, what) in [(vec![BEARS], "same"), (vec![], "impossible")] {
        let came_to = sorcery(ASSASSINATE, 3.0, |before, now| {
            before.creatures[1] = vec![BEARS];
            before.attacked = attacked.clone();
            now.creatures[1].clear();
        });
        assert_eq!(came_to, what);
    }
    // What died in it didn't die in this one.
    let died = |before: &mut HalfTurn| before.killed_other[0] = vec![BEARS];
    assert_eq!(sorcery(REWARD, 4.0, |before, _| died(before)), "same");
    let came_to = outcome(Did::Cast(NURSE), |before, now| {
        died(before);
        before.hand.push(NURSE);
        now.creatures_cast = vec![NURSE];
        now.creatures[0] = vec![NURSE];
        now.mana[0] = 2.0;
    });
    assert_eq!(came_to.as_deref(), Some("same"));
    // An adventurer that the opponent cast came from their hand or from exile.
    for (left, what) in [(3.0, "same"), (4.0, "same"), (5.0, "hands")] {
        let came_to = opponents(Did::Cast(GIANT), |now| {
            now.creatures_cast = vec![GIANT];
            now.creatures[1] = vec![GIANT];
            now.mana[1] = 3.0;
            now.opponent_hand = left;
        });
        assert_eq!(came_to, what);
    }
}

#[test]
fn which_doors_are_unlocked_isnt_told() {
    let nothing = |room: u32, f: &dyn Fn(&mut HalfTurn)| {
        outcome(Did::Nothing, |before, now| {
            before.noncreatures[0] = vec![room];
            now.noncreatures[0] = vec![room];
            f(now);
        })
    };
    // The right one deals 1 damage at the end step.
    for (life, what) in [(20.0, "same"), (19.0, "same"), (18.0, "life")] {
        let came_to = nothing(GLASSWORKS, &|now| now.life[1] = life);
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // The left one draws a card then, for 2 life.
    let drew = |now: &mut HalfTurn| {
        now.life[0] = 18.0;
        now.drawn.push(SHOCK);
        now.hand.push(SHOCK);
    };
    assert_eq!(nothing(ANNEX, &drew).as_deref(), Some("same"));
    assert_eq!(nothing(ANNEX, &|_| ()).as_deref(), Some("same"));
}

#[test]
fn how_far_along_something_is_isnt_told() {
    let there = |t: [&mut HalfTurn; 2], p: usize, x: u32| t.map(|t| t.noncreatures[p] = vec![x]);
    // The opponent's Class, from its second level on, at the user's upkeep.
    for (life, what) in [(18.0, "same"), (17.0, "life")] {
        let came_to = outcome(Did::Triggered(LOSES_TWO), |before, now| {
            there([before, now], 1, TALENT);
            now.abilities[1] = vec![LOSES_TWO];
            now.life[0] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // Its third level is gained from the second.
    for (mana, what) in [(4.0, "same"), (3.0, "impossible")] {
        let came_to = outcome(Did::Activated(LEVEL_3), |before, now| {
            there([before, now], 0, TALENT);
            now.abilities[0] = vec![LEVEL_3];
            now.mana[0] = mana;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // A speed of 1 to 4.
    for (life, what) in [(21.0, "same"), (24.0, "same"), (25.0, "life")] {
        let came_to = outcome(Did::Activated(GAINS_SPEED), |before, now| {
            before.noncreatures[0] = vec![ENGINES];
            now.abilities[0] = vec![GAINS_SPEED];
            now.mana[0] = 2.0;
            now.life[0] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // A Case solved.
    let came_to = outcome(Did::Activated(SOLVED), |before, now| {
        before.noncreatures[0] = vec![SKELETON];
        now.abilities[0] = vec![SOLVED];
        now.mana[0] = 2.0;
        now.hand.push(GOBLIN);
    });
    assert_eq!(came_to.as_deref(), Some("same"));
    // A Stone harnessed.
    let came_to = outcome(Did::Triggered(RETURNS), |before, now| {
        before.killed_other[0] = vec![BEARS];
        there([before, &mut *now], 0, SOUL);
        now.abilities[0] = vec![RETURNS];
        now.creatures[0] = vec![BEARS];
    });
    assert_eq!(came_to.as_deref(), Some("same"));
}

#[test]
fn counters_arent_told() {
    // A planeswalker made with no loyalty, and the back of a card: there as long as nothing
    // happens, and gone or not after an ability that takes counters off.
    let stays = |id: u32| {
        outcome(Did::Nothing, |before, now| {
            before.noncreatures[0] = vec![id];
            now.noncreatures[0] = vec![id];
        })
    };
    assert_eq!(stays(JACE).as_deref(), Some("same"));
    assert_eq!(stays(SORIN).as_deref(), Some("same"));
    for (ability, drawn) in [(SURVEILS, 0), (DRAWS_ONE, 1)] {
        for after in [vec![JACE], vec![]] {
            let came_to = outcome(Did::Activated(ability), |before, now| {
                before.noncreatures[0] = vec![JACE];
                now.noncreatures[0] = after.clone();
                now.abilities[0] = vec![ability];
                now.drawn.extend(vec![FOREST; drawn]);
                now.hand.extend(vec![FOREST; drawn]);
            });
            assert_eq!(came_to.as_deref(), Some("same"));
        }
    }
    // Nor whether there is energy to pay with.
    for after in [vec![PRISON], vec![]] {
        let came_to = outcome(Did::Nothing, |before, now| {
            before.noncreatures[0] = vec![PRISON];
            now.noncreatures[0] = after.clone();
        });
        assert_eq!(came_to.as_deref(), Some("same"));
    }
}

#[test]
fn what_is_in_a_library_isnt_told() {
    // Damage equal to the mana value of the first nonland card in it.
    for (life, what) in [
        (20.0, "same"),
        (19.0, "same"),
        (18.0, "same"),
        (15.0, "life"),
    ] {
        let came_to = sorcery(EXPLOSION, 3.0, |_, now| now.life[1] = life);
        assert_eq!(came_to, what);
    }
    // Nor whether an opponent found a noncreature, nonland card in the top four.
    for (left, what) in [(3.0, "same"), (4.0, "same"), (5.0, "hands")] {
        let came_to = opponents(Did::Cast(TRAINER), |now| {
            now.creatures_cast = vec![TRAINER];
            now.creatures[1] = vec![TRAINER];
            now.mana[1] = 2.0;
            now.opponent_hand = left;
        });
        assert_eq!(came_to, what);
    }
}

#[test]
fn what_else_is_in_a_graveyard_isnt_told() {
    // 2 damage, or 6 with delirium, to a creature with toughness 3.
    for after in [vec![], vec![GIANT]] {
        let came_to = sorcery(HEAT, 1.0, |before, now| {
            before.creatures[1] = vec![GIANT];
            now.creatures[1] = after.clone();
            // (Its own damage, as it becomes the target.)
            now.life[0] = 18.0;
        });
        assert_eq!(came_to, "same");
    }
}

#[test]
fn an_adventure_is_a_way_to_cast_its_card() {
    for (life, what) in [(18.0, "same"), (17.0, "life")] {
        let came_to = outcome(Did::Cast(STOMP), |before, now| {
            before.hand.push(GIANT);
            now.instants_cast[0] = vec![STOMP];
            now.mana[0] = 2.0;
            now.life[1] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn a_sagas_first_chapter_is_its_own() {
    let cast = |listed: &[u32]| {
        outcome(Did::Cast(TORMENT), |before, now| {
            before.hand.push(TORMENT);
            now.noncreatures_cast = vec![TORMENT];
            now.noncreatures[0] = vec![TORMENT];
            now.mana[0] = 4.0;
            now.abilities[0] = listed.to_vec();
            now.life = [22.0, 18.0];
        })
    };
    assert_eq!(cast(&[CHAPTER]).as_deref(), Some("same"));
    assert_eq!(cast(&[CHAPTER, PINGS]), None);
}

#[test]
fn what_triggers_at_the_upkeep_is_played() {
    for (life, what) in [(19.0, "same"), (20.0, "life")] {
        let came_to = outcome(Did::Triggered(BURNS), |before, now| {
            before.creatures[0] = vec![UPKEEP];
            now.creatures[0] = vec![UPKEEP];
            now.abilities[0] = vec![BURNS];
            now.life[0] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn a_card_cast_wasnt_discarded_before() {
    // (It could have been, in place of the land.)
    let came_to = outcome(Did::Cast(SHOCK), |before, now| {
        for t in [before, &mut *now] {
            t.creatures = [vec![THRASHER], vec![VISIONARY, BEARS]];
        }
        now.abilities[0] = vec![THRASHES];
        now.instants_cast[0] = vec![SHOCK];
        now.mana[0] = 1.0;
        now.hand.clear();
        now.creatures[1] = vec![VISIONARY];
    });
    assert_eq!(came_to.as_deref(), Some("same"));
}

#[test]
fn a_game_begins_with_hands_not_told() {
    let mut now = turn(0);
    (now.hand, now.opponent_hand) = (vec![SHOCK; 6], 6.0);
    (now.lands_played, now.lands[0]) = (vec![FOREST], vec![FOREST]);
    let found = play(&world(), vec![now]).outcomes.of;
    assert_eq!(found[&Did::Nothing].same, 1);
}

#[test]
fn a_prepared_creatures_spell_is_cast() {
    for (mine, what) in [(vec![VOXMANCER], "same"), (vec![BEARS], "impossible")] {
        let came_to = outcome(Did::Cast(PREPARED), |before, now| {
            before.creatures[0] = mine.clone();
            now.creatures[0] = mine.clone();
            now.instants_cast[0] = vec![PREPARED];
            now.mana[0] = 1.0;
            now.life[1] = 19.0;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn what_was_sacrificed_for_mana_was_there_or_not() {
    // 1 life for each colorless permanent: two lands, a Treasure, and, unless it was spent,
    // another one.
    for (life, what) in [(23.0, "same"), (24.0, "same"), (25.0, "life")] {
        let came_to = outcome(Did::Cast(BREAKER), |before, now| {
            before.hand.push(BREAKER);
            before.noncreatures[0] = vec![TREASURE; 2];
            now.creatures_cast = vec![BREAKER];
            now.creatures[0] = vec![BREAKER];
            now.noncreatures[0] = vec![TREASURE];
            now.mana[0] = 8.0;
            now.life[0] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn all_cards_come_back_from_the_graveyard() {
    // One known to be there, and one nobody saw go there.
    for (back, what) in [
        (vec![GOBLIN, BEARS], "same"),
        (vec![BEARS], "the active player's board"),
    ] {
        let came_to = sorcery(REALMS, 9.0, |before, now| {
            before.killed_other[0] = vec![GOBLIN];
            now.creatures[0] = back.clone();
        });
        assert_eq!(came_to, what);
    }
}

#[test]
fn what_is_known_to_be_in_the_graveyards() {
    let mut t = turn(0);
    // An adventure's card is exiled, and a prepared creature's spell is a copy.
    t.instants_cast = [vec![SHOCK, STOMP, PREPARED], vec![ANNUL]];
    t.killed_combat[1] = vec![BEARS, TREASURE];
    t.killed_other[0] = vec![GIANT];
    t.discarded = vec![YARD];
    let mut yards = Default::default();
    bury(&world(), &mut yards, &t);
    assert_eq!(yards, [vec![SHOCK, GIANT, YARD], vec![ANNUL, BEARS]]);
}

#[test]
fn a_card_drawn_after_others_were_milled() {
    for (drawn, what) in [(vec![FOREST, GOBLIN], "same"), (vec![FOREST], "hands")] {
        let came_to = outcome(Did::Cast(ICEBERG), |before, now| {
            before.hand.push(ICEBERG);
            now.noncreatures_cast = vec![ICEBERG];
            now.noncreatures[0] = vec![ICEBERG];
            now.mana[0] = 2.0;
            // One card more is in the hand than there was, and another one than it mills.
            now.drawn = drawn.clone();
            now.hand.push(GOBLIN);
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn a_half_cast_is_the_card_in_hand() {
    // (The other half costs 3.)
    for (mana, what) in [(5.0, "same"), (3.0, "impossible")] {
        let came_to = outcome(Did::Cast(YARD), |before, now| {
            before.hand.push(GLASSWORKS);
            now.noncreatures_cast = vec![YARD];
            now.noncreatures[0] = vec![GLASSWORKS];
            now.mana[0] = mana;
            now.life[1] = 19.0;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn the_creature_an_aura_is_on_is_there_for_it_alone() {
    // (This one gives it another name.)
    let came_to = outcome(Did::Nothing, |before, now| {
        before.noncreatures[0] = vec![PROTECTION];
        now.noncreatures[0] = vec![PROTECTION];
    });
    assert_eq!(came_to.as_deref(), Some("same"));
}

#[test]
fn a_creature_equipped_with_a_sacrifice_for_mana_stays() {
    let came_to = outcome(Did::Activated(EQUIPS), |before, now| {
        before.creatures[0] = vec![BEARS];
        before.noncreatures[0] = vec![RING];
        now.creatures[0] = vec![BEARS];
        now.noncreatures[0] = vec![RING];
        now.abilities[0] = vec![EQUIPS];
        now.mana[0] = 3.0;
    });
    assert_eq!(came_to.as_deref(), Some("same"));
}

#[test]
fn an_equip_ability_that_costs_less_for_its_target() {
    for (mana, what) in [(3.0, "same"), (2.0, "impossible")] {
        let came_to = outcome(Did::Activated(EQUIPS_COLORED), |before, now| {
            for t in [before, &mut *now] {
                t.creatures[0] = vec![BEARS];
                t.noncreatures[0] = vec![BLADE];
            }
            now.abilities[0] = vec![EQUIPS_COLORED];
            now.mana[0] = mana;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn a_card_drawn_and_gone_in_the_same_turn() {
    // It was cycled for a land, which was played.
    let came_to = outcome(Did::Activated(CYCLES), |_, now| {
        now.drawn = vec![BRISTLEBACK];
        now.hand = vec![SHOCK];
        now.lands_played = vec![FOREST];
        now.lands[0].push(FOREST);
        now.abilities[0] = vec![CYCLES];
        now.mana[0] = 2.0;
    });
    assert_eq!(came_to.as_deref(), Some("same"));
}

#[test]
fn what_differs_beside_a_token_not_known_isnt_judged() {
    for (life, known) in [(20.0, 1), (19.0, 0)] {
        let mut before = turn(1);
        before.creatures[1] = vec![TOKEN];
        before.mana[0] = 1.0;
        let mut now = before.clone();
        (now.active, now.number, now.mana) = (0, 2, [0.0; 2]);
        (now.drawn, now.hand) = (vec![FOREST], vec![FOREST]);
        now.life[1] = life;
        let found = play(&world(), vec![before, now]).outcomes.of;
        let found = &found[&Did::Nothing];
        assert_eq!((found.same, found.unknown), (known, 1 - known));
        assert_eq!(found.differ(), 0);
    }
}

#[test]
fn what_an_activated_ability_comes_to() {
    for (life, what) in [(19.0, "same"), (18.0, "life")] {
        let came_to = outcome(Did::Activated(PINGS), |before, now| {
            before.creatures[0] = vec![PINGER];
            now.creatures[0] = vec![PINGER];
            now.abilities[0] = vec![PINGS];
            now.life[1] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
}

#[test]
fn what_an_outcome_leaves_open() {
    // Whether the land came before the creature with landfall isn't told.
    for (life, what) in [(20.0, "same"), (21.0, "same"), (22.0, "life")] {
        let came_to = outcome(Did::Cast(OFFSHOOT), |before, now| {
            before.hand.push(OFFSHOOT);
            now.creatures_cast = vec![OFFSHOOT];
            now.creatures[0] = vec![OFFSHOOT];
            now.mana[0] = 1.0;
            now.lands_played = vec![FOREST];
            now.lands[0].push(FOREST);
            now.hand.pop();
            now.life[0] = life;
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // Nor whether what does something at combat was cast before it.
    for (life, what) in [(20.0, "same"), (21.0, "same"), (22.0, "life")] {
        let came_to = outcome(Did::Cast(MONOLITH), |before, now| {
            before.hand.push(MONOLITH);
            now.noncreatures_cast = vec![MONOLITH];
            now.noncreatures[0] = vec![MONOLITH];
            now.mana[0] = 4.0;
            now.life = [life, 40.0 - life];
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // What was found in the library is taken to have been there.
    for (found, what) in [(GOBLIN, "same"), (BEARS, "hands")] {
        let came_to = outcome(Did::Cast(MATRON), |before, now| {
            before.hand.push(MATRON);
            now.creatures_cast = vec![MATRON];
            now.creatures[0] = vec![MATRON];
            now.mana[0] = 3.0;
            now.hand.push(found);
        });
        assert_eq!(came_to.as_deref(), Some(what));
    }
    // A Treasure sacrificed for mana isn't listed.
    let came_to = outcome(Did::Cast(BEARS), |before, now| {
        before.noncreatures[0] = vec![TREASURE];
        before.hand.push(BEARS);
        now.noncreatures[0].clear();
        now.creatures_cast = vec![BEARS];
        now.creatures[0] = vec![BEARS];
        now.mana[0] = 2.0;
    });
    assert_eq!(came_to.as_deref(), Some("same"));
}

#[test]
fn what_isnt_quiet_isnt_asked() {
    let nothing = |f: &dyn Fn(&mut HalfTurn)| outcome(Did::Nothing, |_, now| f(now));
    assert_eq!(nothing(&|_| ()).as_deref(), Some("same"));
    // (A mana ability, listed now and then, is nothing.)
    let taps = |t: &mut HalfTurn| t.abilities[0] = vec![TAPS];
    assert_eq!(nothing(&taps).as_deref(), Some("same"));
    let fought = |t: &mut HalfTurn| t.attacked = vec![BEARS];
    let acted = |t: &mut HalfTurn| t.mana[1] = 1.0;
    let hidden = |t: &mut HalfTurn| t.creatures[1] = vec![board::FACE_DOWN];
    let full = |t: &mut HalfTurn| t.hand = vec![SHOCK; 7];
    let lands = |t: &mut HalfTurn| t.lands_played = vec![FOREST; 2];
    let more: [&dyn Fn(&mut HalfTurn); 5] = [&fought, &acted, &hidden, &full, &lands];
    for f in more {
        assert_eq!(nothing(f), None);
    }
    // An ability without a text may be a triggered one.
    let listed = |x: u32| outcome(Did::Activated(x), |_, now| now.abilities[0] = vec![x]);
    assert_eq!(listed(PINGS).as_deref(), Some("impossible"));
    assert_eq!(listed(NO_TEXT), None);
}
