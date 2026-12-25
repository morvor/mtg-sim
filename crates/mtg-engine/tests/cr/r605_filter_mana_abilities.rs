//! CR 605.3a, 601.2g: a mana ability that costs mana (a filter, such as a Signet's
//! "{1}, {T}: Add {B}{G}") may be activated while paying a cost, its own cost paid first
//! with other mana. The automatic payment plans one such ability when a cost can't be
//! paid without it (or several: `engine_fixes_dec23_6.rs`). What it makes is what it makes once
//! its cost is paid: it may count what that cost takes (devotion, artifacts, Swamps). (Found by
//! the review of item engine-fixes-dec23, which paid random costs on random boards: until then
//! such a payment was planned and then failed; the filter's cost took the first sources there
//! were, even if the rest of the cost needed them, and mana left over from it wasn't counted.)

use crate::r601_audit_common::can_cast;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::mana::{ManaCost, ManaType, SpendContext};
use mtg_engine::mana_abilities::{pay_mana, plan_payment};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether P0 can pay `cost` (a planned payment), and whether the payment is then made, on a
/// copy of the game: both must agree.
fn payable(t: &TestGame, cost: &str) -> bool {
    let c = ManaCost::parse(cost).unwrap();
    let spend = SpendContext::default();
    let planned = plan_payment(&t.g, P0, &c, &spend, None).is_some();
    let paid = pay_mana(&mut t.g.clone(), P0, &c, &spend, None).is_some();
    assert_eq!(planned, paid, "{cost}: planned {planned}, paid {paid}");
    planned
}

fn check(t: &TestGame, yes: &[&str], no: &[&str]) {
    for c in yes {
        assert!(payable(t, c), "{c} should be payable");
    }
    for c in no {
        assert!(!payable(t, c), "{c} shouldn't be payable");
    }
}

#[test]
fn a_signet_filters_a_forests_mana_to_cast_a_spell() {
    cr!("605.3a", "601.2g");
    let mut t = TestGame::new(2);
    let signet = t.battlefield(P0, "Golgari Signet");
    t.lands(P0, "Forest", 1);
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    assert!(t.obj_now(signet).tapped);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    // A Signet alone can't pay its own cost.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(t.cast(P0, bears).try_go().is_err());
    // Nor is {1}{G} paid with one Forest and a Signet when {2}{G} is needed.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    t.lands(P0, "Forest", 1);
    let giant = t.hand(P0, "Centaur Courser");
    assert!(t.cast(P0, giant).try_go().is_err());
}

#[test]
fn a_filters_cost_is_paid_with_other_sources_keeping_pool_mana_for_the_spell() {
    cr!("605.3a", "601.2g");
    // {R} already in the pool, a Forest and a Golgari Signet pay {B}{R}{G}: the Forest's
    // {G} pays the Signet's {1}, and the {R} in the pool stays for the spell.
    let mut t = TestGame::new(2);
    let signet = t.battlefield(P0, "Golgari Signet");
    let forest = t.lands(P0, "Forest", 1)[0];
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::R, 1);
    let thrinax = t.hand(P0, "Sprouting Thrinax");
    t.cast(P0, thrinax).go();
    assert!(t.obj_now(signet).tapped && t.obj_now(forest).tapped);
    assert!(t.g.player(P0).mana_pool.is_empty());
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Sprouting Thrinax").len(), 1);
}

/// What the rest of the cost needs isn't spent on the filter's own: with an Izzet Signet
/// ("{1}, {T}: Add {U}{R}."), Llanowar Elves and a land that makes {W} or {U}, the {1} comes
/// from the Elves for Mantis Rider ({U}{R}{W}), and from the land for Animar ({U}{R}{G}).
#[test]
fn a_filters_cost_is_paid_with_what_the_spell_doesnt_need() {
    cr!("605.3a", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    for spell in ["Mantis Rider", "Animar, Soul of Elements"] {
        for land in ["Azorius Guildgate", "Tundra"] {
            let mut t = TestGame::new(2);
            let permanents = [land, "Izzet Signet", "Llanowar Elves"].map(|n| t.battlefield(P0, n));
            let card = t.hand(P0, spell);
            t.cast(P0, card).go();
            assert!(permanents.iter().all(|p| t.obj_now(*p).tapped));
            t.resolve_all();
            assert_eq!(t.named_on_battlefield(spell).len(), 1);
        }
    }
    // The mana in the pool alike: {R}{G} there and the Signet pay for Goblin Flectomancer
    // ({U}{R}{R}), the {G} paying the {1}.
    for order in [["R", "G"], ["G", "R"]] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Izzet Signet");
        for ty in order {
            let ty = if ty == "R" { ManaType::R } else { ManaType::G };
            t.g.player_mut(P0).mana_pool.add_type(ty, 1);
        }
        let goblin = t.hand(P0, "Goblin Flectomancer");
        t.cast(P0, goblin).go();
        assert!(t.g.player(P0).mana_pool.is_empty());
    }
    // Celestial Prism ("{2}, {T}: Add one mana of any color.") for Goblin Electromancer
    // ({U}{R}): the {2} from the other two, not from the Island.
    let mut t = TestGame::new(2);
    let permanents =
        ["Island", "Celestial Prism", "Forest", "Llanowar Elves"].map(|n| t.battlefield(P0, n));
    let goblin = t.hand(P0, "Goblin Electromancer");
    t.cast(P0, goblin).go();
    assert!(permanents.iter().all(|p| t.obj_now(*p).tapped));
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Goblin Electromancer").len(), 1);
}

#[test]
fn a_filters_cost_is_paid_with_what_the_rest_of_the_cost_doesnt_need() {
    cr!("601.2g", "605.3a", "118.3");
    // Forest and Swamp are alike to Izzet Signet's {1}, but {G}{U}{R} needs the Forest.
    for (first, second) in [("Forest", "Swamp"), ("Swamp", "Forest")] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Izzet Signet");
        t.lands(P0, first, 1);
        t.lands(P0, second, 1);
        check(
            &t,
            &["{G}{U}{R}", "{B}{U}{R}"],
            &["{B}{G}{U}", "{1}{G}{U}{R}"],
        );
        let knuckleblade = t.hand(P0, "Savage Knuckleblade");
        t.cast(P0, knuckleblade).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Savage Knuckleblade").len(), 1);
    }
    // With a Mountain too, the Signet's {1} comes from the Swamp or the Mountain.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Izzet Signet");
    for land in ["Forest", "Swamp", "Mountain"] {
        t.lands(P0, land, 1);
    }
    check(
        &t,
        &["{1}{G}{U}{R}", "{G}{B}{U}{R}", "{G}{U}{R}{R}"],
        &["{G}{U}{U}{R}", "{2}{G}{U}{R}"],
    );
    // Rakdos Carnarium makes {B}{R}: its {R} pays the {1}, as {U}{B}{R} needs its {B}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Izzet Signet");
    t.battlefield(P0, "Rakdos Carnarium");
    check(
        &t,
        &["{U}{B}{R}", "{U}{R}{R}"],
        &["{U}{B}{B}", "{U}{B}{R}{R}"],
    );
    let specter = t.hand(P0, "Sedraxis Specter");
    t.cast(P0, specter).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Sedraxis Specter").len(), 1);
    // {R} in the pool pays the {1} if the rest needs the Forest, not if it needs {R}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Izzet Signet");
    t.lands(P0, "Forest", 1);
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::R, 1);
    check(&t, &["{G}{U}{R}", "{R}{U}{R}"], &["{G}{R}{U}{R}"]);
    // Of {G} and {W} in the pool, Golgari Signet's {1} takes the one the rest doesn't need.
    for pool in [[ManaType::G, ManaType::W], [ManaType::W, ManaType::G]] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Golgari Signet");
        for ty in pool {
            t.g.players[P0.idx()].mana_pool.add_type(ty, 1);
        }
        check(&t, &["{G}{B}{G}", "{W}{B}{G}"], &["{G}{W}{B}{G}"]);
    }
}

#[test]
fn mana_left_from_a_filters_cost_pays_for_the_rest() {
    cr!("601.2g", "605.3a", "118.3a");
    // Thran Dynamo ("{T}: Add {C}{C}{C}.") pays Golgari Signet's {1} and leaves {C}{C}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    t.battlefield(P0, "Thran Dynamo");
    check(&t, &["{2}{B}{G}", "{C}{C}{B}"], &["{3}{B}{G}", "{B}{B}"]);
    // Lake of the Dead: "{T}, Sacrifice a Swamp: Add {B}{B}{B}{B}." pays Cabal Coffers' {2},
    // leaving {B}{B}; Cabal Coffers ("{2}, {T}: Add {B} for each Swamp you control.") then
    // counts two Swamps, not three.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Cabal Coffers");
    t.battlefield(P0, "Lake of the Dead");
    for swamp in t.lands(P0, "Swamp", 3) {
        t.g.objects[swamp.0 as usize].tapped = true;
    }
    check(&t, &["{B}{B}{B}{B}"], &["{B}{B}{B}{B}{B}"]);
    // Mana Reflection: a Plains makes {W}{W}, one of them pays Mystic Gate's {W/U}, and its
    // {W}{U} is {W}{W}{U}{U}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mana Reflection");
    t.battlefield(P0, "Mystic Gate");
    t.lands(P0, "Plains", 1);
    check(
        &t,
        &["{W}{W}{W}{U}{U}", "{W}{W}{W}{W}{W}", "{W}{U}{U}{U}{U}"],
        &["{W}{W}{W}{W}{U}", "{U}{U}{U}{U}{U}", "{2}{W}{W}{U}{U}"],
    );
    // Two sources pay Guild Globe's {2} ("{2}, {T}, Sacrifice this artifact: Add two mana of
    // different colors.") and each leaves some: Simic Growth Chamber's {G} or {U}, and one {C}
    // of Ashnod's Altar's.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Guild Globe");
    t.battlefield(P0, "Simic Growth Chamber");
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Memnite");
    check(
        &t,
        &[
            "{U}{R}{G}{C}",
            "{W}{B}{G}{C}",
            "{W}{B}{G}{U}",
            "{W}{B}{C}{C}",
        ],
        &["{U}{R}{G}{C}{C}", "{W}{W}{G}{C}"],
    );
    // Priest of Yawgmoth ("{T}, Sacrifice an artifact: Add an amount of {B} equal to the
    // sacrificed artifact's mana value.") pays Izzet Signet's {1} with Bottle Gnomes' {B}{B}{B},
    // and leaves {B}{B}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Izzet Signet");
    t.battlefield(P0, "Priest of Yawgmoth");
    t.battlefield(P0, "Bottle Gnomes");
    check(&t, &["{B}{B}{U}{R}"], &["{B}{B}{B}{U}{R}", "{B}{B}{U}{U}"]);
}

#[test]
fn a_filter_may_be_sacrificed_once_its_mana_is_made() {
    cr!("601.2g", "605.3a", "605.3b", "118.3");
    // Two Forests pay Celestial Prism's {2} ("{2}, {T}: Add one mana of any color."), and then
    // Priest of Yawgmoth sacrifices it (mana value 3) for {B}{B}{B}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Priest of Yawgmoth");
    let prism = t.battlefield(P0, "Celestial Prism");
    t.lands(P0, "Forest", 2);
    check(
        &t,
        &["{R}{B}{B}{B}", "{B}{B}{B}{B}", "{G}{G}{B}{B}{B}"],
        &["{G}{R}{B}{B}{B}", "{R}{R}{B}{B}"],
    );
    let obliterator = t.hand(P0, "Phyrexian Obliterator");
    t.cast(P0, obliterator).go();
    assert!(!t.on_battlefield(prism));
}

#[test]
fn mana_only_for_some_spells_doesnt_pay_a_filters_cost() {
    cr!("106.6", "601.2g", "605.3a");
    // Ancient Ziggurat: "{T}: Add one mana of any color. Spend this mana only to cast a creature
    // spell." It pays for Putrid Leech ({B}{G}), but not Golgari Signet's {1}.
    let castable = |t: &mut TestGame, card: ObjectId| {
        let acts = t.g.legal_actions(P0);
        acts.iter()
            .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
    };
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    t.battlefield(P0, "Ancient Ziggurat");
    let leech = t.hand(P0, "Putrid Leech");
    assert!(!castable(&mut t, leech));
    // With a Forest for the Signet's {1}, it pays the {U} of Leovold ({B}{G}{U}).
    t.lands(P0, "Forest", 1);
    let leovold = t.hand(P0, "Leovold, Emissary of Trest");
    assert!(castable(&mut t, leech) && castable(&mut t, leovold));
    t.cast(P0, leovold).go();
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Leovold, Emissary of Trest").len(),
        1
    );
}

/// Mana for artifacts only pays for an artifact's mana ability, as for any other (CR 106.6): Dalakos,
/// Crafter of Wonders ("{T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate
/// abilities of artifacts.") pays for Izzet Signet's {1}, and what's left of it for Golgari Signet's.
/// Before the review of property-tests-3's merge the payment was planned as if it didn't, so
/// that Goblin Electromancer ({U}{R}) wasn't offered, or its cast was reversed.
#[test]
fn mana_for_artifacts_only_pays_an_artifacts_mana_ability() {
    cr!("106.6", "601.2g", "602.2b", "605.3a");
    interp!("automatic-mana-payment");
    ruling!(
        "Dalakos, Crafter of Wonders",
        "to activate abilities of artifact cards that aren’t on the battlefield"
    );
    let goblin = "Goblin Electromancer";
    let castable = |t: &mut TestGame| {
        t.set_step(P0, Step::PrecombatMain);
        t.g.turn.priority = Some(P0);
        let card = t.hand(P0, goblin);
        let casts = |a: &Action| matches!(a, Action::Cast { card: c, .. } if *c == card);
        let offered = t.g.legal_actions(P0).iter().any(casts);
        assert_eq!(t.cast(P0, card).try_go().is_ok(), offered);
        offered
    };
    for maker in ["Dalakos, Crafter of Wonders", "Renowned Weaponsmith"] {
        // Shimmering Grotto ("{1}, {T}: Add one mana of any color.") is no artifact.
        for (filters, pays) in [
            (&["Izzet Signet"][..], true),
            (&["Terrarion"], true),
            (&["Prismatic Lens", "Prismatic Lens"], true),
            (&["Shimmering Grotto", "Shimmering Grotto"], false),
            (&[], false),
        ] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, maker);
            for f in filters {
                t.battlefield(P0, f);
            }
            assert_eq!(castable(&mut t), pays, "{maker} with {filters:?}");
        }
        // Nor does it pay for the ability of a card in the graveyard: Jack-o'-Lantern, "{1}, Exile
        // this card from your graveyard: Add one mana of any color."
        for (other, pays) in [("Grizzly Bears", false), ("Wastes", true)] {
            let mut t = TestGame::new(2);
            for c in [maker, "Island", other] {
                t.battlefield(P0, c);
            }
            t.graveyard(P0, "Jack-o'-Lantern");
            assert_eq!(castable(&mut t), pays, "{maker} with {other}");
        }
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dalakos, Crafter of Wonders");
    t.battlefield(P0, "Izzet Signet");
    t.battlefield(P0, "Golgari Signet");
    check(&t, &["{U}{R}{B}{G}"], &["{U}{R}{B}{G}{1}", "{C}"]);
}

/// Mana that may be spent as though it were of any color pays for a mana ability so too (CR
/// 609.4b), if that's what it may be spent on: with Agatha's Soul Cauldron ("You may spend mana as
/// though it were mana of any color to activate abilities of creatures you control.") a Forest's
/// {G} pays the {B} of Blood Celebrant's "{B}, Pay 1 life: Add one mana of any color.", but not
/// Graven Cairns' {B/R}. (Such a payment wasn't planned.)
#[test]
fn mana_spent_as_though_of_any_color_pays_a_creatures_mana_ability() {
    cr!("609.4b", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    for (cauldron, filter, pays) in [
        (true, "Blood Celebrant", true),
        (false, "Blood Celebrant", false),
        (true, "Graven Cairns", false),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 1);
        t.battlefield(P0, filter);
        if cauldron {
            t.battlefield(P0, "Agatha's Soul Cauldron");
        }
        assert_eq!(payable(&t, "{R}"), pays, "{filter}, {cauldron}");
        let bolt = t.hand(P0, "Lightning Bolt");
        assert_eq!(t.cast(P0, bolt).target(P1).try_go().is_ok(), pays);
        assert_eq!(t.life(P0), if pays { 19 } else { 20 });
    }
}

#[test]
fn what_pays_a_filters_cost_may_be_what_it_counts() {
    cr!("601.2g", "605.3a", "700.5", "118.3");
    ruling!(
        "Nykthos, Shrine to Nyx",
        "you count the number of mana symbols of that color among the mana costs of permanents you control as the ability resolves"
    );
    // Devotion to black: Blood Pet {B}, Vampire Nighthawk {1}{B}{B}. Blood Pet ("Sacrifice this
    // creature: Add {B}.") and a Lotus Petal pay Nykthos's {2}: then it makes only {B}{B}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Nykthos, Shrine to Nyx");
    let pet = t.battlefield(P0, "Blood Pet");
    let nighthawk = t.battlefield(P0, "Vampire Nighthawk");
    t.battlefield(P0, "Lotus Petal");
    check(&t, &["{B}{B}"], &["{B}{B}{B}"]);
    // With another Lotus Petal, the two Petals pay it, and Blood Pet is sacrificed after.
    let petal = t.battlefield(P0, "Lotus Petal");
    check(&t, &["{B}{B}{B}{B}"], &["{B}{B}{B}{B}{B}"]);
    let obliterator = t.hand(P0, "Phyrexian Obliterator");
    t.cast(P0, obliterator).go();
    assert!(t.on_battlefield(nighthawk));
    assert!(!t.on_battlefield(pet) && !t.on_battlefield(petal));
    // Uthros, Titanic Godcore: "12+ | {U}, {T}: Add {U} for each artifact you control." A
    // Lotus Petal that pays its {U} is one artifact less.
    let mut t = TestGame::new(2);
    let uthros = t.battlefield(P0, "Uthros, Titanic Godcore");
    t.g.objects[uthros.0 as usize].tapped = false;
    t.g.add_counters(Entity::Object(uthros), "charge", 12, None);
    t.battlefield(P0, "Lotus Petal");
    for _ in 0..3 {
        t.battlefield(P0, "Darksteel Relic");
    }
    t.settle();
    check(&t, &["{U}{U}{U}"], &["{U}{U}{U}{U}"]);
    // Lotus Bloom ("{T}, Sacrifice this artifact: Add three mana of any one color.") pays it as
    // well, and the rest of the cost with its other {U}{U}.
    let petal = t.named_on_battlefield("Lotus Petal")[0];
    t.g.sacrifice(petal, P0);
    t.battlefield(P0, "Lotus Bloom");
    t.settle();
    check(&t, &["{U}{U}{U}{U}{U}"], &["{U}{U}{U}{U}{U}{U}"]);
}

#[test]
fn what_is_left_once_a_filters_cost_is_paid_pays_for_the_rest() {
    cr!("601.2g", "605.3a", "700.5", "118.3");
    // Ashnod's Altar pays Nykthos's {2} with one of two Vampire Nighthawks ({1}{B}{B}), which
    // leaves a devotion to black of two, and then sacrifices the other for {C}{C}.
    let mut t = TestGame::new(2);
    for c in ["Nykthos, Shrine to Nyx", "Ashnod's Altar"] {
        t.battlefield(P0, c);
    }
    for _ in 0..2 {
        t.battlefield(P0, "Vampire Nighthawk");
    }
    check(&t, &["{2}{B}{B}"], &["{3}{B}{B}", "{B}{B}{B}"]);
    // Phyrexian Altar ("Sacrifice a creature: Add one mana of any color.") can sacrifice one of
    // them instead, but there's no third: Mana Confluence makes the rest.
    t.battlefield(P0, "Phyrexian Altar");
    t.battlefield(P0, "Mana Confluence");
    check(
        &t,
        &["{3}{B}{B}", "{B}{B}{B}{B}"],
        &["{4}{B}{B}", "{1}{B}{B}{B}{B}"],
    );
}

#[test]
fn a_filter_is_planned_with_what_it_makes_once_its_cost_is_paid() {
    cr!("601.2g", "605.3a", "700.5", "107.4e");
    interp!("automatic-mana-payment");
    let with = |names: &[&str]| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Nykthos, Shrine to Nyx");
        for n in names {
            let c = t.battlefield(P0, n);
            t.g.objects[c.0 as usize].summoning_sick = false;
        }
        t
    };
    // Reckless Barbarian ("Sacrifice this creature: Add {R}{R}.", {1}{R}) pays Nykthos's {2},
    // which then makes {B}{B} for Basal Thrull ("{T}, Sacrifice this creature: Add {B}{B}.",
    // {B}{B}). The payment can do without the Barbarian, though Nykthos would count it for {R}.
    for names in [
        ["Basal Thrull", "Reckless Barbarian"],
        ["Reckless Barbarian", "Basal Thrull"],
    ] {
        let t = with(&names);
        check(
            &t,
            &["{B}{B}{B/R}{B}", "{B}{B}{B}{B}"],
            &["{B}{B}{B}{R}", "{1}{B}{B}{B}{B}"],
        );
    }
    // Blood Vassal ({2}{B}) and Tinder Wall ({G}, "Sacrifice this creature: Add {R}{R}.") each
    // pay {1} of it, and the rest of the cost with their other mana. Nykthos makes {B}{B} for
    // Vampire Nighthawk ({1}{B}{B}), not the {B}{B}{B} it would with the Vassal there.
    let names = ["Blood Vassal", "Tinder Wall", "Vampire Nighthawk"];
    check(&with(&names), &["{B}{B}{B}{R}"], &["{B}{B}{B}{R}{R}"]);
    // One of two Blood Pets ({B}, "Sacrifice this creature: Add {B}.") and Tinder Wall pay it.
    let names = ["Blood Pet", "Blood Pet", "Tinder Wall", "Vampire Nighthawk"];
    check(&with(&names), &["{B}{B}{B}{B}{R}"], &["{B}{B}{B}{B}{R}{R}"]);
}

#[test]
fn the_cards_of_what_pays_a_filters_cost_may_be_exiled_for_the_rest() {
    cr!("601.2g", "601.2h", "605.3a", "700.5", "702.66a");
    interp!("default-cost-helpers");
    // Two Blood Pets pay Nykthos's {2}, and it makes {B}{B} for each Vampire Nighthawk. Their
    // cards are then in the graveyard: Tasigur, the Golden Fang ({5}{B}) has delve, and Skaab
    // Goliath ({5}{U}) exiles two creature cards as an additional cost.
    for (spell, land, enough) in [
        ("Tasigur, the Golden Fang", None, 2),
        ("Skaab Goliath", Some("Island"), 3),
    ] {
        for nighthawks in [enough - 1, enough] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Nykthos, Shrine to Nyx");
            let pets = [(); 2].map(|_| t.battlefield(P0, "Blood Pet"));
            for _ in 0..nighthawks {
                t.battlefield(P0, "Vampire Nighthawk");
            }
            if let Some(land) = land {
                t.battlefield(P0, land);
            }
            t.set_step(P0, Step::PrecombatMain);
            let card = t.hand(P0, spell);
            let cast = t.cast(P0, card).try_go().is_ok();
            assert_eq!(
                cast,
                nighthawks == enough,
                "{spell}, {nighthawks} Nighthawks"
            );
            if cast {
                let zone = |o: ObjectId| t.g.obj(t.g.current(o)).zone;
                assert_eq!(pets.map(zone), [Zone::Exile; 2], "{spell}");
                assert_eq!(
                    t.named_on_battlefield("Vampire Nighthawk").len(),
                    nighthawks
                );
            }
        }
    }
}

/// The card of a permanent whose mana pays for the first of two filters is in the graveyard as the
/// total cost is paid too, so what only that card pays for can be cast. It wasn't offered: with
/// several filters, only the cards of permanents sacrificed after the first of them were planned
/// with.
#[test]
fn the_card_of_what_pays_for_the_first_of_two_filters_may_be_exiled_too() {
    cr!("601.2g", "601.2h", "605.3a", "702.66a");
    interp!("default-cost-helpers");
    // Blood Pet ("Sacrifice this creature: Add {B}.") pays for Izzet Signet ("{1}, {T}: Add
    // {U}{R}."), whose {R} pays for Dimir Signet ("{1}, {T}: Add {U}{B}."): {U}{U}{B}. The Pet is
    // the creature card Stitched Drake ({1}{U}{U}) exiles as an additional cost, or one of three
    // cards exiled for the delve of Tasigur, the Golden Fang ({5}{B}).
    let castable = |spell: &str, permanents: &[&str], cards: usize| {
        let mut t = TestGame::new(2);
        let pet = t.battlefield(P0, "Blood Pet");
        for c in permanents {
            t.battlefield(P0, c);
        }
        for _ in 0..cards {
            t.graveyard(P0, "Forest");
        }
        t.set_step(P0, Step::PrecombatMain);
        let card = t.hand(P0, spell);
        let offered = can_cast(&mut t, P0, card, CastMethod::Normal);
        let cast = t.cast(P0, card).try_go().is_ok();
        assert_eq!(offered, cast, "{spell}, {permanents:?}, {cards} cards");
        if cast {
            assert_eq!(t.g.obj(t.g.current(pet)).zone, Zone::Exile, "{spell}");
        }
        cast
    };
    let signets = ["Izzet Signet", "Dimir Signet"];
    assert!(castable("Stitched Drake", &signets, 0));
    assert!(!castable("Stitched Drake", &signets[..1], 0));
    assert!(castable("Tasigur, the Golden Fang", &signets, 2));
    assert!(!castable("Tasigur, the Golden Fang", &signets, 1));
}

/// The mana for a symbol that life could pay is planned for where there's too little life, also with
/// two filters: K'rrik, Son of Yawgmoth ("For each {B} in a cost, you may pay 2 life rather than pay
/// that mana.") and Tasigur, the Golden Fang ({5}{B}, delve) with Reckless Barbarian ("Sacrifice this
/// creature: Add {R}{R}."), an Island and two Signets. That's five mana, Dimir Signet's {B} among
/// them, and the Barbarian's card. With 1 life it wasn't offered: the {B} was left to K'rrik.
#[test]
fn a_symbol_that_life_could_pay_is_paid_with_two_filters_mana_if_theres_too_little_life() {
    cr!("119.4", "601.2g", "601.2h", "605.3a", "702.66a");
    interp!("automatic-mana-payment");
    // (How many cards are exiled, if it can be cast.)
    for (life, signets, exiled) in [
        (1, ["Izzet Signet", "Dimir Signet"], Some(1)),
        // Nothing makes {B}: only life pays for it.
        (1, ["Izzet Signet", "Boros Signet"], None),
        (3, ["Izzet Signet", "Boros Signet"], Some(0)),
    ] {
        let mut t = TestGame::new(2);
        for c in ["K'rrik, Son of Yawgmoth", "Reckless Barbarian", "Island"] {
            t.battlefield(P0, c);
        }
        for c in signets {
            t.battlefield(P0, c);
        }
        t.g.players[P0.idx()].life = life;
        t.set_step(P0, Step::PrecombatMain);
        let tasigur = t.hand(P0, "Tasigur, the Golden Fang");
        let case = format!("{life} life, {signets:?}");
        let offered = can_cast(&mut t, P0, tasigur, CastMethod::Normal);
        assert_eq!(offered, exiled.is_some(), "{case}");
        let cast = t.cast(P0, tasigur).try_go();
        assert_eq!(cast.ok().map(|_| t.g.exile.len()), exiled, "{case}");
    }
}

#[test]
fn what_paid_a_filters_cost_isnt_there_for_the_rest_of_the_cost() {
    cr!("118.3", "601.2g", "601.2h", "605.3a", "700.5");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Natural Order ({2}{G}{G}): "As an additional cost to cast this spell, sacrifice a green
    // creature." Tinder Wall pays Nykthos's {2}, which makes {G}{G}{G} for Asceticism
    // ({3}{G}{G}) and Wild Cantor ({R/G}, "Sacrifice this creature: Add one mana of any
    // color."). The Cantor is the only green creature left: Mana Confluence makes the rest.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Nykthos, Shrine to Nyx");
    let wall = t.battlefield(P0, "Tinder Wall");
    let cantor = t.battlefield(P0, "Wild Cantor");
    t.battlefield(P0, "Asceticism");
    let confluence = t.battlefield(P0, "Mana Confluence");
    t.set_step(P0, Step::PrecombatMain);
    let order = t.hand(P0, "Natural Order");
    t.cast(P0, order).go();
    assert!(!t.on_battlefield(wall) && !t.on_battlefield(cantor));
    assert!(t.obj_now(confluence).tapped);
    assert_eq!(t.life(P0), 19);
}

#[test]
fn what_a_mana_ability_counts_is_counted_before_its_sacrificed() {
    cr!("601.2g", "605.3a", "605.3b");
    // Tolarian Academy ("{T}: Add {U} for each artifact you control.") counts Chromatic Star
    // ("{1}, {T}, Sacrifice this artifact: Add one mana of any color.") if it's tapped first.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tolarian Academy");
    t.battlefield(P0, "Chromatic Star");
    t.battlefield(P0, "Darksteel Relic");
    t.lands(P0, "Island", 1);
    check(
        &t,
        &["{U}{U}{G}", "{1}{G}{U}"],
        &["{U}{U}{U}{G}", "{U}{G}{G}"],
    );
    // As it counts a Lotus Petal that pays for Golgari Signet.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tolarian Academy");
    t.battlefield(P0, "Golgari Signet");
    t.battlefield(P0, "Lotus Petal");
    check(&t, &["{U}{U}{B}{G}"], &["{U}{U}{U}{B}{G}"]);
    let leovold = t.hand(P0, "Leovold, Emissary of Trest");
    t.cast(P0, leovold).go();
}

#[test]
fn what_a_filter_counts_isnt_used_up_before_it() {
    cr!("601.2g", "605.3a", "605.3b");
    let counters = |t: &mut TestGame, o: ObjectId, kind: &str, n: u32| {
        t.g.objects[o.0 as usize].counters.clear();
        t.g.add_counters(Entity::Object(o), kind, n, None);
        t.g.objects[o.0 as usize].tapped = false;
        t.settle();
    };
    // Peat Bog: "{T}, Remove a depletion counter from this land: Add {B}{B}. If there are no
    // depletion counters on this land, sacrifice it." It's a Swamp with Urborg ("Each land is
    // a Swamp in addition to its other land types."), so Cabal Coffers counts it unless its
    // last counter paid the {2}.
    for (left, most) in [(2, 5), (1, 4)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Urborg, Tomb of Yawgmoth");
        let bog = t.battlefield(P0, "Peat Bog");
        t.battlefield(P0, "Cabal Coffers");
        for swamp in t.lands(P0, "Swamp", 2) {
            t.g.objects[swamp.0 as usize].tapped = true;
        }
        counters(&mut t, bog, "depletion", left);
        let urborg = t.named_on_battlefield("Urborg, Tomb of Yawgmoth")[0];
        t.g.objects[urborg.0 as usize].tapped = true;
        let black = |n| "{B}".repeat(n);
        check(&t, &[&black(most)], &[&black(most + 1)]);
        // With another land for the {2}, Peat Bog is tapped after Coffers has counted it.
        t.battlefield(P0, "Ancient Tomb");
        t.settle();
        check(&t, &[&black(6 + 2)], &[&black(6 + 3)]);
    }
    // Workhorse: "Remove a +1/+1 counter from this creature: Add {C}." Selvala ("{G}, {T}: Add
    // X mana in any combination of colors, where X is the greatest power among creatures you
    // control.") counts its power before that.
    let mut t = TestGame::new(2);
    let horse = t.enter(P0, "Workhorse");
    assert_eq!(t.g.obj(horse).power(), 4);
    t.battlefield(P0, "Selvala, Heart of the Wilds");
    t.lands(P0, "Forest", 1);
    check(
        &t,
        &["{C}{C}{W}{U}{B}{R}", "{C}{C}{C}{C}{W}{U}{B}{R}"],
        &["{C}{W}{U}{B}{R}{G}", "{5}{W}{U}{B}{R}"],
    );
}

#[test]
fn a_creature_sacrificed_for_a_filters_cost_is_one_it_can_do_without() {
    cr!("601.2g", "605.3a", "700.5");
    interp!("automatic-mana-payment");
    // Devotion to green: Elvish Warrior {G}{G}, Leatherback Baloth {G}{G}{G}. Ashnod's Altar
    // ("Sacrifice a creature: Add {C}{C}.") pays Nykthos's {2} with a Memnite.
    let board = || {
        let mut t = TestGame::new(2);
        let warrior = t.battlefield(P0, "Elvish Warrior");
        let baloth = t.battlefield(P0, "Leatherback Baloth");
        let memnites = [t.battlefield(P0, "Memnite"), t.battlefield(P0, "Memnite")];
        t.battlefield(P0, "Nykthos, Shrine to Nyx");
        t.battlefield(P0, "Ashnod's Altar");
        (t, warrior, baloth, memnites)
    };
    // The creatures offered as the cost is paid.
    let offered = |t: &TestGame| -> Vec<Entity> {
        let asked = t.asked();
        let sacrifices = asked.iter().filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt.contains("sacrifice") => Some(candidates.clone()),
            _ => None,
        });
        sacrifices.last().unwrap_or_default()
    };
    // {G}{G}{G}{G}{G} needs all the devotion there is: a Memnite, whichever the player chooses.
    let (mut t, warrior, baloth, memnites) = board();
    check(&t, &["{G}{G}{G}{G}{G}"], &["{G}{G}{G}{G}{G}{G}"]);
    t.answer_choose(P0, &[Entity::Object(memnites[1])]);
    let gigantosaurus = t.hand(P0, "Gigantosaurus");
    t.cast(P0, gigantosaurus).go();
    assert_eq!(offered(&t), memnites.map(Entity::Object));
    assert!(t.on_battlefield(warrior) && t.on_battlefield(baloth));
    assert!(t.on_battlefield(memnites[0]) && !t.on_battlefield(memnites[1]));
    // {G}{G}{G} can do without Elvish Warrior too, not without Leatherback Baloth.
    let (mut t, warrior, baloth, memnites) = board();
    let other = t.hand(P0, "Leatherback Baloth");
    t.answer_choose(P0, &[Entity::Object(warrior)]);
    t.cast(P0, other).go();
    let can: Vec<Entity> = [warrior, memnites[0], memnites[1]]
        .map(Entity::Object)
        .to_vec();
    assert_eq!(offered(&t), can);
    assert!(!t.on_battlefield(warrior) && t.on_battlefield(baloth));
    // None is sacrificed if something else pays it: Mana Confluence, for 1 life, pays Izzet
    // Signet's {1}, not Blood Pet ("Sacrifice this creature: Add {B}.").
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Izzet Signet");
    let pet = t.battlefield(P0, "Blood Pet");
    let confluence = t.battlefield(P0, "Mana Confluence");
    let mage = t.hand(P0, "Stormchaser Mage");
    t.cast(P0, mage).go();
    assert!(t.on_battlefield(pet) && t.obj_now(confluence).tapped);
}

#[test]
fn a_mana_ability_that_pays_a_filters_cost_may_be_activated_again() {
    cr!("601.2g", "605.3a", "118.3");
    // Ashnod's Altar pays Golgari Signet's {1} with one Memnite, leaving {C}, and {C}{C} of
    // the rest with another.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    t.battlefield(P0, "Ashnod's Altar");
    t.battlefield(P0, "Memnite");
    check(&t, &["{1}{B}{G}"], &["{2}{B}{G}"]);
    t.battlefield(P0, "Memnite");
    check(&t, &["{3}{B}{G}"], &["{4}{B}{G}"]);
}

#[test]
fn life_paid_for_a_filters_cost_is_gone_for_the_rest() {
    cr!("601.2g", "118.3", "119.4");
    // Mana Confluence: "{T}, Pay 1 life: Add one mana of any color." One pays Golgari
    // Signet's {1}, the others the {U}{U}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    for _ in 0..3 {
        t.battlefield(P0, "Mana Confluence");
    }
    t.g.players[P0.idx()].life = 3;
    check(&t, &["{B}{G}{U}{U}"], &[]);
    t.g.players[P0.idx()].life = 2;
    check(&t, &["{B}{G}{U}"], &["{B}{G}{U}{U}"]);
}

#[test]
fn life_is_paid_before_a_mana_ability_deals_damage() {
    cr!("119.4", "118.3", "601.2g");
    // Ancient Tomb: "{T}: Add {C}{C}. This land deals 2 damage to you." At 2 life, Mana
    // Confluence's 1 life must be paid before that, whichever land the player got first, and
    // whether it's for a cost or for a mana ability's.
    for (first, second) in [
        ("Ancient Tomb", "Mana Confluence"),
        ("Mana Confluence", "Ancient Tomb"),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, first);
        t.battlefield(P0, second);
        t.battlefield(P0, "Golgari Signet");
        for life in [1, 2, 3] {
            t.g.players[P0.idx()].life = life;
            check(
                &t,
                &["{C}{C}{W}", "{C}{C}{B}{G}", "{C}{B}{G}"],
                &["{C}{C}{B}{G}{G}", "{C}{C}{W}{B}"],
            );
        }
    }
    // Caves of Koilos ("{T}: Add {W} or {B}. This land deals 1 damage to you.") pays the {B} of
    // Blood Celebrant ("{B}, Pay 1 life: Add one mana of any color."), and the damage comes first.
    for life in 1..=3 {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Caves of Koilos");
        t.battlefield(P0, "Blood Celebrant");
        t.g.players[P0.idx()].life = life;
        assert_eq!(payable(&t, "{U}"), life > 1, "{life} life");
    }
}

#[test]
fn each_mana_ability_that_costs_mana_is_tried() {
    cr!("601.2g", "605.3a");
    // Nykthos's mana can be of four colors (Breya, Etherium Shaper: {W}{U}{B}{R}), and that of
    // the Interplanar Beacons ("{1}, {T}: Add two mana of different colors. Spend this mana
    // only to cast planeswalker spells.") of any two: only Prismatic Lens ("{1}, {T}: Add one
    // mana of any color.") makes {G} for anything.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Breya, Etherium Shaper");
    t.battlefield(P0, "Nykthos, Shrine to Nyx");
    t.battlefield(P0, "Interplanar Beacon");
    t.battlefield(P0, "Interplanar Beacon");
    t.battlefield(P0, "Prismatic Lens");
    t.lands(P0, "Wastes", 1);
    check(&t, &["{G}", "{2}{G}"], &["{G}{G}"]);
}

#[test]
fn several_filters_make_the_colors_of_monocolored_hybrid_symbols() {
    cr!("107.4e", "601.2g", "605.3a");
    ruling!(
        "Beseech the Queen",
        "you can choose a different way to pay for each symbol"
    );
    // Beseech the Queen ({2/B}{2/B}{2/B}) with two Chromatic Stars ("{1}, {T}, Sacrifice this
    // artifact: Add one mana of any color.") and four Islands: two of those for {B}{B}, and {2}.
    // Reaper King ({2/W}{2/U}{2/B}{2/R}{2/G}) with three Stars and six Islands.
    for (card, stars, islands) in [("Beseech the Queen", 2, 4), ("Reaper King", 3, 6)] {
        for enough in [false, true] {
            let mut t = TestGame::new(2);
            for _ in 0..stars {
                t.battlefield(P0, "Chromatic Star");
            }
            t.lands(P0, "Island", islands - usize::from(!enough));
            let card = t.hand(P0, card);
            t.set_step(P0, Step::PrecombatMain);
            assert_eq!(can_cast(&mut t, P0, card, CastMethod::Normal), enough);
            assert_eq!(t.cast(P0, card).try_go().is_ok(), enough);
        }
    }
    // Any number of them. An Island pays for {2/U}, and two do for one of the others, as one does
    // with a Star: each Star used saves an Island.
    for (cost, blue, others) in [
        ("{2/B}", 0, 1),
        ("{2/B}{2/B}{2/B}", 0, 3),
        ("{2/U}{2/B}{2/R}", 1, 2),
        ("{2/W}{2/U}{2/B}{2/R}{2/G}", 1, 4),
    ] {
        for stars in 0..=3 {
            let mut t = TestGame::new(2);
            for _ in 0..stars {
                t.battlefield(P0, "Chromatic Star");
            }
            for islands in 1..=blue + 2 * others {
                t.lands(P0, "Island", 1);
                let enough = islands + islands.min(stars).min(others) >= blue + 2 * others;
                let with = format!("{cost} with {stars} Stars and {islands} Islands");
                assert_eq!(payable(&t, cost), enough, "{with}");
            }
        }
    }
}
