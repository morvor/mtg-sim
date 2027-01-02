//! CR 601.2b, 601.2c, 601.2f, 601.2h: for a spell whose cost depends on its targets, every
//! choice of targets, X and modes it could be paid for with is offered, and the default
//! answers are one of them. What's offered is compared with every choice there is, each of
//! them tried on a copy of the game. And the Flagbearer that must be among the targets.

use mtg_engine::card::card;
use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::{Mana, ManaType};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::sync::{Arc, Mutex};

/// A question about targets: its text, the candidates, the fewest and the most.
type Asked = (String, Vec<Entity>, u32, u32);

/// Targets by the text of the slot, in order.
type Choice = Vec<(String, Vec<Entity>)>;

/// Chooses the targets it's given, and `x`; the engine's default otherwise.
struct Picker {
    targets: Choice,
    x: Option<i64>,
    modes: Option<Vec<usize>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Agent for Picker {
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::ChooseTargets {
                text,
                candidates,
                min,
                max,
                ..
            } => {
                let q = (text.clone(), candidates.clone(), *min, *max);
                self.asked.lock().unwrap().push(q);
                match self.targets.iter().position(|(t, _)| t == text) {
                    Some(i) => Answer::Entities(self.targets.remove(i).1),
                    None => Answer::Default,
                }
            }
            Decision::ChooseModes { .. } => {
                (self.modes.take()).map_or(Answer::Default, Answer::Indices)
            }
            Decision::ChooseX { .. } => self.x.map_or(Answer::Default, Answer::Number),
            _ => Answer::Default,
        }
    }
}

/// P0 casts `c` on a copy of `g`, choosing `targets` and `x`: the targets asked for, and
/// those the spell has with its X, if it could be cast.
fn attempt(
    g: &Game,
    c: ObjectId,
    targets: &Choice,
    x: Option<i64>,
) -> (Vec<Asked>, Option<(Vec<Vec<Entity>>, i64)>) {
    let mut g = g.clone();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let agent = |asked: &Arc<Mutex<Vec<Asked>>>| -> Box<dyn Agent> {
        Box::new(Picker {
            targets: targets.clone(),
            x,
            modes: None,
            asked: asked.clone(),
        })
    };
    let others = (1..g.players.len()).map(|_| agent(&Default::default()));
    let agents = std::iter::once(agent(&asked)).chain(others).collect();
    g.set_agents(agents);
    let spell = g.cast_spell(P0, c, CastMethod::Normal).ok();
    let has = spell.map(|s| {
        let si = g.obj(s).stack.as_ref().unwrap();
        let slots = si.chosen.iter().flat_map(|m| m.targets.iter());
        let slots = slots.filter(|v| !v.is_empty()).cloned();
        (slots.collect(), i64::from(si.x.unwrap_or(0)))
    });
    let asked = asked.lock().unwrap().clone();
    (asked, has)
}

/// Every choice of targets there would be with all the mana and life one could want.
fn every_choice(g: &Game, c: ObjectId) -> Vec<Choice> {
    let mut g = g.clone();
    for ty in ManaType::ALL {
        for _ in 0..40 {
            g.players[0].mana_pool.add(Mana::new(ty));
        }
    }
    g.players[0].life += 200;
    let mut out = Vec::new();
    let mut todo: Vec<Choice> = vec![vec![]];
    while let Some(chosen) = todo.pop() {
        let (asked, has) = attempt(&g, c, &chosen, None);
        let Some((text, cands, min, max)) = asked.get(chosen.len()) else {
            assert!(has.is_some(), "{chosen:?}");
            out.push(chosen);
            continue;
        };
        for bits in 0u32..1 << cands.len() {
            if (*min..=*max).contains(&bits.count_ones()) {
                let set = (0..cands.len()).filter(|i| bits >> i & 1 == 1);
                let mut with = chosen.clone();
                with.push((text.clone(), set.map(|i| cands[i]).collect()));
                todo.push(with);
            }
        }
    }
    out
}

/// Checks that each choice of targets with which `c` can be paid for is offered, and that
/// the default answers are one of them. How many there are, and how many of those can be
/// paid for.
fn all_payable_are_offered(g: &Game, c: ObjectId, case: &str) -> (usize, usize) {
    let all = every_choice(g, c);
    let mut payable = 0;
    for choice in &all {
        let slots = choice.iter().map(|(_, v)| v).filter(|v| !v.is_empty());
        let wanted: Vec<Vec<Entity>> = slots.cloned().collect();
        let (asked, has) = attempt(g, c, choice, None);
        if has.is_none_or(|(targets, _)| targets != wanted) {
            continue;
        }
        payable += 1;
        for (k, (text, set)) in choice.iter().enumerate() {
            let Some((t, cands, min, max)) = asked.get(k) else {
                assert!(set.is_empty(), "{case}: {choice:?} not asked for");
                continue;
            };
            assert_eq!(t, text);
            let n = set.len() as u32;
            let offered = set.iter().all(|e| cands.contains(e)) && (*min..=*max).contains(&n);
            assert!(
                offered,
                "{case}: {choice:?}, offered {min} to {max} of {cands:?}"
            );
        }
    }
    if payable > 0 {
        assert!(attempt(g, c, &vec![], None).1.is_some(), "{case}: default");
        assert!(listed(g, c), "{case}");
    }
    (all.len(), payable)
}

fn listed(g: &Game, c: ObjectId) -> bool {
    g.clone().legal_actions(P0).contains(&Action::Cast {
        card: c,
        method: CastMethod::Normal,
    })
}

/// P0's `mine` and P1's `theirs`, `lands` of P0, and `spell` in P0's hand.
fn board(
    mine: &[&str],
    theirs: &[&str],
    lands: &[(&str, usize)],
    spell: &str,
) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for (p, names) in [(P0, mine), (P1, theirs)] {
        for n in names {
            assert!(card(n).is_fully_supported(), "{n}");
            t.battlefield(p, n);
        }
    }
    for (n, k) in lands {
        t.lands(P0, n, *k);
    }
    assert!(card(spell).is_fully_supported(), "{spell}");
    let c = t.hand(P0, spell);
    t.g.recompute();
    (t, c)
}

#[test]
fn every_payable_set_of_targets_is_offered() {
    // Terror of the Peaks: "Spells your opponents cast that target this creature cost an
    // additional 3 life to cast." Spellwild Ouphe: "Spells that target this creature cost {2}
    // less to cast." Neither shows in the cost of a spell with that target alone if there's
    // no generic mana to reduce.
    cr!("601.2c", "601.2f", "601.2h", "118.3", "118.7a");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Spellwild Ouphe",
        "The spell may have any number of other targets; that won’t affect the cost reduction unless the spell targets other Spellwild Ouphes as well."
    );
    let peaks = &["Terror of the Peaks", "Grizzly Bears", "Hill Giant"][..];
    let ouphe = &["Grizzly Bears", "Hill Giant", "Spellwild Ouphe"][..];
    for (spell, theirs, land, n, life, expected) in [
        ("Forked Bolt", &peaks[..1], "Mountain", 1, 2, (6, 3)),
        ("Forked Bolt", &peaks[..1], "Mountain", 1, 20, (6, 6)),
        ("Frost Breath", peaks, "Island", 3, 2, (7, 4)),
        ("Phyrexian Purge", peaks, "Lantern", 4, 7, (8, 5)),
        ("Ajani's Presence", ouphe, "Plains", 2, 20, (8, 6)),
        ("Ajani's Presence", ouphe, "Plains", 1, 20, (8, 4)),
        ("Water Whip", ouphe, "Island", 5, 20, (7, 3)),
    ] {
        let case = format!("{spell}, {n} {land}, {life} life");
        let (mine, land) = match land {
            "Lantern" => (&["Chromatic Lantern"][..], "Swamp"),
            _ => (&[][..], land),
        };
        let (mut t, c) = board(mine, theirs, &[(land, n)], spell);
        t.g.players[0].life = life;
        assert_eq!(all_payable_are_offered(&t.g, c, &case), expected, "{case}");
    }
}

#[test]
fn every_payable_set_is_offered_with_later_targets_to_choose() {
    // Magma Opus {6}{U}{R}: "Magma Opus deals 4 damage divided as you choose among any number
    // of targets. Tap two target permanents. ..." Hinata: "Spells you cast cost {1} less to
    // cast for each target.", a permanent targeted twice counting once.
    cr!("601.2c", "601.2f", "601.2h");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Magma Opus",
        "You choose all targets for Magma Opus as you cast the spell. This includes up to four targets for the first effect and two target permanents for the second effect."
    );
    for (mountains, expected) in [(1, (96, 1)), (2, (160, 27))] {
        let lands = [("Island", 1), ("Mountain", mountains)];
        let hinata = ["Hinata, Dawn-Crowned"];
        let (t, c) = board(&hinata, &["Grizzly Bears"], &lands, "Magma Opus");
        let case = format!("{} lands", mountains + 1);
        assert_eq!(all_payable_are_offered(&t.g, c, &case), expected, "{case}");
    }
}

/// The greatest X offered for `c`.
fn greatest_x(t: &mut TestGame, c: ObjectId) -> i64 {
    t.cast(P0, c).go();
    let x = t.asked().into_iter().rev().find_map(|(_, d)| match d {
        Decision::ChooseX { max, .. } => Some(max),
        _ => None,
    });
    x.expect("X was announced")
}

#[test]
fn x_is_offered_only_as_far_as_real_targets_let_it_be_paid() {
    // Lullmage's Domination {X}{U}{U}{U}: "This spell costs {3} less to cast if it targets a
    // creature whose controller has eight or more cards in their graveyard. / Gain control of
    // target creature with mana value X." Fireball {X}{R}: "This spell costs {1} more to cast
    // for each target beyond the first."
    cr!("601.2b", "601.2c", "601.2f", "107.3a");
    interp!("unaffordable-choices-arent-offered");
    let hinata = &["Hinata, Dawn-Crowned"][..];
    let bears = &["Grizzly Bears"][..];
    let ouphe = &["Spellwild Ouphe", "Air Elemental"][..];
    for (spell, mine, theirs, land, most) in [
        (
            "Lullmage's Domination",
            &[][..],
            &["Grizzly Bears", "Craw Wurm"][..],
            ("Island", 6),
            2,
        ),
        ("Entrancing Melody", &[], ouphe, ("Island", 5), 2),
        ("Repeal", &[], ouphe, ("Island", 4), 2),
        ("Fireball", hinata, bears, ("Mountain", 3), 3),
        ("Crackle with Power", hinata, bears, ("Mountain", 5), 1),
        ("Crackle with Power", hinata, bears, ("Mountain", 8), 3),
        ("Blaze", &[], hinata, ("Mountain", 4), 2),
        ("Blaze", hinata, bears, ("Mountain", 4), 4),
    ] {
        let case = format!("{spell} with {land:?}");
        // The greatest X with which some choice of targets works.
        let (mut t, c) = board(mine, theirs, &[land], spell);
        let castable = (0..=most + 3)
            .filter(|x| {
                let (asked, has) = attempt(&t.g, c, &vec![], Some(*x));
                let (text, cands, min, max) = asked.first().cloned().unwrap_or_default();
                let set = |bits: u32| (0..cands.len()).filter(move |i| bits >> i & 1 == 1);
                has.is_some_and(|(_, has)| has == *x)
                    || (0u32..1 << cands.len())
                        .filter(|bits| (min..=max).contains(&bits.count_ones()))
                        .any(|bits| {
                            let set = set(bits).map(|i| cands[i]).collect();
                            let choice = vec![(text.clone(), set)];
                            let has = attempt(&t.g, c, &choice, Some(*x)).1;
                            has.is_some_and(|(_, has)| has == *x)
                        })
            })
            .max();
        assert_eq!(castable, Some(most), "{case}");
        // It's the greatest offered, and the default, which works.
        assert_eq!(greatest_x(&mut t, c), most, "{case}");
        let spell = *t.stack.last().unwrap();
        assert_eq!(
            t.obj(spell).stack.as_ref().unwrap().x,
            Some(most as i32),
            "{case}"
        );
    }
}

#[test]
fn targets_for_each_kick_count_for_the_kicks_and_the_x_offered() {
    // Comet Storm {X}{R}{R}: "Multikicker {1}. Choose any target, then choose another target
    // for each time this spell was kicked." With Hinata each kick pays for itself.
    cr!("601.2b", "601.2f", "702.33c");
    ruling!(
        "Comet Storm",
        "The number of targets you choose for Comet Storm is one more than the number of times it's kicked."
    );
    for (mountains, x) in [(2, 1), (3, 2), (5, 4)] {
        let hinata = ["Hinata, Dawn-Crowned"];
        let lands = [("Mountain", mountains)];
        let (mut t, c) = board(&hinata, &["Grizzly Bears"], &lands, "Comet Storm");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(3));
        assert_eq!(greatest_x(&mut t, c), x, "{mountains} Mountains");
        let kicks = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::OptionalCost { min, max, .. } => Some((min, max)),
            _ => None,
        });
        // (Four targets there are: two creatures and two players.)
        assert_eq!(kicks, Some((0, Some(3))));
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - x as i32);
    }
}

#[test]
fn only_modes_that_can_have_the_target_that_makes_them_payable_are_offered() {
    // Collective Defiance {1}{R}{R}, escalate {1}: "Target player discards all the cards in
    // their hand, then draws that many cards. / Collective Defiance deals 4 damage to target
    // creature. / Collective Defiance deals 3 damage to target opponent or planeswalker."
    // Elderwood Scion: "Spells you cast that target this creature cost {2} less to cast."
    cr!("601.2b", "601.2c", "601.2f", "702.120a");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Collective Defiance",
        "Effects that reduce the cost of spells reduce the total cost, including any escalate costs added."
    );
    let lands = [("Mountain", 2)];
    let (mut t, c) = board(
        &["Elderwood Scion"],
        &["Grizzly Bears"],
        &lands,
        "Collective Defiance",
    );
    t.cast(P0, c).go();
    let sets = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseModes { combinations, .. } => combinations,
        _ => None,
    });
    assert_eq!(sets, Some(vec![vec![1], vec![0, 1], vec![1, 2]]));
    // The default answer: the damage to the Scion, for {R}{R}.
    t.resolve_all();
    assert!(t.named_on_battlefield("Elderwood Scion").is_empty());
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn an_additional_cost_the_spell_cant_be_paid_for_without_says_so() {
    // "You may sacrifice any number of creatures. This spell costs {2} less to cast for each
    // creature sacrificed this way."
    cr!("601.2b", "118.3", "118.8a", "702.166a");
    ruling!(
        "Extus, Oriq Overlord // Awaken the Blood Avatar",
        "However, you can sacrifice any number of creatures, even if they won’t reduce its cost any further."
    );
    let three = &["Memnite", "Memnite", "Memnite"][..];
    let four = &["Memnite", "Memnite", "Memnite", "Memnite"][..];
    for (spell, method, mine, land, range, sacrificed) in [
        (
            "Extus, Oriq Overlord",
            CastMethod::Half(1),
            four,
            ("Badlands", 2),
            (3, Some(4)),
            3,
        ),
        (
            "Extus, Oriq Overlord",
            CastMethod::Half(1),
            three,
            ("Badlands", 5),
            (2, Some(3)),
            2,
        ),
        (
            "Extus, Oriq Overlord",
            CastMethod::Half(1),
            three,
            ("Badlands", 8),
            (0, Some(3)),
            0,
        ),
        (
            "Torgaar, Famine Incarnate",
            CastMethod::Normal,
            three,
            ("Swamp", 4),
            (2, Some(3)),
            2,
        ),
        (
            "Hamlet Glutton",
            CastMethod::Normal,
            &["Bonesplitter"],
            ("Forest", 5),
            (1, None),
            1,
        ),
        (
            "Hamlet Glutton",
            CastMethod::Normal,
            &["Bonesplitter"],
            ("Forest", 7),
            (0, None),
            0,
        ),
    ] {
        let case = format!("{spell} with {land:?}");
        let (mut t, c) = board(mine, &[], &[land], spell);
        // By default as few as it takes.
        let cast = t.g.cast_spell(P0, c, method);
        assert!(cast.is_ok(), "{case}: {cast:?}");
        let asked = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::OptionalCost { min, max, .. } => Some((min, max)),
            _ => None,
        });
        assert_eq!(asked, Some(range), "{case}");
        let left = t.named_on_battlefield(mine[0]).len();
        assert_eq!(mine.len() - left, sacrificed, "{case}");
    }
    // The fourth reduces nothing: {B}{R} is left.
    let (mut t, c) = board(four, &[], &[("Badlands", 2)], "Extus, Oriq Overlord");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(4));
    t.g.cast_spell(P0, c, CastMethod::Half(1)).unwrap();
    assert!(t.named_on_battlefield("Memnite").is_empty());
}

#[test]
fn an_optional_cost_must_be_paid_as_often_as_its_targets_and_x_ask() {
    // March of Burgeoning Life {X}{G}: "As an additional cost to cast this spell, you may exile
    // any number of green cards from your hand. This spell costs {2} less to cast for each card
    // exiled this way. / Choose target creature with mana value less than X."
    cr!("601.2b", "601.2c", "601.2f", "118.8a");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "March of Burgeoning Life",
        "For example, say you wanted to choose a target with mana value 3. You need X to be at least 4. You could choose to cast March of Burgeoning Life by exiling two green cards from your hand and paying {G}, by exiling one green card and paying {2}{G}, or just by paying {4}{G}."
    );
    let elves = &["Llanowar Elves", "Llanowar Elves"][..];
    let lions = &["Savannah Lions", "Savannah Lions"][..];
    let memnites = &["Memnite"; 8][..];
    let courser = &["Centaur Courser"][..];
    let life = "March of Burgeoning Life";
    let light = "March of Otherworldly Light";
    let blade = &["Bonesplitter"][..];
    for (spell, mine, hand, theirs, land, range) in [
        (life, &[][..], elves, courser, ("Forest", 1), (2, Some(2))),
        (life, &[], elves, courser, ("Forest", 3), (1, Some(2))),
        (life, &[], elves, courser, ("Forest", 5), (0, Some(2))),
        // (Mana value X or less.)
        (
            light,
            &[],
            lions,
            &["Craw Wurm"],
            ("Plains", 3),
            (2, Some(2)),
        ),
        // {8}{R}{R}, {1} less for each creature tapped, {1} more with Hinata as the target.
        (
            "Explosive Singularity",
            memnites,
            &[],
            &["Hinata, Dawn-Crowned"],
            ("Mountain", 5),
            (6, Some(8)),
        ),
        // {3}{U}, {2} less if it's bargained.
        (
            "Johann's Stopgap",
            blade,
            &[],
            courser,
            ("Island", 2),
            (1, None),
        ),
        // {2}{R}: a creature; kicked for {5}{R} more, any targets: the players, with no
        // creature there.
        ("Fight with Fire", &[], &[], &[], ("Mountain", 9), (1, None)),
        (
            "Fight with Fire",
            &[],
            &[],
            courser,
            ("Mountain", 9),
            (0, None),
        ),
        // Targeting Spellwild Ouphe would make it cost {2} less, but it has no targets.
        (
            "Hamlet Glutton",
            blade,
            &[],
            &["Spellwild Ouphe"],
            ("Forest", 5),
            (1, None),
        ),
    ] {
        let case = format!("{spell} with {land:?} vs {theirs:?}");
        let (mut t, c) = board(mine, theirs, &[land], spell);
        for n in hand {
            t.hand(P0, n);
        }
        t.g.recompute();
        assert!(listed(&t.g, c), "{case}");
        let cast = t.g.cast_spell(P0, c, CastMethod::Normal);
        assert!(cast.is_ok(), "{case}: {cast:?}");
        let asked = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::OptionalCost { min, max, .. } => Some((min, max)),
            _ => None,
        });
        assert_eq!(asked, Some(range), "{case}");
    }
}

#[test]
fn a_target_that_another_one_makes_payable_is_offered() {
    // Kopala, Warden of Waves: "Spells your opponents cast that target a Merfolk you control
    // cost {2} more to cast.", however many: a second Merfolk costs nothing more.
    // Icefall Regent: "Spells your opponents cast that target this creature cost {2} more".
    cr!("601.2c", "601.2f", "601.2h", "115.3");
    interp!("unaffordable-choices-arent-offered");
    let kopala = "Kopala, Warden of Waves";
    let pearl = "Merfolk of the Pearl Trident";
    let sea = &["Icefall Regent", kopala, pearl][..];
    let four = &[
        "Icefall Regent",
        "Hill Giant",
        "Wind Drake",
        "Grizzly Bears",
    ][..];
    let bears = &["Grizzly Bears"][..];
    let golgari = &[("Swamp", 2), ("Forest", 3)][..];
    for (spell, mine, theirs, lands, expected) in [
        // {1}{B}{G}: "Target creature gets +2/+2 until end of turn. Another target creature
        // gets -2/-2 until end of turn."
        ("Consume Strength", bears, sea, golgari, (12, 8)),
        ("Consume Strength", &[], sea, golgari, (6, 2)),
        // {1}{B}: "Choose two target creatures controlled by the same player."
        ("Incriminate", &[], four, &[("Swamp", 2)], (6, 3)),
        ("Incriminate", &[], four, &[("Swamp", 4)], (6, 6)),
    ] {
        let case = format!("{spell} with {lands:?}, {mine:?}");
        let (t, c) = board(mine, theirs, lands, spell);
        assert_eq!(all_payable_are_offered(&t.g, c, &case), expected, "{case}");
    }
}

/// The sets of modes of `c` offered, and those it can be cast with, whatever its targets, out
/// of the sets of `n` of its `of` modes (one more than once if it may `repeat`).
fn sets_of_modes(
    t: &TestGame,
    c: ObjectId,
    (n, of): (usize, usize),
    repeat: bool,
) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let mut sets: Vec<Vec<usize>> = vec![vec![]];
    for _ in 0..n {
        let more = |s: &Vec<usize>| {
            let first = s.last().map_or(0, |l| l + usize::from(!repeat));
            let with = |m| [&s[..], &[m]].concat();
            (first..of).map(with).collect::<Vec<_>>()
        };
        sets = sets.iter().flat_map(more).collect();
    }
    let works = |modes: &Vec<usize>| {
        let mut g = t.g.clone();
        let agent = |modes| -> Box<dyn Agent> {
            Box::new(Picker {
                targets: vec![],
                x: None,
                modes,
                asked: Default::default(),
            })
        };
        g.set_agents(vec![agent(Some(modes.clone())), agent(None)]);
        let spell = g.cast_spell(P0, c, CastMethod::Normal);
        spell.is_ok_and(|s| {
            let si = g.obj(s).stack.as_ref().unwrap();
            si.chosen
                .iter()
                .filter_map(|m| m.mode)
                .eq(modes.iter().copied())
        })
    };
    let payable = sets.into_iter().filter(works).collect();
    let mut g = t.g.clone();
    let before = t.asked().len();
    g.cast_spell(P0, c, CastMethod::Normal).unwrap();
    let asked = t.asked().into_iter().skip(before);
    let mut offered = asked.filter_map(|(_, d)| match d {
        Decision::ChooseModes { combinations, .. } => combinations,
        _ => None,
    });
    (offered.next().expect("sets of modes"), payable)
}

#[test]
fn sets_of_modes_with_too_few_targets_for_the_reduction_arent_offered() {
    // Hinata, Dawn-Crowned: "Spells you cast cost {1} less to cast for each target."
    cr!("700.2d", "601.2b", "601.2c", "601.2f", "601.2h");
    interp!("unaffordable-choices-arent-offered");
    let hinata = &["Hinata, Dawn-Crowned"][..];
    // Lorehold Command {3}{R}{W}: "Choose two — / Create a 3/2 ... token. / Creatures you
    // control get +1/+0 ... / Lorehold Command deals 3 damage to any target. Target player
    // gains 3 life. / Sacrifice a permanent, then draw two cards."
    let (t, c) = board(
        hinata,
        &["Grizzly Bears"],
        &[("Plateau", 4)],
        "Lorehold Command",
    );
    let (offered, payable) = sets_of_modes(&t, c, (2, 4), false);
    assert_eq!(offered, [[0, 2], [1, 2], [2, 3]]);
    assert_eq!(offered, payable);
    // Fiery Confluence {2}{R}{R}: "Choose three. You may choose the same mode more than once. /
    // Fiery Confluence deals 1 damage to each creature. / Fiery Confluence deals 2 damage to
    // each opponent. / Destroy target artifact."
    ruling!(
        "Fiery Confluence",
        "Each time you select that mode, you can choose a different target, or you can choose the same target."
    );
    let (t, c) = board(
        hinata,
        &["Bonesplitter"],
        &[("Mountain", 3)],
        "Fiery Confluence",
    );
    let (offered, payable) = sets_of_modes(&t, c, (3, 3), true);
    let with_a_target = [
        [0, 0, 2],
        [0, 1, 2],
        [0, 2, 2],
        [1, 1, 2],
        [1, 2, 2],
        [2, 2, 2],
    ];
    assert_eq!(offered, with_a_target);
    assert_eq!(offered, payable);
}

#[test]
fn choosing_no_modes_is_among_the_sets_offered() {
    // Season of the Burrow {3}{W}{W}: "Choose up to five {P} worth of modes. You may choose
    // the same mode more than once. / {P} — Create a 1/1 white Rabbit creature token. /
    // {P}{P} — Exile target nonland permanent. ... / {P}{P}{P} — Return target permanent card
    // with mana value 3 or less from your graveyard to the battlefield ..." The Exile costs {2}
    // more with Icefall Regent as the target.
    cr!("700.2i", "601.2b", "601.2f", "601.2h");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Season of the Burrow",
        "You could even choose no modes at all. You probably shouldn't, but you could."
    );
    let (mut t, c) = board(
        &[],
        &["Icefall Regent"],
        &[("Plains", 5)],
        "Season of the Burrow",
    );
    t.cast(P0, c).go();
    let sets = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseModes { combinations, .. } => combinations,
        _ => None,
    });
    let rabbits: Vec<Vec<usize>> = (0..=5).map(|n| vec![0; n]).collect();
    assert_eq!(sets, Some(rabbits));
    // The default: one mode.
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Rabbit Token").len(), 1);
}

#[test]
fn modes_an_opponent_chooses_arent_limited_by_what_can_be_paid() {
    // Fatal Lore {2}{B}{B}: "An opponent chooses one — / You draw three cards. / You destroy up
    // to two target creatures that player controls. ..."
    cr!("700.2e", "601.2f", "734.1");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Fatal Lore",
        "The opponent chooses which option they want (this is a mode choice)."
    );
    for (mode, works) in [(0, false), (1, true)] {
        let hinata = &["Hinata, Dawn-Crowned"][..];
        let (mut t, c) = board(hinata, &["Grizzly Bears"], &[("Swamp", 3)], "Fatal Lore");
        t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![mode]));
        assert_eq!(t.cast(P0, c).try_go().is_ok(), works, "mode {mode}");
        let asked = t.asked().into_iter().find_map(|(p, d)| match d {
            Decision::ChooseModes { available, .. } => Some((p, available)),
            _ => None,
        });
        assert_eq!(asked, Some((P1, vec![0, 1])));
        assert_eq!(t.in_hand(P0, "Fatal Lore"), !works);
    }
}

#[test]
fn a_way_of_casting_counts_the_targets_it_has_itself() {
    // Another face, an Adventure, a mutating creature spell, a bestowed or disturbed Aura:
    // their targets, and no others. Hinata: {1} less for each target; Killian, Ink Duelist:
    // "Spells you cast that target a creature cost {2} less to cast."
    cr!("601.2c", "601.2f", "702.103b", "702.140a", "702.146a", "716.3a");
    interp!("castability-is-optimistic");
    let hinata = &["Hinata, Dawn-Crowned", "Grizzly Bears"][..];
    let killian = &["Killian, Ink Duelist", "Grizzly Bears"][..];
    let half = CastMethod::Half(1);
    let keyword = |k| CastMethod::Keyword(k);
    let (mutate, bestow) = (keyword(KeywordKind::Mutate), keyword(KeywordKind::Bestow));
    let disturb = keyword(KeywordKind::Disturb);
    for (spell, method, mine, land, least) in [
        // Stomp {1}{R}, Swift End {1}{B}{B}.
        ("Bonecrusher Giant", &half, hinata, "Mountain", 1),
        ("Murderous Rider", &half, hinata, "Swamp", 2),
        ("Murderous Rider", &half, killian, "Swamp", 2),
        // Mutate {1}{G}{G}, {1}{U}.
        ("Gemrazer", &mutate, hinata, "Forest", 2),
        ("Gemrazer", &mutate, killian, "Forest", 2),
        ("Sea-Dasher Octopus", &mutate, killian, "Island", 1),
        // Bestow {4}{U}.
        ("Nyxborn Triton", &bestow, hinata, "Island", 4),
        ("Nyxborn Triton", &bestow, killian, "Island", 3),
        // Disturb {2}{U}, from the graveyard.
        ("Lantern Bearer", &disturb, hinata, "Island", 2),
        ("Lantern Bearer", &disturb, killian, "Island", 1),
    ] {
        for n in [least - 1, least] {
            let case = format!("{spell}, {method:?}, {mine:?}, {n} {land}");
            let (mut t, mut c) = board(mine, &["Hill Giant"], &[(land, n)], spell);
            if *method == disturb {
                c = t.graveyard(P0, spell);
                t.g.recompute();
            }
            let action = Action::Cast {
                card: c,
                method: method.clone(),
            };
            let listed = t.g.legal_actions(P0).contains(&action);
            assert_eq!(listed, n == least, "{case}");
            let cast = t.g.cast_spell(P0, c, method.clone());
            assert_eq!(cast.is_ok(), n == least, "{case}: {cast:?}");
        }
    }
}

#[test]
fn a_reduction_for_a_target_the_spell_cant_have_isnt_counted() {
    // Spellwild Ouphe: "Spells that target this creature cost {2} less to cast."
    cr!("601.2c", "601.2f", "118.3");
    interp!("castability-is-optimistic");
    for (spell, theirs, land, castable) in [
        ("Divination", "Spellwild Ouphe", ("Island", 1), false),
        ("Craw Wurm", "Spellwild Ouphe", ("Forest", 4), false),
        ("Cancel", "Spellwild Ouphe", ("Island", 2), false),
        ("Doom Blade", "Spellwild Ouphe", ("Swamp", 1), true),
        ("Doom Blade", "Grizzly Bears", ("Swamp", 1), false),
    ] {
        let (t, c) = board(&[], &[theirs], &[land], spell);
        assert_eq!(listed(&t.g, c), castable, "{spell} vs {theirs}");
    }
}

#[test]
fn a_splice_cost_is_offered_with_the_reductions_for_its_targets() {
    // Lava Spike {R}, Glacial Ray's splice onto Arcane {1}{R}: with two targets, or a creature
    // as one, the generic mana is taken off.
    cr!("702.47a", "601.2b", "601.2f");
    ruling!(
        "Glacial Ray",
        "You choose all targets for the spell after revealing cards you want to splice, including any targets required by the text of any of those cards."
    );
    for (mine, mountains, offered) in [
        (&["Hinata, Dawn-Crowned"][..], 2, true),
        (&["Killian, Ink Duelist"], 2, true),
        (&[], 2, false),
        (&[], 3, true),
        (&["Hinata, Dawn-Crowned"], 1, false),
    ] {
        let case = format!("{mine:?}, {mountains} Mountains");
        let lands = [("Mountain", mountains)];
        let (mut t, c) = board(mine, &["Grizzly Bears"], &lands, "Lava Spike");
        t.hand(P0, "Glacial Ray");
        t.g.recompute();
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let bears = t.named_on_battlefield("Grizzly Bears")[0];
        t.cast(P0, c).target(P1).target(bears).go();
        t.resolve_all();
        assert_eq!(t.life(P1), 17, "{case}");
        assert_eq!(t.on_battlefield(bears), !offered, "{case}");
    }
}

#[test]
fn a_target_that_avoids_the_increase_of_a_permission_is_the_one_offered() {
    // Mavinda, Students' Advocate: "{0}: You may cast target instant or sorcery card from your
    // graveyard this turn. If that spell doesn't target a creature you control, it costs {8}
    // more to cast this way."
    cr!("601.2c", "601.2f", "601.2h", "118.3");
    interp!("unaffordable-choices-arent-offered");
    let mavinda = &["Mavinda, Students' Advocate"][..];
    let theirs = &["Grizzly Bears", "Hill Giant"][..];
    let (mut t, _) = board(mavinda, theirs, &[("Forest", 2)], "Memnite");
    let growth = t.graveyard(P0, "Titanic Growth");
    let bird = t.named_on_battlefield(mavinda[0])[0];
    t.activate(P0, bird, 0, &[growth.into()]).unwrap();
    t.resolve_all();
    let growth = t.g.current(growth);
    assert!(listed(&t.g, growth));
    t.cast(P0, growth).go();
    let offered = t.asked().into_iter().rev().find_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates),
        _ => None,
    });
    assert_eq!(offered, Some(vec![bird.into()]));
    t.resolve_all();
    assert_eq!(t.pt(bird), (6, 7));
}

/// Coalition Honor Guard: "While an opponent is choosing targets as part of casting a spell
/// they control or activating an ability they control, that player must choose at least one
/// Flagbearer on the battlefield if able."
const GUARD: &str = "Coalition Honor Guard";

#[test]
fn the_number_of_targets_announced_leaves_room_for_a_flagbearer() {
    cr!("601.2c", "601.2h", "734.1");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    // Frost Breath {2}{U}: "Tap up to two target creatures." Callaphe: "Creatures and
    // enchantments you control have 'Spells your opponents cast that target this permanent
    // cost {1} more to cast.'"
    for (callaphe, islands, wanted, expected) in [
        // None, or one that isn't the Flagbearer: the Flagbearer, as many targets as were
        // announced if one is enough.
        (false, 3, &[][..], &[GUARD][..]),
        (false, 3, &["Craw Wurm"], &[GUARD]),
        (false, 3, &["Craw Wurm", GUARD], &["Craw Wurm", GUARD]),
        (true, 4, &[], &[GUARD]),
        (true, 4, &["Craw Wurm"], &[GUARD]),
        (true, 4, &["Craw Wurm", GUARD], &["Craw Wurm", GUARD]),
    ] {
        let case = format!("Callaphe: {callaphe}, {islands} Islands, {wanted:?}");
        let theirs = [GUARD, "Callaphe, Beloved of the Sea"];
        let theirs = &theirs[..1 + usize::from(callaphe)];
        let lands = [("Island", islands)];
        let (mut t, c) = board(&["Craw Wurm"], theirs, &lands, "Frost Breath");
        let id = |t: &TestGame, n: &&str| Entity::Object(t.named_on_battlefield(n)[0]);
        let targets: Vec<Entity> = wanted.iter().map(|n| id(&t, n)).collect();
        t.answer(P0, DecisionKind::Targets, Answer::Entities(targets));
        let spell = t.cast(P0, c).go();
        let expected: Vec<Entity> = expected.iter().map(|n| id(&t, n)).collect();
        let si = t.obj(spell).stack.as_ref().unwrap();
        assert_eq!(si.chosen[0].targets, [expected], "{case}");
        // One at least is asked for.
        let numbers = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseTargets { min, max, .. } => Some((min, max)),
            _ => None,
        });
        assert_eq!(numbers, Some((1, 2)), "{case}");
    }
}

#[test]
fn a_spell_that_cant_be_paid_for_with_the_only_flagbearer_cant_be_cast() {
    // With "up to two target creatures" and without the mana for the Flagbearer, choosing none
    // isn't legal either.
    cr!("601.2c", "601.2h", "734.1", "118.3");
    interp!("flagbearer-that-cant-be-paid-for-stops-the-spell");
    for wanted in [&[][..], &["Craw Wurm"]] {
        let theirs = [GUARD, "Callaphe, Beloved of the Sea"];
        let lands = [("Island", 3)];
        let (mut t, c) = board(&["Craw Wurm"], &theirs, &lands, "Frost Breath");
        let targets = wanted.iter().map(|n| t.named_on_battlefield(n)[0].into());
        let targets: Vec<Entity> = targets.collect();
        t.answer(P0, DecisionKind::Targets, Answer::Entities(targets));
        assert!(t.cast(P0, c).try_go().is_err());
        assert!(t.in_hand(P0, "Frost Breath"));
        // Without the Flagbearer it can be, with no targets.
        let guard = t.named_on_battlefield(GUARD)[0];
        t.g.destroy(guard, None);
        t.settle();
        t.clear_answers();
        t.answer(P0, DecisionKind::Targets, Answer::Entities(vec![]));
        let spell = t.cast(P0, c).go();
        assert_eq!(t.obj(spell).stack.as_ref().unwrap().chosen[0].targets, [[]]);
    }
    // Murder {1}{B}{B}, "Destroy target creature.", has a target: without the mana for the
    // Flagbearer it can't be cast.
    for (swamps, castable) in [(3, false), (4, true)] {
        let theirs = [GUARD, "Callaphe, Beloved of the Sea"];
        let (mut t, c) = board(&["Craw Wurm"], &theirs, &[("Swamp", swamps)], "Murder");
        let wurm = t.named_on_battlefield("Craw Wurm")[0];
        assert_eq!(t.cast(P0, c).target(wurm).try_go().is_ok(), castable);
        assert_eq!(t.in_hand(P0, "Murder"), !castable);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(GUARD).is_empty(), castable);
        assert!(t.on_battlefield(wurm));
    }
    // Urgent Necropsy {2}{B}{G}: "As an additional cost to cast this spell, collect evidence X,
    // where X is the total mana value of the permanents this spell targets. Destroy up to one
    // target artifact, up to one target creature, up to one target enchantment, and up to one
    // target planeswalker." The Flagbearer's mana value is 4.
    for (theirs, evidence, wanted) in [
        (GUARD, "Grizzly Bears", None),
        (GUARD, "Hill Giant", Some(vec![GUARD])),
        ("Hill Giant", "Grizzly Bears", Some(vec![])),
    ] {
        let lands = [("Swamp", 2), ("Forest", 2)];
        let (mut t, c) = board(&[], &[theirs], &lands, "Urgent Necropsy");
        t.graveyard(P0, evidence);
        let spell = t.cast(P0, c).try_go().ok();
        let targets = spell.map(|s| {
            let chosen = &t.obj(s).stack.as_ref().unwrap().chosen[0];
            let targets = chosen.targets.concat().into_iter();
            let names = targets.map(|e| t.obj(e.object().unwrap()).chars.name.to_string());
            names.collect::<Vec<_>>()
        });
        let wanted = wanted.map(|v| v.iter().map(|n: &&str| n.to_string()).collect::<Vec<_>>());
        assert_eq!(targets, wanted, "{theirs}, {evidence}");
    }
}
