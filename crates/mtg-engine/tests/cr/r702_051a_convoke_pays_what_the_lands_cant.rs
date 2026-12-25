//! CR 702.51a: which mana each creature tapped for convoke pays is its controller's choice,
//! so a spell is payable if some choice leaves a rest the lands can pay. Found by the
//! comparison with the clean-room costs reference (item diff-triage-1: costs-diff game seed
//! 8,000,738, records 7 and 12, Fallaji Wayfarer with Oakhame Ranger's {G/W} announced as
//! {W}: the Wayfarer paid the first symbol it could, and the lands couldn't pay the rest).

use crate::r601_audit_common::*;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Casts `spell` with the lands and the creatures named, by default or tapping all the
/// creatures, and says whether it was cast and how many creatures were tapped.
fn cast(lands: &[(&str, usize)], creatures: &[&str], spell: &str, all: bool) -> (bool, usize) {
    supported(spell);
    let mut t = TestGame::new(2);
    for (l, n) in lands {
        t.lands(P0, l, *n);
    }
    let cs: Vec<ObjectId> = creatures.iter().map(|c| t.battlefield(P0, c)).collect();
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, spell);
    let listed = can_cast(&mut t, P0, card, CastMethod::Normal);
    if all {
        let v: Vec<Entity> = cs.iter().map(|c| Entity::Object(*c)).collect();
        t.answer_choose(P0, &v);
    }
    let ok = t.cast_with(P0, card, &[]).is_ok();
    assert_eq!(listed, ok, "{spell}: listed as castable");
    let tapped = cs.iter().filter(|c| t.g.obj(**c).tapped).count();
    if ok {
        assert_eq!(t.g.obj(t.g.current(card)).zone, Zone::Stack);
    }
    (ok, tapped)
}

#[test]
fn a_creature_pays_the_color_the_lands_dont_make() {
    cr!("601.2h", "702.51a", "702.51b");
    ruling!(
        "Fallaji Wayfarer",
        "Tapping a multicolored creature using convoke will pay for {1} or one mana of your choice of any of that creature's colors."
    );
    supported("Fallaji Wayfarer");
    // Fallaji Wayfarer (all colors): "Multicolored spells you cast have convoke."
    // Lightning Helix ({R}{W}) with a Mountain: the Wayfarer pays the {W}. With a Plains:
    // it pays the {R}.
    for land in ["Mountain", "Plains"] {
        for all in [false, true] {
            let r = cast(&[(land, 1)], &["Fallaji Wayfarer"], "Lightning Helix", all);
            assert_eq!(r, (true, 1), "{land}");
        }
    }
    // Neither color: one creature can't pay both.
    assert_eq!(
        cast(
            &[("Island", 1)],
            &["Fallaji Wayfarer"],
            "Lightning Helix",
            false
        ),
        (false, 0)
    );
}

#[test]
fn one_creature_pays_one_of_two_colored_symbols() {
    cr!("601.2h", "702.51a");
    // Siege Wurm ({5}{G}{G}, convoke) with six Islands: Grizzly Bears (green) pays one {G},
    // and the other can't be paid: not castable. With a Forest for it, it is.
    let bears = ["Grizzly Bears"];
    assert_eq!(
        cast(&[("Island", 6)], &bears, "Siege Wurm", false),
        (false, 0)
    );
    let lands = [("Island", 5), ("Forest", 1)];
    assert_eq!(cast(&lands, &bears, "Siege Wurm", false), (true, 1));
    assert_eq!(cast(&lands, &bears, "Siege Wurm", true), (true, 1));
}

#[test]
fn a_creature_that_could_pay_either_color_leaves_one_to_a_creature_that_cant() {
    cr!("601.2h", "702.51a");
    interp!("default-cost-helpers");
    // Lightning Helix ({R}{W}) by convoke alone, in either order of the creatures: Raging
    // Goblin (red) pays the {R}, and the Wayfarer, all colors, the {W}.
    for creatures in [
        ["Raging Goblin", "Fallaji Wayfarer"],
        ["Fallaji Wayfarer", "Raging Goblin"],
    ] {
        for all in [false, true] {
            assert_eq!(cast(&[], &creatures, "Lightning Helix", all), (true, 2));
        }
    }
    // Two green creatures and one that's white and green pay for March of the Multitudes'
    // {G} and one {W}, but not the other {W}; a Plains does.
    let creatures = ["Watchwolf", "Grizzly Bears", "Grizzly Bears"];
    let march = "March of the Multitudes";
    assert_eq!(cast(&[("Forest", 1)], &creatures, march, false), (false, 0));
    assert!(cast(&[("Plains", 1)], &creatures, march, false).0);
}

#[test]
fn creatures_sacrificed_for_mana_arent_tapped_for_convoke() {
    cr!("601.2g", "601.2h", "702.51a");
    interp!("default-cost-helpers");
    ruling!(
        "Siege Wurm",
        "if you sacrifice a creature to activate a mana ability while casting a spell with convoke, that creature won't be on the battlefield when you pay the spell's costs, so you won't be able to tap it for convoke."
    );
    // Siege Wurm ({5}{G}{G}) with Wastes and Ashnod's Altar ("Sacrifice a creature: Add
    // {C}{C}."): two green creatures pay {G}{G}, and the Altar sacrifices both Goblins.
    let lands = [("Wastes", 1), ("Ashnod's Altar", 1)];
    let creatures = [
        "Grizzly Bears",
        "Raging Goblin",
        "Fallaji Wayfarer",
        "Raging Goblin",
    ];
    assert_eq!(cast(&lands, &creatures, "Siege Wurm", false), (true, 2));
    // With a Savannah and an Island, only one creature can convoke, and only a green one:
    // it pays the second {G}, and the two others make {C}{C}{C}{C}.
    let lands = [("Savannah", 1), ("Island", 1), ("Ashnod's Altar", 1)];
    let creatures = ["Fugitive Wizard", "Watchwolf", "Fallaji Wayfarer"];
    assert_eq!(cast(&lands, &creatures, "Siege Wurm", false), (true, 1));
}

#[test]
fn mana_that_cant_be_spent_on_the_spell_isnt_counted_on() {
    cr!("106.6", "601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-cost-helpers");
    ruling!(
        "Whir of Invention",
        "Improvise can't pay for {W}, {U}, {B}, {R}, {G}, or {C} mana symbols in a spell's total cost."
    );
    supported("Reverse Engineer");
    supported("Stoke the Flames");
    // A Powerstone's mana ("{T}: Add {C}. This mana can't be spent to cast a nonartifact
    // spell.") pays for neither spell: Reverse Engineer ({3}{U}{U}, improvise) with an Island,
    // two Forests and a Mox Sapphire needs the Mox's {U} and the Powerstone tapped, and Stoke
    // the Flames ({2}{R}{R}, convoke) with two Mountains needs both Bears.
    let powerstone = |t: &mut TestGame| {
        let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
        mtg_engine::tokens::create_named_tokens(&mut t.g, "1:Powerstone", &mut ctx);
        let id = *t.g.battlefield.last().unwrap();
        t.g.objects[id.0 as usize].tapped = false;
        t.g.dirty = true;
        id
    };
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 1);
    t.lands(P0, "Forest", 2);
    t.battlefield(P0, "Mox Sapphire");
    let stone = powerstone(&mut t);
    t.set_step(P0, Step::PrecombatMain);
    let engineer = t.hand(P0, "Reverse Engineer");
    let spell = t.cast(P0, engineer).go();
    assert!(is_tapped(&t, stone));
    assert_eq!(mana_spent(&t, spell), 4);

    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 2);
    powerstone(&mut t);
    let bears = [(); 2].map(|_| t.battlefield(P0, "Grizzly Bears"));
    t.set_step(P0, Step::PrecombatMain);
    let stoke = t.hand(P0, "Stoke the Flames");
    let spell = t.cast(P0, stoke).target(P1).go();
    assert!(bears.iter().all(|b| is_tapped(&t, *b)));
    assert_eq!(mana_spent(&t, spell), 2);
}

#[test]
fn a_creature_too_new_to_make_mana_is_tapped_before_one_that_can() {
    cr!("302.6", "601.2g", "601.2h", "702.51a");
    interp!("default-cost-helpers");
    ruling!(
        "Conclave Tribunal",
        "You can tap any untapped creature you control to convoke a spell, even one you haven't controlled continuously since the beginning of your most recent turn."
    );
    // Conclave Tribunal ({3}{W}, convoke) with two Islands and two Birds of Paradise, one of them
    // new: only the other can make the {W}, whichever of them came first.
    for new_first in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Island", 2);
        for new in [new_first, !new_first] {
            match new {
                true => t.battlefield_sick(P0, "Birds of Paradise"),
                false => t.battlefield(P0, "Birds of Paradise"),
            };
        }
        let card = t.hand(P0, "Conclave Tribunal");
        assert!(can_cast(&mut t, P0, card, CastMethod::Normal));
        assert!(t.cast(P0, card).try_go().is_ok(), "{new_first}");
    }
}

#[test]
fn creatures_that_make_more_or_less_mana_arent_alike() {
    cr!("601.2g", "601.2h", "702.51a");
    interp!("default-cost-helpers");
    // Siege Wurm ({5}{G}{G}, convoke) with four Islands and two Gyre Sages ("{T}: Add {G} for
    // each +1/+1 counter on this creature."), one with two counters: the other one convokes.
    for sizes in [[0, 2], [2, 0]] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Island", 4);
        let sages = sizes.map(|n| {
            let sage = t.battlefield(P0, "Gyre Sage");
            t.g.add_counters(Entity::Object(sage), "+1/+1", n, None);
            sage
        });
        let card = t.hand(P0, "Siege Wurm");
        assert!(can_cast(&mut t, P0, card, CastMethod::Normal));
        assert!(t.cast(P0, card).try_go().is_ok(), "{sizes:?}");
        assert!(sages.iter().all(|s| t.g.obj(*s).tapped));
    }
}
