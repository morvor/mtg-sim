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
    supported("Reanimate");
    // P1's Containment Priest: "If a nontoken creature would enter and it wasn't cast,
    // exile it instead." P0 reanimates Shimatsu the Bloodcloaked ("As Shimatsu enters,
    // sacrifice any number of permanents.") or Sutured Ghoul ("As this creature enters,
    // exile any number of creature cards from your graveyard.") and applies its own effect
    // first: it never enters, so nothing is sacrificed or exiled for it.
    for name in ["Shimatsu the Bloodcloaked", "Sutured Ghoul"] {
        supported(name);
        let mut t = game();
        t.battlefield(P1, "Containment Priest");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.graveyard(P0, "Hill Giant");
        let creature = t.graveyard(P0, name);
        t.answer(P0, DecisionKind::Replacement, Answer::Index(0));
        t.answer_choose(
            P0,
            &[obj(if name == "Sutured Ghoul" {
                giant
            } else {
                bears
            })],
        );
        cast_new(&mut t, P0, "Reanimate", &[obj(creature)]);
        t.resolve_all();
        assert!(asked_to_order(&t), "{name}");
        assert_eq!(t.zone(creature), Zone::Exile, "{name}");
        assert_eq!(t.zone(bears), Zone::Battlefield, "{name}");
        assert_eq!(t.zone(giant), Zone::Graveyard(P0), "{name}");
    }
}

#[test]
fn kalitas_zombie_enters_tapped_when_thalia_dies_alone() {
    cr!("614.4", "614.6", "616.1f", "616.2");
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
