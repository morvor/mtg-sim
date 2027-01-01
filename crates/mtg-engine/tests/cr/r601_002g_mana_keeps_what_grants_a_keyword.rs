//! CR 601.2g-h, 611.3b: a spell that pays part of its total cost with delve, convoke or
//! improvise must still have it as that cost is paid, after the mana abilities are activated.
//! The automatic payment doesn't sacrifice the permanent that gives it the keyword for mana
//! another one could make (found by the review of item diff-triage-1's delve comparison,
//! `r702_066a_delve_on_small_boards.rs`).

use crate::r601_audit_common::*;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn another_creature_is_sacrificed_for_a_spell_teval_gives_delve() {
    cr!("601.2g", "601.2h", "702.66a");
    interp!("automatic-mana-payment");
    supported("Teval, Arbiter of Virtue");
    // Shivan Dragon ({4}{R}{R}) with "Spells you cast have delve.": two cards exiled, two
    // Mountains, and Ashnod's Altar ("Sacrifice a creature: Add {C}{C}.") for the rest.
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 2);
    t.battlefield(P0, "Ashnod's Altar");
    let teval = t.battlefield(P0, "Teval, Arbiter of Virtue");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let cards = [(); 2].map(|_| t.graveyard(P0, "Hill Giant"));
    t.set_step(P0, Step::PrecombatMain);
    let dragon = t.hand(P0, "Shivan Dragon");
    let spell = t.cast(P0, dragon).go();
    assert!(t.on_battlefield(teval) && !t.on_battlefield(bears));
    assert!(cards.iter().all(|c| t.obj_now(*c).zone == Zone::Exile));
    assert_eq!(mana_spent(&t, spell), 4);
}

#[test]
fn another_creature_is_sacrificed_for_a_spell_chief_engineer_gives_convoke() {
    cr!("601.2g", "601.2h", "702.51a");
    interp!("automatic-mana-payment");
    interp!("default-cost-helpers", "helpers-pay-before-a-treasure");
    ruling!(
        "Dazzling Theater // Prop Room",
        "If you sacrifice Dazzling Theater while casting a creature spell (to activate a mana ability, for example), the spell won't have convoke when you pay its costs unless it has convoke some other way."
    );
    supported("Chief Engineer");
    // Sharding Sphinx ({4}{U}{U}) with "Artifact spells you cast have convoke.": two Fugitive
    // Wizards are tapped for {U}{U}, the Engineer and one Bear for {2}, and Ashnod's Altar makes
    // the rest with the other Bear: one creature sacrificed rather than two (register
    // `default-cost-helpers`).
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ashnod's Altar");
    let wizards = [(); 2].map(|_| t.battlefield(P0, "Fugitive Wizard"));
    let engineer = t.battlefield(P0, "Chief Engineer");
    let bears = [(); 2].map(|_| t.battlefield(P0, "Grizzly Bears"));
    t.set_step(P0, Step::PrecombatMain);
    let sphinx = t.hand(P0, "Sharding Sphinx");
    t.cast(P0, sphinx).go();
    assert!(wizards.iter().all(|w| is_tapped(&t, *w)));
    assert!(t.on_battlefield(engineer));
    let left = bears.iter().filter(|b| t.on_battlefield(**b));
    assert_eq!(left.map(|b| is_tapped(&t, *b)).collect::<Vec<_>>(), [true]);
    // The ruling's case: Dazzling Theater ("Creature spells you cast have convoke."), a tapped
    // creature with Opalescence. Horned Turtle ({2}{U}) can't be cast with the Theater
    // sacrificed for {C}{C} and the Wizard tapped for {U}, since the spell no longer has
    // convoke by then. With the Bears to sacrifice instead, it can.
    supported("Dazzling Theater // Prop Room");
    for with_bears in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ashnod's Altar");
        let theater = t.battlefield(P0, "Dazzling Theater // Prop Room");
        assert!(mtg_engine::rooms::unlock(&mut t.g, theater, 0, P0));
        t.battlefield(P0, "Opalescence");
        let wizard = t.battlefield(P0, "Fugitive Wizard");
        if with_bears {
            t.battlefield(P0, "Grizzly Bears");
        }
        t.set_step(P0, Step::PrecombatMain);
        assert!(t.obj_now(theater).is_creature() && t.g.tap(theater));
        let turtle = t.hand(P0, "Horned Turtle");
        assert_eq!(t.cast(P0, turtle).try_go().is_ok(), with_bears);
        assert!(t.on_battlefield(theater));
        assert_eq!(is_tapped(&t, wizard), with_bears);
        assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
    }
}

#[test]
fn a_creature_that_gives_convoke_is_tapped_rather_than_sacrificed() {
    cr!("601.2g", "601.2h", "702.51a");
    interp!("default-cost-helpers");
    supported("Fallaji Wayfarer");
    // Siege Rhino ({1}{W}{B}{G}) with "Multicolored spells you cast have convoke.": the
    // lands pay {W}{B} and the Bears {G}. Ashnod's Altar can't sacrifice the Wayfarer for the
    // {1}, so it convokes too.
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 1);
    t.lands(P0, "Swamp", 1);
    t.battlefield(P0, "Ashnod's Altar");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let wayfarer = t.battlefield(P0, "Fallaji Wayfarer");
    t.set_step(P0, Step::PrecombatMain);
    let rhino = t.hand(P0, "Siege Rhino");
    t.cast(P0, rhino).go();
    assert!(is_tapped(&t, bears) && is_tapped(&t, wayfarer));
}

#[test]
fn the_artifact_that_gives_improvise_is_tapped_and_another_one_sacrificed() {
    cr!("601.2g", "601.2h", "702.126a");
    interp!("default-cost-helpers");
    ruling!(
        "Inspiring Statuary",
        "if you sacrifice an artifact to activate a mana ability while casting a spell with improvise, that artifact won't be on the battlefield when you pay the spell's costs, so you won't be able to tap it for improvise."
    );
    supported("Inspiring Statuary");
    supported("Krark-Clan Stoker");
    // Air Elemental ({3}{U}{U}) with "Nonartifact spells you cast have improvise.": two
    // Islands, {R}{R} from Krark-Clan Stoker ("{T}, Sacrifice an artifact: Add {R}{R}.") and
    // one artifact tapped. Only the Ornithopter can be sacrificed.
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 2);
    t.battlefield(P0, "Krark-Clan Stoker");
    let ornithopter = t.battlefield(P0, "Ornithopter");
    let statuary = t.battlefield(P0, "Inspiring Statuary");
    t.set_step(P0, Step::PrecombatMain);
    let elemental = t.hand(P0, "Air Elemental");
    let spell = t.cast(P0, elemental).go();
    assert!(!t.on_battlefield(ornithopter));
    assert!(t.on_battlefield(statuary) && is_tapped(&t, statuary));
    assert_eq!(mana_spent(&t, spell), 4);

    // Emrakul, the Aeons Torn ({15}): Krark-Clan Ironworks ("Sacrifice an artifact: Add
    // {C}{C}.") sacrifices the six other artifacts and itself, so only the Statuary is left to
    // tap (the first choice tried: these eight could be tapped in 255 ways).
    supported("Emrakul, the Aeons Torn");
    let mut t = TestGame::new(2);
    let others = [
        "Ornithopter",
        "Memnite",
        "Darksteel Relic",
        "Bone Saw",
        "Spellbook",
        "Tormod's Crypt",
        "Krark-Clan Ironworks",
    ];
    let others = others.map(|a| t.battlefield(P0, a));
    let statuary = t.battlefield(P0, "Inspiring Statuary");
    t.set_step(P0, Step::PrecombatMain);
    let emrakul = t.hand(P0, "Emrakul, the Aeons Torn");
    let spell = t.cast(P0, emrakul).go();
    assert!(!others.iter().any(|a| t.on_battlefield(*a)));
    assert!(is_tapped(&t, statuary));
    assert_eq!(mana_spent(&t, spell), 14);
}

#[test]
fn a_permanent_the_spell_doesnt_need_is_sacrificed() {
    cr!("601.2g", "601.2h", "702.51a", "702.66a");
    interp!("automatic-mana-payment");
    // Master of Etherium ({2}{U}, an artifact creature): one of two Chief Engineers is tapped
    // for {U}, the other one sacrificed to Ashnod's Altar. The spell still has convoke.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ashnod's Altar");
    let engineers = [(); 2].map(|_| t.battlefield(P0, "Chief Engineer"));
    t.set_step(P0, Step::PrecombatMain);
    let master = t.hand(P0, "Master of Etherium");
    t.cast(P0, master).go();
    let left: Vec<_> = engineers.iter().filter(|e| t.on_battlefield(**e)).collect();
    assert!(left.len() == 1 && is_tapped(&t, *left[0]));

    // Gurmag Angler ({6}{B}) has delve itself: Teval is sacrificed.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 1);
    t.battlefield(P0, "Ashnod's Altar");
    let teval = t.battlefield(P0, "Teval, Arbiter of Virtue");
    for _ in 0..4 {
        t.graveyard(P0, "Hill Giant");
    }
    t.set_step(P0, Step::PrecombatMain);
    let angler = t.hand(P0, "Gurmag Angler");
    let spell = t.cast(P0, angler).go();
    assert!(!t.on_battlefield(teval));
    assert_eq!(mana_spent(&t, spell), 3);
}

/// The parts of the total cost are paid in any order (CR 601.2h): what gives the spell the
/// keyword may be tapped for it, and then be what the spell's additional cost sacrifices.
#[test]
fn what_gives_the_keyword_is_tapped_and_then_sacrificed_for_the_spells_own_cost() {
    cr!("601.2g", "601.2h", "702.51a", "702.66a", "702.126a");
    ruling!(
        "Inspiring Statuary",
        "you may tap that permanent (if it's an artifact) for the spell's improvise ability before you sacrifice it to pay that cost."
    );
    // With lands for all but {1}: Costly Plunder ({1}{B}, "sacrifice an artifact or
    // creature") and "Nonartifact spells you cast have improvise."; Demon of Catastrophes
    // ({2}{B}{B}, "sacrifice a creature") and "Creature spells you cast have convoke.";
    // Altar's Reap ({1}{B}, "sacrifice a creature") and "Spells you cast have delve."
    let statuary = ("Inspiring Statuary", "Costly Plunder", 1);
    let eirdu = ("Eirdu, Carrier of Dawn", "Demon of Catastrophes", 3);
    let teval = ("Teval, Arbiter of Virtue", "Altar's Reap", 1);
    for ((giver, card, lands), others, by_default) in [
        (statuary, 0, true),
        (statuary, 1, true),
        (statuary, 1, false),
        (eirdu, 0, true),
        (eirdu, 1, true),
        (eirdu, 1, false),
        (teval, 0, true),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", lands);
        t.graveyard(P0, "Hill Giant");
        let giver = t.battlefield(P0, giver);
        for _ in 0..others {
            t.battlefield(P0, "Ornithopter");
        }
        t.set_step(P0, Step::PrecombatMain);
        let spell = t.hand(P0, card);
        assert!(can_cast(&mut t, P0, spell, CastMethod::Normal), "{card}");
        if !by_default {
            // Tapped for the {1}, and sacrificed.
            t.answer_choose(P0, &[Entity::Object(giver)]);
            t.answer_choose(P0, &[Entity::Object(giver)]);
        }
        let spell = t.cast(P0, spell).go();
        assert_eq!(mana_spent(&t, spell), lands, "{card}");
        assert!(by_default || !t.on_battlefield(giver), "{card}");
        let left = usize::from(t.on_battlefield(giver));
        let left = left + t.named_on_battlefield("Ornithopter").len();
        assert_eq!(left, others, "{card}");
    }
}
