//! CR 601.2c, objects that must be chosen as targets, on small boards: "If any effects say
//! that an object or player must be chosen as a target, the player chooses targets so that they
//! obey the maximum possible number of such effects without violating any rules or effects that
//! say that an object or player can't be chosen as a target." Every choice of targets a spell or
//! ability has when nothing must be chosen (its Flagbearer is a creature without abilities) is
//! made again with a Coalition Honor Guard, and the targets must be a legal choice still, with
//! a Flagbearer if there's a legal choice with one. (Single cases:
//! `r601_002c_what_must_be_chosen_as_a_target.rs`.)

use crate::r601_002c_what_must_be_chosen_as_a_target::{board, chosen, names, numbers, of, GUARD};
use mtg_engine::card::{card, CardDef};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::{BTreeMap, BTreeSet};

/// A spell P0 casts, or an activated ability of a permanent P0 controls, with what's announced
/// before its targets (CR 601.2b).
#[derive(Clone, Debug, Default)]
struct Announced {
    card: String,
    ability: Option<usize>,
    modes: Vec<usize>,
    x: Option<i64>,
    /// The answer to every optional cost.
    kicked: bool,
}

/// The targets, slot by slot.
type Slots = Vec<BTreeSet<Entity>>;

/// The answers to the questions about targets, and the targets.
type Choice = (Vec<Vec<Entity>>, Slots);

/// `a` with the `answers` for its targets on a board with each player's permanents, all mana
/// P0 could need in their pool; `free`: with Flagbearers that ask nothing. The questions about
/// targets, and the targets, if it's legal.
#[allow(clippy::type_complexity)]
fn targets_of(
    a: &Announced,
    players: &[&[&str]],
    answers: &[Vec<Entity>],
    free: bool,
) -> Option<(Vec<(Vec<Entity>, u32, u32)>, Slots)> {
    let mut t = TestGame::new(players.len());
    t.set_step(P0, Step::PrecombatMain);
    for (p, permanents) in players.iter().enumerate() {
        for name in *permanents {
            let (p, def) = (PlayerId(p as u8), card(name));
            if free && def.front().chars.has_subtype("Flagbearer") {
                let mut chars = def.front().chars.clone();
                chars.abilities.clear();
                t.custom(p, CardDef::custom(chars), Zone::Battlefield);
            } else {
                t.battlefield(p, name);
            }
        }
    }
    for ty in ManaType::ALL {
        t.g.players[0].mana_pool.add_type(ty, 9);
    }
    t.answer(P0, DecisionKind::Modes, Answer::Indices(a.modes.clone()));
    if let Some(x) = a.x {
        t.answer(P0, DecisionKind::X, Answer::Number(x));
    }
    for _ in 0..3 {
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(a.kicked));
    }
    for v in answers {
        t.answer_targets(P0, v);
    }
    match a.ability {
        Some(i) => {
            let source = t.battlefield(P0, &a.card);
            t.g.recompute();
            t.activate(P0, source, i, &[]).ok()?;
        }
        None => {
            let c = t.hand(P0, &a.card);
            t.g.recompute();
            t.cast(P0, c).try_go().ok()?;
        }
    }
    let asked = t.asked().into_iter();
    let questions = asked.filter_map(|(_, d)| match d {
        Decision::ChooseTargets {
            candidates,
            min,
            max,
            ..
        } => Some((candidates, min, max)),
        _ => None,
    });
    let slots = chosen(&t).into_iter().map(BTreeSet::from_iter).collect();
    Some((questions.collect(), slots))
}

/// Every set of `min` to `max` of the candidates.
fn sets(cands: &[Entity], min: u32, max: u32) -> Vec<Vec<Entity>> {
    let all = 0u32..1 << cands.len().min(12);
    all.filter(|bits| (min..=max).contains(&bits.count_ones()))
        .map(|bits| {
            let cands = cands.iter().enumerate();
            let of = cands.filter(|(i, _)| *i < 12 && bits & (1 << i) != 0);
            of.map(|(_, e)| *e).collect()
        })
        .collect()
}

/// Every choice of targets offered (with Flagbearers that ask nothing if `free`): the answers
/// it's made with, question by question, and the targets. And whether that's all of them: no
/// more than `most` sets of answers are tried.
fn choices(a: &Announced, players: &[&[&str]], free: bool, most: usize) -> (Vec<Choice>, bool) {
    let (mut out, mut open) = (vec![], vec![vec![]]);
    let mut tried = 0;
    while let Some(answers) = open.pop() {
        tried += 1;
        if tried > most {
            return (out, false);
        }
        let Some((questions, slots)) = targets_of(a, players, &answers, free) else {
            continue;
        };
        match questions.get(answers.len()) {
            Some((cands, min, max)) => {
                for v in sets(cands, *min, *max) {
                    open.push([&answers[..], &[v]].concat());
                }
            }
            // (Targets that don't go together are chosen again: not a legal answer.)
            None => {
                let given = |v: &[Vec<Entity>]| v.iter().map(Vec::len).sum::<usize>();
                if slots.iter().map(BTreeSet::len).sum::<usize>() == given(&answers) {
                    out.push((answers, slots));
                }
            }
        }
    }
    (out, true)
}

/// Checks each of the choices of targets with Flagbearers that must be chosen. Whether one
/// can be.
fn check(a: &Announced, players: &[&[&str]]) -> bool {
    let (all, every) = choices(a, players, true, 4_000);
    assert!(every && !all.is_empty(), "{a:?} on {players:?}");
    let flagbearers = flagbearers(players);
    let has = |s: &Slots| s.iter().flatten().any(|e| flagbearers.contains(e));
    let legal: BTreeSet<&Slots> = all.iter().map(|(_, s)| s).collect();
    let can = legal.iter().any(|s| has(s));
    for (answers, wanted) in &all {
        let Some((_, got)) = targets_of(a, players, answers, false) else {
            panic!("{a:?} on {players:?}: illegal with {wanted:?}");
        };
        if has(wanted) || !can {
            // A choice with a Flagbearer stays as it is, and so does any where none can be one.
            assert_eq!(&got, wanted, "{a:?} on {players:?}");
        } else {
            let ok = has(&got) && legal.contains(&got);
            assert!(ok, "{a:?} on {players:?}: {wanted:?} became {got:?}");
        }
    }
    // The choices offered are those with one, if one can be, and where no question is about
    // more than one target, each is taken as it is.
    let (offered, every) = choices(a, players, false, 4_000);
    assert!(every, "{a:?} on {players:?}");
    let got: BTreeSet<&Slots> = offered.iter().map(|(_, s)| s).collect();
    let right: BTreeSet<&Slots> = legal.into_iter().filter(|s| has(s) || !can).collect();
    assert_eq!(got, right, "{a:?} on {players:?}");
    // (By the answers before a question: the targets listed, and those of a choice taken so.)
    let mut listed: BTreeMap<&[Vec<Entity>], Vec<Entity>> = BTreeMap::new();
    let mut taken: BTreeMap<&[Vec<Entity>], BTreeSet<Entity>> = BTreeMap::new();
    for (answers, got) in &offered {
        let (questions, _) = targets_of(a, players, answers, false).unwrap();
        let given: BTreeSet<Entity> = answers.iter().flatten().copied().collect();
        if got.iter().flatten().copied().collect::<BTreeSet<_>>() != given {
            let several = questions.iter().any(|(_, _, max)| *max > 1);
            assert!(several, "{a:?} on {players:?}: {answers:?} became {got:?}");
            continue;
        }
        for (i, (cands, ..)) in questions.into_iter().enumerate() {
            listed.insert(&answers[..i], cands);
            taken.entry(&answers[..i]).or_default().extend(&answers[i]);
        }
    }
    // Each target listed is one of a choice that's taken as it is.
    for (before, cands) in listed {
        let all: BTreeSet<Entity> = cands.into_iter().collect();
        assert_eq!(all, taken[before], "{a:?} on {players:?} after {before:?}");
    }
    can
}

/// The Flagbearers on such a board.
fn flagbearers(players: &[&[&str]]) -> BTreeSet<Entity> {
    let mut t = TestGame::new(players.len());
    for (p, permanents) in players.iter().enumerate() {
        for name in *permanents {
            t.battlefield(PlayerId(p as u8), name);
        }
    }
    t.g.recompute();
    let all = t.g.battlefield.iter().copied();
    all.filter(|o| t.g.obj(*o).chars.has_subtype("Flagbearer"))
        .map(Entity::Object)
        .collect()
}

fn spell(card: &str, modes: &[usize], x: Option<i64>) -> Announced {
    Announced {
        card: card.into(),
        modes: modes.into(),
        x,
        ..Default::default()
    }
}

fn ability(card: &str, i: usize) -> Announced {
    Announced {
        card: card.into(),
        ability: Some(i),
        ..Default::default()
    }
}

/// Coalition Honor Guard after an Artificial Evolution ("Change the text of target spell or
/// permanent by replacing all instances of one creature type with another."): a Goblin whose
/// ability says "at least one Goblin on the battlefield".
fn goblin_guard() -> CardDef {
    let mut chars = card(GUARD).front().chars.clone();
    mtg_engine::text_change::change_text(&mut chars, "Flagbearer", "Goblin");
    CardDef::custom(chars)
}

#[test]
fn every_choice_of_targets_has_a_flagbearer_if_one_can() {
    cr!("601.2c", "601.2d", "602.2b", "115.1b", "115.6");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let bears: &[&str] = &["Grizzly Bears", "Bonesplitter"];
    let p1: &[&str] = &[GUARD, "Hill Giant"];
    // One opponent; a Flagbearer of each of two; one the player controls too.
    let boards: [&[&[&str]]; 3] = [
        &[bears, p1],
        &[&["Grizzly Bears"], p1, &["Standard Bearer"]],
        &[&["Standard Bearer", "Grizzly Bears"], p1],
    ];
    for (a, expected) in [
        // One target or two, any number, divided among them, X of them and up to X.
        (spell("Frost Breath", &[], None), [true; 3]),
        (spell("Forked Bolt", &[], None), [true; 3]),
        (spell("Fireball", &[], Some(0)), [true; 3]),
        (spell("Rolling Thunder", &[], Some(0)), [false; 3]),
        (spell("Rolling Thunder", &[], Some(1)), [true; 3]),
        (spell("Meteor Swarm", &[], Some(2)), [true; 3]),
        (spell("The Crowd Goes Wild", &[], Some(0)), [false; 3]),
        (spell("The Crowd Goes Wild", &[], Some(2)), [true; 3]),
        // Several instances of "target", a Flagbearer illegal for one of them.
        (spell("Winterthorn Blessing", &[], None), [true; 3]),
        (spell("Smell Fear", &[], None), [true; 3]),
        (spell("Hostile Takeover", &[], None), [true; 3]),
        // Targets that must go together, and those chosen for each player.
        (spell("Incriminate", &[], None), [true; 3]),
        (spell("Mutiny", &[], None), [true; 3]),
        (spell("Chaos Mutation", &[], None), [true; 3]),
        (spell("Mass Mutiny", &[], None), [true; 3]),
        // Modes.
        (spell("Cast into the Fire", &[0], None), [true; 3]),
        (spell("Blessed Alliance", &[0], None), [false; 3]),
        (spell("Blessed Alliance", &[0, 1], None), [true; 3]),
        (spell("Dromoka's Command", &[2, 3], None), [true; 3]),
        // Auras: "Enchant creature", and "Enchant creature you control", which is only the
        // player's own.
        (spell("Pacifism", &[], None), [true; 3]),
        (spell("Shardmage's Rescue", &[], None), [false, false, true]),
        // Activated abilities.
        (ability("Fire Shrine Keeper", 0), [true; 3]),
        (ability("Living Inferno", 0), [true; 3]),
        (ability("Boom Box", 0), [true; 3]),
    ] {
        for (players, can) in boards.iter().zip(expected) {
            assert_eq!(check(&a, players), can, "{a:?} on {players:?}");
        }
    }
}

#[test]
fn the_first_target_leaves_the_second_one_a_flagbearer() {
    // Gauntlets of Chaos: "{5}, Sacrifice this artifact: Exchange control of target artifact,
    // creature, or land you control and target permanent an opponent controls that shares one of
    // those types with it. ..." Legerdemain: "Exchange control of target artifact or creature and
    // another target permanent that shares one of those types with it. ..."
    cr!("601.2c", "602.2b");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    ruling!(
        "Gauntlets of Chaos",
        "As you activate the ability, the targets you choose must be two artifacts, two creatures, or two lands."
    );
    let theirs: &[&str] = &[GUARD, "Sol Ring"];
    let gauntlets = ability("Gauntlets of Chaos", 0);
    for a in [&gauntlets, &spell("Legerdemain", &[], None)] {
        assert!(check(a, &[&["Grizzly Bears", "Bonesplitter"], theirs]));
    }
    // With no creature of the player's, it can't be one.
    assert!(!check(&gauntlets, &[&["Bonesplitter"], theirs]));
}

#[test]
fn targets_that_must_go_together_go_with_a_flagbearer() {
    // Incriminate: "Choose two target creatures controlled by the same player. ..." V.A.T.S.:
    // "... Choose any number of target creatures with equal toughness. ..." A creature that
    // goes with no Flagbearer isn't one to choose, unless no Flagbearer goes with another.
    cr!("601.2c");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let p0: &[&str] = &["Grizzly Bears", "Hill Giant"];
    let boards: [&[&[&str]]; 3] = [
        &[p0, &[GUARD, "Craw Wurm", "Gray Ogre"]],
        &[p0, &[GUARD, "Craw Wurm"], &["Standard Bearer", "Gray Ogre"]],
        &[p0, &[GUARD], &["Craw Wurm", "Gray Ogre"]],
    ];
    for (name, alone) in [
        ("Incriminate", false),
        ("Barrin's Spite", false),
        // "Choose two target creatures controlled by the same opponent."
        ("Trial of Agony", false),
        // "... two target creatures controlled by different players", and any number of them.
        ("Run Away Together", true),
        ("Chaos Mutation", true),
        ("V.A.T.S.", true),
        // "Choose two target creatures that share no creature types."
        ("Rivals' Duel", true),
        // "Exchange control of two target permanents that share a permanent type."
        ("Role Reversal", true),
    ] {
        // On the last board no other creature has the Flagbearer's controller.
        for (players, can) in boards.iter().zip([true, true, alone]) {
            assert_eq!(check(&spell(name, &[], None), players), can, "{name}");
        }
    }
}

#[test]
fn a_flagbearer_that_cant_be_a_target_neednt_be_one() {
    // Frost Breath: "Tap up to two target creatures. ..." Rolling Thunder: "Rolling Thunder deals
    // X damage divided as you choose among any number of targets."
    cr!("601.2c", "702.11b", "702.16b", "702.18a");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    for (why, on_guard, spell) in [
        // "Enchanted creature has shroud."
        ("Robe of Mirrors", true, "Frost Breath"),
        // "Enchanted creature has hexproof and can't be blocked by more than one creature."
        ("Alpha Authority", true, "Frost Breath"),
        // "All creatures have protection from red."
        ("Absolute Law", false, "Rolling Thunder"),
    ] {
        for protected in [true, false] {
            let players: [&[&str]; 2] = [&["Grizzly Bears"], &[GUARD, "Hill Giant"]];
            let lands = [("Island", 3), ("Mountain", 4)];
            let (mut t, c) = board(&players, &lands, spell);
            if protected {
                let aura = t.battlefield(P1, why);
                assert!(!on_guard || t.g.attach(aura, of(&t, P1, GUARD)));
            }
            t.answer_targets(P0, &[]);
            t.cast(P0, c).x(2).go();
            let expected: &[&str] = if protected { &[] } else { &[GUARD] };
            assert_eq!(names(&t), expected, "{why}");
            assert_eq!(numbers(&t), [(expected.len() as u32, 2)], "{why}");
        }
    }
    // Of two, the one that can be: P2's Standard Bearer.
    let players: [&[&str]; 3] = [&["Grizzly Bears"], &[GUARD], &["Standard Bearer"]];
    let (mut t, c) = board(&players, &[("Island", 3)], "Frost Breath");
    let robe = t.battlefield(P1, "Robe of Mirrors");
    assert!(t.g.attach(robe, of(&t, P1, GUARD)));
    t.answer_targets(P0, &[]);
    t.cast(P0, c).go();
    assert_eq!(names(&t), ["Standard Bearer"]);
}

#[test]
fn a_flagbearer_with_ward_must_be_a_target() {
    // Crystal Carapace: "Enchanted creature gets +3/+3 and has ward {2}." Ward is a triggered
    // ability: the creature can be chosen as a target.
    cr!("601.2c", "702.21a");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    for (islands, tapped) in [(3, false), (5, true)] {
        let players: [&[&str]; 2] = [&[], &[GUARD, "Hill Giant"]];
        let (mut t, c) = board(&players, &[("Island", islands)], "Frost Breath");
        let guard = of(&t, P1, GUARD);
        let carapace = t.battlefield(P1, "Crystal Carapace");
        assert!(t.g.attach(carapace, guard));
        t.answer_targets(P0, &[]);
        t.cast(P0, c).go();
        assert_eq!(chosen(&t), [[guard]]);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Frost Breath"));
        assert_eq!(t.obj_now(guard.object().unwrap()).tapped, tapped);
    }
}

#[test]
fn an_earlier_target_phrase_neednt_be_the_flagbearers() {
    // Winterthorn Blessing: "Put a +1/+1 counter on up to one target creature you control. Tap up
    // to one target creature you don't control, ..." P1's Flagbearer can be only the second.
    cr!("601.2c", "115.6");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let lands = [("Forest", 1), ("Island", 1)];
    for (mine, first, expected, asked) in [
        ("Grizzly Bears", false, &[GUARD][..], [(0, 1), (1, 1)]),
        (
            "Grizzly Bears",
            true,
            &["Grizzly Bears", GUARD],
            [(0, 1), (1, 1)],
        ),
        // "At least one Flagbearer on the battlefield": the player's own is one.
        ("Standard Bearer", false, &[GUARD], [(0, 1), (1, 1)]),
        (
            "Standard Bearer",
            true,
            &["Standard Bearer"],
            [(0, 1), (0, 1)],
        ),
    ] {
        let players: [&[&str]; 2] = [&[mine], &[GUARD]];
        let (mut t, c) = board(&players, &lands, "Winterthorn Blessing");
        let own = of(&t, P0, mine);
        t.answer_targets(
            P0,
            if first {
                std::slice::from_ref(&own)
            } else {
                &[]
            },
        );
        t.answer_targets(P0, &[]);
        t.cast(P0, c).go();
        assert_eq!(names(&t), expected);
        assert_eq!(numbers(&t), asked);
    }
    // Hostile Takeover: "Up to one target creature has base power and toughness 1/1 until end of
    // turn. Up to one other target creature has base power and toughness 4/4 until end of turn.
    // ..." The first is another creature: the Flagbearer is the second.
    let lands = [("Island", 3), ("Swamp", 1), ("Mountain", 1)];
    let players: [&[&str]; 2] = [&["Grizzly Bears"], &["Hill Giant", GUARD]];
    let (mut t, c) = board(&players, &lands, "Hostile Takeover");
    let bears = of(&t, P0, "Grizzly Bears");
    t.answer_targets(P0, &[bears]);
    t.answer_targets(P0, &[]);
    t.cast(P0, c).go();
    assert_eq!(names(&t), ["Grizzly Bears", GUARD]);
    assert_eq!(numbers(&t), [(0, 1), (1, 1)]);
    // Profane Command: "Choose two — ... • Target creature gets -X/-X until end of turn. • Up to X
    // target creatures gain fear until end of turn. ..." With "none" for the second, the
    // Flagbearer is that one, not the first.
    let (mut t, c) = board(&players, &[("Swamp", 4)], "Profane Command");
    let bears = of(&t, P0, "Grizzly Bears");
    t.answer_targets(P0, &[bears]);
    t.answer_targets(P0, &[]);
    t.cast(P0, c).modes(&[2, 3]).x(2).go();
    assert_eq!(names(&t), ["Grizzly Bears", GUARD]);
    assert_eq!(numbers(&t), [(1, 1), (1, 2)]);
}

#[test]
fn up_to_x_targets_leave_x_free() {
    // The Crowd Goes Wild {X}{G}: "Support X. (Put a +1/+1 counter on each of up to X target
    // creatures.)"
    cr!("601.2b", "601.2c", "601.2f", "107.3a");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    interp!("flagbearer-that-cant-be-paid-for-stops-the-spell");
    ruling!(
        "The Crowd Goes Wild",
        "You can cast The Crowd Goes Wild with 0 as the value of X. The spell won’t target any creatures"
    );
    let wild = |theirs: &[&str], x: Option<i64>, forests: usize| {
        let players: [&[&str]; 2] = [&["Grizzly Bears"], theirs];
        let (mut t, c) = board(&players, &[("Forest", forests)], "The Crowd Goes Wild");
        t.answer_targets(P0, &[]);
        let cast = t.cast(P0, c);
        match x {
            Some(x) => cast.x(x).go(),
            None => cast.go(),
        };
        let greatest = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseX { max, .. } => Some(max),
            _ => None,
        });
        (names(&t), greatest)
    };
    let none: Vec<String> = vec![];
    assert_eq!(wild(&[GUARD], Some(0), 3), (none, Some(2)));
    assert_eq!(wild(&[GUARD], Some(1), 3), (vec![GUARD.into()], Some(2)));
    // "Spells your opponents cast that target this permanent cost {1} more to cast.": with any X
    // but 0 the Flagbearer is a target, and has to be paid for.
    let callaphe = [GUARD, "Callaphe, Beloved of the Sea"];
    assert_eq!(wild(&callaphe, None, 2).1, Some(0));
    assert_eq!(wild(&callaphe, None, 3).1, Some(1));
}

#[test]
fn a_spell_cast_without_targets_needs_no_flagbearer() {
    // Hopeful Eidolon, a creature spell unless it's cast bestowed; Cyclonic Rift, overloaded.
    // Both are chosen before the targets (CR 601.2b).
    cr!("601.2b", "601.2c", "702.96b", "702.103b");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let players: [&[&str]; 2] = [&["Grizzly Bears"], &[GUARD, "Hill Giant"]];
    for (spell, land, without, with) in [
        (
            "Hopeful Eidolon",
            "Plains",
            CastMethod::Normal,
            CastMethod::Keyword(KeywordKind::Bestow),
        ),
        (
            "Cyclonic Rift",
            "Island",
            CastMethod::Keyword(KeywordKind::Overload),
            CastMethod::Normal,
        ),
    ] {
        for (method, expected) in [(without, &[][..]), (with, &[GUARD])] {
            let (mut t, c) = board(&players, &[(land, 7)], spell);
            let giant = of(&t, P1, "Hill Giant");
            t.answer_targets(P0, &[giant]);
            t.cast(P0, c).method(method).go();
            assert_eq!(names(&t), expected, "{spell}");
        }
    }
}

#[test]
fn a_copy_thats_cast_must_target_a_flagbearer() {
    // Isochron Scepter: "You may copy the exiled card. If you do, you may cast the copy without
    // paying its mana cost."
    cr!("601.2c", "707.12");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let (mut t, bolt) = board(&[&[], &[GUARD]], &[("Island", 2)], "Lightning Bolt");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[bolt.into()]);
    let scepter = t.enter(P0, "Isochron Scepter");
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.activate(P0, scepter, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(names(&t), [GUARD]);
}

#[test]
fn as_many_as_can_be_of_two_kinds_are_targets() {
    // One of two Honor Guards is a Goblin, and asks for a Goblin. Mistform Ultimus is both.
    cr!("601.2c", "612.2");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    for (ultimus, spell, wanted, expected) in [
        // One target: either obeys one of the two.
        (false, "Lightning Bolt", &["P1"][..], &["Goblin"][..]),
        (false, "Lightning Bolt", &["Flagbearer"], &["Flagbearer"]),
        // The Ultimus obeys both.
        (true, "Lightning Bolt", &["Flagbearer"], &["Ultimus"]),
        // Up to two.
        (false, "Frost Breath", &[], &["Goblin", "Flagbearer"]),
        (true, "Frost Breath", &["Ultimus"], &["Ultimus"]),
        (true, "Frost Breath", &["Bears"], &["Ultimus"]),
        (
            true,
            "Frost Breath",
            &["Goblin", "Flagbearer"],
            &["Goblin", "Flagbearer"],
        ),
    ] {
        let lands = [("Island", 3), ("Mountain", 1)];
        let (mut t, c) = board(&[&["Grizzly Bears"], &[]], &lands, spell);
        let goblin = t.custom(P1, goblin_guard(), Zone::Battlefield);
        let guard = t.battlefield(P1, GUARD);
        let both = ultimus.then(|| t.battlefield(P1, "Mistform Ultimus"));
        t.g.recompute();
        assert!(!t.obj(goblin).chars.has_subtype("Flagbearer"));
        let id = |n: &&str| match *n {
            "P1" => Entity::Player(P1),
            "Goblin" => goblin.into(),
            "Flagbearer" => guard.into(),
            "Ultimus" => both.unwrap().into(),
            _ => of(&t, P0, "Grizzly Bears"),
        };
        let expected: BTreeSet<Entity> = expected.iter().map(id).collect();
        let wanted: Vec<Entity> = wanted.iter().map(id).collect();
        t.answer_targets(P0, &wanted);
        t.cast(P0, c).go();
        let got: BTreeSet<Entity> = chosen(&t).into_iter().flatten().collect();
        assert_eq!(got, expected, "{spell} at {wanted:?}, Ultimus: {ultimus}");
    }
}

#[test]
fn as_many_as_can_be_of_two_kinds_are_chosen_for_each_player() {
    // Mass Mutiny: "For each opponent, gain control of up to one target creature that player
    // controls until end of turn. ..." The Goblin is P1's, and chosen; the Flagbearer is P2's, and
    // is one more target; or P1's too, and can't be.
    cr!("601.2c", "612.2");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    for (flagbearers, expected) in [(P2, vec![P1, P2]), (P1, vec![P1])] {
        let players: [&[&str]; 3] = [&[], &[], &["Grizzly Bears"]];
        let (mut t, c) = board(&players, &[("Mountain", 5)], "Mass Mutiny");
        let goblin = t.custom(P1, goblin_guard(), Zone::Battlefield);
        let guard = t.battlefield(flagbearers, GUARD);
        t.g.recompute();
        t.answer_targets(P0, &[goblin.into()]);
        t.answer_targets(P0, &[]);
        let spell = t.cast(P0, c).go();
        let mode = &t.obj(spell).stack.as_ref().unwrap().chosen[0];
        let both = [Entity::Object(goblin), Entity::Object(guard)];
        assert_eq!(mode.targets, [&both[..expected.len()]]);
        assert_eq!(mode.target_players, [expected]);
    }
}

#[test]
fn a_flagbearer_card_in_a_graveyard_isnt_on_the_battlefield() {
    // Raise Dead: "Return target creature card from your graveyard to your hand."
    cr!("601.2c");
    let (mut t, c) = board(&[&[], &[GUARD]], &[("Swamp", 1)], "Raise Dead");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Standard Bearer");
    t.g.recompute();
    t.cast(P0, c).target(bears).go();
    assert_eq!(names(&t), ["Grizzly Bears"]);
}

#[test]
fn a_flagbearer_another_player_chose_isnt_the_players_choice() {
    // Cuombajj Witches: "{T}: This creature deals 1 damage to any target and 1 damage to any
    // target of an opponent's choice." "That player must choose at least one Flagbearer".
    cr!("601.2c", "601.7", "602.2b");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    for others in [GUARD, "Hill Giant"] {
        let theirs: &[&str] = &[GUARD, "Hill Giant"];
        let (mut t, _) = board(&[&["Cuombajj Witches"], theirs], &[], "Memnite");
        let witches = of(&t, P0, "Cuombajj Witches").object().unwrap();
        let second = of(&t, P1, others);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.answer_targets(P1, &[second]);
        t.activate(P0, witches, 0, &[]).unwrap();
        assert_eq!(chosen(&t), [[of(&t, P1, GUARD)], [second]]);
    }
}

#[test]
fn one_flagbearer_is_enough_for_a_spell_with_text_spliced_onto_it() {
    // Kodama's Might: "Target creature gets +2/+2 until end of turn." Glacial Ray, spliced onto
    // it: "Glacial Ray deals 2 damage to any target."
    cr!("601.2c", "702.47d");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    ruling!(
        "Glacial Ray",
        "You choose all targets for the spell after revealing cards you want to splice, including any targets required by the text of any of those cards."
    );
    for (first, second, expected) in [
        ("Grizzly Bears", "P1", ["Grizzly Bears", GUARD]),
        ("Grizzly Bears", GUARD, ["Grizzly Bears", GUARD]),
        (GUARD, "P1", [GUARD, "P1"]),
    ] {
        let players: [&[&str]; 2] = [&["Grizzly Bears"], &[GUARD]];
        let lands = [("Forest", 1), ("Mountain", 2)];
        let (mut t, c) = board(&players, &lands, "Kodama's Might");
        t.hand(P0, "Glacial Ray");
        let id = |n: &str| match n {
            "P1" => Entity::Player(P1),
            GUARD => of(&t, P1, GUARD),
            _ => of(&t, P0, n),
        };
        let [first, second] = [id(first), id(second)];
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, c).target(first).target(second).go();
        assert_eq!(names(&t), expected);
    }
}
