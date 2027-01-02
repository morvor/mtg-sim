//! The timestamp of a static ability's continuous effect (CR 613.7a): the object's, or that
//! of the effect that gave the object the ability, whichever is later, for every way an object
//! comes to have an ability. README reading 6 gives the reasons for the copy cases.
//!
//! The boards use made-up permanents whose order-sensitive effects ("creatures are blue",
//! "creatures have base power and toughness 1/1") show on a bystander which was applied last.

mod common;
use common::*;
use mtg_data::{cr, cr_example};

fn plain() -> Characteristics {
    Characteristics::card("Plain Thing", "{1}", &[Artifact])
}

/// An artifact with "Creatures are [color]." (layer 5).
fn paints(c: Color) -> Characteristics {
    Characteristics::card(&format!("{c:?} Paint"), "{1}", &[Artifact]).with_ability(paint(c))
}

fn paint(c: Color) -> Ability {
    Ability::static_(
        &format!("Creatures are {c:?}."),
        EffectSpec::new(
            Affects::matching(creatures()),
            vec![Modification::set_colors(&[c])],
        ),
    )
}

/// "Creatures have base power and toughness N/N." (layer 7b).
fn sizes(n: i64) -> Ability {
    Ability::static_(
        &format!("Creatures have base power and toughness {n}/{n}."),
        EffectSpec::new(
            Affects::matching(creatures()),
            vec![Modification::set_pt(n, n)],
        ),
    )
}

fn sized(n: i64) -> Characteristics {
    plain().with_ability(sizes(n))
}

/// The card a copy effect copies, where its own static abilities don't function.
fn model(c: Characteristics) -> Object {
    card_in("model", Zone::Graveyard, c)
}

fn bear() -> Object {
    perm("bear", 0, grizzly_bears())
}

fn no_exceptions() -> CopyExceptions {
    CopyExceptions::default()
}

// ----- printed and token-defined abilities -----

#[test]
fn a_printed_ability_has_its_objects_timestamp() {
    cr!("613.7", "613.7a", "613.7d");
    // No effect gave the object its ability: the object's timestamp is the only one there is,
    // wherever the objects stand in the input.
    for (blue, red, last) in [(3, 5, Red), (7, 5, Blue)] {
        for token in [false, true] {
            let mut b = perm("blue", blue, paints(Blue));
            b.token = token;
            let out = run(vec![b, bear(), perm("red", red, paints(Red))], vec![]);
            assert_eq!(out.o("bear").colors, vec![last], "blue at {blue}");
        }
    }
}

// ----- copied abilities -----

#[test]
fn a_copied_ability_has_the_copy_effects_timestamp_if_later() {
    cr!("613.7a", "613.7b", "707.2a", "613.9");
    // "shape" entered at 1, "red" at 5. Becoming a copy of a blue-painting artifact at 10 is
    // what gives shape the ability, so its effect is later than red's.
    let board = |copied_at: u64, red: u64| {
        let out = run(
            vec![
                perm("shape", 1, plain()),
                perm("red", red, paints(Red)),
                bear(),
                model(paints(Blue)),
            ],
            vec![copy_eff(
                "copy",
                copied_at,
                "shape",
                "model",
                no_exceptions(),
            )],
        );
        out.o("bear").colors.clone()
    };
    assert_eq!(board(10, 5), vec![Blue]);
    // Controls: shape was already a copy when red entered; red entered after both.
    assert_eq!(board(4, 5), vec![Red]);
    assert_eq!(board(10, 15), vec![Red]);
}

#[test]
fn the_copied_objects_timestamp_doesnt_matter() {
    cr!("613.7a", "707.2");
    // The object copied has the latest timestamp of all: it isn't among the copiable values,
    // so only the copy effect's counts.
    for (copied_at, last) in [(10, Blue), (4, Red)] {
        let mut m = model(paints(Blue));
        m.timestamp = 99;
        let out = run(
            vec![
                perm("shape", 1, plain()),
                perm("red", 5, paints(Red)),
                bear(),
                m,
            ],
            vec![copy_eff(
                "copy",
                copied_at,
                "shape",
                "model",
                no_exceptions(),
            )],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
}

#[test]
fn an_object_that_enters_as_a_copy_is_like_any_other() {
    cr!("613.7a", "613.7d", "707.5");
    // The copy effect and the object have the same timestamp, so the copied ability has the
    // one a printed ability would.
    for (entered, last) in [(4, Red), (6, Blue)] {
        for printed in [false, true] {
            let (c, effects) = if printed {
                (paints(Blue), vec![])
            } else {
                let e = copy_eff("copy", entered, "clone", "model", no_exceptions());
                (clone_card(), vec![e])
            };
            let out = run(
                vec![
                    perm("clone", entered, c),
                    perm("red", 5, paints(Red)),
                    bear(),
                    model(paints(Blue)),
                ],
                effects,
            );
            assert_eq!(out.o("bear").colors, vec![last], "entered at {entered}");
        }
    }
}

#[test]
fn an_ability_the_copy_effect_adds_has_that_effects_timestamp() {
    cr!("613.7a", "707.9a");
    // "... except it has 'Creatures are blue.'"
    for (copied_at, last) in [(10, Blue), (4, Red)] {
        let out = run(
            vec![
                perm("shape", 1, plain()),
                perm("red", 5, paints(Red)),
                bear(),
                model(craw_wurm()),
            ],
            vec![copy_eff(
                "copy",
                copied_at,
                "shape",
                "model",
                CopyExceptions {
                    add_abilities: vec![paint(Blue)],
                    ..Default::default()
                },
            )],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
}

#[test]
fn a_later_copy_effect_gives_the_abilities_anew() {
    cr!("613.7a", "707.3", "707.4", "707.2b");
    // shape copies the blue painter at 4 and again at 10; "second" copies shape (by then a
    // blue painter) at the time given. Red is at 7.
    let board = |again: Option<u64>, second: Option<u64>| {
        let mut effects = vec![copy_eff("first", 4, "shape", "model", no_exceptions())];
        effects.extend(again.map(|t| copy_eff("again", t, "shape", "model", no_exceptions())));
        effects.extend(second.map(|t| copy_eff("second", t, "other", "shape", no_exceptions())));
        let out = run(
            vec![
                perm("shape", 1, plain()),
                perm("other", 2, plain()),
                perm("red", 7, paints(Red)),
                bear(),
                model(paints(Blue)),
            ],
            effects,
        );
        out.o("bear").colors.clone()
    };
    assert_eq!(board(None, None), vec![Red]);
    assert_eq!(board(Some(10), None), vec![Blue]);
    assert_eq!(board(None, Some(10)), vec![Blue]);
    // Copying a copy before red entered changes nothing.
    assert_eq!(board(None, Some(6)), vec![Red]);
}

#[test]
fn abilities_a_copy_retains_are_still_the_objects_own() {
    cr!("613.7a", "707.9c");
    // "... except it doesn't copy that object's abilities": the object "instead retain[s its]
    // original values", which the copy effect didn't create.
    let out = run(
        vec![
            perm("blue", 1, paints(Blue)),
            perm("red", 5, paints(Red)),
            bear(),
            model(craw_wurm()),
        ],
        vec![copy_eff(
            "copy",
            10,
            "blue",
            "model",
            CopyExceptions {
                retain: vec![CharKind::Abilities],
                ..Default::default()
            },
        )],
    );
    assert_eq!(out.o("blue").name.as_deref(), Some("Craw Wurm"));
    assert_eq!(out.o("blue").abilities, vec![paint(Blue)]);
    assert_eq!(out.o("bear").colors, vec![Red]);
    // Abilities from an earlier copy effect, retained by a later one, keep the earlier one's.
    for (first, last) in [(6, Blue), (4, Red)] {
        let out = run(
            vec![
                perm("shape", 1, plain()),
                perm("red", 5, paints(Red)),
                bear(),
                model(paints(Blue)),
                card_in("wurm", Zone::Graveyard, craw_wurm()),
            ],
            vec![
                copy_eff("first", first, "shape", "model", no_exceptions()),
                copy_eff(
                    "later",
                    10,
                    "shape",
                    "wurm",
                    CopyExceptions {
                        retain: vec![CharKind::Abilities],
                        ..Default::default()
                    },
                ),
            ],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
}

#[test]
fn a_retained_ability_that_copies_applies_once() {
    cr!("613.6", "707.9c");
    // "This is a copy of [model], except it doesn't copy its abilities": the ability is still
    // the same one afterwards, so its effect has been applied in layer 1a.
    let own = Ability::static_(
        "Copies the model",
        EffectSpec::new(
            Affects::Source,
            vec![Modification::copy_with(
                "model",
                CopyExceptions {
                    retain: vec![CharKind::Abilities],
                    ..Default::default()
                },
            )],
        ),
    );
    let out = run(
        vec![
            perm("shape", 1, plain().with_ability(own)),
            model(craw_wurm()),
        ],
        vec![],
    );
    assert_eq!(out.o("shape").pt(), Some((6, 4)));
    assert_eq!(out.applied_in("1a"), vec!["shape:Copies the model"]);
}

#[test]
fn a_static_abilitys_copy_effect_gives_abilities_its_own_timestamp() {
    cr!("613.7a", "707.2c");
    // An Aura with "Enchanted permanent is a copy of [model]": the copy effect has the Aura's
    // timestamp, and so has the ability it gives the older enchanted permanent.
    let aura = Characteristics::card("Copying Aura", "{U}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(Ability::static_(
            "Enchanted permanent is a copy of the model.",
            EffectSpec::new(Affects::Attached, vec![Modification::copy_of("model")]),
        ));
    for (aura_at, host_at, last) in [(10, 1, Blue), (4, 1, Red), (4, 9, Blue)] {
        let out = run(
            vec![
                perm("host", host_at, plain()),
                perm("aura", aura_at, aura.clone()).attached_to("host"),
                perm("red", 5, paints(Red)),
                bear(),
                model(paints(Blue)),
            ],
            vec![],
        );
        assert_eq!(out.o("bear").colors, vec![last], "{aura_at}, {host_at}");
    }
}

#[test]
fn a_copied_ability_that_grants_an_ability() {
    cr!("613.7a");
    // The ability granted is created by the copied ability's effect, whose timestamp is the
    // copy effect's: "holder" (at 2) has 2/2-making from 10, or from 4.
    let grants = plain().with_ability(Ability::static_(
        "Holders have a sizing ability.",
        EffectSpec::new(
            Affects::objects(&["holder"]),
            vec![Modification::add_abilities(vec![sizes(2)])],
        ),
    ));
    for (copied_at, pt) in [(10, (2, 2)), (4, (1, 1))] {
        let out = run(
            vec![
                perm("shape", 1, plain()),
                perm("holder", 2, plain()),
                perm("one", 5, sized(1)),
                bear(),
                model(grants.clone()),
            ],
            vec![copy_eff(
                "copy",
                copied_at,
                "shape",
                "model",
                no_exceptions(),
            )],
        );
        assert_eq!(out.o("bear").pt(), Some(pt));
    }
}

// ----- real cards -----

#[test]
fn becoming_a_copy_of_opalescence_after_humility() {
    cr!("613.7a", "613.6", "613.4b", "707.4");
    // An enchantment on the battlefield since 1 becomes a copy of Opalescence after (10) or
    // before (3) Humility entered (5). Its 7b part is applied after or before Humility's.
    for (copied_at, pt) in [(10, (4, 4)), (3, (1, 1))] {
        let out = run(
            vec![
                perm("old", 1, worship()),
                perm("humility", 5, humility()),
                model(opalescence()),
            ],
            vec![copy_eff("copy", copied_at, "old", "model", no_exceptions())],
        );
        assert_eq!(out.o("humility").pt(), Some(pt), "copied at {copied_at}");
        assert!(out.o("humility").abilities.is_empty());
    }
}

#[test]
fn becoming_a_copy_of_colossus_hammer_while_attached() {
    cr!("613.7a", "613.7e", "113.10c", "613.9");
    // An Equipment attached since 5; the creature gained flying at 8. Becoming a copy of
    // Colossus Hammer doesn't attach the Equipment again, but "loses flying" begins then.
    let equipment =
        Characteristics::card("Plain Equipment", "{1}", &[Artifact]).with_subtypes(&["Equipment"]);
    for (copied_at, flies) in [(10, false), (6, true)] {
        let out = run(
            vec![
                perm("bear", 1, grizzly_bears()),
                perm("equipment", 5, equipment.clone()).attached_to("bear"),
                model(colossus_hammer()),
            ],
            vec![
                copy_eff("copy", copied_at, "equipment", "model", no_exceptions()),
                eff(
                    "wings",
                    8,
                    &["bear"],
                    vec![Modification::add_keywords(&["Flying"])],
                ),
            ],
        );
        assert_eq!(out.o("bear").has_ability("Flying"), flies);
        assert_eq!(out.o("bear").pt(), Some((12, 12)));
    }
}

#[test]
fn a_dependency_overrides_a_copied_abilitys_timestamp() {
    cr!("613.8", "613.8a", "305.7");
    // A land becomes a copy of Urborg before or after Blood Moon entered: Urborg's effect
    // depends on Blood Moon's, which removes its ability, so the order never changes.
    for copied_at in [3, 10] {
        let out = run(
            vec![
                perm("land", 1, gavony_township()),
                perm("moon", 5, blood_moon()),
                perm("island", 2, island()),
                model(urborg()),
            ],
            vec![copy_eff(
                "copy",
                copied_at,
                "land",
                "model",
                no_exceptions(),
            )],
        );
        assert_eq!(out.o("land").subtypes, vec!["Mountain".to_string()]);
        assert_eq!(out.o("island").subtypes, vec!["Island".to_string()]);
    }
}

// ----- a new timestamp for the object -----

#[test]
fn a_new_object_timestamp_keeps_the_order_of_copied_and_granted_abilities() {
    cr!("613.7a", "613.7f");
    cr_example!("613.7a", "rune of flight is an aura");
    // shape has "2/2" from a copy effect and "3/3" from a granting effect, in either order;
    // "one" makes creatures 1/1 at 15. While shape's timestamp is old, one's effect is last;
    // once shape has a newer one (20), its two effects are later, in the same order as before.
    let board = |copied_at: u64, granted_at: u64, shape: u64| {
        let out = run(
            vec![
                perm("shape", shape, plain()),
                perm("one", 15, sized(1)),
                bear(),
                model(sized(2)),
            ],
            vec![
                copy_eff("copy", copied_at, "shape", "model", no_exceptions()),
                eff(
                    "grant",
                    granted_at,
                    &["shape"],
                    vec![Modification::add_abilities(vec![sizes(3)])],
                ),
            ],
        );
        out.o("bear").pt().unwrap()
    };
    assert_eq!(board(10, 12, 1), (1, 1));
    assert_eq!(board(10, 12, 20), (3, 3));
    assert_eq!(board(12, 10, 1), (1, 1));
    assert_eq!(board(12, 10, 20), (2, 2));
    // Both later than "one" with shape's timestamp still old: the same two orders.
    assert_eq!(board(16, 17, 1), (3, 3));
    assert_eq!(board(17, 16, 1), (2, 2));
}

#[test]
fn a_granted_ability_is_after_the_objects_printed_one() {
    cr!("613.7a");
    // Control for the above with the object's own ability: printed, then granted at 3.
    for shape in [1, 20] {
        let out = run(
            vec![perm("shape", shape, sized(2)), bear()],
            vec![eff(
                "grant",
                3,
                &["shape"],
                vec![Modification::add_abilities(vec![sizes(3)])],
            )],
        );
        assert_eq!(out.o("bear").pt(), Some((3, 3)));
    }
}

// ----- text-changing effects -----

#[test]
fn full_text_gives_abilities_the_text_changing_effects_timestamp() {
    cr!("613.7a", "612.6", "107.3j");
    let painter = || {
        let mut c = craw_wurm().with_ability(paint(Blue));
        c.name = Some("Painting Wurm".into());
        card_in("top", Zone::Graveyard, c)
    };
    // Volrath's Shapeshifter's own static ability: the effect has the Shapeshifter's
    // timestamp, so nothing differs from a printed ability.
    for (at, last) in [(1, Red), (6, Blue)] {
        let out = run(
            vec![
                perm("vs", at, volraths_shapeshifter("top")),
                perm("red", 5, paints(Red)),
                bear(),
                painter(),
            ],
            vec![],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
    // An older creature that became a copy of the Shapeshifter at 10 or at 4.
    for (copied_at, last) in [(10, Blue), (4, Red)] {
        let out = run(
            vec![
                perm("old", 1, grizzly_bears()),
                perm("red", 5, paints(Red)),
                bear(),
                painter(),
                model(volraths_shapeshifter("top")),
            ],
            vec![copy_eff("copy", copied_at, "old", "model", no_exceptions())],
        );
        assert_eq!(out.o("old").name.as_deref(), Some("Painting Wurm"));
        assert_eq!(out.o("bear").colors, vec![last]);
    }
}

#[test]
fn changing_a_word_of_an_ability_doesnt_change_its_timestamp() {
    cr!("613.7a", "612.1", "612.2");
    // The ability was there before the text-changing effect, which only changes its words.
    let swap = || text_swap("swap", 10, "blue", Word::Color(Blue), Word::Color(Green));
    for (red, last) in [(5, Red), (1, Green)] {
        let out = run(
            vec![
                perm("blue", 2, paints(Blue)),
                perm("red", red, paints(Red)),
                bear(),
            ],
            vec![swap()],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
    // A copied ability with a word changed keeps the copy effect's.
    for (copied_at, last) in [(7, Green), (4, Red)] {
        let out = run(
            vec![
                perm("blue", 1, plain()),
                perm("red", 5, paints(Red)),
                bear(),
                model(paints(Blue)),
            ],
            vec![
                copy_eff("copy", copied_at, "blue", "model", no_exceptions()),
                swap(),
            ],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
}

// ----- flipped and face-down permanents -----

#[test]
fn the_flipped_half_of_a_copied_flip_card() {
    cr!("613.7a", "707.3", "710.2");
    let flip_card = || {
        let mut c = nezumi_shortfang();
        c.flip.as_mut().expect("a flip card").abilities = vec![paint(Blue)];
        c
    };
    let flipped = |c: Characteristics| {
        let mut o = perm("flipped", 1, c);
        o.flipped = true;
        o
    };
    // A flipped permanent becomes a copy of an unflipped flip card: it has the flipped half's
    // ability from the copy effect.
    for (copied_at, last) in [(10, Blue), (4, Red)] {
        let out = run(
            vec![
                flipped(jushi_apprentice()),
                perm("red", 5, paints(Red)),
                bear(),
                model(flip_card()),
            ],
            vec![copy_eff(
                "copy",
                copied_at,
                "flipped",
                "model",
                no_exceptions(),
            )],
        );
        assert_eq!(out.o("bear").colors, vec![last]);
    }
    // Its own flipped half has the permanent's timestamp (flipping gives no new one).
    let out = run(
        vec![flipped(flip_card()), perm("red", 5, paints(Red)), bear()],
        vec![],
    );
    assert_eq!(out.o("bear").colors, vec![Red]);
}

#[test]
fn a_face_down_permanents_listed_abilities_arent_from_a_copy_effect() {
    cr!("613.7a", "613.7f", "708.2", "708.10");
    let board = |face_down: bool, ts: u64, red: u64| {
        let mut o = perm("fd", ts, grinning_demon());
        o.face_down = face_down;
        // (A made-up face-down ability; real ones have ward or nothing.)
        o.face_down_characteristics = Some(
            Characteristics {
                card_types: vec![Creature],
                colors: Some(vec![]),
                ..Default::default()
            }
            .with_pt(2, 2)
            .with_ability(paint(Green)),
        );
        let out = run(
            vec![
                o,
                perm("red", red, paints(Red)),
                bear(),
                model(paints(Blue)),
            ],
            vec![copy_eff("copy", 10, "fd", "model", no_exceptions())],
        );
        out.o("bear").colors.clone()
    };
    // Turned face down at 4, a copy since 10: what it has is from its face-down status.
    assert_eq!(board(true, 4, 5), vec![Red]);
    assert_eq!(board(true, 6, 5), vec![Green]);
    // Turned face up at 12, after red entered at 11: its timestamp is later than the copy's.
    assert_eq!(board(false, 12, 11), vec![Blue]);
    assert_eq!(board(false, 12, 13), vec![Red]);
}

// ----- simultaneous timestamps -----

#[test]
fn a_static_ability_is_before_a_resolved_effect_that_began_with_it() {
    cr!("613.7n", "613.7a");
    // An object enters as a copy of something with "This creature is blue", under an effect
    // that makes it red as it enters (611.2e): red is later. So it is if the object was there
    // and the same resolving spell makes it a copy and red.
    let own_blue = grizzly_bears().with_ability(Ability::static_(
        "This creature is blue.",
        EffectSpec::new(Affects::Source, vec![Modification::set_colors(&[Blue])]),
    ));
    for entered in [1, 7] {
        for red_at in [6, 7, 8] {
            let out = run(
                vec![perm("x", entered, plain()), model(own_blue.clone())],
                vec![
                    eff(
                        "red",
                        red_at,
                        &["x"],
                        vec![Modification::set_colors(&[Red])],
                    ),
                    copy_eff("copy", 7, "x", "model", no_exceptions()),
                ],
            );
            let last = if red_at < 7 { Blue } else { Red };
            assert_eq!(out.o("x").colors, vec![last], "{entered}, {red_at}");
        }
    }
    // A granted ability shares the granting effect's timestamp, so 613.7n orders it too: an
    // effect that gives "base power and toughness 1/1" as an ability and sets 4/4 itself.
    let out = run(
        vec![bear()],
        vec![eff(
            "both",
            7,
            &["bear"],
            vec![
                Modification::add_abilities(vec![sizes(1)]),
                Modification::set_pt(4, 4),
            ],
        )],
    );
    assert_eq!(out.o("bear").pt(), Some((4, 4)));
}
