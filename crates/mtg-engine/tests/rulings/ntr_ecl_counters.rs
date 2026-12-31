//! Situations of the "Name the Rule" quiz on Lorwyn Eclipsed (docs/question-sets/README.md) in
//! our own words: blighting, and counters put and doubled.

use crate::ntr_common::*;
use crate::r_s01_common::{tokens, triggers_on_stack};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s07_common::damage_on;
use crate::r_s24_common::{controller, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn blighting_any_creature_with_a_loading_zone() {
    cr!("701.68a", "614.1a", "614.6");
    ruling!(
        "Sourbread Auntie",
        "The creature you choose to put -1/-1 counters on doesn't have to have enough toughness to survive the process."
    );
    question!("name-the-rule", "ecl-1");
    for chosen in 0..3 {
        let mut t = game(&["Sourbread Auntie", "Loading Zone"]);
        let goblin = creature_token(&mut t, P0, "Goblin", "BR", (1, 1));
        let elf = creature_token(&mut t, P0, "Elf", "BG", (2, 2));
        t.battlefield(P0, "Loading Zone");
        let auntie = t.enter(P0, "Sourbread Auntie");
        let auntie = t.g.current(auntie);
        let mine = [goblin, elf, auntie];
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(mine[chosen])]);
        t.resolve_all();
        assert_eq!(choices_offered(&t, P0, from), [mine.map(o).to_vec()]);
        for (i, id) in mine.into_iter().enumerate() {
            let n = if i == chosen { 4 } else { 0 };
            assert_eq!(t.obj(id).counter("-1/-1"), n, "{chosen}: {i}");
            assert_eq!(t.on_battlefield(id), i != chosen, "{chosen}: {i}");
        }
        // The Goblins the ability creates: two, not twice as many.
        let left = usize::from(chosen != 0) + usize::from(chosen != 1);
        assert_eq!(tokens(&t, P0).len(), left + 2, "{chosen}");
    }
}

#[test]
fn whether_and_what_to_blight_is_chosen_as_the_ability_resolves() {
    cr!("608.2d", "603.3", "115.1", "701.68a");
    question!("name-the-rule", "ecl-2");
    for blights in [true, false] {
        let mut t = game(&["Dream Seizer", "Disruptor of Currents"]);
        let faerie = creature_token(&mut t, P0, "Faerie", "UB", (1, 1));
        t.hand(P1, "Shock");
        let from = t.asked().len();
        let seizer = sorcery(&mut t, P0, "Dream Seizer", "BCCC", &[]);
        // Nothing is chosen as the ability is put on the stack.
        assert_eq!(waiting(&t), 1);
        assert!(choices_offered(&t, P0, from).is_empty());
        assert!(target_choices(&t, P0, from).is_empty());
        // In response, the Seizer is returned to its owner's hand: the token is left.
        let disruptor = t.hand(P1, "Disruptor of Currents");
        cast_for(&mut t, P1, disruptor, "UUCCC", &[]);
        t.answer_targets(P1, &[o(seizer)]);
        t.resolve();
        t.resolve();
        assert!(t.in_hand(P0, "Dream Seizer"));
        assert_eq!(waiting(&t), 1);
        let from = t.asked().len();
        t.answer_yes(P0, blights);
        t.answer_choose(P0, &[o(faerie)]);
        t.resolve();
        let offered = choices_offered(&t, P0, from);
        assert_eq!(offered.first(), blights.then_some(&vec![o(faerie)]));
        // The counter and the discard are parts of one resolution.
        assert_eq!(t.on_battlefield(faerie), !blights);
        assert_eq!(t.in_graveyard(P1, "Shock"), blights);
        assert_eq!(t.stack_len(), 0);
    }
}

#[test]
fn a_discarded_hand_and_a_sacrificed_enchantment_are_two_events() {
    cr!("602.2b", "601.2h", "603.2c");
    question!("name-the-rule", "ecl-12");
    let mut t = game(&["Moonshadow", "Reverberating Summons"]);
    let moonshadow = t.battlefield(P0, "Moonshadow");
    counters(&mut t, moonshadow, "-1/-1", 1);
    let summons = t.battlefield(P0, "Reverberating Summons");
    t.hand(P0, "Bear Cub");
    t.hand(P0, "Bear Cub");
    add_mana(&mut t, P0, "RC");
    activate_containing(&mut t, P0, summons, "Draw two").unwrap();
    t.settle();
    assert_eq!(t.graveyard_size(P0), 3);
    // The two Bear Cubs together, and the enchantment.
    assert_eq!(triggers_on_stack(&t, "remove a -1/-1 counter"), 2);
}

#[test]
fn an_aura_sacrificed_before_or_after_blighting() {
    cr!("602.2b", "601.2h", "603.2");
    question!("name-the-rule", "ecl-12");
    let triggers = |first: &'static str| {
        let mut t = game(&["Moonshadow", "Spiral into Solitude"]);
        let moonshadow = t.battlefield(P0, "Moonshadow");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let spiral = attach_new(&mut t, P0, "Spiral into Solitude", bears);
        choose_option(&mut t, P0, &[first]);
        add_mana(&mut t, P0, "WC");
        t.answer_choose(P0, &[o(moonshadow)]);
        activate_containing(&mut t, P0, spiral, "Exile enchanted").unwrap();
        t.settle();
        assert_eq!(t.counters(moonshadow, "-1/-1"), 1);
        triggers_on_stack(&t, "remove a -1/-1 counter")
    };
    assert_eq!((triggers("Blight"), triggers("Sacrifice")), (1, 0));
}

#[test]
fn an_ally_that_isnt_a_creature_gets_a_counter_and_haste() {
    cr!("608.2k", "608.2c", "122.6");
    ruling!(
        "Firdoch Core",
        "Changeling is a characteristic-defining ability. It functions in all zones, not only while a card that has it is on the battlefield."
    );
    question!("name-the-rule", "ecl-15");
    let mut t = game(&["Wartime Protestors", "Lasting Tarfire", "Firdoch Core"]);
    t.battlefield(P0, "Wartime Protestors");
    t.battlefield(P0, "Lasting Tarfire");
    let core = sorcery(&mut t, P0, "Firdoch Core", "CCC", &[]);
    assert_eq!(waiting(&t), 1);
    t.resolve();
    assert!(!t.obj(core).is(mtg_engine::types::CardType::Creature));
    assert_eq!(t.counters(core, "+1/+1"), 1);
    assert!(has(&mut t, core, KeywordKind::Haste));
    add_mana(&mut t, P0, "CCCC");
    activate_containing(&mut t, P0, core, "becomes a 4/4").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(core), (5, 5));
    // The counter wasn't put on a creature.
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!((waiting(&t), t.life(P1)), (0, 20));
}

#[test]
fn an_optional_blight_is_announced_first_and_paid_last() {
    cr!("601.2b", "601.2c", "601.2g", "601.2h", "701.68a");
    ruling!(
        "Pyrrhic Strike",
        "Once you've announced that you're casting a spell or activating an ability, players can't take actions until you've finished doing so."
    );
    question!("name-the-rule", "ecl-16");
    let board = |mana: &str| {
        let mut t = game(&[
            "Morselhoarder",
            "Gathering Stone",
            "Nightmare Sower",
            "Pyrrhic Strike",
        ]);
        let hoarder = t.battlefield(P0, "Morselhoarder");
        t.battlefield(P0, "Grizzly Bears");
        let stone = t.battlefield(P1, "Gathering Stone");
        let sower = t.battlefield(P1, "Nightmare Sower");
        let strike = t.hand(P0, "Pyrrhic Strike");
        add_mana(&mut t, P0, mana);
        t.answer_choose(P0, &[o(hoarder)]);
        let from = t.asked().len();
        let cast = t.cast(P0, strike).kicked(true).modes(&[0, 1]);
        let cast = cast.target(stone).target(sower).try_go();
        (t, from, hoarder, cast.is_ok())
    };
    let (mut t, from, hoarder, cast) = board("WCC");
    assert!(cast);
    assert_eq!(t.counters(hoarder, "-1/-1"), 2);
    let asked = t.offered_since(from);
    let last = |kind: fn(&Decision) -> bool| asked.iter().rposition(|(_, d)| kind(d)).unwrap();
    let order = [
        last(|d| matches!(d, Decision::OptionalCost { .. })),
        last(|d| matches!(d, Decision::ChooseModes { .. })),
        last(|d| matches!(d, Decision::ChooseTargets { .. })),
        last(|d| matches!(d, Decision::ChooseEntities { .. })),
    ];
    assert!(order.is_sorted(), "{order:?}");
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Gathering Stone"));
    assert!(t.in_graveyard(P1, "Nightmare Sower"));
    // The counters put on Morselhoarder to pay the cost come after the mana abilities.
    let (t, _, hoarder, cast) = board("WC");
    assert!(!cast);
    assert_eq!(t.counters(hoarder, "-1/-1"), 0);
}

#[test]
fn a_stolen_figure_keeps_its_protection_from_its_new_controller() {
    cr!("702.16b", "702.16k", "611.2c", "202.3");
    // (Which players an effect gives protection from is settled as it resolves.)
    ruling!(
        "Cliffside Rescuer",
        "The players that the target permanent has protection from are determined as Cliffside Rescuer’s ability resolves."
    );
    question!("name-the-rule", "ecl-18");
    let mut t = game(&["Dockworker Drone", "Figure of Fable", "Mutinous Massacre"]);
    let drone = t.battlefield(P0, "Dockworker Drone");
    counters(&mut t, drone, "+1/+1", 1);
    let figure = t.battlefield(P1, "Figure of Fable");
    for (mana, needle) in [
        ("W", "becomes a Kithkin Scout"),
        ("WWC", "is a Scout"),
        ("WWWCCC", "is a Soldier"),
    ] {
        add_mana(&mut t, P1, mana);
        activate_containing(&mut t, P1, figure, needle).unwrap();
        t.resolve_all();
    }
    assert_eq!(t.pt(figure), (7, 8));
    tap(&mut t, figure);
    choose_option(&mut t, P0, &["even"]);
    let from = t.asked().len();
    sorcery(&mut t, P0, "Mutinous Massacre", "BBRRCCC", &[]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Dockworker Drone"));
    assert_eq!(controller(&mut t, figure), P0);
    assert!(!tapped(&t, figure) && has(&mut t, figure, KeywordKind::Haste));
    assert_eq!(t.counters(figure, "+1/+1"), 0);
    let targets = target_choices(&t, P0, from);
    assert!(targets.iter().all(|c| !c.contains(&o(figure))));
}

#[test]
fn damage_is_increased_before_its_counters_are_doubled() {
    cr!("120.4b", "120.4c", "120.3d", "702.80a");
    question!("name-the-rule", "ecl-19");
    let mut t = game(&[
        "Valley Flamecaller",
        "Ghalta, Primal Hunger",
        "Loading Zone",
        "Barbed Bloodletter",
    ]);
    let flamecaller = t.battlefield(P0, "Valley Flamecaller");
    let ghalta = t.battlefield(P1, "Ghalta, Primal Hunger");
    t.battlefield(P1, "Loading Zone");
    attack_and_block(
        &mut t,
        &[(flamecaller, P1.into())],
        P1,
        &[(ghalta, flamecaller)],
    );
    respond(&mut t, P0, "Barbed Bloodletter", "BC", &[]);
    t.resolve_all();
    assert_eq!(t.pt(flamecaller), (4, 5));
    let from = t.asked().len();
    t.advance_to(P0, Step::CombatDamage);
    assert_eq!(t.counters(ghalta, "-1/-1"), 10);
    assert_eq!(damage_on(&t, ghalta), 0);
    // Nobody had effects to order.
    assert!(options_offered(&t, P0, from).is_empty());
    assert!(options_offered(&t, P1, from).is_empty());
}

#[test]
fn a_color_chosen_as_a_permanent_enters_against_counters_for_colorless_creatures() {
    cr!("614.12", "616.1", "616.1f", "611.3c");
    ruling!(
        "Curator Beastie",
        "This is because a replacement effect created by an object entering can only apply to that object."
    );
    question!("name-the-rule", "ecl-21");
    let mut servants = vec![];
    for pick in [0, 1] {
        let mut t = game(&[
            "Curator Beastie",
            "Glaring Fleshraker",
            "Painter's Servant",
            "Friendly Teddy",
            "Raise the Past",
        ]);
        t.battlefield(P0, "Curator Beastie");
        t.battlefield(P0, "Glaring Fleshraker");
        let servant = t.graveyard(P0, "Painter's Servant");
        let teddy = t.graveyard(P0, "Friendly Teddy");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        let from = t.asked().len();
        sorcery(&mut t, P0, "Raise the Past", "WWCC", &[]);
        let ordered = asked_of(&t, P0, from, |d| {
            matches!(d, Decision::ChooseReplacement { .. })
        });
        assert_eq!(ordered, 1);
        let on = |t: &TestGame, c| t.counters(t.g.current(c), "+1/+1");
        servants.push(on(&t, servant));
        assert_eq!(on(&t, teddy), 2);
        // Both were of the chosen color as they entered.
        assert!(!colors(&mut t, servant).is_empty() && !colors(&mut t, teddy).is_empty());
        t.resolve_all();
        assert_eq!(t.life(P1), 20);
    }
    servants.sort();
    assert_eq!(servants, [0, 2]);
}
