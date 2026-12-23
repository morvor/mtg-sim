//! CR 601.2b, 601.2c, 601.2f, 601.2h: for a spell whose cost depends on its targets, every
//! choice of targets, X and modes it could be paid for with is offered, and the default
//! answers are one of them. What's offered is compared with every choice there is, each of
//! them tried on a copy of the game. And the Flagbearer that must be among the targets.

use mtg_engine::card::card;
use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::game::Game;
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
    g.legal_actions(P0).contains(&Action::Cast {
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
    cr!("601.2c", "601.2f", "601.2h", "118.3", "118.7c");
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
    cr!("601.2c", "601.2d", "601.2f", "601.2h");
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
                let (_, cands, min, max) = asked.first().cloned().unwrap_or_default();
                let set = |bits: u32| (0..cands.len()).filter(move |i| bits >> i & 1 == 1);
                has.is_some_and(|(_, has)| has == *x)
                    || (0u32..1 << cands.len())
                        .filter(|bits| (min..=max).contains(&bits.count_ones()))
                        .any(|bits| {
                            let set = set(bits).map(|i| cands[i]).collect();
                            let choice = vec![(asked[0].0.clone(), set)];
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
    for (spell, method, mine, land, range, sacrificed) in [
        (
            "Extus, Oriq Overlord",
            CastMethod::Half(1),
            three,
            ("Badlands", 2),
            (3, Some(3)),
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
}

/// Coalition Honor Guard: "While an opponent is choosing targets as part of casting a spell
/// they control or activating an ability they control, that player must choose at least one
/// Flagbearer on the battlefield if able."
const GUARD: &str = "Coalition Honor Guard";

#[test]
fn a_flagbearer_is_among_as_many_targets_as_were_announced() {
    // "If the spell has a variable number of targets, the player announces how many targets
    // they will choose before they announce those targets. ... Once the number of targets the
    // spell has is determined, that number doesn't change".
    cr!("601.2c", "601.2h", "734.1");
    interp!("flagbearer-among-the-announced-number");
    // Frost Breath {2}{U}: "Tap up to two target creatures." Callaphe: "Creatures and
    // enchantments you control have 'Spells your opponents cast that target this permanent
    // cost {1} more to cast.'"
    for (callaphe, islands, wanted, expected) in [
        // None: nothing to choose.
        (false, 3, &[][..], Some(&[][..])),
        // One: the Flagbearer.
        (false, 3, &["Craw Wurm"], Some(&[GUARD])),
        (false, 3, &["Craw Wurm", GUARD], Some(&["Craw Wurm", GUARD])),
        // A Flagbearer that costs more must be chosen all the same: without the mana the
        // casting is reversed. None can still be chosen.
        (true, 3, &["Craw Wurm"], None),
        (true, 3, &[], Some(&[])),
        (true, 4, &["Craw Wurm"], Some(&[GUARD])),
        (true, 4, &["Craw Wurm", GUARD], Some(&["Craw Wurm", GUARD])),
    ] {
        let case = format!("Callaphe: {callaphe}, {islands} Islands, {wanted:?}");
        let theirs = [GUARD, "Callaphe, Beloved of the Sea"];
        let theirs = &theirs[..1 + usize::from(callaphe)];
        let (mut t, c) = board(
            &["Craw Wurm"],
            theirs,
            &[("Island", islands)],
            "Frost Breath",
        );
        let id = |t: &TestGame, n: &&str| Entity::Object(t.named_on_battlefield(n)[0]);
        let targets: Vec<Entity> = wanted.iter().map(|n| id(&t, n)).collect();
        t.answer(P0, DecisionKind::ChooseTargets, Answer::Entities(targets));
        let cast = t.cast(P0, c).try_go();
        let expected = expected.map(|v| v.iter().map(|n| id(&t, n)).collect::<Vec<_>>());
        match (cast, expected) {
            (Ok(s), Some(v)) => {
                assert_eq!(
                    t.obj(s).stack.as_ref().unwrap().chosen[0].targets,
                    [v],
                    "{case}"
                )
            }
            (Err(_), None) => assert!(t.in_hand(P0, "Frost Breath"), "{case}"),
            (cast, expected) => panic!("{case}: {cast:?}, not {expected:?}"),
        }
    }
}
