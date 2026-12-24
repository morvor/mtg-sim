//! A permanent's own "As this enters, choose ..." ability is a replacement effect of a
//! static ability (CR 614.1c), not a self-replacement effect (614.15: those are effects of a
//! resolving spell or ability replacing its own effects), so it isn't applied before the
//! other effects on its entering by 616.1a: the player it enters under orders it with them
//! (616.1, 616.1e), and an effect applied first keeps what it did once the choice makes it
//! inapplicable (616.1f). Found by nversion-replacement-4 in the comparison with the
//! clean-room reference (corpus-biased random decks: Outpost Siege's "As ~ enters, choose
//! Khans or Dragons." and Orb of Dreams's "Permanents enter tapped.", which the reference
//! offered to be ordered and the engine applied in its own order without asking).

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

/// P0 controls Grumgully, the Generous ("Each other non-Human creature you control enters
/// with an additional +1/+1 counter on it.") and casts Metallic Mimic ("As this creature
/// enters, choose a creature type. This creature is the chosen type in addition to its
/// other types."), choosing Human, answering the choice among the effects with `order`.
/// Returns the game, the Mimic, and the options P0 was offered.
fn mimic_choosing_human(order: usize) -> (TestGame, ObjectId, Vec<String>) {
    supported("Grumgully, the Generous");
    supported("Metallic Mimic");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grumgully, the Generous");
    let human = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == "Human")
        .unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(human));
    t.answer(P0, DecisionKind::Replacement, Answer::Index(order));
    let mimic = cast_resolve(&mut t, P0, "Metallic Mimic", &[]);
    let mimic = t.g.current(mimic);
    let asked = replacement_choices(&t)
        .into_iter()
        .flat_map(|(_, o)| o)
        .collect();
    (t, mimic, asked)
}

#[test]
fn metallic_mimic_choosing_human_after_grumgully_applied_keeps_its_counter() {
    cr!("614.1c", "614.15", "616.1", "616.1e", "616.1f");
    ruling!(
        "Metallic Mimic",
        "The choice of creature type is made as Metallic Mimic enters the battlefield."
    );
    ruling!(
        "Grumgully, the Generous",
        "A non-Human creature you control that would enter the battlefield with no +1/+1 counters on it enters with one +1/+1 counter on it."
    );
    // P0 is asked to order the two effects (CR 616.1): Metallic Mimic's choice and
    // Grumgully's counter.
    let (t, mimic, asked) = mimic_choosing_human(0);
    assert!(t.obj_now(mimic).chars.has_subtype("Human"));
    assert_eq!(asked.len(), 2, "{asked:?}");
    let g = option_index(&asked, "Grumgully");
    option_index(&asked, "Metallic Mimic");
    // Grumgully's effect applied first: the Mimic was a non-Human creature then, and keeps
    // the counter once it becomes a Human (616.1f).
    let (t, mimic, _) = mimic_choosing_human(g);
    assert_eq!(plus_counters(&t, mimic), 1);
    // The choice first: it's a Human, Grumgully's effect no longer applies (616.1f).
    let (t, mimic, _) = mimic_choosing_human(1 - g);
    assert_eq!(plus_counters(&t, mimic), 0);
}

#[test]
fn outpost_siege_entering_under_orb_of_dreams_orders_its_choice_with_orbs_effect() {
    cr!("614.1c", "614.15", "616.1", "616.1a", "616.1e");
    ruling!(
        "Outpost Siege",
        "Each Siege will have one of the two listed abilities, depending on your choice as it enters the battlefield."
    );
    // Outpost Siege: "As this enchantment enters, choose Khans or Dragons." (anchor words,
    // CR 607.2m); Orb of Dreams: "Permanents enter tapped." Both are replacement effects of
    // static abilities modifying how Outpost Siege enters (614.1c); neither is a
    // self-replacement effect (614.15), so its controller chooses which applies first
    // (616.1, 616.1e). Either way it enters tapped with the word chosen. (Before the fix,
    // the choice was applied first as a self-replacement effect, 616.1a, without asking.)
    supported("Outpost Siege");
    supported("Orb of Dreams");
    for order in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Orb of Dreams");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(order));
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.lands(P0, "Mountain", 4);
        let siege = cast_resolve(&mut t, P0, "Outpost Siege", &[]);
        let siege = t.g.current(siege);
        let asked = replacement_choices(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0].0, P0);
        option_index(&asked[0].1, "Outpost Siege");
        option_index(&asked[0].1, "Orb of Dreams");
        assert!(t.obj_now(siege).tapped, "order {order}");
        assert_eq!(
            t.obj_now(siege).choices.text.as_deref(),
            Some("Dragons"),
            "order {order}"
        );
    }
}

/// Cursed Mirror: "As this artifact enters, you may have it become a copy of any creature on
/// the battlefield until end of turn, except it has haste." It's a static ability's effect
/// (614.1c), not a self-replacement effect (614.15), and one that makes the object a copy
/// as it enters (616.1c): an effect that changes under whose control it enters is applied
/// first (616.1b), and then its new controller chooses.
#[test]
fn cursed_mirror_taken_by_gather_specimens_copies_what_its_new_controller_chooses() {
    cr!("614.1c", "614.12", "614.15", "616.1b", "616.1c");
    ruling!(
        "Gather Specimens",
        "If Clone would enter under an opponent's control, you choose which creature it copies as it enters under your control."
    );
    for name in ["Cursed Mirror", "Gather Specimens", "March of the Machines"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    // March of the Machines ("Each noncreature artifact is an artifact creature with power
    // and toughness each equal to its mana value.") makes Cursed Mirror a creature as it
    // would exist on the battlefield, so Gather Specimens ("If a creature would enter the
    // battlefield under an opponent's control this turn, it enters under your control
    // instead.") applies from the start.
    t.battlefield(P0, "March of the Machines");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.lands(P1, "Island", 6);
    let gather = t.hand(P1, "Gather Specimens");
    t.cast(P1, gather).go();
    t.resolve();
    t.lands(P0, "Mountain", 3);
    let mirror = t.hand(P0, "Cursed Mirror");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[Entity::Object(giant)]);
    // (What P0 would choose, if P0 were asked.)
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    let mirror = t.cast(P0, mirror).go();
    t.resolve();
    let m = t.obj_now(mirror);
    assert_eq!(m.controller, P1, "{}", t.dump_log());
    assert_eq!(m.chars.name, "Hill Giant", "{}", t.dump_log());
    assert!(m.has_keyword(mtg_engine::keywords::KeywordKind::Haste));
}

/// P0 controls March of the Machines, Grumgully, the Generous and `creature`, and casts Cursed
/// Mirror, having it become a copy of that creature.
fn mirror_copying(creature: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    for name in [
        "Cursed Mirror",
        "March of the Machines",
        "Grumgully, the Generous",
        creature,
    ] {
        supported(name);
    }
    t.battlefield(P0, "March of the Machines");
    t.battlefield(P0, "Grumgully, the Generous");
    let original = t.battlefield(P0, creature);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(original)]);
    let mirror = cast_resolve(&mut t, P0, "Cursed Mirror", &[]);
    let mirror = t.g.current(mirror);
    assert_eq!(t.obj_now(mirror).chars.name, creature, "{}", t.dump_log());
    (t, mirror)
}

#[test]
fn cursed_mirror_becomes_a_copy_before_other_effects_apply() {
    cr!("616.1", "616.1c", "616.1f", "614.12");
    ruling!(
        "Grumgully, the Generous",
        "If a non-Human creature enters the battlefield as a copy of a Human creature, it won't get a +1/+1 counter."
    );
    // With March of the Machines Cursed Mirror would be a non-Human artifact creature on the
    // battlefield, so Grumgully's effect ("Each other non-Human creature you control enters with
    // an additional +1/+1 counter on it.") applies from the start. The effect that makes it a
    // copy must be chosen first (616.1c): as a copy of a Human it gets no counter (616.1f), as a
    // copy of another creature it does, and there's no order to choose.
    let (t, mirror) = mirror_copying("Elite Vanguard");
    assert_eq!(plus_counters(&t, mirror), 0, "{}", t.dump_log());
    assert!(replacement_choices(&t).is_empty());
    let (t, mirror) = mirror_copying("Grizzly Bears");
    assert_eq!(plus_counters(&t, mirror), 1, "{}", t.dump_log());
    assert!(replacement_choices(&t).is_empty());
}
