//! CR 608.2d: a player can't choose an impossible option. Only an untapped permanent can be
//! tapped, and only a tapped one untapped (701.26a–b), unless it "can't become untapped" (614.17).
//! So "you may untap target creature" (Beacon Hawk) isn't offered for an untapped creature, and
//! of "you may tap or untap target creature" (Twiddle, Pestermite, Puppeteer) there is only one
//! thing to do. As one of several instructions the untapping may do nothing (Gustcloak Savior,
//! 609.3). Found by the review of item rulings-notes-1.

use crate::r603_audit_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// How the permanent is as the effect is applied.
#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    Untapped,
    Tapped,
    /// Tapped, with a stun counter: untapping it removes the counter instead (122.1d).
    Stunned,
    /// Tapped, enchanted with Frozen in Ice ("... can't become untapped").
    Frozen,
}

const ALL: [How; 4] = [How::Untapped, How::Tapped, How::Stunned, How::Frozen];

/// Makes the permanent so.
fn make(t: &mut TestGame, id: ObjectId, how: How) {
    t.g.obj_mut(id).tapped = how != How::Untapped;
    match how {
        How::Stunned => t.g.obj_mut(id).counters.insert(counters::STUN.into(), 1),
        How::Frozen => {
            supported("Frozen in Ice");
            let ice = t.battlefield(P1, "Frozen in Ice");
            assert!(t.g.attach(ice, e(id)));
            None
        }
        _ => None,
    };
    t.g.dirty = true;
    t.g.recompute();
}

/// The permanent as it should be after being untapped by an effect that could untap it.
fn is_untapped(t: &TestGame, id: ObjectId, how: How) -> bool {
    match how {
        How::Stunned => tapped(t, id) && t.counters(id, counters::STUN) == 0,
        _ => !tapped(t, id),
    }
}

/// How many yes/no questions and choices between options P0 was asked since decision `from`.
fn asked(t: &TestGame, from: usize) -> (usize, usize) {
    let count = |f: fn(&Decision) -> bool| {
        (t.asked()[from..].iter())
            .filter(|(p, d)| *p == P0 && f(d))
            .count()
    };
    (
        count(|d| matches!(d, Decision::YesNo { .. })),
        count(|d| matches!(d, Decision::ChooseOption { .. })),
    )
}

#[test]
fn of_tap_or_untap_only_what_can_be_done_is_offered() {
    cr!("608.2d", "701.26a", "701.26b", "614.17");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    ruling!(
        "Twiddle",
        "If you use Twiddle to tap a card and before it takes effect your opponent taps it, Twiddle will not automatically untap the card."
    );
    ruling!(
        "Blossombind",
        "If a resolving spell or ability says that a player may untap or put counters on that creature, that player can't choose to do so."
    );
    for name in ["Twiddle", "Pestermite", "Puppeteer", "Fatestitcher"] {
        supported(name);
        for how in ALL {
            for yes in [true, false] {
                let mut t = TestGame::new(2);
                // The Giant is as it is only once it has been chosen as the target.
                let giant = t.battlefield(P1, "Hill Giant");
                match name {
                    "Twiddle" => {
                        t.lands(P0, "Island", 1);
                        let card = t.hand(P0, name);
                        t.cast(P0, card).target(giant).go();
                    }
                    "Pestermite" => {
                        t.answer_targets(P0, &[e(giant)]);
                        t.enter(P0, name);
                        t.settle();
                    }
                    _ => {
                        t.lands(P0, "Island", 1);
                        let id = t.battlefield(P0, name);
                        t.activate(P0, id, 0, &[e(giant)]).unwrap();
                    }
                }
                assert_eq!(t.stack_len(), 1, "{name}");
                make(&mut t, giant, how);
                let from = t.asked().len();
                t.answer_yes(P0, yes);
                t.resolve();
                let can = how != How::Frozen;
                assert_eq!(asked(&t, from), (usize::from(can), 0), "{name} {how:?}");
                let case = format!("{name} {how:?} {yes}: {}", t.dump_log());
                if !(can && yes) {
                    assert_eq!(tapped(&t, giant), how != How::Untapped, "{case}");
                    let stun = u32::from(how == How::Stunned);
                    assert_eq!(t.counters(giant, counters::STUN), stun, "{case}");
                } else if how == How::Untapped {
                    assert!(tapped(&t, giant), "{case}");
                } else {
                    assert!(is_untapped(&t, giant, how), "{case}");
                }
            }
        }
    }
}

#[test]
fn you_may_untap_a_creature_isnt_offered_for_one_that_cant_be_untapped() {
    cr!("608.2d", "701.26b", "614.17");
    ruling!(
        "Blossombind",
        "If a resolving spell or ability says that a player may untap or put counters on that creature, that player can't choose to do so."
    );
    // Beacon Hawk: "Whenever this creature deals combat damage to a player, you may untap target
    // creature."
    supported("Beacon Hawk");
    for how in ALL {
        let mut t = TestGame::new(2);
        let hawk = t.battlefield(P0, "Beacon Hawk");
        let giant = t.battlefield(P0, "Hill Giant");
        make(&mut t, giant, how);
        t.answer_targets(P0, &[e(giant)]);
        t.answer_yes(P0, true);
        let from = t.asked().len();
        t.attack(&[(hawk, P1.into())], &[]);
        assert_eq!(t.life(P1), 19);
        let can = matches!(how, How::Tapped | How::Stunned);
        assert_eq!(asked(&t, from), (usize::from(can), 0), "{how:?}");
        assert_eq!(
            is_untapped(&t, giant, how),
            can || how == How::Untapped,
            "{how:?}"
        );
    }
    // Nettle Sentinel: "Whenever you cast a green spell, you may untap this creature." (Frozen in
    // Ice would take the ability away.)
    supported("Nettle Sentinel");
    for how in [How::Untapped, How::Tapped, How::Stunned] {
        let mut t = TestGame::new(2);
        let sentinel = t.battlefield(P0, "Nettle Sentinel");
        make(&mut t, sentinel, how);
        t.lands(P0, "Forest", 1);
        let growth = t.hand(P0, "Giant Growth");
        t.cast(P0, growth).target(sentinel).go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        let can = how != How::Untapped;
        assert_eq!(asked(&t, from), (usize::from(can), 0), "{how:?}");
        assert!(is_untapped(&t, sentinel, how), "{how:?}");
    }
}

#[test]
fn an_untapping_that_does_nothing_doesnt_stop_the_rest_of_what_is_offered() {
    cr!("608.2d", "609.3", "506.4");
    // Gustcloak Savior: "Whenever a creature you control becomes blocked, you may untap that
    // creature and remove it from combat." Serra Angel attacks untapped (vigilance).
    supported("Gustcloak Savior");
    for (attacker, how) in [
        ("Hill Giant", How::Tapped),
        ("Serra Angel", How::Untapped),
        ("Hill Giant", How::Frozen),
        ("Hill Giant", How::Stunned),
    ] {
        for yes in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Gustcloak Savior");
            let attacker = t.battlefield(P0, attacker);
            let blocker = t.battlefield(P1, "Wall of Air");
            t.answer(
                P0,
                DecisionKind::Attackers,
                Answer::Attackers(vec![(attacker, P1.into())]),
            );
            t.advance_to(P0, Step::DeclareAttackers);
            make(&mut t, attacker, how);
            t.answer(
                P1,
                DecisionKind::Blockers,
                Answer::Blockers(vec![(blocker, attacker)]),
            );
            t.advance_to(P0, Step::DeclareBlockers);
            t.settle();
            assert_eq!(t.stack_len(), 1, "{how:?}");
            let from = t.asked().len();
            t.answer_yes(P0, yes);
            t.resolve();
            assert_eq!(asked(&t, from), (1, 0), "{how:?}");
            assert_eq!(t.g.attackers().contains(&attacker), !yes, "{how:?}");
            if yes && how != How::Frozen {
                assert!(is_untapped(&t, attacker, how), "{how:?}");
            } else {
                assert_eq!(tapped(&t, attacker), how != How::Untapped, "{how:?}");
            }
        }
    }
}

/// "That player untaps a land they control" (Hokori, Dust Drinker; Rising Waters), "untap a
/// creature you control" (White Plume Adventurer): the permanent the player chooses is one
/// that can become untapped. Found by the review of item card-votes-1.
#[test]
fn the_permanent_a_player_chooses_to_untap_is_one_that_can_be() {
    cr!("608.2d", "701.26b", "614.17");
    for card in ["Hokori, Dust Drinker", "Rising Waters"] {
        supported(card);
        let mut t = TestGame::new(2);
        t.battlefield(P1, card);
        let lands: Vec<ObjectId> = ["Forest", "Island", "Swamp", "Mountain"]
            .map(|name| t.battlefield(P0, name))
            .to_vec();
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        t.resolve_all();
        let offered = [How::Tapped, How::Stunned];
        for (i, how) in [(1, How::Tapped), (2, How::Stunned)] {
            make(&mut t, lands[i], how);
        }
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        let from = t.asked().len();
        // The untapped Forest isn't one of them.
        t.answer(
            P0,
            DecisionKind::Entities,
            Answer::Entities(vec![e(lands[0])]),
        );
        t.resolve_all();
        let of: Vec<Vec<Entity>> = (t.asked()[from..].iter())
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(of, [vec![e(lands[1]), e(lands[2])]], "{card}");
        let untapped = (1..3).filter(|&i| is_untapped(&t, lands[i], offered[i - 1]));
        assert_eq!(untapped.count(), 1, "{card}");
    }
    supported("White Plume Adventurer");
    for how in ALL {
        let mut t = TestGame::new(2);
        // (First of the two, so the one a player who doesn't say would get.)
        let adventurer = t.battlefield(P0, "White Plume Adventurer");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.advance_to(P1, Step::Upkeep);
        make(&mut t, bears, how);
        t.settle();
        t.resolve_all();
        let left_tapped = matches!(how, How::Frozen | How::Stunned);
        assert_eq!(tapped(&t, bears), left_tapped, "{how:?}");
        assert_eq!(t.counters(bears, counters::STUN), 0, "{how:?}");
        assert!(!tapped(&t, adventurer));
    }
}
