//! Winter's Chill (compiled: a choice of three payments for each target, `oracle/patterns/combat_procedures.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn each_controller_picks_one_of_three_outcomes() {
    cr!("615.1a", "603.7a");
    ruling!("Winter's Chill", "The three options are");
    let mut t = TestGame::new(2);
    t.lands(P0, "Snow-Covered Island", 4);
    let chill = t.hand(P0, "Winter's Chill");
    t.lands(P1, "Forest", 5);
    let bears: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P1, "Grizzly Bears")).collect();
    t.advance_to(P1, Step::Upkeep);
    t.answer(
        P1,
        DecisionKind::Attackers,
        Answer::Attackers(bears.iter().map(|b| (*b, Entity::Player(P0))).collect()),
    );
    t.advance_to(P1, Step::DeclareAttackers);
    // Bear 0: pays {2}. Bear 1: declines {2}, pays {1}. Bear 2: pays nothing.
    for yes in [true, false, true, false, false] {
        t.answer_yes(P1, yes);
    }
    t.cast(P0, chill)
        .x(3)
        .targets(&bears.iter().map(|b| Entity::Object(*b)).collect::<Vec<_>>())
        .go();
    t.resolve_all();
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
    t.advance_to(P1, Step::PostcombatMain);
    // Bears 0 and 2 dealt damage; bear 1's was prevented.
    assert_eq!(t.life(P0), 16);
    assert!(t.on_battlefield(bears[0]));
    assert!(t.on_battlefield(bears[1]));
    assert!(!t.on_battlefield(bears[2]));
}

/// P1 attacks P0 with `attackers`; P0 casts Winter's Chill with X = their number,
/// targeting them, in the declare attackers step.
fn chill(t: &mut TestGame, attackers: &[ObjectId]) {
    t.lands(P0, "Snow-Covered Island", attackers.len() + 1);
    let chill = t.hand(P0, "Winter's Chill");
    t.advance_to(P1, Step::Upkeep);
    t.answer(
        P1,
        DecisionKind::Attackers,
        Answer::Attackers(attackers.iter().map(|b| (*b, Entity::Player(P0))).collect()),
    );
    t.advance_to(P1, Step::DeclareAttackers);
    t.cast(P0, chill)
        .x(attackers.len() as i64)
        .targets(
            &attackers
                .iter()
                .map(|b| Entity::Object(*b))
                .collect::<Vec<_>>(),
        )
        .go();
    t.resolve_all();
}

#[test]
fn by_default_no_one_pays_and_each_creature_is_destroyed() {
    cr!("118.12", "603.7a");
    interp!("default-yes-no");
    let mut t = TestGame::new(2);
    let lands = t.lands(P1, "Forest", 2);
    let bear = t.battlefield(P1, "Grizzly Bears");
    chill(&mut t, &[bear]);
    t.advance_to(P1, Step::PostcombatMain);
    assert!(
        lands.iter().all(|l| !t.obj_now(*l).tapped),
        "P1 paid nothing"
    );
    assert_eq!(t.life(P0), 18);
    assert!(!t.on_battlefield(bear));
}

#[test]
fn paying_only_one_prevents_damage_dealt_to_it_too_for_this_combat_only() {
    cr!("615.1a", "511.2");
    ruling!(
        "Winter's Chill",
        "pay {1} to have creature neither deal or receive damage"
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.lands(P1, "Mountain", 5);
    let bear = t.battlefield(P1, "Grizzly Bears");
    // P1 declines {2} and pays {1}.
    t.answer_yes(P1, false);
    t.answer_yes(P1, true);
    chill(&mut t, &[bear]);
    // The Giant blocks the Bears: neither deals the other damage.
    t.answer(
        P0,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, bear)]),
    );
    t.advance_to(P1, Step::EndOfCombat);
    assert_eq!(t.obj_now(bear).damage, 0);
    assert_eq!(t.obj_now(giant).damage, 0);
    // "Untap all creatures that attacked this turn. After this main phase, there is an
    // additional combat phase followed by an additional main phase.": in that combat the
    // prevention is over.
    t.advance_to(P1, Step::PostcombatMain);
    let assault = t.hand(P1, "Relentless Assault");
    t.cast(P1, assault).go();
    t.resolve();
    t.advance_to(P1, Step::BeginningOfCombat);
    t.answer(
        P1,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bear, Entity::Player(P0))]),
    );
    t.answer(
        P0,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, bear)]),
    );
    t.advance_to(P1, Step::EndOfCombat);
    assert!(!t.on_battlefield(bear));
    assert_eq!(t.obj_now(giant).damage, 2);
}
