//! Celebr-8000 (formerly hand-written; compiled by `src/oracle/patterns/die_result_table.rs`).

use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

const KEYWORDS: [KeywordKind; 6] = [
    KeywordKind::Menace,
    KeywordKind::Vigilance,
    KeywordKind::Lifelink,
    KeywordKind::Flying,
    KeywordKind::Indestructible,
    KeywordKind::DoubleStrike,
];

/// Celebr-8000 on P0's battlefield after its beginning-of-combat trigger resolved with
/// the dice showing `rolls`.
fn roll(rolls: &[u32]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, "Celebr-8000");
    t.set_step(P0, Step::PrecombatMain);
    t.g.dice.loaded.extend(rolls.iter().copied());
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    (t, id)
}

fn keywords(t: &TestGame, id: ObjectId) -> Vec<KeywordKind> {
    KEYWORDS
        .into_iter()
        .filter(|k| t.obj_now(id).has_keyword(*k))
        .collect()
}

#[test]
fn celebr_8000_compiles() {
    let def = mtg_engine::card::card("Celebr-8000");
    assert!(
        def.unsupported_text().is_empty(),
        "{:?}",
        def.unsupported_text()
    );
}

#[test]
fn each_other_result_grants_its_ability_until_end_of_turn() {
    cr!("706.3a");
    let (mut t, id) = roll(&[2, 5]);
    assert_eq!(t.pt(id), (3, 3));
    assert_eq!(keywords(&t, id), [KeywordKind::Menace, KeywordKind::Flying]);
    let (t2, id2) = roll(&[3, 6]);
    assert_eq!(
        keywords(&t2, id2),
        [KeywordKind::Vigilance, KeywordKind::Indestructible]
    );
    let (t3, id3) = roll(&[4, 1]);
    assert_eq!(keywords(&t3, id3), [KeywordKind::Lifelink]);
    assert_eq!(t3.pt(id3), (4, 4), "the 1 gives +1/+1");
    // Until end of turn.
    t.advance_to(P1, Step::Upkeep);
    assert!(keywords(&t, id).is_empty());
    assert_eq!(t.pt(id), (3, 3));
}

#[test]
fn doubles_also_grant_double_strike() {
    cr!("706.5");
    let (t, id) = roll(&[1, 1]);
    assert_eq!(t.pt(id), (5, 5), "+1/+1 for each result of 1");
    assert_eq!(keywords(&t, id), [KeywordKind::DoubleStrike]);
    let (t, id) = roll(&[5, 5]);
    assert_eq!(t.pt(id), (3, 3));
    assert_eq!(
        keywords(&t, id),
        [KeywordKind::Flying, KeywordKind::DoubleStrike]
    );
}

#[test]
fn a_result_above_six_grants_nothing_but_doubles_still_count() {
    cr!("706.2", "706.5");
    ruling!(
        "Celebr-8000",
        "If you roll a result higher than 6 because of modifications to the results, Celebr-8000 won't gain any ability from that roll. If you roll doubles of such a number, it will still gain double strike"
    );
    // Two Xenosquirrels: "After you roll a die, you may remove a +1/+1 counter from this
    // creature. If you do, increase or decrease the result by 1." Each raises a 6 to 7.
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, "Celebr-8000");
    for _ in 0..2 {
        let s = t.battlefield(P0, "Xenosquirrels");
        t.g.objects[s.0 as usize]
            .counters
            .insert(counters::PLUS1.into(), 2);
    }
    t.set_step(P0, Step::PrecombatMain);
    t.g.dice.loaded.extend([6, 6]);
    // The first Xenosquirrels: on the first die, increase, and not on the second. The other:
    // not on the first die (now 7), on the second, increase.
    for a in [true, false, false, true] {
        t.answer_yes(P0, a);
    }
    for _ in 0..3 {
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
    }
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.pt(id), (3, 3));
    assert_eq!(
        keywords(&t, id),
        [KeywordKind::DoubleStrike],
        "7 and 7: doubles only"
    );
}

/// Celebr-8000 rolls a 3 and a 5 with a Xenosquirrels with `counters` +1/+1 counters on P0's
/// battlefield; P0 answers `uses` when offered it (each time to increase the result). Its
/// abilities, how often P0 was offered it, and the counters left before state-based actions.
fn with_xenosquirrels(counters: u32, uses: &[bool]) -> (Vec<KeywordKind>, usize, u32) {
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, "Celebr-8000");
    let s = t.battlefield(P0, "Xenosquirrels");
    // (Kept alive without counters.)
    t.battlefield(P0, "Glorious Anthem");
    t.g.objects[s.0 as usize]
        .counters
        .insert(counters::PLUS1.into(), counters);
    t.set_step(P0, Step::PrecombatMain);
    t.g.dice.loaded.extend([3, 5]);
    for u in uses {
        t.answer_yes(P0, *u);
        if *u {
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
        }
    }
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    let offered = t
        .asked()
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count();
    let left = t.g.obj(s).counter(counters::PLUS1);
    (keywords(&t, id), offered, left)
}

#[test]
fn xenosquirrels_can_change_each_die_for_a_counter_of_its_own() {
    // Two dice rolled at once are two die rolls (706.5: "the result of each of those rolls";
    // The Space Family Goblinson's ruling, 2022-10-07: "If you roll more than one die at a time,
    // however, that does count as multiple die rolls."), so "After you roll a die, you may
    // remove a +1/+1 counter ..." is offered for each, and each use removes a counter (118.10).
    // (Judge audit 3: it was offered for one die only.)
    cr!("706.2", "706.5", "118.10");
    use KeywordKind::*;
    // 3 and 5 become 4 and 6.
    let both = with_xenosquirrels(2, &[true, true]);
    assert_eq!(both, (vec![Lifelink, Indestructible], 2, 0));
    // Only the second.
    let second = with_xenosquirrels(2, &[false, true]);
    assert_eq!(second, (vec![Vigilance, Indestructible], 2, 1));
    // With one counter, it can't be used again once that is removed (118.3).
    let one = with_xenosquirrels(1, &[true, true]);
    assert_eq!(one, (vec![Lifelink, Flying], 1, 0));
}

#[test]
fn xenosquirrels_can_change_a_die_only_once() {
    cr!("706.2", "706.2b");
    interp!("die-modifier-once-for-each-die-rolled");
    // The 3 is increased and the 5 isn't; there's a counter left, but it isn't offered again.
    let once = with_xenosquirrels(2, &[true, false]);
    assert_eq!(
        once,
        (vec![KeywordKind::Lifelink, KeywordKind::Flying], 2, 1)
    );
}
