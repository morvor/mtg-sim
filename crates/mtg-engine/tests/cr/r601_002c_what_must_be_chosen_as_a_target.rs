//! CR 601.2c: "If any effects say that an object or player must be chosen as a target, the
//! player chooses targets so that they obey the maximum possible number of such effects
//! without violating any rules or effects that say that an object or player can't be chosen as
//! a target." Coalition Honor Guard: "While an opponent is choosing targets as part of casting
//! a spell they control or activating an ability they control, that player must choose at least
//! one Flagbearer on the battlefield if able."

use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

pub(crate) const GUARD: &str = "Coalition Honor Guard";

/// Each player's permanents (the first player's entered first), `lands` of P0, and `spell` in P0's hand.
pub(crate) fn board(
    permanents: &[&[&str]],
    lands: &[(&str, usize)],
    spell: &str,
) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(permanents.len());
    t.set_step(P0, Step::PrecombatMain);
    for (p, names) in permanents.iter().enumerate() {
        for n in *names {
            assert!(card(n).is_fully_supported(), "{n}");
            t.battlefield(PlayerId(p as u8), n);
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

/// The permanent named `name` that `p` controls.
pub(crate) fn of(t: &TestGame, p: PlayerId, name: &str) -> Entity {
    let named = t.named_on_battlefield(name).into_iter();
    let mut own = named.filter(|o| t.g.obj(*o).controller == p);
    Entity::Object(own.next().unwrap_or_else(|| panic!("{name}")))
}

/// The targets of the spell or ability on top of the stack, slot by slot.
pub(crate) fn chosen(t: &TestGame) -> Vec<Vec<Entity>> {
    let si = t.g.obj(*t.g.stack.last().unwrap()).stack.as_ref().unwrap();
    si.chosen.iter().flat_map(|m| m.targets.clone()).collect()
}

/// The names of the targets of the spell or ability on top of the stack, in order.
pub(crate) fn names(t: &TestGame) -> Vec<String> {
    let name = |e: Entity| match e {
        Entity::Object(o) => t.g.obj(o).chars.name.to_string(),
        Entity::Player(p) => format!("P{}", p.0),
    };
    chosen(t).into_iter().flatten().map(name).collect()
}

#[test]
fn one_flagbearer_among_the_targets_of_all_the_modes_is_enough() {
    // Dromoka's Command: "Put a +1/+1 counter on target creature. / Target creature you control
    // fights target creature you don't control."
    cr!("601.2c", "700.2");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let mine: &[&str] = &["Grizzly Bears", "Craw Wurm"];
    let theirs: &[&str] = &[GUARD, "Hill Giant"];
    let lands = [("Forest", 1), ("Plains", 1)];
    for (counter, fought, expected) in [
        // The Flagbearer is a target of the second mode, so the first may have any.
        (
            "Grizzly Bears",
            GUARD,
            ["Grizzly Bears", "Craw Wurm", GUARD],
        ),
        (GUARD, "Hill Giant", [GUARD, "Craw Wurm", "Hill Giant"]),
        // It's no target yet, so the last one that it can be has to be it.
        (
            "Grizzly Bears",
            "Hill Giant",
            ["Grizzly Bears", "Craw Wurm", GUARD],
        ),
    ] {
        let (mut t, c) = board(&[mine, theirs], &lands, "Dromoka's Command");
        let id = |n: &str| Entity::Object(t.named_on_battlefield(n)[0]);
        let targets = [counter, "Craw Wurm", fought].map(id);
        let cast = t.cast(P0, c).modes(&[2, 3]);
        targets.into_iter().fold(cast, |b, e| b.target(e)).go();
        assert_eq!(names(&t), expected);
    }
}

#[test]
fn targets_another_player_or_chance_chooses_neednt_be_flagbearers() {
    cr!("601.2c", "602.2b");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    ruling!(
        "Enroll in the Coalition",
        "If a player chooses targets for another player’s spell or ability, or if targets are chosen randomly, they don’t have to target a Flagbearer."
    );
    // Preacher: "{T}: ... gain control of target creature of an opponent's choice they
    // control." P1 chooses it.
    let (mut t, _) = board(&[&["Preacher"], &["Grizzly Bears", GUARD]], &[], "Memnite");
    let (preacher, bears) = (of(&t, P0, "Preacher"), of(&t, P1, "Grizzly Bears"));
    t.answer_targets(P1, &[bears]);
    t.activate(P0, preacher.object().unwrap(), 0, &[]).unwrap();
    assert_eq!(chosen(&t), [[bears]]);
    // Goblin Test Pilot: "{T}: This creature deals 2 damage to any target chosen at random."
    let mut seen = BTreeSet::new();
    for skipped in 0..30 {
        let (mut t, _) = board(&[&["Goblin Test Pilot"], &[GUARD]], &[], "Memnite");
        for _ in 0..skipped {
            t.g.random_range(0, 9);
        }
        let pilot = t.named_on_battlefield("Goblin Test Pilot")[0];
        t.activate(P0, pilot, 0, &[]).unwrap();
        seen.extend(names(&t));
    }
    assert!(seen.len() > 1, "{seen:?}");
}

#[test]
fn the_other_target_is_one_that_goes_with_the_flagbearer() {
    // Mutiny: "Target creature an opponent controls deals damage equal to its power to another
    // target creature that player controls."
    cr!("601.2c", "115.3");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let p1: &[&str] = &["Grizzly Bears", "Hill Giant"];
    let p2: &[&str] = &[GUARD, "Craw Wurm"];
    let (mut t, c) = board(&[&[], p1, p2], &[("Mountain", 1)], "Mutiny");
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| of(&t, P1, n));
    t.cast(P0, c).target(bears).target(giant).go();
    // The Flagbearer is P2's, so the other target is P2's too.
    assert_eq!(names(&t), [GUARD, "Craw Wurm"]);
    let wurm = of(&t, P2, "Craw Wurm").object().unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(wurm).damage, 2);
    // Incriminate: "Choose two target creatures controlled by the same player." P0's
    // Flagbearer goes with nothing, P1's does.
    for (p0, expected) in [
        (&[GUARD][..], [GUARD, "Hill Giant"]),
        (&["Grizzly Bears"], [GUARD, "Hill Giant"]),
    ] {
        let p1: &[&str] = &["Craw Wurm", "Hill Giant", GUARD];
        let (mut t, c) = board(&[p0, p1], &[("Swamp", 2)], "Incriminate");
        let [wurm, giant] = ["Craw Wurm", "Hill Giant"].map(|n| of(&t, P1, n));
        t.cast(P0, c).targets(&[wurm, giant]).go();
        assert_eq!(names(&t), expected);
        assert!(chosen(&t)[0].contains(&of(&t, P1, GUARD)));
    }
}

#[test]
fn of_two_flagbearers_the_one_the_spell_can_be_paid_for_with_is_offered() {
    // Callaphe, Beloved of the Sea: "Creatures and enchantments you control have 'Spells your
    // opponents cast that target this permanent cost {1} more to cast.'"
    cr!("601.2c", "601.2f", "601.2h");
    interp!("unaffordable-choices-arent-offered");
    ruling!(
        "Coalition Honor Guard",
        "Any player’s Flagbearer may be targeted."
    );
    let p1: &[&str] = &[GUARD, "Callaphe, Beloved of the Sea"];
    for (swamps, of_p1) in [(3, false), (4, true)] {
        let players = [&["Grizzly Bears"][..], p1, &[GUARD]];
        let (mut t, c) = board(&players, &[("Swamp", swamps)], "Murder");
        t.cast(P0, c).go();
        let offered = t.asked().into_iter().find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        });
        let mut guards = vec![of(&t, P2, GUARD)];
        guards.extend(of_p1.then(|| of(&t, P1, GUARD)));
        let offered: BTreeSet<Entity> = offered.unwrap().into_iter().collect();
        assert_eq!(offered, guards.into_iter().collect(), "{swamps} Swamps");
        assert!(offered.contains(&chosen(&t)[0][0]));
    }
}

#[test]
fn x_is_offered_as_far_as_a_flagbearer_can_be_paid_for() {
    // Blaze {X}{R}, with a Flagbearer that makes it cost {1} more.
    cr!("601.2b", "601.2c", "601.2f", "107.3a");
    interp!("unaffordable-choices-arent-offered");
    let p1: &[&str] = &["Callaphe, Beloved of the Sea", GUARD];
    let (mut t, c) = board(&[&[], p1], &[("Mountain", 4)], "Blaze");
    t.cast(P0, c).go();
    let most = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseX { max, .. } => Some(max),
        _ => None,
    });
    assert_eq!(most, Some(2));
    assert_eq!(names(&t), [GUARD]);
}

#[test]
fn the_flagbearer_and_its_partner_change_as_few_targets_as_can_be() {
    // Bioshift: "Move any number of +1/+1 counters from target creature onto another target
    // creature with the same controller."
    cr!("601.2c", "115.3");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let p1: &[&str] = &["Grizzly Bears", "Hill Giant"];
    let p2: &[&str] = &["Craw Wurm", GUARD];
    let (mut t, c) = board(&[&[], p1, p2], &[("Island", 1)], "Bioshift");
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| of(&t, P1, n));
    t.cast(P0, c).target(bears).target(giant).go();
    assert_eq!(names(&t), [GUARD, "Craw Wurm"]);
    // (After it, the Craw Wurm is offered as the first: the Guard can be the second then.)
    let first = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseTargets { candidates, .. } => Some(candidates),
        _ => None,
    });
    let theirs = [GUARD, "Craw Wurm"].map(|n| of(&t, P2, n));
    assert_eq!(first.unwrap(), theirs);
    // With a Flagbearer of each player, P1's goes with the target chosen first. Mutiny: "Target
    // creature an opponent controls deals damage equal to its power to another target creature
    // that player controls."
    for (spell, land) in [("Bioshift", "Island"), ("Mutiny", "Mountain")] {
        let (mut t, c) = board(&[&[], &[], p2], &[(land, 1)], spell);
        for n in ["Grizzly Bears", "Hill Giant", "Standard Bearer"] {
            t.battlefield(P1, n);
        }
        let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| of(&t, P1, n));
        t.cast(P0, c).target(bears).target(giant).go();
        assert_eq!(names(&t), ["Grizzly Bears", "Standard Bearer"], "{spell}");
    }
}

#[test]
fn a_flagbearer_the_spell_can_be_paid_for_with_takes_the_targets_place() {
    // P1's costs {1} more with Callaphe, P2's doesn't.
    cr!("601.2c", "601.2f", "601.2h");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    interp!("unaffordable-choices-arent-offered");
    let p1: &[&str] = &[GUARD, "Callaphe, Beloved of the Sea"];
    let players = [&["Grizzly Bears"][..], p1, &[GUARD]];
    let (mut t, c) = board(&players, &[("Swamp", 3)], "Murder");
    let bears = of(&t, P0, "Grizzly Bears");
    t.cast(P0, c).target(bears).go();
    assert_eq!(chosen(&t), [[of(&t, P2, GUARD)]]);
}

#[test]
fn damage_is_divided_among_the_targets_with_the_flagbearer() {
    // Forked Bolt: "Forked Bolt deals 2 damage divided as you choose among one or two targets."
    cr!("601.2c", "601.2d");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let p1: &[&str] = &["Grizzly Bears", "Hill Giant", GUARD];
    let (mut t, c) = board(&[&[], p1], &[("Mountain", 1)], "Forked Bolt");
    let [bears, giant] = ["Grizzly Bears", "Hill Giant"].map(|n| of(&t, P1, n));
    t.answer_targets(P0, &[bears, giant]);
    t.cast(P0, c).go();
    let among = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::Divide { recipients, .. } => Some(recipients),
        _ => None,
    });
    assert_eq!(among, Some(vec![of(&t, P1, GUARD), giant]));
    assert_eq!(names(&t), [GUARD, "Hill Giant"]);
}

#[test]
fn an_ability_targets_a_flagbearer_too() {
    // Equip: "Attach this permanent to target creature you control." The player's own
    // Flagbearer is the only one it can target.
    cr!("601.2c", "602.2b", "702.6a");
    let mine: &[&str] = &["Bonesplitter", "Hill Giant", "Standard Bearer"];
    for (theirs, expected) in [(GUARD, "Standard Bearer"), ("Grizzly Bears", "Hill Giant")] {
        let (mut t, _) = board(&[mine, &[theirs]], &[("Plains", 1)], "Memnite");
        let blade = of(&t, P0, "Bonesplitter").object().unwrap();
        let giant = of(&t, P0, "Hill Giant");
        t.answer(P0, DecisionKind::Targets, Answer::Entities(vec![giant]));
        t.activate(P0, blade, 0, &[]).unwrap();
        assert_eq!(names(&t), [expected], "vs {theirs}");
    }
}

/// The fewest and the most targets asked for, question by question.
pub(crate) fn numbers(t: &TestGame) -> Vec<(u32, u32)> {
    let asked = t.asked().into_iter();
    let number = |(_, d)| match d {
        Decision::ChooseTargets { min, max, .. } => Some((min, max)),
        _ => None,
    };
    asked.filter_map(number).collect()
}

#[test]
fn a_flagbearer_is_one_more_target_where_there_is_room() {
    cr!("601.2c", "115.6");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    // "Any number of target creatures", strive ("costs {2}{W} more to cast for each target
    // beyond the first"): Ajani's Presence.
    let mine: &[&str] = &["Grizzly Bears"];
    let theirs: &[&str] = &[GUARD, "Hill Giant"];
    let (mut t, c) = board(&[mine, theirs], &[("Plains", 4)], "Ajani's Presence");
    t.answer_targets(P0, &[]);
    t.cast(P0, c).go();
    assert_eq!(names(&t), [GUARD]);
    assert_eq!(numbers(&t), [(1, 2)]);
    let (mut t, c) = board(&[mine, theirs], &[("Plains", 4)], "Ajani's Presence");
    let both = [of(&t, P0, "Grizzly Bears"), of(&t, P1, GUARD)];
    t.answer_targets(P0, &both);
    t.cast(P0, c).go();
    assert_eq!(chosen(&t), [both]);
    // Damage divided among any number of targets (Rolling Thunder {X}{R}{R}): none of it can't
    // be dealt, the Flagbearer is dealt all of it.
    let (mut t, c) = board(&[mine, theirs], &[("Mountain", 4)], "Rolling Thunder");
    t.answer_targets(P0, &[]);
    t.cast(P0, c).x(2).go();
    assert_eq!(names(&t), [GUARD]);
    let guard = of(&t, P1, GUARD).object().unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(guard).damage, 2);
    // Several slots, only one of which a Flagbearer could be in. Chaotic Transformation: "Exile
    // up to one target artifact, up to one target creature, up to one target enchantment, ..."
    let mine: &[&str] = &["Bonesplitter"];
    let lands = [("Mountain", 6)];
    let (mut t, c) = board(&[mine, theirs], &lands, "Chaotic Transformation");
    for _ in 0..5 {
        t.answer_targets(P0, &[]);
    }
    t.cast(P0, c).go();
    assert_eq!(names(&t), [GUARD]);
    // (The artifact, the creature, then the lands.)
    assert_eq!(numbers(&t), [(0, 1), (1, 1), (0, 1)]);
}

#[test]
fn an_abilitys_up_to_one_target_is_a_flagbearer() {
    // Teferi, Time Raveler: "-3: Return up to one target artifact, creature, or enchantment to
    // its owner's hand. Draw a card."
    cr!("601.2c", "602.2b", "115.6");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    for (theirs, expected) in [(GUARD, &[GUARD][..]), ("Hill Giant", &[])] {
        let (mut t, _) = board(&[&["Teferi, Time Raveler"], &[theirs]], &[], "Memnite");
        let teferi = of(&t, P0, "Teferi, Time Raveler").object().unwrap();
        t.answer_targets(P0, &[]);
        t.activate(P0, teferi, 1, &[]).unwrap();
        assert_eq!(names(&t), expected);
        assert_eq!(numbers(&t), [(expected.len() as u32, 1)]);
    }
}

#[test]
fn a_flagbearer_is_among_the_targets_chosen_for_each_player() {
    // Mass Mutiny: "For each opponent, gain control of up to one target creature that player
    // controls until end of turn."
    cr!("601.2c", "115.6", "608.2b");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let p1: &[&str] = &["Grizzly Bears", GUARD];
    let p2: &[&str] = &["Hill Giant"];
    for (wanted, expected) in [
        (None, &[GUARD][..]),
        (Some((P1, "Grizzly Bears")), &[GUARD]),
        (Some((P2, "Hill Giant")), &[GUARD, "Hill Giant"]),
    ] {
        let (mut t, c) = board(&[&[], p1, p2], &[("Mountain", 5)], "Mass Mutiny");
        for p in [P1, P2] {
            let v = wanted.filter(|(q, _)| *q == p).map(|(q, n)| of(&t, q, n));
            t.answer_targets(P0, v.as_slice());
        }
        t.cast(P0, c).go();
        let mut among = names(&t);
        among.sort();
        assert_eq!(among, expected, "{wanted:?}");
        // One for P1, up to one for P2.
        assert_eq!(numbers(&t), [(1, 1), (0, 1)]);
        t.resolve_all();
        let guard = t.named_on_battlefield(GUARD)[0];
        assert_eq!(t.g.obj(guard).controller, P0);
    }
    // P2 has the Flagbearer: one for each of them is still up to the player.
    let (mut t, c) = board(&[&[], p2, &[GUARD]], &[("Mountain", 5)], "Mass Mutiny");
    t.answer_targets(P0, &[]);
    t.answer_targets(P0, &[]);
    t.cast(P0, c).go();
    assert_eq!(names(&t), [GUARD]);
    assert_eq!(numbers(&t), [(0, 1), (1, 1)]);
}

#[test]
fn what_is_announced_before_the_targets_neednt_let_a_flagbearer_be_one() {
    // X, the modes and the additional costs are chosen first (CR 601.2b), freely.
    cr!("601.2b", "601.2c", "115.6");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    let theirs: &[&str] = &[GUARD, "Bonesplitter"];
    // Distorting Wake: "Return X target nonland permanents to their owners' hands."
    let (mut t, c) = board(&[&[], theirs], &[("Island", 4)], "Distorting Wake");
    t.cast(P0, c).x(0).go();
    assert!(names(&t).is_empty());
    // Boros Charm: "4 damage to target player or planeswalker", or "Target creature gains double
    // strike".
    let lands = [("Mountain", 1), ("Plains", 1)];
    let (mut t, c) = board(&[&[], theirs], &lands, "Boros Charm");
    t.cast(P0, c).modes(&[0]).target(P1).go();
    assert_eq!(names(&t), ["P1"]);
    // Orim's Thunder: "Destroy target artifact or enchantment. If this spell was kicked, it deals
    // damage equal to that permanent's mana value to target creature."
    for (kicked, expected) in [
        (false, &["Bonesplitter"][..]),
        (true, &["Bonesplitter", GUARD]),
    ] {
        let lands = [("Plains", 3), ("Mountain", 1)];
        let (mut t, c) = board(&[&["Hill Giant"], theirs], &lands, "Orim's Thunder");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(kicked));
        t.cast(P0, c).go();
        assert_eq!(names(&t), expected);
    }
}

#[test]
fn triggered_abilities_and_copies_neednt_target_a_flagbearer() {
    cr!("603.3d", "707.10c", "115.6");
    interp!("flagbearer-must-be-chosen-whatever-the-number");
    ruling!(
        "Coalition Honor Guard",
        "or if a copy of a spell or ability is put onto the stack and has new targets chosen, it doesn’t have to target a Flagbearer."
    );
    ruling!(
        "Coalition Honor Guard",
        "don’t have to target a Flagbearer."
    );
    // Together Forever: "When this enchantment enters, support 2. (Put a +1/+1 counter on each of
    // up to two target creatures.)"
    let players: [&[&str]; 2] = [&["Hill Giant"], &[GUARD]];
    for wanted in [&[][..], &["Hill Giant"]] {
        let (mut t, c) = board(&players, &[("Plains", 2)], "Together Forever");
        let targets: Vec<Entity> = wanted.iter().map(|n| of(&t, P0, n)).collect();
        t.answer_targets(P0, &targets);
        t.cast(P0, c).go();
        t.resolve();
        t.settle();
        assert_eq!(names(&t), wanted);
        assert_eq!(numbers(&t), [(0, 2)]);
    }
    // Twincast: "Copy target instant or sorcery spell. You may choose new targets for the copy."
    let (mut t, c) = board(&players, &[("Island", 5)], "Frost Breath");
    t.cast(P0, c).go();
    assert_eq!(names(&t), [GUARD]);
    let breath = *t.g.stack.last().unwrap();
    let twincast = t.hand(P0, "Twincast");
    t.cast(P0, twincast).target(breath).go();
    let giant = of(&t, P0, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[giant]);
    t.resolve();
    assert_eq!(chosen(&t), [[giant]]);
}
