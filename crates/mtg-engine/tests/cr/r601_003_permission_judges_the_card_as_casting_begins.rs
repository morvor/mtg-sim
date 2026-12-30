//! CR 601.3: an effect's permission to cast "creature spells with power or toughness 1 or less"
//! from a graveyard is judged as the player begins to cast the card, by the card where it is
//! (register `permission-judges-defined-power-on-the-stack`): a Tarmogoyf there counts itself.
//! What CR 601.3a-f has considered is judged as the spell would be: the other set of
//! characteristics it would be cast with, and what effects on spells would make of it.

use mtg_engine::decision::Action;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The ways `p` is offered to cast `card` now.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

/// P0's precombat main phase, with `permanents` and six lands of each basic type.
fn game(permanents: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(P0, land, 6);
    }
    for p in permanents {
        t.battlefield(P0, p);
    }
    t
}

/// Casts `card` normally, checking that it's offered exactly if it can be cast: the spell's
/// power and toughness.
fn cast(t: &mut TestGame, card: ObjectId, what: &str) -> Option<(i32, i32)> {
    let listed = offered(t, P0, card).contains(&CastMethod::Normal);
    let spell = t.cast(P0, card).try_go().ok();
    assert_eq!(listed, spell.is_some(), "{what}: offered and cast");
    assert_eq!(spell.is_none(), t.g.is_live(card), "{what}: the card");
    spell.map(|s| t.pt(s))
}

/// "In Alex's graveyard, Lhurgoyf is a 2/3 creature, so Alex does not have permission to begin
/// casting it." (Rules quiz of The Name of the Rule, Mar 4, 2026, question 19.)
#[test]
fn a_permission_by_power_counts_the_card_among_those_in_the_graveyard() {
    cr!("601.3", "604.3");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Boneyard Wurm",
        "If Boneyard Wurm is in your graveyard, it will count itself."
    );
    for (card, others, spell) in [
        // 1/2 in the graveyard, then 0/1.
        ("Lhurgoyf", vec![], Some((0, 1))),
        ("Lhurgoyf", vec!["Island"], Some((0, 1))),
        // 2/3 in the graveyard: 1/2 on the stack doesn't matter.
        ("Lhurgoyf", vec!["Grizzly Bears"], None),
        ("Boneyard Wurm", vec![], Some((0, 0))),
        ("Boneyard Wurm", vec!["Grizzly Bears"], None),
        ("Tarmogoyf", vec!["Grizzly Bears"], Some((1, 2))),
        ("Tarmogoyf", vec!["Island"], None),
        // "Other creature cards": 1/1 in the graveyard as on the stack, and 2/2.
        ("Boneyard Mycodrax", vec!["Grizzly Bears"], Some((1, 1))),
        (
            "Boneyard Mycodrax",
            vec!["Grizzly Bears", "Hill Giant"],
            None,
        ),
        // "Leonardo gets +1/+0 for each other creature you control." isn't
        // characteristic-defining: 1/3 but on the battlefield (CR 113.6).
        ("Leonardo, Big Brother", vec!["Grizzly Bears"], Some((1, 3))),
        ("Hill Giant", vec![], None),
    ] {
        let what = format!("{card} with {others:?}");
        let mut t = game(&["Leonardo, Sewer Samurai"]);
        let c = t.graveyard(P0, card);
        for o in &others {
            t.graveyard(P0, o);
        }
        assert_eq!(cast(&mut t, c, &what), spell, "{what}");
    }
}

/// Yixlid Jailer: "Cards in graveyards lose all abilities." Tarmogoyf is 0/1 in the graveyard,
/// so Leonardo lets it be cast, however big the spell is: nothing chosen in the proposal
/// changed what the permission asks for.
#[test]
fn a_card_small_in_the_graveyard_may_become_a_bigger_spell() {
    cr!("601.3", "601.2e");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Yixlid Jailer",
        "For example, Tarmogoyf is a 0/1 creature card in your graveyard while you control Yixlid Jailer."
    );
    for jailer in [true, false] {
        let mut t = game(&["Leonardo, Sewer Samurai"]);
        if jailer {
            t.battlefield(P0, "Yixlid Jailer");
        }
        let goyf = t.graveyard(P0, "Tarmogoyf");
        for o in ["Island", "Hill Giant", "Lightning Bolt", "Divination"] {
            t.graveyard(P0, o);
        }
        t.g.recompute();
        assert_eq!(t.pt(goyf), if jailer { (0, 1) } else { (4, 5) });
        let spell = cast(&mut t, goyf, "Tarmogoyf");
        assert_eq!(spell, jailer.then_some((4, 5)));
        if jailer {
            t.resolve_all();
            let goyf = t.named_on_battlefield("Tarmogoyf")[0];
            assert_eq!(t.pt(goyf), (4, 5));
            assert_eq!(t.counters(goyf, "finality"), 1);
        }
    }
}

/// CR 601.3e: the characteristics of the way it's cast take the place of the card's: a
/// prototyped spell's, a face-down spell's, an Adventure's, a bestowed Aura's.
#[test]
fn another_set_of_characteristics_is_judged_in_place_of_the_cards() {
    cr!("601.3e");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Assemble the Players",
        "you can cast it face down from the top of your library, even if it doesn't normally have power 2 or less"
    );
    let prototype = CastMethod::Keyword(KeywordKind::Prototype);
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    let bestow = CastMethod::Keyword(KeywordKind::Bestow);
    for (card, yes, no) in [
        // A 3/3, 1/1 prototyped.
        ("Combat Thresher", vec![prototype], vec![CastMethod::Normal]),
        // A 2/2 face down, which Leonardo doesn't permit.
        (
            "Abzan Guide",
            vec![],
            vec![CastMethod::Normal, morph.clone()],
        ),
        // A 1/1 with a sorcery as its Adventure.
        (
            "Cheeky House-Mouse // Squeak By",
            vec![CastMethod::Normal],
            vec![CastMethod::Half(1)],
        ),
        // A 2/2, a 2/1 and a 1/1 as creature spells; bestowed they're none.
        (
            "Leafcrown Dryad",
            vec![],
            vec![CastMethod::Normal, bestow.clone()],
        ),
        (
            "Nyxborn Eidolon",
            vec![CastMethod::Normal],
            vec![bestow.clone()],
        ),
        ("Hopeful Eidolon", vec![CastMethod::Normal], vec![bestow]),
    ] {
        let mut t = game(&["Leonardo, Sewer Samurai", "Grizzly Bears"]);
        let c = t.graveyard(P0, card);
        let ways = offered(&mut t, P0, c);
        for m in yes {
            assert!(ways.contains(&m), "{card} {m:?}: {ways:?}");
        }
        for m in no {
            assert!(!ways.contains(&m), "{card} {m:?}: {ways:?}");
        }
    }
    // "cast a creature spell with power 2 or less from the top of your library"
    let mut t = game(&["Assemble the Players"]);
    let guide = t.library_top(P0, "Abzan Guide");
    assert_eq!(offered(&mut t, P0, guide), vec![morph.clone()]);
    let spell = t.cast(P0, guide).method(morph).go();
    assert_eq!(t.pt(spell), (2, 2));
}

/// Maro in a library counts the cards in its owner's hand, which its leaving doesn't change.
#[test]
fn a_permission_by_power_from_the_top_of_a_library() {
    cr!("601.3", "604.3");
    for (hand, spell) in [(3, None), (4, Some((4, 4)))] {
        let mut t = game(&["Thundermane Dragon"]);
        for _ in 0..hand {
            t.hand(P0, "Island");
        }
        let maro = t.library_top(P0, "Maro");
        assert_eq!(cast(&mut t, maro, "Maro"), spell, "{hand} cards in hand");
    }
}

/// An effect that applies to spells is considered too (CR 601.3e), and doesn't change where the
/// card's own power is counted: with Encroaching Mycosynth, Boneyard Wurm is an artifact
/// creature card and would be an artifact creature spell.
#[test]
fn effects_on_spells_are_considered_with_the_power_the_card_has_where_it_is() {
    cr!("601.3", "601.3e");
    interp!("permission-judges-defined-power-on-the-stack");
    for (others, spell) in [(vec![], Some((0, 0))), (vec!["Grizzly Bears"], None)] {
        let mut t = game(&["Leonardo, Sewer Samurai", "Encroaching Mycosynth"]);
        let wurm = t.graveyard(P0, "Boneyard Wurm");
        for o in &others {
            t.graveyard(P0, o);
        }
        assert_eq!(cast(&mut t, wurm, "Boneyard Wurm"), spell, "{others:?}");
    }
}

/// Ashes of the Fallen: "Each creature card in your graveyard has the chosen creature type in
/// addition to its other types." Gisa and Geralf: "Once during each of your turns, you may cast
/// a Zombie creature spell from your graveyard." The Giant is a Zombie as the casting begins,
/// though the spell isn't one.
#[test]
fn a_type_the_card_has_only_in_the_graveyard_counts_as_casting_begins() {
    cr!("601.3", "601.2e");
    interp!("permission-judges-defined-power-on-the-stack");
    for (ashes, mycosynth) in [(true, false), (true, true), (false, false)] {
        let mut t = game(&["Gisa and Geralf"]);
        if mycosynth {
            t.battlefield(P0, "Encroaching Mycosynth");
        }
        if ashes {
            let zombie = mtg_engine::types::subtype_lists()
                .creature
                .iter()
                .position(|s| s == "Zombie")
                .unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(zombie));
            t.enter(P0, "Ashes of the Fallen");
        }
        let giant = t.graveyard(P0, "Hill Giant");
        let spell = cast(&mut t, giant, "Hill Giant");
        assert_eq!(spell, ashes.then_some((3, 3)), "{ashes} {mycosynth}");
        if ashes {
            assert!(!t
                .g
                .obj(*t.g.stack.last().unwrap())
                .chars
                .has_subtype("Zombie"));
        }
    }
}

/// Goreclaw, Terror of Qal Sisma: "Creature spells you cast with power 4 or greater cost {2}
/// less to cast." is about the spell, whose cost is determined on the stack (CR 601.2f): there
/// Lhurgoyf ({2}{G}{G}) no longer counts itself. (Karador, Ghost Chieftain lets it be cast from
/// the graveyard whatever its power.)
#[test]
fn a_cost_reduction_by_power_looks_at_the_spell() {
    cr!("601.2a", "601.2f", "604.3");
    for (others, lands) in [(3, 4), (4, 2)] {
        for have in [lands - 1, lands] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.battlefield(P0, "Goreclaw, Terror of Qal Sisma");
            t.battlefield(P0, "Karador, Ghost Chieftain");
            t.lands(P0, "Forest", have);
            let c = t.graveyard(P0, "Lhurgoyf");
            for _ in 0..others {
                t.graveyard(P0, "Hill Giant");
            }
            let what = format!("{others} others, {have} lands");
            let spell = cast(&mut t, c, &what);
            let pt = (have == lands).then_some((others, others + 1));
            assert_eq!(spell, pt, "{what}");
        }
    }
}
