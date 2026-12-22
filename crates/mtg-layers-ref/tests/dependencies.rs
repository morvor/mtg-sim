//! Dependencies (CR 613.8) and the ability-loss interactions they decide, with the rulings of
//! the cards involved.

mod common;
use common::*;
use mtg_data::{cr, ruling};

fn names(o: &ComputedObject) -> Vec<&str> {
    o.ability_names()
}

#[test]
fn blood_moon_turns_off_urborg_in_either_order() {
    ruling!(
        "Urborg, Tomb of Yawgmoth",
        "it won't turn lands into Swamps, no matter in what order those effects started to apply"
    );
    ruling!(
        "Blood Moon",
        "Nonbasic lands will lose any other land types and abilities they had"
    );
    ruling!(
        "Blood Moon",
        "This effect doesn't affect names or supertypes"
    );
    cr!("613.8a", "613.8b", "613.8c", "305.7", "305.6");
    for (urborg_ts, moon_ts) in [(1, 2), (2, 1)] {
        let out = run(
            vec![
                perm("urborg", urborg_ts, urborg()),
                perm("moon", moon_ts, blood_moon()),
                perm("forest", 3, forest()),
                perm("svog", 4, svogthos()),
            ],
            vec![],
        );
        let u = out.o("urborg");
        assert_eq!(
            u.subtypes,
            vec!["Mountain".to_string()],
            "urborg ts {urborg_ts}"
        );
        assert_eq!(names(u), vec!["{T}: Add {R}."]);
        assert_eq!(u.name.as_deref(), Some("Urborg, Tomb of Yawgmoth"));
        assert!(u.has_supertype(Legendary));
        let f = out.o("forest");
        assert_eq!(f.subtypes, vec!["Forest".to_string()]);
        assert_eq!(names(f), vec!["{T}: Add {G}."]);
        let s = out.o("svog");
        assert_eq!(s.subtypes, vec!["Mountain".to_string()]);
        assert_eq!(names(s), vec!["{T}: Add {R}."]);
        assert_eq!(
            out.applied_in("4"),
            vec!["moon:Nonbasic lands are Mountains."]
        );
    }
    // Without Blood Moon, Urborg makes every land a Swamp.
    let out = run(
        vec![perm("urborg", 1, urborg()), perm("forest", 3, forest())],
        vec![],
    );
    assert!(out.o("forest").has_subtype("Swamp"));
    assert!(
        out.o("forest").has_ability("{T}: Add {B}.")
            && out.o("forest").has_ability("{T}: Add {G}.")
    );
}

#[test]
fn magus_of_the_moon_keeps_working_without_its_abilities() {
    ruling!("Magus of the Moon", "If Magus of the Moon loses its abilities, it continues to turn nonbasic lands into Mountains");
    ruling!(
        "Magus of the Moon",
        "They gain the land type Mountain and gain the ability"
    );
    cr!("613.1d", "613.1f");
    for (magus_ts, humility_ts) in [(1, 2), (2, 1)] {
        let out = run(
            vec![
                perm("magus", magus_ts, magus_of_the_moon()),
                perm("humility", humility_ts, humility()),
                perm("svog", 3, svogthos()),
            ],
            vec![],
        );
        assert!(out.o("magus").abilities.is_empty());
        assert_eq!(out.o("magus").pt(), Some((1, 1)));
        assert_eq!(out.o("svog").subtypes, vec!["Mountain".to_string()]);
        assert_eq!(names(out.o("svog")), vec!["{T}: Add {R}."]);
    }
}

#[test]
fn mycosynth_lattice_applies_before_march_of_the_machines() {
    ruling!("Mycosynth Lattice", "Combined with March of the Machines from the Mirrodin set, this can then make those Auras become creatures");
    ruling!("Mycosynth Lattice", "Spells on the stack and cards in other zones aren't permanents, so those spells and cards don't become artifacts");
    ruling!(
        "Mycosynth Lattice",
        "makes everything, in every zone of the game, colorless"
    );
    cr!("613.8a", "613.8b", "613.1d", "613.1e");
    // March has the earlier timestamp, but depends on the Lattice (which changes what it
    // applies to), so the Lattice applies first.
    let out = run(
        vec![
            perm("march", 1, march_of_the_machines()),
            perm("lattice", 2, mycosynth_lattice()),
            perm("forest", 3, forest()),
            perm("rune", 4, rune_of_flight()).attached_to("forest"),
            perm("bear", 5, grizzly_bears()),
            card_in("hand-bear", Zone::Hand, grizzly_bears()),
        ],
        vec![],
    );
    assert_eq!(
        out.applied_in("4"),
        vec![
            "lattice:All permanents are artifacts in addition to their other types.",
            "march:Each noncreature artifact is an artifact creature with power and toughness each equal to its mana value."
        ]
    );
    let rune = out.o("rune");
    assert!(rune.is(Artifact) && rune.is(Creature) && rune.is(Enchantment));
    assert!(rune.has_subtype("Aura"));
    assert_eq!(rune.pt(), Some((2, 2)));
    assert_eq!(out.o("forest").pt(), Some((0, 0)));
    assert_eq!(out.o("lattice").pt(), Some((6, 6)));
    assert_eq!(out.o("march").pt(), Some((4, 4)));
    assert_eq!(out.o("bear").pt(), Some((2, 2)));
    assert!(out.o("bear").is(Artifact));
    for id in ["rune", "forest", "bear", "hand-bear"] {
        assert!(out.o(id).colors.is_empty(), "{id}");
    }
    assert!(!out.o("hand-bear").is(Artifact));
}

#[test]
fn life_and_limb_and_blood_moon_form_a_loop() {
    cr!("613.8a", "613.8b", "205.1a", "205.3c");
    let objs = |ll_ts: u64, moon_ts: u64| {
        let mut sap = perm("sap", 5, saproling_token());
        sap.token = true;
        vec![
            perm("ll", ll_ts, life_and_limb()),
            perm("moon", moon_ts, blood_moon()),
            perm("trop", 3, tropical_island()),
            sap,
        ]
    };
    // Each depends on the other: Blood Moon on Life and Limb (which makes the Saproling a
    // nonbasic land), Life and Limb on Blood Moon (which stops Tropical Island being a
    // Forest). In a loop, timestamp order decides.
    let out = run(objs(1, 2), vec![]);
    let trop = out.o("trop");
    assert!(trop.is(Creature) && trop.is(Land));
    assert!(trop.has_subtype("Mountain") && trop.has_subtype("Saproling"));
    assert!(!trop.has_subtype("Forest") && !trop.has_subtype("Island"));
    assert_eq!(trop.pt(), Some((1, 1)));
    assert_eq!(trop.colors, vec![Green]);
    assert_eq!(names(trop), vec!["{T}: Add {R}."]);
    let sap = out.o("sap");
    assert!(sap.is(Land) && sap.has_subtype("Mountain") && !sap.has_subtype("Forest"));

    let out = run(objs(2, 1), vec![]);
    let trop = out.o("trop");
    assert!(!trop.is(Creature));
    assert_eq!(trop.subtypes, vec!["Mountain".to_string()]);
    let sap = out.o("sap");
    assert!(sap.is(Land) && sap.is(Creature));
    assert!(sap.has_subtype("Forest") && sap.has_subtype("Saproling"));
    assert!(sap.has_ability("{T}: Add {G}."));
}

#[test]
fn life_and_limb_types_keep_their_correlation() {
    ruling!(
        "Life and Limb",
        "Each subtype maintains its correlation to the proper type"
    );
    ruling!("Life and Limb", "Each Forest has the ability");
    cr!("205.1a", "205.3c", "305.6");
    let mut sap = perm("sap", 2, saproling_token());
    sap.token = true;
    let objs = || {
        vec![
            perm("ll", 1, life_and_limb()),
            perm("forest", 3, forest()),
            sap.clone(),
        ]
    };
    let out = run(objs(), vec![]);
    for id in ["forest", "sap"] {
        let o = out.o(id);
        assert!(o.is(Creature) && o.is(Land), "{id}");
        assert!(
            o.has_subtype("Forest") && o.has_subtype("Saproling"),
            "{id}"
        );
        assert!(o.has_ability("{T}: Add {G}."), "{id}");
        assert_eq!(o.pt(), Some((1, 1)), "{id}");
        assert_eq!(o.colors, vec![Green], "{id}");
    }
    assert!(out.o("forest").has_supertype(Basic));
    // Removing the creature type takes the creature types with it, not the land types.
    let out = run(
        objs(),
        vec![eff(
            "forest-not-creature",
            10,
            &["forest"],
            vec![Modification::RemoveCardTypes(vec![Creature])],
        )],
    );
    assert_eq!(out.o("forest").subtypes, vec!["Forest".to_string()]);
    assert!(!out.o("forest").is(Creature));
}

#[test]
fn starfield_of_nyx_depends_on_what_changes_its_enchantment_count() {
    cr!("613.8a", "613.8b", "611.3a");
    let sylvan_library = Characteristics::card("Sylvan Library", "{1}{G}", &[Enchantment])
        .with_ability(kw(
            "At the beginning of your draw step, you may draw two additional cards.",
        ));
    let base = || {
        vec![
            perm("starfield", 1, starfield_of_nyx()),
            perm("leyline", 2, leyline_of_sanctity()),
            perm("words", 3, words_of_worship()),
            perm("worship", 4, worship()),
        ]
    };
    // Five enchantments: the others are creatures.
    let mut five = base();
    five.push(perm("library", 5, sylvan_library));
    let out = run(five, vec![]);
    assert_eq!(out.o("leyline").pt(), Some((4, 4)));
    assert_eq!(out.o("words").pt(), Some((3, 3)));
    assert_eq!(out.o("library").pt(), Some((2, 2)));
    assert!(!out.o("starfield").is(Creature));
    // Song of the Dryads (the fifth enchantment, later timestamp) makes Worship a land: the
    // count drops to four, so Starfield's effect doesn't exist once Song's has applied, and
    // Starfield's effect depends on Song's.
    let mut with_song = base();
    with_song.push(perm("song", 10, song_of_the_dryads()).attached_to("worship"));
    let out = run(with_song, vec![]);
    assert_eq!(out.o("worship").card_types, vec![Land]);
    assert!(out.o("worship").colors.is_empty());
    assert!(!out.o("leyline").is(Creature));
    assert!(!out.o("words").is(Creature));
    assert_eq!(
        out.applied_in("4"),
        vec!["song:Enchanted permanent is a colorless Forest land."]
    );
}

#[test]
fn conspiracy_waits_for_march_of_the_machines() {
    ruling!("Conspiracy", "This can grant a creature type to animated lands and artifacts that would otherwise have no creature type");
    ruling!(
        "Conspiracy",
        "Affected spells, cards, and creatures lose all of their other creature types"
    );
    cr!("613.8a", "613.8b");
    let out = run(
        vec![
            perm("conspiracy", 1, conspiracy()).with_choice("creature_type", "Elf"),
            perm("march", 2, march_of_the_machines()),
            perm("ring", 3, sol_ring()),
            perm("bear", 4, grizzly_bears()),
        ],
        vec![],
    );
    let ring = out.o("ring");
    assert!(ring.is(Creature));
    assert_eq!(ring.subtypes, vec!["Elf".to_string()]);
    assert_eq!(ring.pt(), Some((1, 1)));
    assert_eq!(out.o("bear").subtypes, vec!["Elf".to_string()]);
}

#[test]
fn humility_stops_a_lords_effects_whatever_the_timestamps() {
    cr!("613.8a", "613.8c", "604.2");
    for (king_ts, humility_ts) in [(1, 2), (2, 1)] {
        let out = run(
            vec![
                perm("king", king_ts, goblin_king()),
                perm("humility", humility_ts, humility()),
                perm("goblin", 3, raging_goblin()),
            ],
            vec![],
        );
        let g = out.o("goblin");
        assert!(
            g.abilities.is_empty(),
            "king ts {king_ts}: {:?}",
            g.ability_names()
        );
        assert_eq!(g.pt(), Some((1, 1)));
        assert!(out.o("king").abilities.is_empty());
        assert_eq!(out.o("king").pt(), Some((1, 1)));
    }
    // Without Humility the lord works.
    let out = run(
        vec![
            perm("king", 1, goblin_king()),
            perm("goblin", 3, raging_goblin()),
        ],
        vec![],
    );
    assert_eq!(out.o("goblin").pt(), Some((2, 2)));
    assert!(out.o("goblin").has_ability("Mountainwalk"));
}

#[test]
fn humility_and_opalescence_by_timestamp() {
    ruling!("Humility", "The rest of it will apply even if the permanent loses its ability before it's finished applying");
    ruling!("Opalescence", "Does not animate itself");
    cr!("613.6", "613.1d", "613.1f", "613.4b", "613.7");
    // Opalescence entered before Humility.
    let out = run(
        vec![
            perm("opal", 1, opalescence()),
            perm("humility", 2, humility()),
            perm("worship", 3, worship()),
        ],
        vec![],
    );
    for id in ["humility", "worship"] {
        let o = out.o(id);
        assert!(o.is(Creature) && o.is(Enchantment), "{id}");
        assert!(o.abilities.is_empty(), "{id}");
        assert_eq!(o.pt(), Some((1, 1)), "{id}");
    }
    assert!(!out.o("opal").is(Creature));
    // Humility entered before Opalescence.
    let out = run(
        vec![
            perm("humility", 1, humility()),
            perm("opal", 2, opalescence()),
            perm("worship", 3, worship()),
        ],
        vec![],
    );
    for id in ["humility", "worship"] {
        assert!(out.o(id).abilities.is_empty(), "{id}");
        assert_eq!(out.o(id).pt(), Some((4, 4)), "{id}");
    }
}

#[test]
fn humility_and_two_opalescences() {
    ruling!("Humility", "If the timestamp order is Opalescence, Humility, Opalescence, the second Opalescence is 1/1");
    ruling!("Opalescence", "But can be animated by another Opalescence");
    cr!("613.6", "613.7");
    let run3 = |order: [&str; 3]| {
        let objs = order
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let c = if id.starts_with("opal") {
                    opalescence()
                } else {
                    humility()
                };
                perm(id, i as u64 + 1, c)
            })
            .collect();
        run(objs, vec![])
    };
    let out = run3(["opal1", "humility", "opal2"]);
    assert_eq!(out.o("opal2").pt(), Some((1, 1)));
    assert_eq!(out.o("humility").pt(), Some((4, 4)));
    assert_eq!(out.o("opal1").pt(), Some((4, 4)));
    let out = run3(["opal1", "opal2", "humility"]);
    for id in ["opal1", "opal2", "humility"] {
        assert_eq!(out.o(id).pt(), Some((1, 1)), "{id}");
        assert!(out.o(id).abilities.is_empty(), "{id}");
    }
    let out = run3(["humility", "opal1", "opal2"]);
    for id in ["opal1", "opal2", "humility"] {
        assert_eq!(out.o(id).pt(), Some((4, 4)), "{id}");
    }
}

#[test]
fn player_effects_come_after_objects() {
    cr!("613.10", "613.1f");
    // Leyline of Sanctity animated by Opalescence and stripped by Humility: its controller
    // no longer has hexproof.
    let out = run(
        vec![
            perm("opal", 1, opalescence()),
            perm("humility", 2, humility()),
            perm("leyline", 3, leyline_of_sanctity()),
        ],
        vec![],
    );
    assert!(out.player(0).unwrap().abilities.is_empty());
    let out = run(
        vec![
            perm("humility", 2, humility()),
            perm("leyline", 3, leyline_of_sanctity()),
        ],
        vec![],
    );
    assert_eq!(
        out.player(0).unwrap().abilities,
        vec!["Hexproof".to_string()]
    );
    // And player effects among themselves go in timestamp order.
    let out = run(
        vec![perm("leyline", 3, leyline_of_sanctity())],
        vec![ContinuousEffect::resolved(
            "lose-hexproof",
            1,
            10,
            Affects::Players(PlayerSet::All),
            vec![Modification::PlayerRemoveAbilities(vec!["Hexproof".into()])],
        )],
    );
    assert!(out.player(0).unwrap().abilities.is_empty());
}

#[test]
fn effects_in_a_loop_wait_for_an_effect_outside_it() {
    cr!("613.8b", "613.8c");
    // Life and Limb and Blood Moon depend on each other; Life and Limb also depends on a
    // later resolved effect making Ruins a Forest (it changes what Life and Limb applies to).
    // The loop waits for that effect as a whole: it applies first, though its timestamp is
    // the latest, and Blood Moon (which depends on nothing outside the loop) waits with Life
    // and Limb rather than applying before it.
    let mut sap = perm("sap", 5, saproling_token());
    sap.token = true;
    let out = run(
        vec![
            perm("ll", 1, life_and_limb()),
            perm("moon", 2, blood_moon()),
            perm("trop", 3, tropical_island()),
            perm(
                "ruins",
                4,
                Characteristics::card("Ruins", "", &[Land]).with_ability(kw("{T}: Add {C}.")),
            ),
            sap,
        ],
        vec![eff(
            "to-forest",
            20,
            &["ruins"],
            vec![Modification::add_types(&[], &["Forest"])],
        )],
    );
    // "to-forest" (timestamp 20) applies first; then the loop in timestamp order: Life and
    // Limb (Tropical Island, the Saproling and Ruins are Forests or Saprolings), then Blood
    // Moon.
    assert_eq!(out.applied_in("4")[0], "to-forest");
    let ruins = out.o("ruins");
    assert!(ruins.is(Creature) && ruins.has_subtype("Mountain") && !ruins.has_subtype("Forest"));
    assert_eq!(ruins.pt(), Some((1, 1)));
}
