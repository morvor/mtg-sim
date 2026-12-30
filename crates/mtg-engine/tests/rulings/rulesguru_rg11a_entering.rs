//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-11), in our own
//! words: replacement effects on permanents entering and tokens being created (CR 614.12,
//! 616).

use crate::r_s01_common::tokens;
use crate::r_s04_common::{crew, is_creature};
use crate::r_s24_common::{choose_creature_type, controller};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::yes_no_since;
use crate::rulesguru_rg11a_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// P1 casts Gather Specimens in P0's main phase and it resolves.
fn gather(t: &mut TestGame) {
    respond(t, P1, "Gather Specimens", "UUUCCC", &[]);
}

/// The names, controllers and owners of all the tokens.
fn all_tokens(t: &TestGame) -> Vec<(String, PlayerId, PlayerId)> {
    let mut v = Vec::new();
    for p in [P0, P1] {
        for id in tokens(t, p) {
            let c = t.g.obj(id);
            v.push((c.chars.name.to_string(), c.controller, c.owner));
        }
    }
    v
}

#[test]
fn who_takes_a_copying_creature_chooses_what_it_copies() {
    cr!("616.1", "616.1b", "616.1c", "707.2");
    ruling!(
        "Gather Specimens",
        "If Clone would enter under an opponent's control, you choose which creature it copies as it enters under your control."
    );
    ruling!(
        "Demolition Stomper",
        "If a permanent becomes a copy of a Vehicle, the copy won't be a creature"
    );
    rulesguru!(72, 125);
    // P0's Gigantoplasm with P0's crewed Stomper to copy, or their Phyrexian Metamorph with
    // P0's Helm: P1 decides, for that permanent or for another one.
    for (shifter, mana, model) in [
        ("Gigantoplasm", "UCCC", "Demolition Stomper"),
        ("Phyrexian Metamorph", "UCCC", "Prowler's Helm"),
    ] {
        for other in [false, true] {
            let mut t = game(&[shifter, model, "Gather Specimens"]);
            let theirs = t.battlefield(P0, model);
            let ogre = t.battlefield(P0, "Gray Ogre");
            if model == "Demolition Stomper" {
                let giant = t.battlefield(P0, "Craw Wurm");
                assert!(crew(&mut t, P0, theirs, &[giant]));
                t.resolve_all();
                assert!(is_creature(&t, theirs));
            }
            gather(&mut t);
            let from = t.asked().len();
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[o(if other { ogre } else { theirs })]);
            let copy = cast_out(&mut t, P0, shifter, mana, &[]);
            assert_eq!(controller(&mut t, copy), P1, "{shifter}");
            let name = if other { "Gray Ogre" } else { model };
            assert_eq!(t.obj_now(copy).chars.name, name);
            assert_eq!(is_creature(&t, copy), other);
            assert_eq!(yes_no_since(&t, P0, from), 0, "P0 has no say");
        }
    }
}

#[test]
fn a_noncreature_becoming_a_copy_of_a_creature_is_taken_as_it_was_chosen() {
    cr!("616.1", "616.1c", "616.2", "614.12");
    rulesguru!(124);
    // Copy Artifact isn't a creature, so P0 picks the Sentinel; then it would enter as one,
    // and Gather Specimens applies. P1 has nothing to choose.
    for sentinel_copied in [true, false] {
        let mut t = game(&["Copy Artifact", "Darksteel Sentinel", "Gather Specimens"]);
        let sentinel = t.battlefield(P0, "Darksteel Sentinel");
        let helm = t.battlefield(P0, "Prowler's Helm");
        gather(&mut t);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(if sentinel_copied { sentinel } else { helm })]);
        let copy = cast_out(&mut t, P0, "Copy Artifact", "UC", &[]);
        if sentinel_copied {
            assert_eq!(types(&mut t, copy), "Artifact Creature Enchantment — Golem");
            assert_eq!(controller(&mut t, copy), P1);
        } else {
            assert_eq!(types(&mut t, copy), "Artifact Enchantment — Equipment");
            assert_eq!(controller(&mut t, copy), P0);
        }
        assert_eq!(t.obj_now(copy).owner, P0);
        assert_eq!(yes_no_since(&t, P1, from), 0);
    }
}

#[test]
fn devouring_a_permanent_doesnt_stop_its_effect_on_the_devourer() {
    cr!("614.12", "614.12a", "616.1", "616.1f", "702.82a");
    interp!("entry-effects-of-a-leaving-source");
    interp!("entries-worked-out-before-anything-moves");
    rulesguru!(221, 264);
    // Devour 1 for the Mimic and the Mimic's own counter; devour 1 and two counters for
    // the Biomancer's power. The order makes no difference.
    for (source, devourer, mana, counters) in [
        ("Metallic Mimic", "Voracious Dragon", "RRCCC", 2),
        ("Master Biomancer", "Gluttonous Slime", "GCC", 3),
    ] {
        for first in [source, devourer] {
            let mut t = game(&[source, devourer]);
            choose_creature_type(&mut t, P0, "Dragon");
            let eaten = t.enter(P0, source);
            t.clear_answers();
            t.battlefield(P0, "Island");
            prefer(&mut t, P0, &[first]);
            t.answer_choose(P0, &[o(eaten)]);
            let d = cast_out(&mut t, P0, devourer, mana, &[]);
            assert!(!t.on_battlefield(eaten), "{devourer}");
            assert_eq!(
                t.counters(d, "+1/+1"),
                counters,
                "{devourer}, {first} first"
            );
        }
    }
}

#[test]
fn devouring_containment_priest_doesnt_let_the_devourer_enter() {
    cr!("614.12", "614.12a", "614.6", "616.1f");
    interp!("entry-effects-of-a-leaving-source");
    interp!("replaced-entry-does-nothing-as-it-enters");
    rulesguru!(263);
    for first in ["Containment Priest", "Thunder-Thrash Elder"] {
        let mut t = game(&[
            "Containment Priest",
            "Thunder-Thrash Elder",
            "Grave Upheaval",
        ]);
        let priest = t.battlefield(P0, "Containment Priest");
        let elder = t.graveyard(P0, "Thunder-Thrash Elder");
        prefer(&mut t, P0, &[first]);
        t.answer_choose(P0, &[o(priest)]);
        sorcery(&mut t, P0, "Grave Upheaval", "BRCCCC", &[o(elder)]);
        t.resolve_all();
        assert_eq!(t.zone(elder), Zone::Exile, "{first} first");
        assert!(t.on_battlefield(priest), "{first} first");
    }
}

#[test]
fn a_doubled_saproling_is_two_angels() {
    cr!("616.1", "616.1f", "614.5");
    rulesguru!(331);
    for first in ["Divine Visitation", "Parallel Lives"] {
        let mut t = game(&["Divine Visitation", "Parallel Lives", "Sprout"]);
        t.battlefield(P0, "Divine Visitation");
        t.battlefield(P0, "Parallel Lives");
        prefer(&mut t, P0, &[first]);
        cast_out(&mut t, P0, "Sprout", "G", &[]);
        let made = tokens(&t, P0);
        assert_eq!(made.len(), 2, "{first} first");
        for id in made {
            assert_eq!(types(&mut t, id), "Creature — Angel");
            assert_eq!(t.pt(id), (4, 4));
            assert_eq!(colors(&mut t, id), "W");
        }
    }
}

#[test]
fn whose_token_doubler_applies_when_another_player_gets_the_token() {
    cr!("616.1g", "616.1b", "616.2", "701.7a", "111.2");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    ruling!(
        "Divine Visitation",
        "If an effect changes under whose control a token would enter the battlefield, that effect applies after Divine Visitation's effect is able to be applied."
    );
    ruling!(
        "Crafty Cutpurse",
        "Crafty Cutpurse’s replacement effect is applied before any other replacement effects that would also modify how the token enters the battlefield."
    );
    rulesguru!(521, 524, 525);
    let made = |t: &mut TestGame, name: &str, mana: &str| {
        cast_out(t, P0, name, mana, &[]);
        all_tokens(t)
    };
    // P0 creates a Centaur with their own Doubling Season; Gather Specimens has what they
    // create enter under P1's control: two, created by P0, who is their owner.
    let mut t = game(&["Doubling Season", "Call of the Conclave"]);
    t.battlefield(P0, "Doubling Season");
    gather(&mut t);
    let centaur = ("Centaur Token".to_string(), P1, P0);
    let got = made(&mut t, "Call of the Conclave", "GW");
    assert_eq!(got, vec![centaur.clone(), centaur]);
    // Crafty Cutpurse has P1 create the Treefolk instead, so P1's Doubling Season applies.
    let mut t = game(&["Reach of Branches", "Crafty Cutpurse"]);
    t.battlefield(P1, "Doubling Season");
    let cutpurse = t.hand(P1, "Crafty Cutpurse");
    cast_for(&mut t, P1, cutpurse, "UCCC", &[]);
    t.resolve_all();
    let treefolk = ("Treefolk Shaman Token".to_string(), P1, P1);
    let got = made(&mut t, "Reach of Branches", "GCCCC");
    assert_eq!(got, vec![treefolk.clone(), treefolk]);
    // With Gather Specimens P0 still creates the Elephant, so P1's Parallel Lives doesn't.
    let mut t = game(&["Parallel Lives", "Elephant Ambush"]);
    t.battlefield(P1, "Parallel Lives");
    gather(&mut t);
    let got = made(&mut t, "Elephant Ambush", "GGCC");
    assert_eq!(got, vec![("Elephant Token".to_string(), P1, P0)]);
}
