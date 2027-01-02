//! CR 118.3, 601.2b, 601.2c, 601.2f, 601.2h: a cost that depends on a spell's targets or
//! modes. X counts the reductions the targets to come can give; targets, numbers of targets
//! and combinations of modes that would leave a cost the player can't pay aren't offered.

use mtg_engine::card::card;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The target choices asked of P0: candidates, the fewest and the most.
fn targets_offered(t: &TestGame) -> Vec<(Vec<Entity>, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if p == P0 => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// The greatest X P0 was last offered.
fn most_x(t: &TestGame) -> i64 {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseX { max, .. } => Some(max),
            _ => None,
        })
        .expect("X was announced")
}

#[test]
fn x_counts_a_reduction_that_depends_on_the_targets_to_come() {
    // Killian: "Spells you cast that target a creature cost {2} less to cast."
    // Fireball {X}{R}: "This spell costs {1} more to cast for each target beyond the first."
    cr!("601.2b", "601.2c", "601.2f", "107.3a");
    ruling!(
        "Killian, Ink Duelist",
        "If a spell has additional costs, apply those increases before applying cost reductions."
    );
    supported("Killian, Ink Duelist");
    supported("Fireball");
    // With three Mountains: X up to 4 with a creature among the targets, 2 without.
    for (x, at_creature) in [(4, true), (3, true), (2, true), (2, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Killian, Ink Duelist");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let lands = t.lands(P0, "Mountain", 3);
        let fireball = t.hand(P0, "Fireball");
        let target = if at_creature { obj(wurm) } else { P1.into() };
        t.cast(P0, fireball).x(x).target(target).go();
        assert_eq!(most_x(&t), 4);
        let tapped = lands.iter().filter(|l| t.obj_now(**l).tapped).count() as i64;
        let cost = if at_creature {
            (x - 2).max(0) + 1
        } else {
            x + 1
        };
        assert_eq!(tapped, cost, "X = {x}");
        // With X = 4 only a creature makes it affordable, and exactly one target.
        let (cands, min, max) = targets_offered(&t).pop().unwrap();
        if x == 4 {
            assert!(cands.contains(&obj(wurm)) && !cands.contains(&P1.into()));
            assert_eq!((min, max), (1, 1));
        } else {
            assert!(cands.contains(&obj(wurm)) && cands.contains(&P1.into()));
        }
        t.resolve_all();
        assert_eq!(t.life(P1), if at_creature { 20 } else { 18 });
    }
    // Two targets, one a creature: {X}{R}, {1} more, then {2} less.
    for (x, cost) in [(0, 1), (1, 1), (3, 3)] {
        let mut t = main_phase();
        t.battlefield(P0, "Killian, Ink Duelist");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let lands = t.lands(P0, "Mountain", 3);
        let fireball = t.hand(P0, "Fireball");
        t.cast(P0, fireball)
            .x(x)
            .targets(&[obj(wurm), P1.into()])
            .go();
        let tapped = lands.iter().filter(|l| t.obj_now(**l).tapped).count();
        assert_eq!(tapped, cost, "X = {x}");
    }
    // Without a creature to target, X is what the mana pays for.
    let mut t = main_phase();
    t.battlefield(P0, "Island");
    t.lands(P0, "Mountain", 3);
    let fireball = t.hand(P0, "Fireball");
    t.cast(P0, fireball).x(3).target(P1).go();
    assert_eq!(most_x(&t), 3);
}

#[test]
fn only_a_target_that_makes_the_spell_affordable_is_offered() {
    // "This spell costs {2} less to cast if it targets a black permanent."
    cr!("601.2c", "601.2f", "601.2h", "118.3");
    interp!("castability-is-optimistic");
    supported("Bouncer's Beatdown");
    for (forests, green_too) in [(1, false), (2, false), (3, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Craw Wurm");
        t.lands(P0, "Forest", forests);
        let green = t.battlefield(P1, "Grizzly Bears");
        let black = t.battlefield(P1, "Walking Corpse");
        let c = t.hand(P0, "Bouncer's Beatdown");
        t.cast(P0, c).target(black).go();
        let (cands, ..) = targets_offered(&t).pop().unwrap();
        assert!(cands.contains(&obj(black)));
        assert_eq!(cands.contains(&obj(green)), green_too, "{forests} Forests");
        t.resolve_all();
        assert!(t.in_exile("Walking Corpse"));
    }
}

/// How a Phyrexian symbol is paid is announced before the targets are chosen: what's left of the
/// mana and the life then has to pay for the target.
#[test]
fn a_target_is_offered_by_the_way_announced_for_a_phyrexian_symbol() {
    cr!("107.4f", "119.4", "601.2b", "601.2c", "601.2f", "602.2b");
    interp!("unaffordable-choices-arent-offered");
    for c in [
        "Gut Shot",
        "Terror of the Peaks",
        "Hex Parasite",
        "Kopala, Warden of Waves",
    ] {
        supported(c);
    }
    const EITHER: usize = 0;
    const MANA: usize = 1;
    const LIFE: usize = 2;
    // Gut Shot ({R/P}) with a Mountain. Terror of the Peaks: "Spells your opponents cast that
    // target this creature cost an additional 3 life to cast."
    for (way, needed) in [(MANA, 3), (LIFE, 5), (EITHER, 3)] {
        for life in 2..=6 {
            let mut t = main_phase();
            t.battlefield(P0, "Mountain");
            let terror = t.battlefield(P1, "Terror of the Peaks");
            t.g.players[0].life = life;
            let shot = t.hand(P0, "Gut Shot");
            t.answer(P0, DecisionKind::Option, Answer::Index(way));
            t.answer_targets(P0, &[obj(terror)]);
            let cast = t.cast(P0, shot).try_go().is_ok();
            let (cands, ..) = targets_offered(&t).pop().unwrap();
            assert!(cands.contains(&P1.into()));
            assert_eq!(
                cands.contains(&obj(terror)),
                life >= needed,
                "{way}, {life} life"
            );
            assert_eq!(cast, life >= needed, "{way}, {life} life");
        }
    }
    // Hex Parasite ("{X}{B/P}: Remove up to X counters from target permanent. ...") with three
    // Swamps and X = 1. Kopala: "Abilities your opponents activate that target a Merfolk you
    // control cost {2} more to activate."
    for (way, offered) in [(MANA, false), (LIFE, true), (EITHER, true)] {
        let mut t = main_phase();
        t.lands(P0, "Swamp", 3);
        let parasite = t.battlefield(P0, "Hex Parasite");
        let kopala = t.battlefield(P1, "Kopala, Warden of Waves");
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        t.answer(P0, DecisionKind::Option, Answer::Index(way));
        t.answer_targets(P0, &[obj(kopala)]);
        let activated = t.activate(P0, parasite, 0, &[]).is_ok();
        let (cands, ..) = targets_offered(&t).pop().unwrap();
        assert!(cands.contains(&obj(parasite)));
        assert_eq!(cands.contains(&obj(kopala)), offered, "{way}");
        assert_eq!(activated, offered, "{way}");
        assert_eq!(t.life(P0), if activated { 18 } else { 20 }, "{way}");
    }
}

#[test]
fn only_numbers_of_targets_that_can_be_paid_for_are_offered() {
    // Hinata: "Spells you cast cost {1} less to cast for each target." "Spells your
    // opponents cast cost {1} more to cast for each target." Frost Breath {2}{U}: "Tap up to
    // two target creatures."
    cr!("601.2c", "601.2f", "601.2h", "118.3");
    interp!("castability-is-optimistic");
    ruling!(
        "Hinata, Dawn-Crowned",
        "Hinata's last two abilities ability count the number of players or objects that are targets of a spell as it is cast"
    );
    supported("Hinata, Dawn-Crowned");
    supported("Frost Breath");
    for (hinata, islands, range) in [
        (P0, 1, (2, 2)),
        (P0, 2, (1, 2)),
        (P0, 3, (0, 2)),
        (P1, 3, (0, 0)),
        (P1, 4, (0, 1)),
        (P1, 5, (0, 2)),
    ] {
        let case = format!("Hinata of {hinata:?}, {islands} Islands");
        let mut t = main_phase();
        t.battlefield(hinata, "Hinata, Dawn-Crowned");
        t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P1, "Hill Giant");
        t.lands(P0, "Island", islands);
        let c = t.hand(P0, "Frost Breath");
        let cast = Action::Cast {
            card: c,
            method: CastMethod::Normal,
        };
        assert!(t.g.legal_actions(P0).contains(&cast), "{case}");
        // (The default answer: as few targets as there may be.)
        t.cast(P0, c).go();
        let asked = targets_offered(&t).pop();
        match asked {
            Some((_, min, max)) => assert_eq!((min, max), range, "{case}"),
            None => assert_eq!(range, (0, 0), "{case}"),
        }
    }
    // Strive: "This spell costs {2}{U} more to cast for each target beyond the first."
    supported("Aerial Formation");
    for (islands, most) in [(1, 1), (3, 1), (4, 2), (7, 3)] {
        let mut t = main_phase();
        for _ in 0..4 {
            t.battlefield(P0, "Grizzly Bears");
        }
        t.lands(P0, "Island", islands);
        let c = t.hand(P0, "Aerial Formation");
        t.cast(P0, c).go();
        let (_, min, max) = targets_offered(&t).pop().unwrap();
        assert_eq!((min, max), (0, most), "{islands} Islands");
    }
}

#[test]
fn only_modes_that_can_be_paid_for_together_are_offered() {
    // Three Steps Ahead {U}: "Spree (Choose one or more additional costs.) + {1}{U} — Counter
    // target spell. + {3} — Create a token that's a copy of target artifact or creature you
    // control. + {2} — Draw two cards, then discard a card."
    cr!("700.2h", "118.3", "601.2b", "601.2h");
    interp!("castability-is-optimistic");
    ruling!(
        "Three Steps Ahead",
        "You must choose at least one of the listed modes and pay its associated additional cost in order to cast a spell with spree."
    );
    supported("Three Steps Ahead");
    let one = [vec![0], vec![1], vec![2]];
    let two = [vec![0, 1], vec![0, 2], vec![1, 2]];
    for (islands, sets) in [
        (3, Some(vec![vec![0], vec![2]])),
        (4, Some(one.to_vec())),
        (5, Some([&one[..], &[vec![0, 2]]].concat())),
        (6, Some([&one[..], &two[..]].concat())),
        (8, None),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Island", islands);
        t.lands(P0, "Mountain", 1);
        let bolt = t.hand(P0, "Lightning Bolt");
        t.cast(P0, bolt).target(P1).go();
        let c = t.hand(P0, "Three Steps Ahead");
        t.cast(P0, c).modes(&[2]).go();
        let modes = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseModes {
                available,
                max,
                combinations,
                ..
            } => Some((available, max, combinations)),
            _ => None,
        });
        let (available, max, combinations) = modes.expect("modes were chosen");
        // What the numbers and the available modes alone allow, and what's payable.
        let allowed: Vec<Vec<usize>> = [&one[..], &two[..], &[vec![0, 1, 2]]]
            .concat()
            .into_iter()
            .filter(|s| s.len() as u32 <= max && s.iter().all(|m| available.contains(m)))
            .collect();
        let offered = combinations.unwrap_or(allowed);
        let all = [&one[..], &two[..], &[vec![0, 1, 2]]].concat();
        assert_eq!(offered, sets.unwrap_or(all), "{islands} Islands");
    }
    // Choosing others anyway is an illegal casting, which is reversed (CR 734.1).
    cr!("734.1");
    let mut t = main_phase();
    let bears = t.battlefield(P0, "Grizzly Bears");
    let lands = t.lands(P0, "Island", 5);
    let c = t.hand(P0, "Three Steps Ahead");
    let cast = t.cast(P0, c).modes(&[1, 2]).target(bears).try_go();
    assert!(cast.is_err());
    assert_eq!(t.stack_len(), 0);
    assert!(t.in_hand(P0, "Three Steps Ahead"));
    assert!(lands.iter().all(|l| !t.obj_now(*l).tapped));
}

#[test]
fn an_optional_cost_after_a_declined_one_is_judged_without_it() {
    // Hamlet Glutton {5}{G}{G}: "Bargain", "This spell costs {2} less to cast if it's
    // bargained." Zinnia: "Creature spells you cast gain offspring {2} as you cast them."
    cr!("601.2b", "118.3", "118.8a", "702.166a", "702.175a");
    ruling!(
        "Hamlet Glutton",
        "Bargain means “As an additional cost to cast this spell, you may sacrifice an artifact, enchantment, or token.”"
    );
    supported("Hamlet Glutton");
    supported("Zinnia, Valley's Voice");
    for (forests, bargain, offspring) in [
        (7, true, true),
        (7, false, false),
        (8, false, false),
        (9, false, true),
    ] {
        let case = format!("{forests} Forests, bargained: {bargain}");
        let mut t = main_phase();
        t.battlefield(P0, "Zinnia, Valley's Voice");
        t.battlefield(P0, "Ornithopter");
        t.lands(P0, "Forest", forests);
        let c = t.hand(P0, "Hamlet Glutton");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(bargain));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
        t.cast(P0, c).go();
        let asked: Vec<String> = (t.asked().into_iter())
            .filter_map(|(_, d)| match d {
                Decision::OptionalCost { name, .. } => Some(name.to_lowercase()),
                _ => None,
            })
            .collect();
        assert!(asked[0].contains("bargain"), "{asked:?}");
        assert_eq!(asked.len() > 1, offspring, "{case}: {asked:?}");
    }
}
