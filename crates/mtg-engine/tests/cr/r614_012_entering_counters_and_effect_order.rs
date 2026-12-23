//! CR 614.12: which replacement effects modify how a permanent enters is determined from
//! the permanent as it would exist on the battlefield, "taking into account replacement
//! effects that have already modified how it enters the battlefield (see rule 616.1),
//! continuous effects from the permanent's own static abilities that would apply to it once
//! it's on the battlefield, and continuous effects that already exist and would apply to
//! the permanent" — so an effect can become applicable through another (616.2). What a later
//! effect sees is the permanent it will be (`Game::with_hypothetical_entry`):
//!
//! - without the counters it enters with, from an "enters with" effect or from tribute:
//!   what a permanent is because of its counters it isn't until it has entered (register
//!   `entering-counters-dont-count-as-it-enters`; the ruling on Arixmethes, a land while it
//!   has a slumber counter on it: "replacement effects that modify how creatures you control
//!   enter the battlefield will see Arixmethes entering as a creature rather than a land");
//! - with what the ability putting it onto the battlefield says it is (611.2e) applied after
//!   the effects of its own static abilities (613.7n), and before what another replacement
//!   effect already applied has it enter as ("as a Mutant in addition to its other types",
//!   Master Biomancer), as the permanent is once it's there.
//!
//! Metallic Mimic ("Each other creature you control of the chosen type enters with an
//! additional +1/+1 counter on it.") shows which creature type it would have.

use crate::r614_audit_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 controls Metallic Mimic naming `ty`.
fn mimic_naming(t: &mut TestGame, ty: &str) -> ObjectId {
    supported("Metallic Mimic");
    let i = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == ty)
        .unwrap_or_else(|| panic!("no creature type {ty}"));
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    let mimic = t.enter(P0, "Metallic Mimic");
    t.settle();
    assert!(t.obj_now(mimic).chars.has_subtype(ty));
    mimic
}

/// P0 controls Sigarda's Summons and Metallic Mimic naming Angel.
fn summons_and_mimic_naming_angel(t: &mut TestGame) {
    supported("Sigarda's Summons");
    t.battlefield(P0, "Sigarda's Summons");
    mimic_naming(t, "Angel");
}

#[test]
fn a_creature_given_a_counter_by_grumgully_isnt_an_angel_as_it_enters_under_sigardas_summons() {
    cr!("614.12", "614.1c", "122.6");
    interp!("entering-counters-dont-count-as-it-enters");
    supported("Grumgully, the Generous");
    let mut t = TestGame::new(2);
    summons_and_mimic_naming_angel(&mut t);
    t.battlefield(P0, "Grumgully, the Generous");
    // Grumgully's effect ("Each other non-Human creature you control enters with an
    // additional +1/+1 counter on it.") applies to Grizzly Bears. Sigarda's Summons
    // ("Creatures you control with +1/+1 counters on them ... are Angels in addition to
    // their other types.") makes it an Angel because of that counter, so not until it has
    // entered: Metallic Mimic's effect doesn't apply.
    let bears = cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
    let bears = t.g.current(bears);
    assert_eq!(plus_counters(&t, bears), 1);
    // On the battlefield it's an Angel, with base power and toughness 4/4.
    assert!(t.obj_now(bears).chars.has_subtype("Angel"));
    assert_eq!(t.pt(bears), (5, 5));
}

#[test]
fn tribute_counters_dont_make_ornitharch_an_angel_as_it_enters_under_sigardas_summons() {
    cr!("614.12", "702.104a", "122.6a");
    interp!("entering-counters-dont-count-as-it-enters");
    ruling!(
        "Ornitharch",
        "If the opponent pays tribute, the creature will enter the battlefield with the specified number of +1/+1 counters on it. It won’t enter the battlefield and then have the +1/+1 counters placed on it."
    );
    supported("Ornitharch");
    let mut t = TestGame::new(2);
    summons_and_mimic_naming_angel(&mut t);
    // Ornitharch (tribute 2) is an Archon. P1 pays tribute: it enters with the two +1/+1
    // counters P1 puts on it, and is an Angel once it has: not as Metallic Mimic's effect
    // looks at it.
    t.answer_yes(P1, true);
    let orni = cast_resolve(&mut t, P0, "Ornitharch", &[]);
    let orni = t.g.current(orni);
    assert_eq!(plus_counters(&t, orni), 2);
    assert!(t.obj_now(orni).chars.has_subtype("Angel"));
    assert_eq!(t.pt(orni), (6, 6));
    // Tribute was paid: its ability made no Birds.
    let tokens =
        t.g.permanents()
            .filter(|o| o.kind == mtg_engine::object::ObjKind::Token)
            .count();
    assert_eq!(tokens, 0);
}

#[test]
fn counters_skullbriar_keeps_make_it_an_angel_as_it_enters_under_sigardas_summons() {
    cr!("614.12", "122.2");
    interp!("entering-counters-dont-count-as-it-enters");
    ruling!(
        "Skullbriar, the Walking Grave",
        "The counters that remain on Skullbriar as it changes zones aren't \"placed\" on Skullbriar."
    );
    supported("Skullbriar, the Walking Grave");
    supported("Reanimate");
    let mut t = TestGame::new(2);
    summons_and_mimic_naming_angel(&mut t);
    // "Counters remain on Skullbriar as it moves to any zone other than a player's hand or
    // library." It doesn't enter with its two counters, it has them already: with them it's
    // an Angel on the battlefield, and Metallic Mimic's effect applies.
    let skullbriar = t.battlefield(P0, "Skullbriar, the Walking Grave");
    t.g.add_counters(obj(skullbriar), counters::PLUS1, 2, None);
    t.g.destroy(skullbriar, None);
    t.settle();
    let skullbriar = t.g.current(skullbriar);
    assert_eq!(plus_counters(&t, skullbriar), 2);
    cast_resolve(&mut t, P0, "Reanimate", &[obj(skullbriar)]);
    let skullbriar = t.g.current(skullbriar);
    assert!(t.on_battlefield(skullbriar));
    assert_eq!(plus_counters(&t, skullbriar), 3);
    assert_eq!(t.pt(skullbriar), (7, 7));
}

/// Arixmethes, Slumbering Isle's counters: slumber, +1/+1.
const ARIXMETHES: [&str; 2] = ["slumber", counters::PLUS1];

#[test]
fn arixmethes_enters_as_a_creature_whichever_effect_is_applied_first() {
    cr!("614.12", "616.1e", "616.1f", "616.2");
    interp!("entering-counters-dont-count-as-it-enters");
    ruling!(
        "Arixmethes, Slumbering Isle",
        "Similarly, replacement effects that modify how creatures you control enter the battlefield will see Arixmethes entering as a creature rather than a land. However, triggered abilities (such as landfall abilities) will see that a land has entered the battlefield and not a creature."
    );
    // "Arixmethes enters tapped with five slumber counters on it. As long as Arixmethes has
    // a slumber counter on it, it's a land. (It's not a creature.)"
    let enters = |mine: &'static str| {
        outcomes(move |a: &[usize]| {
            let mine = [mine, "Steppe Lynx"];
            let (t, n) = enters_with(
                P0,
                "Arixmethes, Slumbering Isle",
                &mine,
                &[],
                &ARIXMETHES,
                a,
            );
            let arix = t.named_on_battlefield("Arixmethes, Slumbering Isle")[0];
            assert!(t.obj_now(arix).tapped);
            assert!(t.obj_now(arix).is(CardType::Land) && !t.obj_now(arix).is(CardType::Creature));
            // Landfall sees the land it is (Steppe Lynx, 0/1, gets +2/+2).
            let lynx = t.named_on_battlefield("Steppe Lynx")[0];
            assert_eq!(t.pt(lynx), (2, 3));
            (t, n)
        })
    };
    // Grumgully: "Each other non-Human creature you control enters with an additional +1/+1
    // counter on it."
    assert_eq!(enters("Grumgully, the Generous"), one(&[5, 1]));
    // Winding Constrictor: "If one or more counters would be put on an artifact or creature
    // you control, that many plus one ...". Loading Zone: "... on a creature, Spacecraft, or
    // Planet you control, twice that many ...".
    assert_eq!(enters("Winding Constrictor"), one(&[6, 0]));
    assert_eq!(enters("Loading Zone"), one(&[10, 0]));
}

/// The only outcome is `v`.
fn one(v: &[u32]) -> std::collections::BTreeSet<Vec<u32>> {
    [v.to_vec()].into_iter().collect()
}

#[test]
fn arixmethes_isnt_a_land_that_cant_enter_under_worms_of_the_earth() {
    cr!("614.17d", "614.17");
    interp!("entering-counters-dont-count-as-it-enters");
    ruling!(
        "Arixmethes, Slumbering Isle",
        "Arixmethes isn't a land until after it has entered the battlefield."
    );
    // Worms of the Earth: "Lands can't enter the battlefield."
    let (t, n) = enters_with(
        P0,
        "Arixmethes, Slumbering Isle",
        &["Worms of the Earth"],
        &[],
        &ARIXMETHES,
        &[],
    );
    let arix = t.named_on_battlefield("Arixmethes, Slumbering Isle");
    assert_eq!(arix.len(), 1, "it entered");
    assert_eq!(n, [5, 0]);
    assert!(t.obj_now(arix[0]).is(CardType::Land));
}

#[test]
fn an_overlord_cast_for_its_impending_cost_enters_as_a_creature_but_isnt_one_once_it_has() {
    cr!("614.12", "702.176a", "603.6a");
    interp!("entering-counters-dont-count-as-it-enters");
    // Overlord of the Balemurk: "Impending 5—{1}{B} (If you cast this spell for its impending
    // cost, it enters with five time counters and isn't a creature until the last is
    // removed. ...)". P1's Authority of the Consuls: "Creatures your opponents control enter
    // tapped. Whenever a creature an opponent controls enters, you gain 1 life."
    let cast = |mine: &'static [&'static str]| {
        outcomes(move |a: &[usize]| {
            let mut t = TestGame::new(2);
            for c in mine {
                supported(c);
                t.battlefield(P0, c);
            }
            supported("Authority of the Consuls");
            supported("Overlord of the Balemurk");
            t.battlefield(P1, "Authority of the Consuls");
            t.lands(P0, "Swamp", 2);
            for i in a {
                t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
            }
            let card = t.hand(P0, "Overlord of the Balemurk");
            let overlord = t
                .cast(P0, card)
                .method(CastMethod::Keyword(KeywordKind::Impending))
                .go();
            t.resolve_all();
            let overlord = t.g.current(overlord);
            assert!(t.on_battlefield(overlord));
            // Tapped, as a creature entering; no life gained, as an enchantment entered.
            assert!(t.obj_now(overlord).tapped);
            assert!(!t.obj_now(overlord).is(CardType::Creature));
            assert_eq!(t.life(P1), 20);
            let n = vec![t.counters(overlord, "time"), plus_counters(&t, overlord)];
            (t, n)
        })
    };
    assert_eq!(cast(&[]), one(&[5, 0]));
    // Winding Constrictor adds a time counter, and Grumgully a +1/+1 counter, to the
    // creature they see entering, before or after it's given its time counters.
    assert_eq!(cast(&["Winding Constrictor"]), one(&[6, 0]));
    assert_eq!(cast(&["Grumgully, the Generous"]), one(&[5, 1]));
}

#[test]
fn grand_master_of_flowers_enters_as_a_planeswalker_however_much_loyalty_he_gets() {
    cr!("614.12", "306.5b", "616.2");
    interp!("entering-counters-dont-count-as-it-enters");
    // Loyalty 3. "As long as Grand Master of Flowers has seven or more loyalty counters on
    // him, he's a 7/7 Dragon God creature with flying and indestructible." Doubled twice he
    // has twelve; Winding Constrictor adds none, as he isn't a creature until he has entered.
    let play = |a: &[usize]| {
        let (t, n) = enters_with(
            P0,
            "Grand Master of Flowers",
            &["Doubling Season", "Doubling Season", "Winding Constrictor"],
            &[],
            &[counters::LOYALTY],
            a,
        );
        let master = t.named_on_battlefield("Grand Master of Flowers")[0];
        assert!(t.obj_now(master).is(CardType::Creature));
        assert!(!t.obj_now(master).is(CardType::Planeswalker));
        (t, n)
    };
    assert_eq!(outcomes(play), one(&[12]));
}

#[test]
fn mephidross_vampire_put_onto_the_battlefield_by_the_master_is_a_mutant_and_no_vampire() {
    cr!("613.7n", "611.2e", "614.12", "205.1a");
    supported("The Master, Transcendent");
    supported("Mephidross Vampire");
    let mut t = TestGame::new(2);
    mimic_naming(&mut t, "Vampire");
    let master = t.battlefield(P0, "The Master, Transcendent");
    let vampire = t.library_top(P1, "Mephidross Vampire");
    t.g.mill(P1, 1);
    t.settle();
    let vampire = t.g.current(vampire);
    // "{T}: Put target creature card in a graveyard that was milled this turn onto the
    // battlefield under your control. It's a green Mutant with base power and toughness 3/3.
    // (It loses its other colors and creature types.)" The effect of Mephidross Vampire's
    // own ability ("Each creature you control is a Vampire in addition to its other creature
    // types ...") has the earlier timestamp (613.7n): The Master's effect, applied after it,
    // leaves Mephidross Vampire a Mutant and no Vampire, as Metallic Mimic sees it as it
    // enters.
    t.activate(P0, master, 0, &[obj(vampire)])
        .expect("The Master's ability");
    t.resolve_all();
    let vampire = t.g.current(vampire);
    assert!(t.on_battlefield(vampire));
    assert!(t.obj_now(vampire).chars.has_subtype("Mutant"));
    assert!(!t.obj_now(vampire).chars.has_subtype("Vampire"));
    assert_eq!(plus_counters(&t, vampire), 0);
    assert_eq!(t.pt(vampire), (3, 3));
    // Its ability makes P0's other creatures Vampires.
    assert!(t.obj_now(master).chars.has_subtype("Vampire"));
}

/// P0 controls Metallic Mimic naming Mutant, Master Biomancer (2/4: "Each other creature you
/// control enters with a number of additional +1/+1 counters on it equal to this creature's
/// power and as a Mutant in addition to its other types."), `rhythms` Rhythms of the Wild
/// ("Nontoken creatures you control have riot.") and Otherworldly Escort, which is destroyed
/// and returns: "When this creature dies, if it's not a Spirit, return it to the battlefield
/// under its owner's control with four charge counters on it. It's a Spirit Detective." P0
/// answers the choices among replacement effects with `picks` and takes haste for riot.
fn escort_returns(rhythms: usize, picks: &[usize]) -> (TestGame, ObjectId) {
    supported("Master Biomancer");
    supported("Otherworldly Escort");
    supported("Rhythm of the Wild");
    let mut t = TestGame::new(2);
    mimic_naming(&mut t, "Mutant");
    t.battlefield(P0, "Master Biomancer");
    for _ in 0..rhythms {
        t.battlefield(P0, "Rhythm of the Wild");
    }
    let escort = t.battlefield(P0, "Otherworldly Escort");
    for i in picks {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    for _ in 0..rhythms {
        t.answer_yes(P0, false);
    }
    t.g.destroy(escort, None);
    t.resolve_all();
    (t, escort)
}

/// The returned Escort is a Spirit Detective Mutant: Master Biomancer's two counters, then
/// (it's entering as a Mutant) Metallic Mimic's one.
fn assert_spirit_detective_mutant(t: &TestGame, escort: ObjectId, what: &str) {
    let escort = t.g.current(escort);
    assert!(t.on_battlefield(escort), "{what}");
    let c = &t.obj_now(escort).chars;
    assert!(
        c.has_subtype("Spirit") && c.has_subtype("Detective") && c.has_subtype("Mutant"),
        "{what}"
    );
    assert!(!c.has_subtype("Human"), "{what}");
    assert_eq!(t.counters(escort, "charge"), 4, "{what}");
    assert_eq!(plus_counters(t, escort), 3, "{what}");
}

#[test]
fn otherworldly_escort_returning_under_master_biomancer_enters_as_a_spirit_detective_mutant() {
    cr!("614.12", "616.2", "611.2e", "614.1c", "702.136a", "702.136b");
    interp!("entry-types-added-after-what-the-effect-says-it-is");
    ruling!(
        "Rhythm of the Wild",
        "If a creature enters the battlefield with two instances of riot, you may choose to have it get two +1/+1 counters, one +1/+1 counter and haste, or two instances of haste."
    );
    // Master Biomancer's effect alone, first.
    let (t, escort) = escort_returns(0, &[]);
    assert_spirit_detective_mutant(&t, escort, "Biomancer alone");
    // With two instances of riot (two Rhythms of the Wild), P0 applies riot, taking haste,
    // whenever it's offered, so Master Biomancer's effect comes after both: its "as a
    // Mutant" is still what the Escort enters as after "It's a Spirit Detective". (The
    // answers are found by replaying the return with those found so far.)
    let mut picks: Vec<usize> = Vec::new();
    for _ in 0..4 {
        let (probe, _) = escort_returns(2, &picks);
        let choices = replacement_choices(&probe);
        match choices.get(picks.len()) {
            Some((_, options)) if options.iter().any(|o| o.contains("Riot")) => {
                picks.push(option_index(options, "Riot"));
            }
            _ => break,
        }
    }
    let (t, escort) = escort_returns(2, &picks);
    let choices = replacement_choices(&t);
    assert!(
        !choices.is_empty(),
        "riot and Master Biomancer's effect were offered"
    );
    assert!(
        choices[0]
            .1
            .iter()
            .any(|o| o.starts_with("Master Biomancer")),
        "{choices:?}"
    );
    let riots = t
        .asked()
        .iter()
        .filter(|(p, d)| {
            *p == P0 && matches!(d, Decision::YesNo { prompt, .. } if prompt.starts_with("Riot"))
        })
        .count();
    assert_eq!(riots, 2);
    assert!(t
        .obj_now(t.g.current(escort))
        .has_keyword(KeywordKind::Haste));
    assert_spirit_detective_mutant(&t, escort, "after riot twice");
}
