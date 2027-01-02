//! Item `research-settled-1`, point 1: how permanents enter the battlefield is worked out in
//! full, with every other object still where it is; what "as this enters" effects have
//! players sacrifice, return, exile, discard or remove is done only as the permanents enter
//! (interpretation `entries-worked-out-before-anything-moves`: Callum Milne, NetRep, Jan 6,
//! 2017: "to "apply" a replacement effect is not to perform the actions it describes, but
//! instead to modify the set of instructions you're about to carry out").

use crate::r_residue_counters_common::*;
use crate::r_s06_common::attach_new;
use crate::r_s24_common::choose_creature_type;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn asked_to_order(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseReplacement { .. }))
}

#[test]
fn a_devoured_corpsejack_menace_still_doubles_the_counters() {
    cr!("614.1c", "614.12", "702.82a", "616.1f");
    interp!("entries-worked-out-before-anything-moves");
    supported("Thromok the Insatiable");
    supported("Corpsejack Menace");
    // Thromok: devour X, where X is the number of creatures devoured this way. Corpsejack
    // Menace: "If one or more +1/+1 counters would be put on a creature you control, twice
    // that many +1/+1 counters are put on it instead." It's devoured alone: 1 counter,
    // doubled; with the Bears: 4, doubled.
    for with_bears in [false, true] {
        let mut t = game();
        let menace = t.battlefield(P0, "Corpsejack Menace");
        let mut devoured = vec![obj(menace)];
        if with_bears {
            devoured.push(obj(t.battlefield(P0, "Grizzly Bears")));
        }
        t.answer_choose(P0, &devoured);
        let thromok = t.enter(P0, "Thromok the Insatiable");
        assert!(t.in_graveyard(P0, "Corpsejack Menace"));
        assert_eq!(plus1(&t, thromok), if with_bears { 8 } else { 2 });
    }
}

#[test]
fn an_effect_shimatsu_frees_by_sacrificing_an_aura_doesnt_apply_to_it() {
    cr!("614.1c", "614.12", "616.1f");
    interp!("entries-worked-out-before-anything-moves");
    for c in [
        "Shimatsu the Bloodcloaked",
        "Conclave Mentor",
        "Minimus Containment",
        "Sage of Fables",
        "Xenograft",
        "Song of the Dryads",
    ] {
        supported(c);
    }
    // The other way around: P0's Conclave Mentor ("If one or more +1/+1 counters would be put
    // on a creature you control, that many plus one ...") is enchanted by P0's Minimus
    // Containment and has lost its ability. Shimatsu ("As Shimatsu enters, sacrifice any
    // number of permanents. Shimatsu enters with that many +1/+1 counters on it.")
    // sacrifices the Containment; the Mentor has its ability again only once Shimatsu has
    // entered.
    let mut t = game();
    let mentor = t.battlefield(P0, "Conclave Mentor");
    let aura = attach_new(&mut t, P0, "Minimus Containment", mentor);
    t.answer_choose(P0, &[obj(aura)]);
    let shimatsu = t.enter(P0, "Shimatsu the Bloodcloaked");
    assert!(t.in_graveyard(P0, "Minimus Containment"));
    assert_eq!(plus1(&t, shimatsu), 1);
    // Xenograft naming Wizard, a Forest under Song of the Dryads: Shimatsu isn't a Wizard as
    // it enters, so Sage of Fables gives it no counter; it is one afterwards.
    let mut t = game();
    t.battlefield(P0, "Sage of Fables");
    choose_creature_type(&mut t, P0, "Wizard");
    let xenograft = t.enter(P0, "Xenograft");
    let song = attach_new(&mut t, P0, "Song of the Dryads", xenograft);
    t.answer_choose(P0, &[obj(song)]);
    let shimatsu = t.enter(P0, "Shimatsu the Bloodcloaked");
    assert!(t.in_graveyard(P0, "Song of the Dryads"));
    assert_eq!(plus1(&t, shimatsu), 1);
    assert!(t.obj_now(shimatsu).chars.has_subtype("Wizard"));
}

#[test]
fn a_metallic_mimic_returned_by_rescuer_sphinx_still_gives_it_its_counter() {
    cr!("614.1c", "614.12", "616.1f");
    interp!("entries-worked-out-before-anything-moves");
    ruling!(
        "Rescuer Sphinx",
        "No player may take actions between the time you choose which permanent to return and the time Rescuer Sphinx is on the battlefield with a +1/+1 counter."
    );
    supported("Metallic Mimic");
    supported("Rescuer Sphinx");
    // Metallic Mimic (naming Sphinx): "Each other creature you control of the chosen type
    // enters with an additional +1/+1 counter on it." The Sphinx returns the Mimic, and is
    // given its own counter and the Mimic's, whichever effect P0 applies first.
    for first in [0usize, 1] {
        let mut t = game();
        choose_creature_type(&mut t, P0, "Sphinx");
        let mimic = t.enter(P0, "Metallic Mimic");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(mimic)]);
        let sphinx = t.enter(P0, "Rescuer Sphinx");
        assert!(t.in_hand(P0, "Metallic Mimic"), "first {first}");
        assert_eq!(plus1(&t, sphinx), 2, "first {first}");
    }
}

#[test]
fn a_thief_of_blood_doesnt_shrink_master_biomancer_for_a_creature_entering_with_it() {
    cr!("614.12", "614.12a");
    interp!("entries-worked-out-before-anything-moves");
    interp!("simultaneous-entries-ordered-by-controller");
    supported("Thief of Blood");
    supported("Master Biomancer");
    // Master Biomancer (2/4): "Each other creature you control enters with a number of
    // additional +1/+1 counters on it equal to Master Biomancer's power and as a Mutant in
    // addition to its other types." With three +1/+1 counters its power is 5, also for the
    // Bears entering with a Thief of Blood that removes them, whichever comes first among
    // the moves; the Thief gets 5 and the 3 it removes.
    for names in [
        ["Thief of Blood", "Grizzly Bears"],
        ["Grizzly Bears", "Thief of Blood"],
    ] {
        let mut t = game();
        let biomancer = with_counters(&mut t, P0, "Master Biomancer", 3);
        let ids = enter_together(&mut t, &[(P0, names[0]), (P0, names[1])]);
        let at = |n: &str| ids[names.iter().position(|x| *x == n).unwrap()];
        assert_eq!(plus1(&t, at("Grizzly Bears")), 5, "{names:?}");
        assert_eq!(plus1(&t, at("Thief of Blood")), 8, "{names:?}");
        assert_eq!(plus1(&t, biomancer), 0, "{names:?}");
    }
}

#[test]
fn a_counter_put_as_phylactery_lich_enters_isnt_there_for_a_thief_entering_with_it() {
    cr!("614.12", "614.12a");
    interp!("entries-worked-out-before-anything-moves");
    supported("Phylactery Lich");
    // "As this creature enters, put a phylactery counter on an artifact you control." The
    // counter is put as the two enter, once the counters the Thief removes are known.
    for names in [
        ["Phylactery Lich", "Thief of Blood"],
        ["Thief of Blood", "Phylactery Lich"],
    ] {
        let mut t = game();
        let ring = t.battlefield(P0, "Sol Ring");
        let ids = enter_together(&mut t, &[(P0, names[0]), (P0, names[1])]);
        let thief = ids[names.iter().position(|n| *n == "Thief of Blood").unwrap()];
        assert_eq!(t.counters(ring, "phylactery"), 1, "{names:?}");
        assert_eq!(plus1(&t, thief), 0, "{names:?}");
        assert_eq!(t.named_on_battlefield("Phylactery Lich").len(), 1);
    }
}

#[test]
fn a_permanent_can_be_returned_for_only_one_of_two_sphinxes_entering_together() {
    cr!("614.12a", "614.13a");
    interp!("entries-worked-out-before-anything-moves");
    interp!("simultaneous-entries-ordered-by-controller");
    // One nonland permanent to return: the Sphinx P0 applies first returns it and gets a
    // counter; for the other the cost can't be paid.
    for pick in [0usize, 1] {
        let mut t = game();
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(bears)]);
        t.answer_yes(P0, true);
        let ids = enter_together(&mut t, &[(P0, "Rescuer Sphinx"), (P0, "Rescuer Sphinx")]);
        assert!(asked_to_order(&t));
        assert!(t.in_hand(P0, "Grizzly Bears"));
        assert_eq!(plus1(&t, ids[pick]), 1, "pick {pick}");
        assert_eq!(plus1(&t, ids[1 - pick]), 0, "pick {pick}");
    }
    // Two of them: each Sphinx returns another one, even if the same one is named twice.
    let mut t = game();
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    for _ in 0..2 {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(bears)]);
    }
    let ids = enter_together(&mut t, &[(P0, "Rescuer Sphinx"), (P0, "Rescuer Sphinx")]);
    assert!(t.in_hand(P0, "Grizzly Bears") && t.in_hand(P0, "Hill Giant"));
    assert_eq!([plus1(&t, ids[0]), plus1(&t, ids[1])], [1, 1]);
}

#[test]
fn cards_put_into_graveyards_for_one_despoiler_cant_pay_for_another() {
    cr!("614.12a", "614.13a", "118.3");
    interp!("entries-worked-out-before-anything-moves");
    supported("Ulamog's Despoiler");
    // "As this creature enters, you may put two cards your opponents own from exile into
    // their owners' graveyards. If you do, this creature enters with four +1/+1 counters on
    // it." Three such cards are enough for one Despoiler, four for two.
    for (cards, with) in [(3usize, 1usize), (4, 2)] {
        let mut t = game();
        for _ in 0..cards {
            t.exile(P1, "Grizzly Bears");
        }
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        let ids = enter_together(
            &mut t,
            &[(P0, "Ulamog's Despoiler"), (P0, "Ulamog's Despoiler")],
        );
        let got = ids.iter().filter(|d| plus1(&t, **d) == 4).count();
        assert_eq!(got, with, "{cards} cards");
        assert_eq!(t.g.player(P1).graveyard.len(), 2 * with, "{cards} cards");
    }
}

#[test]
fn indominus_rex_gets_the_counters_of_the_cards_discarded_as_it_enters() {
    cr!("614.1c", "614.12a");
    interp!("entries-worked-out-before-anything-moves");
    supported("Indominus Rex, Alpha");
    supported("Golgari Grave-Troll");
    // "As Indominus Rex enters, discard any number of creature cards. It enters with a
    // flying counter on it if a card discarded this way has flying. ..." The cards are
    // still in the hand while that's worked out; the Troll entering with it counts the one
    // creature card in the graveyard, not the discarded ones.
    let mut t = game();
    t.graveyard(P0, "Grizzly Bears");
    let angel = t.hand(P0, "Serra Angel");
    let wurm = t.hand(P0, "Craw Wurm");
    t.answer_choose(P0, &[obj(angel), obj(wurm)]);
    let ids = enter_together(
        &mut t,
        &[(P0, "Indominus Rex, Alpha"), (P0, "Golgari Grave-Troll")],
    );
    assert_eq!(t.counters(ids[0], "flying"), 1);
    assert_eq!(t.counters(ids[0], "vigilance"), 1);
    assert_eq!(t.counters(ids[0], "trample"), 0);
    assert_eq!(plus1(&t, ids[1]), 1);
    assert!(t.in_graveyard(P0, "Serra Angel") && t.in_graveyard(P0, "Craw Wurm"));
}

#[test]
fn the_mimeoplasm_counts_the_other_cards_power_as_it_was_in_the_graveyard() {
    cr!("614.1c", "614.12a", "707.5");
    interp!("entries-worked-out-before-anything-moves");
    ruling!(
        "The Mimeoplasm",
        "The Mimeoplasm will enter with those +1/+1 counters and +1/+1 counters equal to the power of the other exiled card"
    );
    supported("The Mimeoplasm");
    supported("Lord of Extinction");
    supported("Triskelion");
    // Ten cards in all graveyards, Triskelion ("enters with three +1/+1 counters on it") and
    // Lord of Extinction ("power and toughness are each equal to the number of cards in all
    // graveyards") among them. The Mimeoplasm enters as a copy of Triskelion with 13
    // counters: the Lord's power is counted with both still in the graveyards (Nathan Long,
    // NetRep, Oct 23, 2014, https://apps.magicjudges.org/forum/topic/13514/: "The Mimeoplasm
    // looks at the power of the creature card as it existed in the graveyard, not the power
    // of the creature card in exile").
    let mut t = game();
    let triskelion = t.graveyard(P0, "Triskelion");
    let lord = t.graveyard(P1, "Lord of Extinction");
    for _ in 0..8 {
        t.graveyard(P1, "Swamp");
    }
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(triskelion), obj(lord)]);
    t.answer_choose(P0, &[obj(triskelion)]);
    let ooze = t.enter(P0, "The Mimeoplasm");
    assert_eq!(t.obj_now(ooze).chars.name, "Triskelion");
    assert_eq!(plus1(&t, ooze), 13);
    assert_eq!(t.pt(ooze), (14, 14));
    assert!(t.in_exile("Triskelion") && t.in_exile("Lord of Extinction"));
}

#[test]
fn an_aura_entering_with_a_rescuer_sphinx_that_returns_the_creature_it_enchants() {
    cr!("614.12a", "303.4f", "704.5m");
    interp!("entries-worked-out-before-anything-moves");
    supported("Holy Strength");
    // Holy Strength ("Enchant creature") enters with a Rescuer Sphinx, both from the
    // graveyard: P0 chooses the Bears as what it enters attached to, and to return the Bears
    // for the Sphinx. The Bears are still there as that's chosen; they leave as the two
    // enter, and the Aura, attached to nothing, is put into the graveyard.
    for names in [
        ["Holy Strength", "Rescuer Sphinx"],
        ["Rescuer Sphinx", "Holy Strength"],
    ] {
        let mut t = game();
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(bears)]);
        t.answer_choose(P0, &[obj(bears)]);
        let ids = enter_together(&mut t, &[(P0, names[0]), (P0, names[1])]);
        t.settle();
        let sphinx = ids[names.iter().position(|n| *n == "Rescuer Sphinx").unwrap()];
        assert!(t.in_hand(P0, "Grizzly Bears"), "{names:?}");
        assert_eq!(plus1(&t, sphinx), 1, "{names:?}");
        assert!(t.in_graveyard(P0, "Holy Strength"), "{names:?}");
    }
}

#[test]
fn life_paid_for_two_phyrexian_processors_entering_together_is_payable_together() {
    cr!("614.12a", "614.12b", "119.4");
    interp!("entries-worked-out-before-anything-moves");
    supported("Phyrexian Processor");
    // "As this artifact enters, pay any amount of life." 20 life: 15 for the first leaves
    // at most 5 for the second.
    let mut t = game();
    t.answer(P0, DecisionKind::Number, Answer::Number(15));
    t.answer(P0, DecisionKind::Number, Answer::Number(5));
    enter_together(
        &mut t,
        &[(P0, "Phyrexian Processor"), (P0, "Phyrexian Processor")],
    );
    let most: Vec<i64> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseNumber { max, .. } => Some(*max),
            _ => None,
        })
        .collect();
    assert_eq!(most, [20, 5]);
    assert_eq!(t.life(P0), 0);
}

#[test]
fn nothing_is_sacrificed_or_exiled_for_a_creature_exiled_instead_of_entering() {
    cr!("614.6", "616.1", "616.1e");
    interp!("replaced-entry-does-nothing-as-it-enters");
    supported("Containment Priest");
    supported("Zombify");
    // P1's Containment Priest: "If a nontoken creature would enter and it wasn't cast,
    // exile it instead." P0 returns Shimatsu the Bloodcloaked ("As Shimatsu enters,
    // sacrifice any number of permanents."), Sutured Ghoul ("As this creature enters,
    // exile any number of creature cards from your graveyard."), Thief of Blood ("As this
    // creature enters, remove all counters from all permanents.") or Minion of the Wastes
    // ("As this creature enters, pay any amount of life.") and applies its own effect
    // first: it never enters, so nothing is sacrificed, exiled, removed or paid for it.
    for name in [
        "Shimatsu the Bloodcloaked",
        "Sutured Ghoul",
        "Thief of Blood",
        "Minion of the Wastes",
    ] {
        supported(name);
        let mut t = game();
        t.battlefield(P1, "Containment Priest");
        let bears = t.battlefield(P0, "Grizzly Bears");
        put_counters(&mut t, bears, "+1/+1", 2);
        let giant = t.graveyard(P0, "Hill Giant");
        let creature = t.graveyard(P0, name);
        prefer_replacement(&mut t, P0, name);
        match name {
            "Shimatsu the Bloodcloaked" => {
                t.answer_choose(P0, &[obj(bears)]);
            }
            "Sutured Ghoul" => {
                t.answer_choose(P0, &[obj(giant)]);
            }
            _ => {
                t.answer(P0, DecisionKind::Number, Answer::Number(5));
            }
        }
        cast_new(&mut t, P0, "Zombify", &[obj(creature)]);
        t.resolve_all();
        assert!(asked_to_order(&t), "{name}");
        // What to sacrifice or exile, or how much life to pay, was chosen.
        let chose = t.asked().iter().any(|(_, d)| {
            matches!(
                d,
                Decision::ChooseEntities { .. } | Decision::ChooseNumber { .. }
            )
        });
        assert_eq!(chose, name != "Thief of Blood", "{name}");
        assert_eq!(t.zone(creature), Zone::Exile, "{name}");
        assert_eq!(t.zone(bears), Zone::Battlefield, "{name}");
        assert_eq!(plus1(&t, bears), 2, "{name}");
        assert_eq!(t.zone(giant), Zone::Graveyard(P0), "{name}");
        assert_eq!(t.life(P0), 20, "{name}");
    }
}

#[test]
fn what_a_creature_exiled_instead_of_entering_would_have_used_is_there_for_the_others() {
    cr!("614.6", "616.1f", "614.12b");
    interp!("replaced-entry-does-nothing-as-it-enters");
    supported("Overlaid Terrain");
    supported("Phyrexian Processor");
    // With P1's Containment Priest again, Shimatsu the Bloodcloaked and Overlaid Terrain ("As
    // this enchantment enters, sacrifice all lands you control.") enter together. P0 has
    // Shimatsu's own effect applied first and chooses the Forest; then it's exiled instead.
    // The Forest isn't sacrificed for it, so it's one of the lands sacrificed for Overlaid
    // Terrain.
    let mut t = game();
    t.battlefield(P1, "Containment Priest");
    let forest = t.battlefield(P0, "Forest");
    let island = t.battlefield(P0, "Island");
    prefer_replacement(&mut t, P0, "Shimatsu");
    t.answer_choose(P0, &[obj(forest)]);
    let ids = enter_together(
        &mut t,
        &[(P0, "Shimatsu the Bloodcloaked"), (P0, "Overlaid Terrain")],
    );
    assert_eq!(t.zone(ids[0]), Zone::Exile);
    assert_eq!(t.zone(ids[1]), Zone::Battlefield);
    assert_eq!(t.zone(island), Zone::Graveyard(P0));
    assert_eq!(t.zone(forest), Zone::Graveyard(P0));

    // Nor is the life chosen for Minion of the Wastes paid, so all of it can be paid for
    // Phyrexian Processor.
    let mut t = game();
    t.battlefield(P1, "Containment Priest");
    prefer_replacement(&mut t, P0, "Minion of the Wastes");
    t.answer(P0, DecisionKind::Number, Answer::Number(15));
    t.answer(P0, DecisionKind::Number, Answer::Number(8));
    let ids = enter_together(
        &mut t,
        &[(P0, "Minion of the Wastes"), (P0, "Phyrexian Processor")],
    );
    let most: Vec<i64> = t
        .asked()
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseNumber { max, .. } => Some(*max),
            _ => None,
        })
        .collect();
    assert_eq!(most, [20, 20]);
    assert_eq!(t.zone(ids[0]), Zone::Exile);
    assert_eq!(t.zone(ids[1]), Zone::Battlefield);
    assert_eq!(t.life(P0), 12);
}

#[test]
fn what_is_used_instead_of_entering_or_as_a_permanent_enters_goes_to_the_first_effect_applied() {
    cr!("614.13a", "616.1f");
    interp!(
        "simultaneous-entries-ordered-by-controller",
        "entries-worked-out-before-anything-moves"
    );
    // Lotus Vale ("If this land would enter, sacrifice two untapped lands instead. If you do,
    // put this land onto the battlefield. If you don't, put it into its owner's graveyard.")
    // with Overlaid Terrain ("As this enchantment enters, sacrifice all lands you control."),
    // and Mox Diamond ("... you may discard a land card instead. ...") with Heightened
    // Awareness ("As this enchantment enters, discard your hand."): what the first one's
    // effect takes, the other's can't.
    for (replaced, other) in [
        ("Lotus Vale", "Overlaid Terrain"),
        ("Mox Diamond", "Heightened Awareness"),
    ] {
        supported(replaced);
        supported(other);
        for first in [replaced, other] {
            let mut t = game();
            let used = if replaced == "Lotus Vale" {
                t.lands(P0, "Plains", 3)
            } else {
                vec![t.hand(P0, "Forest"), t.hand(P0, "Shock")]
            };
            t.answer_yes(P0, true);
            prefer_replacement(&mut t, P0, first);
            let ids = enter_together(&mut t, &[(P0, replaced), (P0, other)]);
            assert!(asked_to_order(&t), "{first}");
            for o in used {
                assert_eq!(t.zone(o), Zone::Graveyard(P0), "{first}");
            }
            assert_eq!(t.zone(ids[1]), Zone::Battlefield, "{first}");
            let expected = if first == replaced {
                Zone::Battlefield
            } else {
                Zone::Graveyard(P0)
            };
            assert_eq!(t.zone(ids[0]), expected, "{first}");
        }
    }
}

#[test]
fn kalitas_zombie_enters_tapped_when_thalia_dies_alone() {
    cr!("614.4", "614.6", "616.1f", "616.2");
    rulesguru!(1735);
    interp!("replacing-instructions-run-as-the-effect-applies");
    supported("Kalitas, Traitor of Ghet");
    supported("Thalia, Heretic Cathar");
    // P0's Kalitas: "If a nontoken creature an opponent controls would die, instead exile
    // that card and create a 2/2 black Zombie creature token." P1's Thalia, Heretic Cathar
    // (3/2): "Creatures and nonbasic lands your opponents control enter tapped." Thalia's
    // effect applies to the Zombie her own dying makes, however she dies.
    for spell in ["Murder", "Shock", "Diabolic Edict"] {
        let mut t = game();
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let thalia = t.battlefield(P1, "Thalia, Heretic Cathar");
        let target = if spell == "Diabolic Edict" {
            Entity::Player(P1)
        } else {
            obj(thalia)
        };
        cast_new(&mut t, P0, spell, &[target]);
        t.resolve_all();
        assert_eq!(t.zone(thalia), Zone::Exile, "{spell}");
        let zombies: Vec<ObjectId> =
            t.g.battlefield
                .iter()
                .copied()
                .filter(|o| t.obj_now(*o).is_token())
                .collect();
        assert_eq!(zombies.len(), 1, "{spell}");
        assert!(t.obj_now(zombies[0]).tapped, "{spell}");
    }
}

#[test]
fn kalitas_zombie_enters_tapped_when_dralnu_has_thalia_sacrificed() {
    cr!("614.4", "614.6", "616.1f", "616.2");
    interp!("replacing-instructions-run-as-the-effect-applies");
    supported("Dralnu, Lich Lord");
    // The same with Thalia leaving by an event that itself replaces another: P1's Dralnu,
    // Lich Lord ("If damage would be dealt to Dralnu, sacrifice that many permanents
    // instead.") is dealt 1 damage, and P1 sacrifices Thalia.
    for damage in [1, 2] {
        let mut t = game();
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let thalia = t.battlefield(P1, "Thalia, Heretic Cathar");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let dralnu = t.battlefield(P1, "Dralnu, Lich Lord");
        let chosen = [obj(thalia), obj(bears)];
        t.answer_choose(P1, &chosen[..damage]);
        let spell = ["Gut Shot", "Shock"][damage - 1];
        cast_new(&mut t, P0, spell, &[obj(dralnu)]);
        t.resolve_all();
        assert!(t.on_battlefield(dralnu), "{spell}");
        assert_eq!(t.zone(thalia), Zone::Exile, "{spell}");
        let zombies = t.named_on_battlefield("Zombie Token");
        assert_eq!(zombies.len(), damage, "{spell}");
        for z in zombies {
            assert!(t.obj_now(z).tapped, "{spell}");
        }
    }
}

#[test]
fn a_creature_dying_alone_still_changes_the_counters_and_life_that_replace_its_dying() {
    cr!("614.4", "614.6", "616.1f");
    interp!("replacing-instructions-run-as-the-effect-applies");
    supported("Vorinclex, Monstrous Raider");
    supported("Ravenous Slime");
    supported("Plague Drone");
    supported("The Darkness Crystal");
    // P1's Vorinclex, Monstrous Raider (6/6): "If an opponent would put one or more counters
    // on a permanent or player, they put half that many of each of those kinds of counters
    // on that permanent or player instead, rounded down." P0's Ravenous Slime exiles it and
    // gets 3 +1/+1 counters, not 6.
    let mut t = game();
    let slime = t.battlefield(P0, "Ravenous Slime");
    let vorinclex = t.battlefield(P1, "Vorinclex, Monstrous Raider");
    cast_new(&mut t, P0, "Murder", &[obj(vorinclex)]);
    t.resolve_all();
    assert_eq!(t.zone(vorinclex), Zone::Exile);
    assert_eq!(plus1(&t, slime), 3);
    // P1's Plague Drone: "If an opponent would gain life, that player loses that much life
    // instead." P0's The Darkness Crystal exiles it "and you gain 2 life".
    let mut t = game();
    t.battlefield(P0, "The Darkness Crystal");
    let drone = t.battlefield(P1, "Plague Drone");
    cast_new(&mut t, P0, "Murder", &[obj(drone)]);
    t.resolve_all();
    assert_eq!(t.zone(drone), Zone::Exile);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn permanents_entering_together_see_what_players_do_as_one_of_them_enters() {
    cr!("603.6d", "603.10", "603.10a", "119.4");
    interp!("done-as-a-permanent-enters-is-part-of-its-entering");
    ruling!(
        "Vilis, Broker of Blood",
        "A player loses life if they pay life."
    );
    // "As this artifact enters, pay any amount of life." is part of the event that puts the
    // Processor onto the battlefield, and the creature that enters in it is on the
    // battlefield right after it: "Whenever you lose life, draw that many cards."
    for names in [
        ["Phyrexian Processor", "Vilis, Broker of Blood"],
        ["Vilis, Broker of Blood", "Phyrexian Processor"],
    ] {
        let mut t = game();
        let hand = t.hand_size(P0);
        t.answer(P0, DecisionKind::Number, Answer::Number(3));
        enter_together(&mut t, &names.map(|n| (P0, n)));
        t.resolve_all();
        assert_eq!(t.life(P0), 17, "{names:?}");
        assert_eq!(t.hand_size(P0), hand + 3, "{names:?}");
    }
    // "As this enchantment enters, you lose life equal to your life total."
    for names in [
        ["Lich", "Vilis, Broker of Blood"],
        ["Vilis, Broker of Blood", "Lich"],
    ] {
        let mut t = game();
        t.g.players[0].life = 3;
        let hand = t.hand_size(P0);
        enter_together(&mut t, &names.map(|n| (P0, n)));
        t.resolve_all();
        assert_eq!(t.life(P0), 0, "{names:?}");
        assert_eq!(t.hand_size(P0), hand + 3, "{names:?}");
    }
    // "As this enchantment enters, discard your hand." with "Whenever you discard a creature
    // card, create a 2/2 black Zombie creature token."
    for names in [
        ["Heightened Awareness", "Bone Miser"],
        ["Bone Miser", "Heightened Awareness"],
    ] {
        let mut t = game();
        t.hand(P0, "Grizzly Bears");
        t.hand(P0, "Hill Giant");
        enter_together(&mut t, &names.map(|n| (P0, n)));
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Hill Giant"), "{names:?}");
        assert_eq!(t.named_on_battlefield("Zombie Token").len(), 2, "{names:?}");
    }
    // But "whenever a player sacrifices a permanent" looks back to just before the event,
    // where Mayhem Devil isn't on the battlefield yet ("As Shimatsu enters, sacrifice any
    // number of permanents.").
    for (devil_enters, damage) in [(true, 0), (false, 1)] {
        let mut t = game();
        let forest = t.battlefield(P0, "Forest");
        let mut names = vec![(P0, "Shimatsu the Bloodcloaked")];
        if devil_enters {
            names.push((P0, "Mayhem Devil"));
        } else {
            t.battlefield(P0, "Mayhem Devil");
        }
        t.answer_choose(P0, &[obj(forest)]);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        enter_together(&mut t, &names);
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Forest"));
        assert_eq!(t.life(P1), 20 - damage, "Devil enters: {devil_enters}");
    }
    // So does "whenever one or more cards leave your graveyard" (Tormod, the Desecrator, with
    // Sutured Ghoul's "As this creature enters, exile any number of creature cards from your
    // graveyard.").
    for (tormod_enters, zombies) in [(true, 0), (false, 1)] {
        let mut t = game();
        let giant = t.graveyard(P0, "Hill Giant");
        let mut names = vec![(P0, "Sutured Ghoul")];
        if tormod_enters {
            names.push((P0, "Tormod, the Desecrator"));
        } else {
            t.battlefield(P0, "Tormod, the Desecrator");
        }
        t.answer_choose(P0, &[obj(giant)]);
        enter_together(&mut t, &names);
        t.resolve_all();
        assert_eq!(t.zone(giant), Zone::Exile);
        let tokens = t.named_on_battlefield("Zombie Token").len();
        assert_eq!(tokens, zombies, "Tormod enters: {tormod_enters}");
    }
}

/// The other way around, a permanent that leaves as one of them enters isn't there right after
/// the event: Vilis, returned to its owner's hand as Rescuer Sphinx enters, doesn't see the life
/// paid as Phyrexian Processor enters with it.
#[test]
fn a_permanent_leaving_as_another_enters_doesnt_see_what_players_do_then() {
    cr!("603.6d", "603.10", "119.4");
    interp!("done-as-a-permanent-enters-is-part-of-its-entering");
    supported("Rescuer Sphinx");
    for names in [
        ["Rescuer Sphinx", "Phyrexian Processor"],
        ["Phyrexian Processor", "Rescuer Sphinx"],
    ] {
        for (returned, drawn) in [("Vilis, Broker of Blood", 0), ("Grizzly Bears", 3)] {
            let mut t = game();
            let vilis = t.battlefield(P0, "Vilis, Broker of Blood");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let hand = t.hand_size(P0);
            let back = if returned == "Grizzly Bears" {
                bears
            } else {
                vilis
            };
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(back)]);
            t.answer(P0, DecisionKind::Number, Answer::Number(3));
            enter_together(&mut t, &names.map(|n| (P0, n)));
            t.resolve_all();
            assert_eq!(t.zone(back), Zone::Hand(P0), "{names:?} {returned}");
            assert_eq!(t.life(P0), 17, "{names:?} {returned}");
            assert_eq!(t.hand_size(P0), hand + 1 + drawn, "{names:?} {returned}");
        }
    }
}
