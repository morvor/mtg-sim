//! CR 601.2g-h, 702.66a: delve exiles cards as the total cost is paid, after the player's
//! chance to activate mana abilities, so a permanent sacrificed for its own mana can then
//! be exiled for delve too. Found by the comparison with the clean-room costs reference
//! (item diff-triage-1: costs-diff game seed 2,000,860 offered X = 1 for Empty the Pits).

use crate::r601_audit_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Empty the Pits ({X}{X}{B}{B}{B}{B}) with three Forests, two Swamps and `creature`.
fn pits(creature: &str) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Swamp", 2);
    let c = t.battlefield(P0, creature);
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, "Empty the Pits");
    (t, c, card)
}

#[test]
fn a_creature_sacrificed_for_mana_is_exiled_for_delve() {
    cr!("601.2g", "601.2h", "702.66a", "702.66b");
    ruling!(
        "Teval, Arbiter of Virtue",
        "applies only after the total cost of the spell with delve is determined"
    );
    supported("Empty the Pits");
    supported("Blood Vassal");
    // Blood Vassal: "Sacrifice this creature: Add {B}{B}." Seven mana with the lands', and
    // the Vassal's card for the eighth: X = 2.
    let (mut t, vassal, card) = pits("Blood Vassal");
    let spell = t.cast(P0, card).go();
    assert_eq!(offered_x_max(&t, P0), Some(2));
    assert_eq!(x_of(&t, spell), Some(2));
    let v = t.g.current(vassal);
    assert_eq!(t.g.obj(v).zone, Zone::Exile);
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Zombie Token").len(), 2);
}

#[test]
fn a_creature_is_not_sacrificed_when_the_graveyard_has_enough_cards() {
    cr!("601.2g", "702.66a");
    interp!("default-cost-helpers");
    // Gurmag Angler ({6}{B}) with five lands and two cards in the graveyard, both exiled.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 5);
    let vassal = t.battlefield(P0, "Blood Vassal");
    let bears = [(); 2].map(|_| Entity::Object(t.graveyard(P0, "Grizzly Bears")));
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    t.answer_choose(P0, &bears);
    t.cast(P0, angler).go();
    assert!(t.on_battlefield(vassal));
}

#[test]
fn a_creature_exiled_instead_of_dying_pays_only_with_its_mana() {
    cr!("601.2g", "614.6", "702.66a");
    // Rest in Peace: "If a card or token would be put into a graveyard from anywhere, exile
    // it instead." The Vassal's card never reaches the graveyard: X = 1.
    let (mut t, _, card) = pits("Blood Vassal");
    t.battlefield(P1, "Rest in Peace");
    let spell = t.cast(P0, card).go();
    assert_eq!(offered_x_max(&t, P0), Some(1));
    assert_eq!(x_of(&t, spell), Some(1));
}

#[test]
fn a_creature_another_player_owns_goes_to_their_graveyard() {
    cr!("400.3", "601.2g", "702.66a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Swamp", 2);
    let vassal = t.battlefield(P1, "Blood Vassal");
    t.g.objects[vassal.0 as usize].base_controller = P0;
    t.g.dirty = true;
    t.g.recompute();
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, "Empty the Pits");
    let spell = t.cast(P0, card).go();
    assert_eq!(offered_x_max(&t, P0), Some(1));
    assert_eq!(x_of(&t, spell), Some(1));
}

#[test]
fn a_spell_only_delve_after_a_mana_ability_can_pay_for_is_castable() {
    cr!("601.2g", "601.2h", "702.66a");
    // Gurmag Angler ({6}{B}) with four Swamps and Blood Vassal: six mana and the Vassal.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 4);
    let vassal = t.battlefield(P0, "Blood Vassal");
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    t.cast(P0, angler).go();
    let v = t.g.current(vassal);
    assert_eq!(t.g.obj(v).zone, Zone::Exile);
    t.resolve();
    assert_eq!(t.named_on_battlefield("Gurmag Angler").len(), 1);
}

#[test]
fn mana_that_may_be_spent_only_on_some_spells_counts_too() {
    cr!("106.6", "601.2g", "702.66a");
    interp!("castability-is-optimistic");
    // Tasigur, the Golden Fang ({5}{B}): {B} from Delighted Halfling ("{T}: Add one mana of any
    // color. Spend this mana only to cast a legendary spell, and that spell can't be
    // countered."), {R}{R} from Tinder Wall ("Sacrifice this creature: Add {R}{R}."), two
    // cards in the graveyard and then the Wall's. Gurmag Angler ({6}{B}, not legendary) with
    // one card more is listed as well, but casting it is reversed.
    for (name, cards, castable) in [
        ("Tasigur, the Golden Fang", 2, true),
        ("Gurmag Angler", 3, false),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Delighted Halfling");
        let wall = t.battlefield(P0, "Tinder Wall");
        for _ in 0..cards {
            t.graveyard(P0, "Forest");
        }
        t.set_step(P0, Step::PrecombatMain);
        let card = t.hand(P0, name);
        assert!(can_cast(&mut t, P0, card, CastMethod::Normal), "{name}");
        assert_eq!(t.cast(P0, card).try_go().is_ok(), castable, "{name}");
        assert_eq!(t.in_exile("Tinder Wall"), castable, "{name}");
        assert_eq!(t.on_battlefield(wall), !castable, "{name}");
    }
}

#[test]
fn mana_of_a_chosen_color_is_the_color_the_payment_needs() {
    cr!("601.2g", "601.2h", "702.66a");
    // Lotus Petal: "{T}, Sacrifice this artifact: Add one mana of any color." With five
    // Forests, the Petal makes Gurmag Angler's {B} and its card pays the seventh mana.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 5);
    let petal = t.battlefield(P0, "Lotus Petal");
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    t.cast(P0, angler).go();
    let petal = t.g.current(petal);
    assert_eq!(t.g.obj(petal).zone, Zone::Exile);
}

#[test]
fn a_player_who_exiles_nothing_has_the_casting_reversed() {
    cr!("601.2h", "702.66a", "734.1");
    // Delve is a choice ("you may exile a card"): without it the rest can't be paid, and the
    // sacrifice for mana is undone with the casting.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 4);
    let vassal = t.battlefield(P0, "Blood Vassal");
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    t.answer_choose(P0, &[]);
    assert!(t.cast_with(P0, angler, &[]).is_err());
    // The Vassal had been sacrificed by then: its card was the one delve could exile.
    let asked = t.asked();
    let offered: Vec<usize> = asked
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
            _ => None,
        })
        .collect();
    assert_eq!(offered, [1]);
    assert!(t.on_battlefield(vassal));
    assert!(t.g.player(P0).graveyard.is_empty());
    assert!(t.in_hand(P0, "Gurmag Angler"));
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert_eq!(untapped_lands(&t, P0), 4);
}

#[test]
fn two_creatures_are_sacrificed_and_exiled_when_one_isnt_enough() {
    cr!("601.2g", "601.2h", "702.66a");
    // Gurmag Angler ({6}{B}) with a Swamp and two Blood Vassals: five mana and two cards.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 1);
    let vassals = [(); 2].map(|_| t.battlefield(P0, "Blood Vassal"));
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    t.cast(P0, angler).go();
    for v in vassals {
        let v = t.g.current(v);
        assert_eq!(t.g.obj(v).zone, Zone::Exile);
    }
}

#[test]
fn a_card_exiled_for_mana_isnt_exiled_for_delve_too() {
    cr!("118.3", "601.2g", "601.2h", "702.66a");
    interp!("default-cost-helpers");
    supported("Molt Tender");
    // Gurmag Angler ({6}{B}) with Blood Vassal, Molt Tender ("{T}, Exile a card from your
    // graveyard: Add one mana of any color.") and one card in the graveyard. That card pays
    // for one mana, exiled for delve or for the Tender's, and so does the Vassal's: with the
    // Vassal's {B}{B}, three more mana are needed.
    for swamps in [2, 3] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", swamps);
        t.battlefield(P0, "Blood Vassal");
        t.battlefield(P0, "Molt Tender");
        t.graveyard(P0, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        let angler = t.hand(P0, "Gurmag Angler");
        assert_eq!(
            can_cast(&mut t, P0, angler, CastMethod::Normal),
            swamps == 3
        );
        if swamps == 3 {
            let spell = t.cast(P0, angler).go();
            let delved = t.obj(spell).stack.as_ref().unwrap().cast.delved.len();
            assert_eq!(mana_spent(&t, spell) + delved, 7);
            assert!(t.g.player(P0).graveyard.is_empty());
        }
    }
}

#[test]
fn delve_leaves_the_cards_an_additional_cost_exiles() {
    cr!("601.2h", "702.66a", "702.66b");
    interp!("default-cost-helpers");
    supported("Skaab Ruinator");
    // Skaab Ruinator ({1}{U}{U}, "As an additional cost to cast this spell, exile three
    // creature cards from your graveyard."), given delve by Teval, with two Islands: the
    // noncreature card pays the {1}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Teval, Arbiter of Virtue");
    t.lands(P0, "Island", 2);
    let cards = ["Hill Giant", "Hill Giant", "Shock", "Hill Giant"].map(|n| t.graveyard(P0, n));
    t.set_step(P0, Step::PrecombatMain);
    let ruinator = t.hand(P0, "Skaab Ruinator");
    let spell = t.cast(P0, ruinator).go();
    assert!(cards.iter().all(|c| t.obj_now(*c).zone == Zone::Exile));
    let delved = &t.obj(spell).stack.as_ref().unwrap().cast.delved;
    assert_eq!(delved[..], [t.g.current(cards[2])]);
}

/// `name` is castable by `P0`, and cast with the default choices.
fn cast_as_offered(t: &mut TestGame, name: &str) -> ObjectId {
    supported(name);
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, name);
    assert!(can_cast(t, P0, card, CastMethod::Normal), "{name}");
    t.cast_with(P0, card, &[])
        .unwrap_or_else(|e| panic!("{name}: offered, but {}", e.0))
}

#[test]
fn a_token_sacrificed_for_mana_isnt_offered_to_delve() {
    cr!("108.2b", "111.8", "601.2g", "702.66a");
    // Gurmag Angler ({6}{B}) with two Swamps, the Treasure Strike It Rich made and Blood Vassal:
    // five mana, and the cards of Strike It Rich and the Vassal. The Treasure is sacrificed
    // before the Vassal, but a token isn't a card, and can't leave the graveyard.
    supported("Gurmag Angler");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 1);
    let strike = t.hand(P0, "Strike It Rich");
    t.cast(P0, strike).go();
    t.resolve();
    let treasure = t.named_on_battlefield("Treasure Token")[0];
    t.lands(P0, "Swamp", 2);
    let vassal = t.battlefield(P0, "Blood Vassal");
    let angler = t.hand(P0, "Gurmag Angler");
    t.cast(P0, angler).go();
    assert!(!t.on_battlefield(treasure));
    let offered = t.asked().into_iter().find_map(|(_, d)| match d {
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if prompt.contains("to delve") => Some(candidates),
        _ => None,
    });
    let offered = offered.expect("asked which cards to exile");
    let name = |e: &Entity| t.g.obj(e.object().unwrap()).name().to_string();
    let offered: Vec<String> = offered.iter().map(name).collect();
    assert_eq!(offered, ["Strike It Rich", "Blood Vassal"]);
    assert_eq!(t.g.obj(t.g.current(vassal)).zone, Zone::Exile);
}

#[test]
fn what_counts_a_permanent_makes_its_mana_before_the_permanent_is_sacrificed() {
    cr!("601.2g", "601.2h", "702.66a");
    // Gaea's Cradle: "{T}: Add {G} for each creature you control." With Blood Vassal and one
    // more creature it makes {G}{G} only before the Vassal is sacrificed for {B}{B}: with a
    // card in the graveyard and the Vassal's, Hooting Mandrills ({5}{G}) is paid for.
    let mut t = TestGame::new(2);
    let cradle = t.battlefield(P0, "Gaea's Cradle");
    let vassal = t.battlefield(P0, "Blood Vassal");
    t.battlefield(P0, "Grizzly Bears");
    t.graveyard(P0, "Hill Giant");
    let spell = cast_as_offered(&mut t, "Hooting Mandrills");
    assert_eq!(mana_spent(&t, spell), 4);
    assert!(is_tapped(&t, cradle));
    assert_eq!(t.obj_now(vassal).zone, Zone::Exile);
    // Tolarian Academy: "{T}: Add {U} for each artifact you control." {U}{U} before Lotus
    // Petal is sacrificed: Treasure Cruise ({7}{U}) with four cards in the graveyard.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tolarian Academy");
    let petal = t.battlefield(P0, "Lotus Petal");
    t.battlefield(P0, "Ornithopter");
    for _ in 0..4 {
        t.graveyard(P0, "Hill Giant");
    }
    let spell = cast_as_offered(&mut t, "Treasure Cruise");
    assert_eq!(mana_spent(&t, spell), 3);
    assert_eq!(t.obj_now(petal).zone, Zone::Exile);
}

#[test]
fn what_counts_the_cards_makes_its_mana_before_they_are_exiled() {
    cr!("601.2g", "601.2h", "702.66a");
    // Deathbloom Ritualist: "{T}: Add X mana of any one color, where X is the number of creature
    // cards in your graveyard." With three there and three Swamps, that's six mana: one of the
    // cards pays the rest of Gurmag Angler ({6}{B}), and makes the Ritualist's mana no less.
    let mut t = TestGame::new(2);
    let ritualist = t.battlefield(P0, "Deathbloom Ritualist");
    t.lands(P0, "Swamp", 3);
    for _ in 0..3 {
        t.graveyard(P0, "Grizzly Bears");
    }
    let spell = cast_as_offered(&mut t, "Gurmag Angler");
    assert_eq!((mana_spent(&t, spell), t.graveyard_size(P0)), (6, 2));
    assert!(is_tapped(&t, ritualist));
}

#[test]
fn a_filter_that_counts_the_cards_is_activated_before_they_are_exiled() {
    cr!("601.2g", "601.2h", "605.3a", "702.66a");
    // Crypt of Agadeem: "{2}, {T}: Add {B} for each black creature card in your graveyard."
    // Blood Vassal's mana pays the {2}, and the Crypt counts its card and the four there. With a
    // Swamp that's six mana for Empty the Pits ({X}{X}{B}{B}{B}{B}), and four of the cards pay
    // the rest of X = 3.
    let mut t = TestGame::new(2);
    let crypt = t.battlefield(P0, "Crypt of Agadeem");
    t.battlefield(P0, "Blood Vassal");
    t.lands(P0, "Swamp", 1);
    for _ in 0..4 {
        t.graveyard(P0, "Vampire Nighthawk");
    }
    let spell = cast_as_offered(&mut t, "Empty the Pits");
    assert_eq!(offered_x_max(&t, P0), Some(3));
    assert_eq!(x_of(&t, spell), Some(3));
    assert_eq!((mana_spent(&t, spell), t.graveyard_size(P0)), (6, 1));
    assert!(is_tapped(&t, crypt));
}

#[test]
fn a_permanent_tapped_for_mana_before_the_cards_are_exiled_can_still_be_sacrificed_for_mana() {
    cr!("601.2g", "601.2h", "702.66a");
    ruling!(
        "Skull of Ramos",
        "You can activate the sacrifice ability while this card is tapped."
    );
    // Treasure Cruise ({7}{U}): Swamp, Wastes, Black Lotus's {U}{U}{U}, Skull of Ramos tapped
    // and sacrificed for {B}{B}, and a card exiled for the eighth mana. What's tapped for mana
    // isn't tapped to pay the spell's cost (as for convoke), so the Skull can be sacrificed.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 1);
    t.lands(P0, "Wastes", 1);
    t.battlefield(P0, "Black Lotus");
    let skull = t.battlefield(P0, "Skull of Ramos");
    let spell = cast_as_offered(&mut t, "Treasure Cruise");
    let delved = t.obj(spell).stack.as_ref().unwrap().cast.delved.len();
    assert_eq!(mana_spent(&t, spell) + delved, 8);
    assert!(!t.on_battlefield(skull));
}

#[test]
fn delve_exiles_the_card_of_a_permanent_sacrificed_for_mana_not_of_one_exiled_for_it() {
    cr!("601.2g", "601.2h", "702.66a");
    interp!("default-cost-helpers");
    interp!("never-exerted-for-mana-automatically");
    // Ether has "{T}, Exile this artifact: Add {U}. ..." and, a Food with Ragost ("Artifacts you
    // control are Foods in addition to their other types ..."), Ninja Pizza's "{T}, Sacrifice
    // this artifact: Add one mana of any color.". Only its sacrifice puts a card into the
    // graveyard, for delve to exile: with six Forests that's seven mana and a card for Treasure
    // Cruise ({7}{U}).
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 6);
    t.battlefield(P0, "Ragost, Deft Gastronaut");
    t.battlefield(P0, "Ninja Pizza");
    let ether = t.battlefield(P0, "Ether");
    let spell = cast_as_offered(&mut t, "Treasure Cruise");
    let ether = t.g.current(ether);
    assert_eq!(mana_spent(&t, spell), 7);
    assert_eq!(
        t.obj(spell).stack.as_ref().unwrap().cast.delved[..],
        [ether]
    );
}

/// Overeager Apprentice ("Discard a card, Sacrifice this creature: Add {B}{B}{B}.") pays with
/// its mana only (`default-cost-helpers`), so another permanent's card is what's exiled:
/// Gurmag Angler ({6}{B}) with two cards in the graveyard, {B}{B}{B}, and Archaeological Dig's
/// mana ("{T}, Sacrifice this land: Add one mana of any color.") and its card.
#[test]
fn a_permanent_left_out_of_delve_doesnt_keep_anothers_card_from_it() {
    cr!("601.2g", "601.2h", "702.66a");
    interp!("default-cost-helpers");
    for order in [
        ["Overeager Apprentice", "Archaeological Dig"],
        ["Archaeological Dig", "Overeager Apprentice"],
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        for name in order {
            t.battlefield(P0, name);
        }
        t.graveyard(P0, "Grizzly Bears");
        t.graveyard(P0, "Forest");
        t.hand(P0, "Hill Giant");
        let angler = t.hand(P0, "Gurmag Angler");
        assert!(can_cast(&mut t, P0, angler, CastMethod::Normal));
        t.cast(P0, angler).go();
        assert!(t.in_exile("Archaeological Dig"), "{order:?}");
        assert!(t.in_graveyard(P0, "Overeager Apprentice"), "{order:?}");
    }
}
