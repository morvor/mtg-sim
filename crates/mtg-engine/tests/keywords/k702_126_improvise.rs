//! CR 702.126 Improvise.

use crate::common_k702_125_139::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

const NORMAL: CastMethod = CastMethod::Normal;

fn tapped(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|id| t.obj_now(**id).tapped).count()
}

fn improvise_prompts(t: &TestGame) -> Vec<u32> {
    t.asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { prompt, max, .. } if prompt.contains("improvise") => {
                Some(max)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn artifacts_can_be_tapped_to_pay_generic_mana() {
    cr!("702.126", "702.126a");
    ruling!(
        "Whir of Invention",
        "Improvise doesn't change a spell's mana cost or mana value."
    );
    assert_supported_card("Reverse Engineer");
    let mut t = TestGame::new(2);
    // Reverse Engineer: {3}{U}{U} sorcery, improvise, "Draw three cards."
    t.lands(P0, "Island", 2);
    let arts = battlefield_n(&mut t, P0, "Ornithopter", 3);
    let re = t.hand(P0, "Reverse Engineer");
    assert!(castable(&mut t, P0, re, NORMAL));
    t.answer_choose(
        P0,
        &arts.iter().map(|a| Entity::Object(*a)).collect::<Vec<_>>(),
    );
    let spell = t.cast(P0, re).go();
    assert_eq!(tapped(&t, &arts), 3);
    assert_eq!(untapped_lands(&t, P0), 0);
    assert_eq!(t.g.mana_value_of(spell), 5);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 3);
}

#[test]
fn improvise_cant_pay_colored_mana() {
    cr!("702.126a");
    ruling!(
        "Whir of Invention",
        "Improvise can't pay for {W}, {U}, {B}, {R}, {G}, or {C} mana symbols in a spell's total cost."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 1);
    battlefield_n(&mut t, P0, "Ornithopter", 6);
    let re = t.hand(P0, "Reverse Engineer");
    assert!(!castable(&mut t, P0, re, NORMAL));
    t.lands(P0, "Island", 1);
    assert!(castable(&mut t, P0, re, NORMAL));
}

#[test]
fn tapped_artifacts_and_other_players_artifacts_cant_improvise() {
    cr!("702.126a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 2);
    let mine = battlefield_n(&mut t, P0, "Ornithopter", 3);
    t.g.tap(mine[0]);
    battlefield_n(&mut t, P1, "Ornithopter", 3);
    let re = t.hand(P0, "Reverse Engineer");
    assert!(!castable(&mut t, P0, re, NORMAL));
    t.g.untap(mine[0]);
    assert!(castable(&mut t, P0, re, NORMAL));
}

#[test]
fn improvise_applies_after_the_total_cost_is_determined() {
    cr!("702.126b");
    ruling!(
        "Whir of Invention",
        "When using improvise to cast a spell with {X} in its mana cost, first choose the value for X."
    );
    assert_supported_card("Whir of Invention");
    let mut t = TestGame::new(2);
    // Whir of Invention {X}{U}{U}{U} with X=3: the total cost is {3}{U}{U}{U}, so at most
    // three of the four artifacts can be tapped; two of them pay {2}.
    t.lands(P0, "Island", 4);
    let arts = battlefield_n(&mut t, P0, "Ornithopter", 4);
    t.library_top(P0, "Memnite");
    let whir = t.hand(P0, "Whir of Invention");
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.answer_choose(
        P0,
        &arts[..2]
            .iter()
            .map(|a| Entity::Object(*a))
            .collect::<Vec<_>>(),
    );
    t.cast(P0, whir).go();
    assert_eq!(tapped(&t, &arts), 2);
    assert_eq!(untapped_lands(&t, P0), 0);
    assert_eq!(improvise_prompts(&t), vec![3]);
}

#[test]
fn improvise_can_pay_a_cost_increase() {
    cr!("702.126b");
    ruling!(
        "Whir of Invention",
        "When calculating a spell's total cost, include any alternative costs, additional costs, or anything else that increases or reduces the cost to cast the spell. Improvise applies after the total cost is calculated."
    );
    let mut t = TestGame::new(2);
    // Thalia, Guardian of Thraben: noncreature spells cost {1} more.
    t.battlefield(P1, "Thalia, Guardian of Thraben");
    t.lands(P0, "Island", 2);
    let arts = battlefield_n(&mut t, P0, "Ornithopter", 3);
    let re = t.hand(P0, "Reverse Engineer");
    assert!(!castable(&mut t, P0, re, NORMAL));
    let more = t.battlefield(P0, "Ornithopter");
    assert!(castable(&mut t, P0, re, NORMAL));
    t.cast(P0, re).go();
    assert_eq!(tapped(&t, &[arts[0], arts[1], arts[2], more]), 4);
}

#[test]
fn multiple_instances_of_improvise_are_redundant() {
    cr!("702.126c");
    let mut def = custom_card(
        "Twice-Improvised Insight",
        "Sorcery",
        None,
        "Improvise\nImprovise\nDraw three cards.",
    );
    def.faces[0].chars.mana_cost = mtg_engine::mana::ManaCost::parse("{3}{U}{U}");
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 4);
    let arts = battlefield_n(&mut t, P0, "Ornithopter", 5);
    let s = t.custom(P0, def, Zone::Hand(P0));
    // One artifact pays {1}; the Islands pay the rest. A second instance would offer the
    // remaining {2} again.
    t.answer_choose(P0, &[Entity::Object(arts[0])]);
    t.cast(P0, s).go();
    assert_eq!(improvise_prompts(&t), vec![3]);
    assert_eq!(tapped(&t, &arts), 1);
    assert_eq!(untapped_lands(&t, P0), 0);
}

#[test]
fn spells_you_cast_can_be_given_improvise() {
    cr!("702.126a");
    assert_supported_card("Inspiring Statuary");
    let mut t = TestGame::new(2);
    // Inspiring Statuary: "Nonartifact spells you cast have improvise."
    let statuary = t.battlefield(P0, "Inspiring Statuary");
    t.lands(P0, "Island", 1);
    let orni = t.battlefield(P0, "Ornithopter");
    let div = t.hand(P0, "Divination");
    assert!(castable(&mut t, P0, div, NORMAL));
    t.cast(P0, div).go();
    assert_eq!(tapped(&t, &[statuary, orni]), 2);
    // An artifact spell doesn't have improvise.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Inspiring Statuary");
    battlefield_n(&mut t, P0, "Ornithopter", 3);
    t.lands(P0, "Island", 1);
    let jugg = t.hand(P0, "Juggernaut");
    assert!(!castable(&mut t, P0, jugg, NORMAL));
}

/// A spell with convoke and improvise: by default, what pays the {5} that two creatures tapped for
/// {G}{G} leave is judged without those, which are still there to be tapped as the cost is paid.
#[test]
fn what_convoke_taps_isnt_sacrificed_for_the_rest() {
    cr!("601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-cost-helpers");
    ruling!(
        "Siege Wurm",
        "if you sacrifice a creature to activate a mana ability while casting a spell with convoke, that creature won't be on the battlefield when you pay the spell's costs, so you won't be able to tap it for convoke."
    );
    // Siege Wurm ({5}{G}{G}, convoke) with "Nonartifact spells you cast have improvise.":
    // Ashnod's Altar ("Sacrifice a creature: Add {C}{C}.") is tapped for {1} like the others.
    let mut t = TestGame::new(2);
    let bears = battlefield_n(&mut t, P0, "Grizzly Bears", 2);
    let mut artifacts = battlefield_n(&mut t, P0, "Inspiring Statuary", 4);
    artifacts.push(t.battlefield(P0, "Ashnod's Altar"));
    let wurm = t.hand(P0, "Siege Wurm");
    assert!(castable(&mut t, P0, wurm, NORMAL));
    t.cast(P0, wurm).go();
    assert_eq!((tapped(&t, &bears), tapped(&t, &artifacts)), (2, 5));
    assert!(bears.iter().all(|b| t.on_battlefield(*b)));
}

#[test]
fn the_next_spell_you_cast_this_turn_has_improvise() {
    cr!("702.126a");
    assert_supported_card("Archway of Innovation");
    let mut t = TestGame::new(2);
    // Archway of Innovation: "{U}, {T}: The next spell you cast this turn has improvise."
    let archway = t.battlefield(P0, "Archway of Innovation");
    t.lands(P0, "Island", 2);
    let arts = battlefield_n(&mut t, P0, "Ornithopter", 2);
    let div = t.hand(P0, "Divination");
    // {U} from an Island and tapping the Archway: one Island is left, and the two
    // artifacts can pay the rest.
    t.activate(P0, archway, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(untapped_lands(&t, P0), 1);
    assert!(castable(&mut t, P0, div, NORMAL));
    t.cast(P0, div).go();
    assert_eq!(tapped(&t, &arts), 2);
}

#[test]
fn an_artifact_too_new_to_make_mana_is_tapped_before_one_that_can() {
    cr!("302.6", "601.2g", "601.2h", "702.126a");
    interp!("default-cost-helpers");
    // Reverse Engineer ({3}{U}{U}, improvise) with an Island, two Wastes and two Silver Myr
    // ("{T}: Add {U}."), one of them new: only the other can make the second {U}.
    for new_first in [true, false] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 1);
        t.lands(P0, "Wastes", 2);
        for new in [new_first, !new_first] {
            match new {
                true => t.battlefield_sick(P0, "Silver Myr"),
                false => t.battlefield(P0, "Silver Myr"),
            };
        }
        let card = t.hand(P0, "Reverse Engineer");
        assert!(castable(&mut t, P0, card, NORMAL));
        assert!(t.cast(P0, card).try_go().is_ok(), "{new_first}");
    }
}

#[test]
fn an_artifact_creature_pays_by_convoke_or_by_improvise() {
    cr!("118.3", "601.2h", "702.51a", "702.126a");
    // Siege Wurm ({5}{G}{G}, convoke) with Inspiring Statuary ("Nonartifact spells you cast have
    // improvise.", tapped), two Forests and an Ornithopter needs four more mana, not three.
    for (wastes, enough) in [(3, false), (4, true)] {
        let mut t = TestGame::new(2);
        let statuary = t.battlefield(P0, "Inspiring Statuary");
        t.g.obj_mut(statuary).tapped = true;
        t.battlefield(P0, "Ornithopter");
        t.lands(P0, "Forest", 2);
        t.lands(P0, "Wastes", wastes);
        let wurm = t.hand(P0, "Siege Wurm");
        assert_eq!(castable(&mut t, P0, wurm, NORMAL), enough);
        assert_eq!(t.cast(P0, wurm).try_go().is_ok(), enough);
    }
}

#[test]
fn keywords_pay_in_an_order_that_leaves_a_payable_rest() {
    cr!("601.2g", "601.2h", "702.51a", "702.66a", "702.126a");
    interp!("default-cost-helpers");
    let artifacts = |t: &mut TestGame, n| battlefield_n(t, P0, "Bonesplitter", n);
    // Reverse Engineer ({3}{U}{U}, improvise) with Teval, Arbiter of Virtue ("Spells you cast have
    // delve."), an Island and three cards in the graveyard: Mox Sapphire makes the second {U}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Teval, Arbiter of Virtue");
    let mox = t.battlefield(P0, "Mox Sapphire");
    t.lands(P0, "Island", 1);
    for _ in 0..3 {
        t.graveyard(P0, "Forest");
    }
    let card = t.hand(P0, "Reverse Engineer");
    assert!(castable(&mut t, P0, card, NORMAL));
    t.cast(P0, card).go();
    assert!(t.obj_now(mox).tapped && t.g.player(P0).graveyard.is_empty());
    // Siege Wurm ({5}{G}{G}, convoke) with Inspiring Statuary (tapped), five Bonesplitters and
    // Grizzly Bears: Copper Myr makes the second {G}, which it can't pay by convoke.
    let mut t = TestGame::new(2);
    let statuary = t.battlefield(P0, "Inspiring Statuary");
    t.g.obj_mut(statuary).tapped = true;
    let mut tap = artifacts(&mut t, 5);
    tap.push(t.battlefield(P0, "Grizzly Bears"));
    tap.push(t.battlefield(P0, "Copper Myr"));
    let wurm = t.hand(P0, "Siege Wurm");
    assert!(castable(&mut t, P0, wurm, NORMAL));
    t.cast(P0, wurm).go();
    assert_eq!(tapped(&t, &tap), 7);
}
