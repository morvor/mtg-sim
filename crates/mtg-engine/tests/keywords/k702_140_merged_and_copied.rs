//! Merging is a copiable effect with a timestamp (CR 731.2a, 613.7): among copy effects that
//! apply to the same permanent the later one counts. A merged permanent isn't double-faced
//! (CR 731.2i), but its double-faced components turn over.

use crate::common_k702_140_152::add_mana;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 casts Gemrazer (4/4 with reach and trample) for its mutate cost onto their `creature`.
fn mutate_gemrazer(t: &mut TestGame, creature: ObjectId, on_top: bool) {
    let gemrazer = t.hand(P0, "Gemrazer");
    add_mana(t, P0, ManaType::G, 3);
    t.g.turn.priority = Some(P0);
    t.cast(P0, gemrazer)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(creature)
        .go();
    t.answer(
        P0,
        DecisionKind::Option,
        Answer::Index(usize::from(!on_top)),
    );
    t.resolve_all();
    assert!(merge::is_merged(&t.g, creature), "{}", t.dump_log());
}

/// P0's Cytoshape: `what` becomes a copy of `of` until end of turn.
fn cytoshape(t: &mut TestGame, what: ObjectId, of: ObjectId) {
    let shape = t.hand(P0, "Cytoshape");
    for m in [ManaType::G, ManaType::U, ManaType::C] {
        add_mana(t, P0, m, 1);
    }
    t.g.turn.priority = Some(P0);
    t.answer_choose(P0, &[of.into()]);
    t.cast(P0, shape).target(what).go();
    t.resolve_all();
}

fn seen(t: &TestGame, id: ObjectId) -> (String, (i32, i32), bool, bool) {
    let c = &t.obj_now(id).chars;
    let has = |k| c.has_keyword(k);
    (
        c.name.to_string(),
        t.pt(id),
        has(KeywordKind::Flying),
        has(KeywordKind::Reach),
    )
}

#[test]
fn a_merge_and_a_copy_effect_apply_in_timestamp_order() {
    cr!("731.2a", "613.2a", "613.7", "702.140e");
    let board = || {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let flier = t.battlefield(P0, "Wind Drake");
        let boar = t.battlefield(P1, "Durkwood Boars");
        (t, flier, boar)
    };
    let gemrazer = |flying| ("Gemrazer".to_string(), (4, 4), flying, true);
    let boars = |reach| ("Durkwood Boars".to_string(), (4, 4), false, reach);
    // The copy effect is the older one: the merged permanent is Gemrazer at once, with the
    // abilities the other component has then.
    let (mut t, flier, boar) = board();
    cytoshape(&mut t, flier, boar);
    mutate_gemrazer(&mut t, flier, true);
    assert_eq!(seen(&t, flier), gemrazer(false));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(seen(&t, flier), gemrazer(true));
    // Gemrazer under it: the Boars until end of turn, with its abilities.
    let (mut t, flier, boar) = board();
    cytoshape(&mut t, flier, boar);
    mutate_gemrazer(&mut t, flier, false);
    assert_eq!(seen(&t, flier), boars(true));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(
        seen(&t, flier),
        ("Wind Drake".to_string(), (2, 2), true, true)
    );
    // The copy effect is the later one: a copy and nothing else.
    let (mut t, flier, boar) = board();
    mutate_gemrazer(&mut t, flier, true);
    cytoshape(&mut t, flier, boar);
    assert_eq!(seen(&t, flier), boars(false));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(seen(&t, flier), gemrazer(true));
}

/// The daybound component under Gemrazer turns over as it becomes night. A token that's a copy
/// of the merged permanent has only one face, and doesn't.
#[test]
fn a_copy_of_a_merged_permanent_has_one_face() {
    cr!("731.2i", "707.8a", "702.145b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // (A Wall while it's the target of the mutating spell, which can't target a Human.)
    t.answer(P0, DecisionKind::Option, Answer::Text("Wall".into()));
    let conspiracy = t.enter(P0, "Conspiracy");
    let watch = t.battlefield(P0, "Village Watch");
    t.settle();
    mutate_gemrazer(&mut t, watch, false);
    t.g.destroy(conspiracy, None);
    t.settle();
    let counterpart = t.hand(P0, "Cackling Counterpart");
    add_mana(&mut t, P0, ManaType::U, 3);
    t.g.turn.priority = Some(P0);
    t.cast(P0, counterpart).target(watch).go();
    t.resolve_all();
    let all = t.named_on_battlefield("Village Watch");
    assert_eq!(all.len(), 2);
    let token = *all.iter().find(|x| **x != watch).unwrap();
    // It becomes night: P1 casts no spells during their turn.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(
        t.obj_now(watch).chars.name,
        "Village Reavers",
        "{}",
        t.dump_log()
    );
    assert_eq!(t.obj_now(token).chars.name, "Village Watch");
}
