//! CR 601.2g-h, 602.2b: a permanent sacrificed to another permanent's mana ability, or to its
//! own that sacrifices any of a kind, as a cost is paid may be one of the cards that the cost
//! then exiles from its player's graveyard, if its card gets there and the cost doesn't need
//! the permanent itself (register `default-cost-helpers`).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Action;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether the activated ability of `source` is among P0's legal actions.
fn offered(t: &mut TestGame, source: ObjectId) -> bool {
    t.g.dirty = true;
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let mut abilities = t.g.obj(source).chars.abilities.iter();
    let activated = abilities.find(|a| matches!(a.kind, AbilityKind::Activated(_)));
    let ability = activated.expect("an activated ability").uid;
    let action = Action::Activate { source, ability };
    t.g.legal_actions(P0).contains(&action)
}

/// P0's enchantment with an ability of that cost, these permanents and these cards in the
/// graveyard.
fn shrine(cost: &str, permanents: &[&str], graveyard: &[&str]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for name in permanents {
        t.battlefield(P0, name);
    }
    for name in graveyard {
        t.graveyard(P0, name);
    }
    let text = format!("{cost}: You gain 1 life.");
    let shrine = card_from_text("Test Shrine", "{1}", "Enchantment", None, &text);
    let shrine = t.custom(P0, shrine, Zone::Battlefield);
    (t, shrine)
}

/// Grim Lavamancer ("{R}, {T}, Exile two cards from your graveyard: ...") with Phyrexian Altar
/// ("Sacrifice a creature: Add one mana of any color.") and one card in the graveyard: Grizzly
/// Bears is sacrificed for the {R} and is the second card, but not as a token, nor if another
/// player owns it. The Lavamancer can't be sacrificed for it, as it has to be tapped.
#[test]
fn a_creature_sacrificed_to_phyrexian_altar_is_the_second_card_grim_lavamancer_exiles() {
    cr!("108.2b", "118.3", "400.3", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    supported("Grim Lavamancer");
    supported("Phyrexian Altar");
    for (bears, payable) in [
        ("none", false),
        ("a card", true),
        ("a token", false),
        ("another player's card", false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Phyrexian Altar");
        let lavamancer = t.battlefield(P0, "Grim Lavamancer");
        let forest = t.graveyard(P0, "Forest");
        let other = (bears != "none").then(|| {
            let owner = if bears == "another player's card" {
                P1
            } else {
                P0
            };
            let id = t.battlefield(owner, "Grizzly Bears");
            let o = &mut t.g.objects[id.0 as usize];
            o.base_controller = P0;
            if bears == "a token" {
                o.kind = ObjKind::Token;
            }
            id
        });
        assert_eq!(offered(&mut t, lavamancer), payable, "{bears}");
        let r = t.activate(P0, lavamancer, 0, &[P1.into()]);
        assert_eq!(r.is_ok(), payable, "{bears}");
        assert_eq!(is_tapped(&t, lavamancer), payable, "{bears}");
        assert!(t.on_battlefield(lavamancer));
        if let Some(b) = other {
            assert_eq!(t.on_battlefield(b), !payable, "{bears}");
        }
        for c in [Some(forest), other.filter(|_| payable)]
            .into_iter()
            .flatten()
        {
            assert_eq!(t.zone(c) == Zone::Exile, payable, "{bears}");
        }
        assert_eq!(pool_total(&t, P0), 0, "{bears}");
    }
}

/// Stitched Drake ("As an additional cost to cast this spell, exile a creature card from your
/// graveyard.", {1}{U}{U}) with two Islands and an empty graveyard: Grizzly Bears makes the
/// third mana with Phyrexian Altar, and is the creature card. So does an Ornithopter with
/// Krark-Clan Ironworks ("Sacrifice an artifact: Add {C}{C}."), but not an artifact that isn't
/// a creature.
#[test]
fn a_permanent_sacrificed_for_mana_is_the_creature_card_stitched_drake_exiles() {
    cr!("118.8", "601.2b", "601.2g", "601.2h");
    interp!("default-cost-helpers");
    supported("Stitched Drake");
    for (by, permanent, castable) in [
        ("Phyrexian Altar", "Grizzly Bears", true),
        ("Krark-Clan Ironworks", "Ornithopter", true),
        ("Krark-Clan Ironworks", "Darksteel Relic", false),
    ] {
        supported(by);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, by);
        let permanent_id = t.battlefield(P0, permanent);
        t.lands(P0, "Island", 2);
        let drake = t.hand(P0, "Stitched Drake");
        assert_eq!(can_cast(&mut t, P0, drake, CastMethod::Normal), castable);
        let r = t.cast(P0, drake).try_go();
        assert_eq!(r.is_ok(), castable, "{permanent}");
        assert_eq!(t.on_battlefield(permanent_id), !castable, "{permanent}");
        assert_eq!(t.zone(permanent_id) == Zone::Exile, castable, "{permanent}");
    }
}

/// Skirk Prospector ("Sacrifice a Goblin: Add {R}."), Thermopod and Krark-Clan Ironworks may be
/// sacrificed to their own ability, and be the second card exiled; Phyrexian Altar, which isn't
/// a creature, may not.
#[test]
fn a_permanent_may_be_chosen_for_its_own_ability() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    ruling!(
        "Skirk Prospector",
        "You can sacrifice any Goblin you control to activate Skirk Prospector’s activated ability, including Skirk Prospector itself."
    );
    for (permanent, payable) in [
        ("Skirk Prospector", true),
        ("Thermopod", true),
        ("Krark-Clan Ironworks", true),
        ("Phyrexian Altar", false),
    ] {
        supported(permanent);
        let cost = "{1}, Exile two cards from your graveyard";
        let (mut t, shrine) = shrine(cost, &[permanent], &["Forest"]);
        assert_eq!(offered(&mut t, shrine), payable, "{permanent}");
        let r = t.activate(P0, shrine, 0, &[]);
        assert_eq!(r.is_ok(), payable, "{permanent}");
        let exiled = if payable { 2 } else { 0 };
        assert_eq!(t.g.exile.len(), exiled, "{permanent}");
        assert_eq!(t.named_on_battlefield(permanent).is_empty(), payable);
    }
}

/// What the rest of the cost taps, sacrifices or exiles must be there too: an ability with each
/// of these costs, with these permanents and these cards in the graveyard.
#[test]
fn the_rest_of_the_cost_must_still_be_payable() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    interp!("default-cost-helpers");
    let (ashnod, phyrexian) = ("Ashnod's Altar", "Phyrexian Altar");
    let (bears, giant, arbor) = ("Grizzly Bears", "Hill Giant", "Dryad Arbor");
    let creature_card = "Exile a creature card from your graveyard";
    let tap = &format!("{{1}}, Tap an untapped creature you control, {creature_card}");
    let sacrifice = &format!("{{1}}, Sacrifice a creature, {creature_card}");
    let two = &"{1}, Exile two creature cards from your graveyard".to_string();
    let blue = &format!("{{U}}, {creature_card}");
    let and_a_land = &format!("{{1}}, {creature_card}, Exile a land card from your graveyard");
    for (cost, permanents, graveyard, payable) in [
        (tap, &[ashnod, bears][..], &[][..], false),
        (tap, &[ashnod, bears, giant], &[], true),
        (sacrifice, &[ashnod, bears], &[], false),
        (sacrifice, &[ashnod, bears, giant], &[], true),
        (two, &[ashnod, bears], &[giant], true),
        (two, &[ashnod, bears], &["Forest"], false),
        // Only one permanent is planned to be sacrificed so (the register's limit).
        (two, &[ashnod, bears, giant], &[], false),
        // The Altar makes the mana it's needed for.
        (blue, &[ashnod, bears], &[], false),
        (blue, &[phyrexian, bears], &[], true),
        (blue, &[ashnod, bears, "Island"], &[], true),
        // Dryad Arbor is a land card and a creature card, but one card.
        (and_a_land, &[ashnod, arbor], &[bears], true),
        (and_a_land, &[ashnod, arbor], &["Forest"], true),
        (and_a_land, &[ashnod, arbor], &[], false),
    ] {
        let what = format!("{cost}, with {permanents:?} and {graveyard:?}");
        let (mut t, shrine) = shrine(cost, permanents, graveyard);
        assert_eq!(offered(&mut t, shrine), payable, "{what}");
        let r = t.activate(P0, shrine, 0, &[]);
        assert_eq!(r.is_ok(), payable, "{what}");
    }
}

/// A player has a chance to activate mana abilities only if the total cost includes a mana
/// payment, which it doesn't if 2 life pay for each of its Phyrexian symbols: Grizzly Bears is
/// sacrificed only for mana that pays for one of them.
#[test]
fn a_cost_paid_with_life_alone_gives_no_chance_to_sacrifice_for_mana() {
    cr!("107.4f", "601.2b", "601.2g", "602.2b");
    interp!("default-cost-helpers");
    for (mana, altar, life) in [
        ("{R/P}", "Ashnod's Altar", None),
        ("{R/P}", "Phyrexian Altar", Some(20)),
        ("{R/P}{G/P}", "Ashnod's Altar", None),
        ("{R/P}{G/P}", "Phyrexian Altar", Some(18)),
        ("{1}{R/P}", "Ashnod's Altar", Some(18)),
    ] {
        let cost = format!("{mana}, Exile a creature card from your graveyard");
        let (mut t, shrine) = shrine(&cost, &[altar, "Grizzly Bears"], &[]);
        assert_eq!(offered(&mut t, shrine), life.is_some(), "{mana}, {altar}");
        let r = t.activate(P0, shrine, 0, &[]);
        assert_eq!(r.is_ok(), life.is_some(), "{mana}, {altar}");
        assert_eq!(t.life(P0), life.unwrap_or(20), "{mana}, {altar}");
    }
}

/// A permanent may be tapped for mana of its own before another's mana ability sacrifices it, and
/// its card be exiled then: Llanowar Elves makes {G}, and Phyrexian Altar sacrifices it for the
/// other mana of Fungal Plots' "{1}{G}, Exile a creature card from your graveyard" (it wasn't
/// offered; found on random boards by the review of property-tests-3 after its merge). Not if the
/// Elves came this turn (302.6). A land is tapped, then sacrificed to Squandered Resources
/// ("Sacrifice a land: Add one mana of any type the sacrificed land could produce.").
#[test]
fn a_permanent_is_tapped_for_mana_before_it_is_sacrificed_for_mana() {
    cr!("302.6", "601.2g", "601.2h", "602.2b", "605.3a");
    interp!("default-cost-helpers");
    let (altar, elves, birds) = ("Phyrexian Altar", "Llanowar Elves", "Birds of Paradise");
    let resources = "Squandered Resources";
    for (mana, permanents, payable) in [
        ("{3}", &[altar, elves, "Mountain"][..], true),
        ("{4}", &[altar, elves, "Mountain"], false),
        ("{G}{U}{R}", &[altar, elves, "Mountain"], true),
        ("{G}{U}", &[altar, elves], true),
        ("{U}{B}", &[altar, elves], false),
        ("{U}{B}", &[altar, birds], true),
        ("{4}", &[resources, "Island", "Swamp"], true),
        ("{5}", &[resources, "Island", "Swamp"], false),
        ("{U}{U}{B}{B}", &[resources, "Island", "Swamp"], true),
        ("{U}{U}{U}", &[resources, "Island", "Swamp"], false),
    ] {
        supported(permanents[0]);
        let of = if permanents[0] == altar {
            "creature"
        } else {
            "land"
        };
        let cost = format!("{mana}, Exile a {of} card from your graveyard");
        let what = format!("{cost}, with {permanents:?}");
        let (mut t, test) = shrine(&cost, permanents, &[]);
        assert_eq!(offered(&mut t, test), payable, "{what}");
        let r = t.activate(P0, test, 0, &[]);
        assert_eq!(r.is_ok(), payable, "{what}");
        assert_eq!(t.g.exile.len(), usize::from(payable), "{what}");
    }
    let cost = "{3}, Exile a creature card from your graveyard";
    let (mut t, test) = shrine(cost, &[altar, "Mountain"], &[]);
    let sick = t.battlefield_sick(P0, elves);
    assert!(!offered(&mut t, test));
    assert!(t.activate(P0, test, 0, &[]).is_err());
    assert!(t.on_battlefield(sick));
    let plots = "Fungal Plots";
    supported(plots);
    for (creature, payable) in [(elves, true), ("Grizzly Bears", false)] {
        let (mut t, _) = shrine("{1}", &[altar, plots, creature], &[]);
        let id = t.named_on_battlefield(plots)[0];
        assert_eq!(offered(&mut t, id), payable, "{creature}");
        let r = t.activate(P0, id, 0, &[]);
        assert_eq!(r.is_ok(), payable, "{creature}");
        t.resolve_all();
        let saprolings = t.named_on_battlefield("Saproling Token").len();
        assert_eq!(saprolings, usize::from(payable), "{creature}");
        assert_eq!(t.g.exile.len(), saprolings, "{creature}");
    }
}

/// So may the card of a land that its own mana ability sacrifices as it makes the mana: Hickory
/// Woodlot ("{T}, Remove a depletion counter from this land: Add {G}{G}. If there are no
/// depletion counters on this land, sacrifice it.") and Gemstone Mine with their last counter, not
/// with two.
#[test]
fn a_land_its_own_mana_ability_sacrifices_is_the_card_exiled() {
    cr!("601.2g", "601.2h", "602.2b", "605.3a");
    interp!("default-cost-helpers");
    for (land, kind, mana, other) in [
        ("Hickory Woodlot", "depletion", "{G}{G}", "{G}{G}{G}"),
        ("Gemstone Mine", "mining", "{U}", "{2}"),
    ] {
        supported(land);
        for (mana, counters, payable) in [(mana, 1, true), (mana, 2, false), (other, 1, false)] {
            let cost = format!("{mana}, Exile a land card from your graveyard");
            let what = format!("{cost}, {land} with {counters}");
            let (mut t, test) = shrine(&cost, &[land], &[]);
            let id = t.named_on_battlefield(land)[0];
            t.g.obj_mut(id).counters.insert(kind.into(), counters);
            assert_eq!(offered(&mut t, test), payable, "{what}");
            let r = t.activate(P0, test, 0, &[]);
            assert_eq!(r.is_ok(), payable, "{what}");
            assert_eq!(t.zone(id) == Zone::Exile, payable, "{what}");
        }
    }
}
