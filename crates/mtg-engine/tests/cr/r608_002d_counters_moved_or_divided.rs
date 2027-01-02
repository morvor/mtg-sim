//! CR 608.2d with 122.5: a player isn't offered to move a counter that can't be moved (its object
//! is gone or has none, it can't be removed, or the other one can't have it), to put a dead
//! creature's counters on something that can't have them, to divide counters among creatures that
//! can't have them, to get counters they can't get, or to remove counters that can't be removed.
//! Found by the review of item rulings-notes-1, beside `r608_002d_counters_that_cant_be_put.rs`.

use crate::r506_common::custom_card;
use crate::r603_audit_common::supported;
use mtg_engine::decision::Action;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// What P0 has been asked since decision `from`, in order: "may", the kinds of counters offered,
/// the most of a number, the objects offered.
#[derive(Debug, PartialEq)]
enum Asked {
    May,
    Kinds(Vec<String>),
    UpTo(i64),
    Among(Vec<Entity>),
}

fn asked(t: &TestGame, from: usize) -> Vec<Asked> {
    (t.asked()[from..].iter())
        .filter(|(p, _)| *p == P0)
        .filter_map(|(_, d)| match d {
            Decision::YesNo { .. } => Some(Asked::May),
            Decision::ChooseOption { options, .. } => Some(Asked::Kinds(options.clone())),
            Decision::ChooseNumber { max, .. } => Some(Asked::UpTo(*max)),
            Decision::ChooseEntities { candidates, .. } => Some(Asked::Among(candidates.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn you_may_move_a_counter_isnt_offered_when_it_cant_be_moved() {
    cr!("122.5", "608.2d", "702.58a");
    interp!("impossible-choice-options-not-offered");
    interp!("moving-all-counters-needs-each-to-be-movable");
    ruling!(
        "The Ozolith",
        "You can't move only some of the counters from The Ozolith onto the target creature."
    );
    ruling!(
        "The Ozolith",
        "If The Ozolith leaves the battlefield after the last ability triggers but before it resolves, you can't move any counters from it onto the target creature."
    );
    ruling!(
        "Arcbound Fiend",
        "If it doesn’t have a counter on it when the ability resolves, nothing happens."
    );
    // Sporeback Troll: "Graft 2 (This creature enters with two +1/+1 counters on it. Whenever
    // another creature enters, you may move a +1/+1 counter from this creature onto it.)"
    supported("Sporeback Troll");
    supported("Melira's Keepers");
    for (name, troll_leaves, can) in [
        ("Grizzly Bears", false, true),
        ("Grizzly Bears", true, false),
        ("Melira's Keepers", false, false),
    ] {
        let mut t = TestGame::new(2);
        let troll = t.enter(P0, "Sporeback Troll");
        t.settle();
        assert_eq!((t.stack_len(), t.counters(troll, PLUS1)), (0, 2));
        let new = t.enter(P0, name);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if troll_leaves {
            t.g.exile_object(troll, None).unwrap();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{name} {troll_leaves}");
        assert_eq!(t.counters(new, PLUS1), u32::from(can));
        if !troll_leaves {
            assert_eq!(t.counters(troll, PLUS1), 2 - u32::from(can));
        }
    }
    // The Ozolith: "At the beginning of combat on your turn, if The Ozolith has counters on it, you
    // may move all counters from The Ozolith onto target creature."
    supported("The Ozolith");
    supported("Blightbeetle");
    // Whether it leaves, and whether the creature can't have +1/+1 counters (Blightbeetle): then the
    // flying counters alone can't be moved either ("You can't move only some of the counters").
    for (leaves, beetle) in [(false, false), (true, false), (false, true)] {
        let mut t = TestGame::new(2);
        let ozolith = t.battlefield(P0, "The Ozolith");
        let bears = t.battlefield(P0, "Grizzly Bears");
        if beetle {
            t.battlefield(P1, "Blightbeetle");
        }
        for kind in [PLUS1, "flying"] {
            t.g.add_counters(e(ozolith), kind, 2, None);
        }
        t.answer_targets(P0, &[e(bears)]);
        t.set_step(P0, Step::PrecombatMain);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if leaves {
            t.g.exile_object(ozolith, None).unwrap();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let can = !leaves && !beetle;
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{leaves} {beetle}");
        let on = |t: &TestGame, id| (t.counters(id, PLUS1), t.counters(id, "flying"));
        let (left, moved) = match (leaves, beetle) {
            (true, _) => ((0, 0), (0, 0)),
            (false, false) => ((0, 0), (2, 2)),
            (false, true) => ((2, 2), (0, 0)),
        };
        assert_eq!(on(&t, bears), moved, "{leaves} {beetle}");
        if !leaves {
            assert_eq!(on(&t, ozolith), left, "{leaves} {beetle}");
        }
    }
    // Arcbound Fiend: "At the beginning of your upkeep, you may move a +1/+1 counter from target
    // creature onto this creature."
    supported("Arcbound Fiend");
    for (n, can) in [(1, true), (0, false)] {
        let mut t = TestGame::new(2);
        let fiend = t.battlefield(P0, "Arcbound Fiend");
        t.g.add_counters(e(fiend), PLUS1, 3, None);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.add_counters(e(bears), PLUS1, n, None);
        t.g.add_counters(e(bears), "flying", 1, None);
        t.set_step(P1, Step::End);
        t.answer_targets(P0, &[e(bears)]);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{n}");
        assert_eq!(t.counters(fiend, PLUS1), 3 + u32::from(can));
        assert_eq!(t.counters(bears, PLUS1), 0);
    }
}

#[test]
fn only_counters_that_can_be_moved_are_there_to_choose_from() {
    cr!("122.5", "608.2d");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    ruling!(
        "Nesting Grounds",
        "You choose which kind of counter to move as that ability resolves."
    );
    ruling!(
        "Scrounging Bandar",
        "If that creature becomes an illegal target or if Scrounging Bandar has left the battlefield, you can't move any counters."
    );
    ruling!(
        "Fear of Sleep Paralysis",
        "If an ability tries to move a stun counter from a permanent an opponent controls to another permanent while you control Fear of Sleep Paralysis, that counter won't move."
    );
    // Nesting Grounds: "{1}, {T}: Move a counter from target permanent you control onto a second
    // target permanent." Blightbeetle: "Creatures your opponents control can't have +1/+1 counters
    // put on them." Fear of Sleep Paralysis: "Stun counters can't be removed from permanents your
    // opponents control." Solemnity stops them all.
    supported("Nesting Grounds");
    supported("Blightbeetle");
    supported("Fear of Sleep Paralysis");
    supported("Solemnity");
    const FEAR: &str = "Fear of Sleep Paralysis";
    const KINDS: &[&str] = &[PLUS1, "charge", "flying", "stun"];
    for (stop, on) in [
        ("", KINDS),
        ("Blightbeetle", KINDS),
        (FEAR, KINDS),
        ("Solemnity", KINDS),
        ("", &["stun"]),
        (FEAR, &["stun"]),
    ] {
        let mut t = TestGame::new(2);
        let grounds = t.battlefield(P0, "Nesting Grounds");
        t.lands(P0, "Wastes", 1);
        let ring = t.battlefield(P0, "Sol Ring");
        let bears = t.battlefield(P0, "Grizzly Bears");
        for kind in on {
            t.g.add_counters(e(ring), kind, 1, None);
        }
        if !stop.is_empty() {
            t.battlefield(P1, stop);
        }
        t.activate(P0, grounds, 1, &[e(ring), e(bears)]).unwrap();
        let from = t.asked().len();
        // (In the order of their names.)
        let able: Vec<&str> = (on.iter().copied())
            .filter(|k| match stop {
                "Blightbeetle" => *k != PLUS1,
                FEAR => *k != "stun",
                _ => stop.is_empty(),
            })
            .collect();
        let mut want = vec![];
        if able.len() > 1 {
            want.push(Asked::Kinds(able.iter().map(|k| k.to_string()).collect()));
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
        }
        t.resolve();
        assert_eq!(asked(&t, from), want, "{stop} {on:?}");
        let moved = able.get(1).or(able.first());
        for kind in on {
            let n = u32::from(moved == Some(kind));
            assert_eq!(t.counters(bears, kind), n, "{stop} {on:?} {kind}");
            assert_eq!(t.counters(ring, kind), 1 - n, "{stop} {on:?} {kind}");
        }
    }
    // Scrounging Bandar: "At the beginning of your upkeep, you may move any number of +1/+1 counters
    // from this creature onto another target creature." Neither whether nor how many is asked.
    supported("Scrounging Bandar");
    for (name, leaves, moved) in [
        ("Grizzly Bears", false, 1),
        ("Grizzly Bears", true, 0),
        ("Melira's Keepers", false, 0),
    ] {
        let mut t = TestGame::new(2);
        let bandar = t.battlefield(P0, "Scrounging Bandar");
        t.g.add_counters(e(bandar), PLUS1, 2, None);
        let to = t.battlefield(P0, name);
        t.set_step(P1, Step::End);
        t.answer_targets(P0, &[e(to)]);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if leaves {
            t.g.exile_object(bandar, None).unwrap();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        t.resolve();
        let got = asked(&t, from);
        assert_eq!(got.len(), 2 * moved as usize, "{name} {leaves}: {got:?}");
        assert_eq!(t.counters(to, PLUS1), moved, "{name} {leaves}");
        if !leaves {
            assert_eq!(t.counters(bandar, PLUS1), 2 - moved);
        }
    }
    // Forgotten Ancient: "At the beginning of your upkeep, you may move any number of +1/+1 counters
    // from this creature onto other creatures."
    supported("Forgotten Ancient");
    for (names, solemnity, can) in [
        (&["Melira's Keepers", "Grizzly Bears"][..], false, true),
        (&["Melira's Keepers"], false, false),
        (&["Grizzly Bears"], true, false),
    ] {
        let mut t = TestGame::new(2);
        let ancient = t.battlefield(P0, "Forgotten Ancient");
        t.g.add_counters(e(ancient), PLUS1, 2, None);
        for name in names {
            t.battlefield(P1, name);
        }
        if solemnity {
            t.battlefield(P1, "Solemnity");
        }
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, false);
        t.resolve();
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{names:?} {solemnity}");
        assert_eq!(t.counters(ancient, PLUS1), 2);
    }
    // Slippery Bogbonder: "When this creature enters, put a hexproof counter on target creature.
    // Then move any number of counters from among creatures you control onto that creature."
    supported("Slippery Bogbonder");
    for beetle in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        t.g.add_counters(e(bears), PLUS1, 1, None);
        t.g.add_counters(e(giant), PLUS1, 2, None);
        t.g.add_counters(e(giant), "flying", 3, None);
        if beetle {
            t.battlefield(P1, "Blightbeetle");
        }
        t.answer_targets(P0, &[e(bears)]);
        t.enter(P0, "Slippery Bogbonder");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        let all = [2, 3].map(Asked::UpTo);
        let want: Vec<Asked> = all.into_iter().skip(usize::from(beetle)).collect();
        for _ in &want {
            t.answer(P0, DecisionKind::Number, Answer::Number(2));
        }
        t.resolve();
        assert_eq!(asked(&t, from), want, "{beetle}");
        assert_eq!(t.counters(bears, "hexproof"), 1);
        assert_eq!(t.counters(bears, "flying"), 2);
        assert_eq!(t.counters(giant, "flying"), 1);
        assert_eq!(t.counters(bears, PLUS1), if beetle { 1 } else { 3 });
        assert_eq!(t.counters(giant, PLUS1), if beetle { 2 } else { 0 });
    }
}

#[test]
fn counters_are_divided_only_among_those_that_can_have_them() {
    cr!("608.2d", "614.17");
    interp!("counter-choice-excludes-what-cant-have-them");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Vastwood Hydra",
        "You choose how the counters will be distributed when the ability resolves."
    );
    ruling!(
        "Solemnity",
        "If a resolving spell or ability says that a player may put counters on one of those objects, that player can’t choose to do so."
    );
    // Vastwood Hydra: "When this creature dies, you may distribute a number of +1/+1 counters equal
    // to the number of +1/+1 counters on this creature among any number of creatures you control."
    supported("Vastwood Hydra");
    supported("Tatterkite");
    for (names, solemnity) in [
        (&["Grizzly Bears", "Hill Giant", "Tatterkite"][..], false),
        (&["Tatterkite"], false),
        (&["Grizzly Bears", "Hill Giant"], true),
    ] {
        let mut t = TestGame::new(2);
        let hydra = t.battlefield(P0, "Vastwood Hydra");
        t.g.add_counters(e(hydra), PLUS1, 3, None);
        let ids: Vec<ObjectId> = names.iter().map(|n| t.battlefield(P0, n)).collect();
        t.g.destroy(hydra, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if solemnity {
            t.battlefield(P1, "Solemnity");
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let able: Vec<Entity> = (names.iter().zip(&ids))
            .filter(|(n, _)| **n != "Tatterkite" && !solemnity)
            .map(|(_, id)| e(*id))
            .collect();
        let mut got = asked(&t, from);
        if able.is_empty() {
            assert_eq!(got, vec![], "{names:?} {solemnity}");
        } else {
            got.truncate(2);
            assert_eq!(got, vec![Asked::May, Asked::Among(able)], "{names:?}");
        }
        let put: u32 = ids.iter().map(|id| t.counters(*id, PLUS1)).sum();
        assert_eq!(put, if got.is_empty() { 0 } else { 3 });
        for (name, id) in names.iter().zip(&ids) {
            assert!(*name != "Tatterkite" || t.counters(*id, PLUS1) == 0);
        }
    }
    // Jugan, the Rising Star: "When Jugan dies, you may distribute five +1/+1 counters among any
    // number of target creatures."
    supported("Jugan, the Rising Star");
    for names in [&["Grizzly Bears", "Tatterkite"][..], &["Tatterkite"]] {
        let mut t = TestGame::new(2);
        let jugan = t.battlefield(P0, "Jugan, the Rising Star");
        let ids: Vec<ObjectId> = names.iter().map(|n| t.battlefield(P1, n)).collect();
        t.g.destroy(jugan, None);
        t.answer_targets(P0, &ids.iter().map(|id| e(*id)).collect::<Vec<_>>());
        if ids.len() > 1 {
            t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![3, 2]));
        }
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let can = names.len() > 1;
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{names:?}");
        let on: Vec<u32> = ids.iter().map(|id| t.counters(*id, PLUS1)).collect();
        assert_eq!(on, if can { vec![3, 0] } else { vec![0] });
    }
}

#[test]
fn you_may_put_its_counters_isnt_offered_for_what_cant_have_them() {
    cr!("608.2d", "614.17", "702.43a");
    interp!("impossible-choice-options-not-offered");
    // Arcbound Worker: "Modular 1 ([...] When it dies, you may put its +1/+1 counters on target
    // artifact creature.)"
    supported("Arcbound Worker");
    supported("Tatterkite");
    for (name, can) in [("Memnite", true), ("Tatterkite", false)] {
        let mut t = TestGame::new(2);
        let worker = t.battlefield(P0, "Arcbound Worker");
        t.g.add_counters(e(worker), PLUS1, 2, None);
        let to = t.battlefield(P0, name);
        t.g.destroy(worker, None);
        t.answer_targets(P0, &[e(to)]);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{name}");
        assert_eq!(t.counters(to, PLUS1), 2 * u32::from(can), "{name}");
    }
    // Captain Marvel, Apex Avenger: "Whenever you put one or more counters on another creature, if
    // it's not a Kree, you may put the same number and kind of counters on Captain Marvel."
    const MARVEL: &str = "Captain Marvel, Apex Avenger";
    supported(MARVEL);
    supported("Blossombind");
    // Whose Blightbeetle there is, or whether she's enchanted by Blossombind.
    for stop in ["", "Blightbeetle", "Blossombind"] {
        let mut t = TestGame::new(2);
        let marvel = t.battlefield(P0, MARVEL);
        let bears = t.battlefield(P0, "Grizzly Bears");
        for kind in [PLUS1, "flying"] {
            t.g.add_counters(e(bears), kind, 2, Some(marvel));
            t.settle();
        }
        assert_eq!(t.stack_len(), 2);
        if !stop.is_empty() {
            let id = t.battlefield(P1, stop);
            if stop == "Blossombind" {
                assert!(t.g.attach(id, e(marvel)));
            }
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve_all();
        let (plus, flying) = match stop {
            "" => (2, 2),
            "Blightbeetle" => (0, 2),
            _ => (0, 0),
        };
        assert_eq!(asked(&t, from).len() as u32, (plus + flying) / 2, "{stop}");
        assert_eq!(t.counters(marvel, PLUS1), plus, "{stop}");
        assert_eq!(t.counters(marvel, "flying"), flying, "{stop}");
    }
}

#[test]
fn a_series_is_offered_while_something_in_it_can_be_done() {
    cr!("608.2d", "609.3", "122.5", "122.8");
    interp!("impossible-choice-options-not-offered");
    supported("Melira's Keepers");
    // No card has these texts today. Each is about a creature that's tapped or not, which can or
    // can't have counters, and has none.
    const STUN: &str = "{0}: You may tap target creature and put a stun counter on it.";
    const MOVE: &str = "{0}: You may move a +1/+1 counter from target creature onto this creature \
                        and tap that creature.";
    const CHOSEN: &str = "{0}: You may choose a creature you control and put a stun counter on it.";
    for (text, name, tapped, can) in [
        (STUN, "Hill Giant", false, true),
        (STUN, "Hill Giant", true, true),
        (STUN, "Melira's Keepers", false, true),
        (STUN, "Melira's Keepers", true, false),
        (MOVE, "Hill Giant", false, true),
        (MOVE, "Hill Giant", true, false),
        // Which creature isn't known before it's chosen.
        (CHOSEN, "Hill Giant", false, true),
    ] {
        let mut t = TestGame::new(2);
        let def = custom_card("Test Warden", "Creature — Human", Some((2, 2)), text);
        let warden = t.custom(P0, def, Zone::Battlefield);
        let id = t.battlefield(P0, name);
        if tapped {
            t.g.tap(id);
        }
        let targets: &[Entity] = if text == CHOSEN { &[] } else { &[e(id)] };
        t.activate(P0, warden, 0, targets).unwrap();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        if text == CHOSEN {
            t.answer(P0, DecisionKind::Entities, Answer::Entities(vec![e(id)]));
        }
        t.resolve();
        let mut got = asked(&t, from);
        got.truncate(1);
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(got, want, "{text} {name} {tapped}");
        let taps = text != CHOSEN && can;
        assert_eq!(t.obj_now(id).tapped, tapped || taps, "{text} {name}");
        let stunned = text != MOVE && name == "Hill Giant";
        assert_eq!(t.counters(id, "stun"), u32::from(stunned), "{text} {name}");
    }
    // "Its counters" are those it had as it died (122.8).
    const DIED: &str = "When this creature dies, you may put its counters on target creature.";
    const TAPS: &str = "When this creature dies, you may tap target creature and put this \
                        creature's counters on it.";
    for (text, name, counters, tapped, can) in [
        (DIED, "Hill Giant", 2, false, true),
        (DIED, "Hill Giant", 0, false, false),
        (DIED, "Melira's Keepers", 2, false, false),
        (TAPS, "Hill Giant", 0, false, true),
        (TAPS, "Hill Giant", 0, true, false),
        (TAPS, "Hill Giant", 2, true, true),
        (TAPS, "Melira's Keepers", 2, false, true),
        (TAPS, "Melira's Keepers", 2, true, false),
    ] {
        let mut t = TestGame::new(2);
        let def = custom_card("Test Bearer", "Creature — Human", Some((2, 2)), text);
        let bearer = t.custom(P0, def, Zone::Battlefield);
        if counters > 0 {
            t.g.add_counters(e(bearer), "stun", counters, None);
        }
        let id = t.battlefield(P0, name);
        if tapped {
            t.g.tap(id);
        }
        t.g.destroy(bearer, None);
        t.answer_targets(P0, &[e(id)]);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let case = format!("{text} {name} {counters} {tapped}");
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{case}");
        let put = if name == "Hill Giant" { counters } else { 0 };
        assert_eq!(t.counters(id, "stun"), put, "{case}");
        assert_eq!(t.obj_now(id).tapped, tapped || text == TAPS, "{case}");
    }
}

#[test]
fn you_may_get_counters_isnt_offered_to_a_player_who_cant_get_them() {
    cr!("608.2d", "614.17");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Suncleanser",
        "If a resolving spell or ability says that a player may give counters to that creature or player, that player can’t choose to do so."
    );
    // Synth Eradicator: "Whenever this creature attacks, exile the top card of your library. You may
    // get {E}{E} (two energy counters). If you don't, you may play that card this turn."
    supported("Synth Eradicator");
    supported("Suncleanser");
    // Solemnity: "Players can't get counters." Suncleanser: "Target opponent loses all counters. That
    // player can't get counters for as long as this creature remains on the battlefield."
    for stop in ["", "Solemnity", "Suncleanser", "Suncleanser, gone"] {
        let mut t = TestGame::new(2);
        let synth = t.battlefield(P0, "Synth Eradicator");
        match stop {
            "" => {}
            "Solemnity" => {
                t.battlefield(P1, stop);
            }
            _ => {
                t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![1]));
                t.answer_targets(P1, &[P0.into()]);
                let cleanser = t.enter(P1, "Suncleanser");
                t.resolve_all();
                if stop.ends_with("gone") {
                    t.g.exile_object(cleanser, None).unwrap();
                }
            }
        }
        let forest = t.library_top(P0, "Forest");
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.attack(&[(synth, P1.into())], &[]);
        let can = stop.is_empty() || stop.ends_with("gone");
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{stop}");
        let energy = t.g.player(P0).counters.get("energy").copied();
        assert_eq!(energy.unwrap_or(0), if can { 2 } else { 0 }, "{stop}");
        t.advance_to(P0, Step::PostcombatMain);
        let forest = t.g.current(forest);
        assert_eq!(t.zone(forest), Zone::Exile);
        t.g.turn.priority = Some(P0);
        let play = Action::PlayLand { card: forest };
        assert_eq!(t.g.legal_actions(P0).contains(&play), !can, "{stop}");
        if !can {
            t.play_land(P0, forest).unwrap();
            assert!(t.on_battlefield(forest));
        }
    }
}

#[test]
fn only_counters_that_can_be_removed_are_there_to_choose_from() {
    cr!("608.2d", "101.2");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    // Medicine Runner: "When this creature enters, you may remove a counter from target permanent."
    // Fear of Sleep Paralysis: "Stun counters can't be removed from permanents your opponents
    // control."
    supported("Medicine Runner");
    supported("Fear of Sleep Paralysis");
    let kinds = |k: &[&str]| Asked::Kinds(k.iter().map(|k| format!("{k} counter")).collect());
    for (fear, on, want, removed) in [
        (false, &["stun"][..], vec![Asked::May], Some("stun")),
        (true, &["stun"], vec![], None),
        (
            false,
            &["flying", "stun"],
            vec![Asked::May, kinds(&["flying", "stun"])],
            Some("stun"),
        ),
        (true, &["flying", "stun"], vec![Asked::May], Some("flying")),
        (
            true,
            &["flying", "reach", "stun"],
            vec![Asked::May, kinds(&["flying", "reach"])],
            Some("reach"),
        ),
    ] {
        let mut t = TestGame::new(2);
        if fear {
            t.battlefield(P1, "Fear of Sleep Paralysis");
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        for kind in on {
            t.g.add_counters(e(bears), kind, 1, None);
        }
        t.answer_targets(P0, &[e(bears)]);
        t.enter(P0, "Medicine Runner");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        if want.len() > 1 {
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
        }
        t.resolve();
        assert_eq!(asked(&t, from), want, "{fear} {on:?}");
        for kind in on {
            let n = u32::from(removed != Some(kind));
            assert_eq!(t.counters(bears, kind), n, "{fear} {on:?}: {kind}");
        }
    }
    // Sensational Spider-Man: "Whenever Sensational Spider-Man attacks, tap target creature defending
    // player controls and put a stun counter on it. Then you may remove up to three stun counters
    // from among all permanents. Draw cards equal to the number of stun counters removed this way."
    supported("Sensational Spider-Man");
    for fear in [false, true] {
        let mut t = TestGame::new(2);
        let spider = t.battlefield(P0, "Sensational Spider-Man");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.add_counters(e(bears), "stun", 2, None);
        let giant = t.battlefield(P1, "Hill Giant");
        if fear {
            t.battlefield(P1, "Fear of Sleep Paralysis");
        }
        let hand = t.hand_size(P0);
        let from = t.asked().len();
        t.answer_targets(P0, &[e(giant)]);
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        t.attack(&[(spider, P1.into())], &[]);
        let mut got = asked(&t, from);
        got.retain(|q| matches!(q, Asked::May | Asked::UpTo(_)));
        let all = [Asked::May, Asked::UpTo(2), Asked::UpTo(1)];
        let want: Vec<Asked> = (all.into_iter())
            .filter(|q| !fear || *q != Asked::UpTo(2))
            .collect();
        assert_eq!(got, want, "{fear}");
        assert_eq!(t.counters(bears, "stun"), if fear { 2 } else { 1 });
        assert_eq!(t.counters(giant, "stun"), 0);
        assert_eq!(t.hand_size(P0), hand + if fear { 1 } else { 2 });
    }
    // Overseer of Vault 76: "At the beginning of combat on your turn, you may remove three quest
    // counters from among permanents you control. When you do, put a +1/+1 counter on each creature
    // you control and they gain vigilance until end of turn."
    supported("Overseer of Vault 76");
    for n in [2, 3] {
        let mut t = TestGame::new(2);
        let overseer = t.battlefield(P0, "Overseer of Vault 76");
        let ring = t.battlefield(P0, "Sol Ring");
        t.g.add_counters(e(overseer), "quest", 1, None);
        t.g.add_counters(e(ring), "quest", n - 1, None);
        // (Not one of theirs.)
        let theirs = t.battlefield(P1, "Sol Ring");
        t.g.add_counters(e(theirs), "quest", 1, None);
        t.set_step(P0, Step::PrecombatMain);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve_all();
        let can = n == 3;
        let want = if can { vec![Asked::May] } else { vec![] };
        assert_eq!(asked(&t, from), want, "{n}");
        assert_eq!(t.counters(overseer, PLUS1), u32::from(can));
        assert_eq!(t.counters(overseer, "quest"), u32::from(!can));
        assert_eq!(t.counters(theirs, "quest"), 1);
    }
}
