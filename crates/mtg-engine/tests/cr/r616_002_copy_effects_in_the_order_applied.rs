//! CR 616.1c, 616.2, 613.7: copy effects that apply as a permanent enters apply to it in the
//! order they were applied to its entering, whichever way each is worded: "enters as a copy"
//! (Essence of the Wild, Infinite Reflection), "as this enters, you may have it become a copy
//! until end of turn" (Cursed Mirror), or a token created as a copy with exceptions (Soul
//! Separator). The last one decides what it is, and what those before it did (the exceptions
//! and "as this enters" choices included) no longer shows.

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::GameObject;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The name, power and toughness of an object followed across zones, as it is now.
fn shown(t: &TestGame, id: ObjectId) -> (String, (i32, i32)) {
    let id = t.g.current(id);
    (t.obj_now(id).chars.name.to_string(), t.pt(id))
}

/// The only token named `name`.
fn token<'a>(t: &'a TestGame, name: &str) -> &'a GameObject {
    let all: Vec<ObjectId> = t
        .named_on_battlefield(name)
        .into_iter()
        .filter(|o| t.obj_now(*o).is_token())
        .collect();
    assert_eq!(all.len(), 1, "tokens named {name}: {}", t.dump_log());
    t.obj_now(all[0])
}

#[test]
fn cursed_mirror_enters_as_essence_of_the_wild_in_either_order() {
    cr!("616.1c", "616.2", "613.7");
    ruling!(
        "Essence of the Wild",
        "If a creature such as Clone is entering under your control, there will be two copy effects to apply: the creature's own and Essence of the Wild's. No matter what order these effects are applied, the creature will be a copy of Essence of the Wild when it enters."
    );
    supported("Essence of the Wild");
    supported("March of the Machines");
    // With March of the Machines the Mirror would enter as a creature, so both copy effects
    // are there to choose from. Without it only the Mirror's own applies at first, and
    // Essence of the Wild's once that has made it a creature (CR 616.2). Either way it's
    // Essence of the Wild, not the chosen Grizzly Bears, this turn and later.
    for (march, first) in [(true, 0), (true, 1), (false, 0)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Essence of the Wild");
        if march {
            t.battlefield(P0, "March of the Machines");
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(bears)]);
        let mirror = cast_resolve(&mut t, P0, "Cursed Mirror", &[]);
        let what = format!("march {march}, first {first}: {}", t.dump_log());
        assert_eq!(replacement_choices(&t).len(), usize::from(march), "{what}");
        let essence = ("Essence of the Wild".to_string(), (6, 6));
        assert_eq!(shown(&t, mirror), essence, "{what}");
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(shown(&t, mirror), essence, "{what}");
    }
}

#[test]
fn cursed_mirror_enters_as_the_creature_infinite_reflection_enchants() {
    cr!("616.1c", "616.2", "613.7");
    ruling!(
        "Infinite Reflection",
        "If a creature such as Clone is entering under your control, there will be two copy effects to apply: the creature's own and Infinite Reflection's. No matter what order these effects are applied, the creature will be a copy of the enchanted creature when it enters."
    );
    supported("Infinite Reflection");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Infinite Reflection", &[obj(giant)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    let mirror = cast_resolve(&mut t, P0, "Cursed Mirror", &[]);
    let hill_giant = ("Hill Giant".to_string(), (3, 3));
    assert_eq!(shown(&t, mirror), hill_giant, "{}", t.dump_log());
    // "... except it has haste" was part of the Mirror's own copy effect.
    let now = t.obj_now(t.g.current(mirror));
    assert!(!now.has_keyword(KeywordKind::Haste), "{}", t.dump_log());
}

#[test]
fn a_double_faced_token_copys_exceptions_go_with_the_copy() {
    cr!("707.8a", "707.9", "616.1c", "613.7");
    ruling!(
        "Soul Separator",
        "If you copy a double-faced creature card with Soul Separator’s ability, the resulting Spirit token will be a double-faced token. The listed exceptions will apply to both the front and back faces of the Spirit token."
    );
    supported("Soul Separator");
    supported("Delver of Secrets // Insectile Aberration");
    // "Create a token that's a copy of that card, except it's 1/1, it's a Spirit in addition to
    // its other types, and it has flying": with Essence of the Wild the token enters as a copy
    // of that instead, an ordinary 6/6.
    for card in ["Grizzly Bears", "Delver of Secrets // Insectile Aberration"] {
        for essence in [false, true] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            if essence {
                t.battlefield(P0, "Essence of the Wild");
            }
            let separator = t.battlefield(P0, "Soul Separator");
            let exiled = t.graveyard(P0, card);
            let name = t.obj_now(exiled).chars.name.to_string();
            t.lands(P0, "Plains", 5);
            t.activate(P0, separator, 0, &[obj(exiled)]).unwrap();
            t.resolve();
            let what = format!("{card}, essence {essence}: {}", t.dump_log());
            if essence {
                // Both tokens (the Zombie is a creature entering under P0's control too).
                let tokens: Vec<&GameObject> = t
                    .named_on_battlefield("Essence of the Wild")
                    .into_iter()
                    .map(|o| t.obj_now(o))
                    .filter(|o| o.is_token())
                    .collect();
                assert_eq!(tokens.len(), 2, "{what}");
                for o in tokens {
                    assert_eq!(t.pt(o.id), (6, 6), "{what}");
                    assert!(!o.has_keyword(KeywordKind::Flying), "{what}");
                    assert!(!o.chars.has_subtype("Spirit"), "{what}");
                }
            } else {
                let spirit = token(&t, &name);
                assert_eq!(t.pt(spirit.id), (1, 1), "{what}");
                assert!(spirit.has_keyword(KeywordKind::Flying), "{what}");
                assert!(spirit.chars.has_subtype("Spirit"), "{what}");
                // The exceptions apply to the back face too: Insectile Aberration is 3/2.
                if card.contains("//") {
                    let id = spirit.id;
                    mtg_engine::dfc::transform(&mut t.g, id);
                    t.settle();
                    let (name, pt) = shown(&t, id);
                    assert_eq!((name.as_str(), pt), ("Insectile Aberration", (1, 1)));
                    assert!(t.obj_now(id).chars.has_subtype("Spirit"));
                }
            }
        }
    }
}

#[test]
fn cursed_mirror_copying_primal_plasma_makes_its_own_choice() {
    cr!("613.2a", "614.12", "707.2");
    ruling!(
        "Primal Plasma",
        "If an object enters the battlefield as a copy of Primal Plasma, it copies the values determined by its enters-the-battlefield replacement effect, but its power and toughness are determined by the copy's own enters-the-battlefield replacement effect. This can cause you to have a 3/3 creature with flying"
    );
    ruling!(
        "Cursed Mirror",
        "Any \"As [this creature] enters the battlefield\" or \"[This creature] enters the battlefield with\" abilities of the copied creature will also work."
    );
    supported("Primal Plasma");
    // P1's Primal Plasma became a 2/2 creature with flying. The Mirror becomes a copy of that
    // as it enters, and then P0's choice: a 3/3 (with the flying it copied), a 2/2 creature
    // with flying or a 1/6 creature with defender.
    for (pick, pt, defender) in [(0, (3, 3), false), (1, (2, 2), false), (2, (1, 6), true)] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.answer(P1, DecisionKind::Option, Answer::Index(1));
        let plasma = cast_resolve(&mut t, P1, "Primal Plasma", &[]);
        let plasma = t.g.current(plasma);
        assert_eq!(t.pt(plasma), (2, 2));
        assert!(t.obj_now(plasma).has_keyword(KeywordKind::Flying));
        t.set_step(P0, Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(plasma)]);
        t.answer(P0, DecisionKind::Option, Answer::Index(pick));
        let mirror = cast_resolve(&mut t, P0, "Cursed Mirror", &[]);
        let what = format!("pick {pick}: {}", t.dump_log());
        assert_eq!(
            shown(&t, mirror),
            ("Primal Plasma".to_string(), pt),
            "{what}"
        );
        let now = t.obj_now(t.g.current(mirror));
        assert!(now.has_keyword(KeywordKind::Flying), "{what}");
        assert!(now.has_keyword(KeywordKind::Haste), "{what}");
        assert_eq!(now.has_keyword(KeywordKind::Defender), defender, "{what}");
        // "... until end of turn": then it's Cursed Mirror again.
        t.advance_to(P1, Step::Upkeep);
        let now = t.obj_now(t.g.current(mirror));
        assert_eq!(now.chars.name.as_str(), "Cursed Mirror", "{what}");
    }
}
