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
fn a_loop_waits_for_what_its_oldest_member_depends_on() {
    cr!("613.8b", "613.8c");
    // Life and Limb and Blood Moon depend on each other; Life and Limb also depends on a
    // later resolved effect making Ruins a Forest (it changes what Life and Limb applies to).
    // Life and Limb is the loop's oldest member, so the loop waits for that effect: it applies
    // first, though its timestamp is the latest, and Blood Moon (which depends on nothing
    // outside the loop) waits for Life and Limb, the older member of its loop.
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

const CONSPIRACY: &str = "conspiracy:Creatures you control are the chosen type.";
const NEXUS: &str = "nexus:Creatures you control are every creature type.";
const LIFE_AND_LIMB: &str = "ll:All Forests and all Saprolings are 1/1 green Saproling creatures and Forest lands in addition to their other types.";
const BLOOD_MOON: &str = "moon:Nonbasic lands are Mountains.";
const OMEN: &str =
    "omen:Lands you control are every basic land type in addition to their other types.";
const YAVIMAYA: &str = "yavimaya:Each land is a Forest in addition to its other land types.";

/// The object's land types among the basic ones.
fn basic_land_types(o: &ComputedObject) -> Vec<&'static str> {
    ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .filter(|t| o.has_subtype(t))
        .collect()
}

/// A 1/1 green Saproling creature land whose only land type is Mountain: what Life and Limb,
/// then Blood Moon, make of a nonbasic object.
fn assert_saproling_mountain(o: &ComputedObject) {
    assert!(o.is(Creature) && o.is(Land), "{}", o.id);
    assert!(o.has_subtype("Saproling"), "{}", o.id);
    assert_eq!(basic_land_types(o), vec!["Mountain"], "{}", o.id);
    assert_eq!(o.pt(), Some((1, 1)), "{}", o.id);
    assert_eq!(o.colors, vec![Green], "{}", o.id);
    assert_eq!(names(o), vec!["{T}: Add {R}."], "{}", o.id);
}

#[test]
fn life_and_limb_and_blood_moon_wait_for_prismatic_omen() {
    cr!("613.8a", "613.8b", "613.8c", "305.7");
    let board = |saproling_controller| {
        let mut sap = perm("sap", 6, saproling_token()).controlled_by(saproling_controller);
        sap.token = true;
        vec![
            perm("ll", 1, life_and_limb()),
            perm("moon", 2, blood_moon()),
            perm("omen", 3, prismatic_omen()),
            perm("township", 4, gavony_township()),
            perm("trop", 5, tropical_island()),
            sap,
        ]
    };
    // An opponent's Saproling: Life and Limb and Blood Moon form a loop (Tropical Island, the
    // Saproling). Life and Limb, the older, also depends on the Omen, which makes the Township
    // a Forest; the Omen depends on neither. So the loop waits for the Omen.
    let out = run(board(1), vec![]);
    assert_eq!(out.applied_in("4"), vec![OMEN, LIFE_AND_LIMB, BLOOD_MOON]);
    for id in ["township", "trop", "sap"] {
        assert_saproling_mountain(out.o(id));
    }

    // The Omen's controller's own Saproling: Life and Limb makes it a land they control, so
    // the Omen depends on Life and Limb too. All three are one loop, in timestamp order: the
    // Township isn't a Forest when Life and Limb applies, and the Omen applies last.
    let out = run(board(0), vec![]);
    assert_eq!(out.applied_in("4"), vec![LIFE_AND_LIMB, BLOOD_MOON, OMEN]);
    let township = out.o("township");
    assert!(township.is(Land) && !township.is(Creature));
    assert!(!township.has_ability("{T}: Add {C}."));
    for id in ["township", "trop", "sap"] {
        let o = out.o(id);
        assert_eq!(basic_land_types(o).len(), 5, "{id}");
        assert_eq!(o.abilities.len(), 5, "{id}: {:?}", names(o));
        assert_eq!(o.is(Creature), id != "township", "{id}");
    }
}

#[test]
fn conspiracy_and_life_and_limb_start_before_blood_moon() {
    cr!("613.8a", "613.8b", "613.8c", "305.7");
    // Conspiracy depends on Life and Limb (which makes Stomping Ground a creature) and Life
    // and Limb on Conspiracy (which makes the Kobolds a Saproling). Life and Limb also depends
    // on Blood Moon (which stops Stomping Ground being a Forest), and Blood Moon on nothing
    // yet. Conspiracy, the loop's oldest member, depends on nothing outside it, so it applies
    // first. Then the Kobolds are a Saproling, which Life and Limb would make a nonbasic land:
    // Blood Moon now depends on Life and Limb as well, a loop in timestamp order.
    let out = run(
        vec![
            perm("conspiracy", 1, conspiracy()).with_choice("creature_type", "Saproling"),
            perm("ll", 2, life_and_limb()),
            perm("moon", 3, blood_moon()),
            perm("ground", 4, stomping_ground()),
            perm("kobolds", 5, kobolds_of_kher_keep()),
        ],
        vec![],
    );
    assert_eq!(
        out.applied_in("4"),
        vec![CONSPIRACY, LIFE_AND_LIMB, BLOOD_MOON]
    );
    for id in ["ground", "kobolds"] {
        assert_saproling_mountain(out.o(id));
    }
    // Conspiracy's effect replaced the Kobolds' creature type.
    assert!(!out.o("kobolds").has_subtype("Kobold"));
}

#[test]
fn maskwood_nexus_and_life_and_limb_start_before_yavimaya() {
    cr!("613.8a", "613.8b", "613.8c", "305.6");
    for with_forest in [false, true] {
        let mut objs = vec![
            perm("nexus", 1, maskwood_nexus()),
            perm("ll", 2, life_and_limb()),
            perm("yavimaya", 3, yavimaya()),
            perm("bear", 4, grizzly_bears()),
            perm("plains", 5, plains()),
        ];
        if with_forest {
            objs.push(perm("forest", 6, forest()));
        }
        let out = run(objs, vec![]);
        // Life and Limb depends on the Nexus (which makes the Bears a Saproling) and on
        // Yavimaya (which makes the Plains a Forest). Without a Forest it applies to nothing
        // yet, so nothing depends on it and the Nexus, the oldest, applies first. With one,
        // the Nexus depends on it (it makes the Forest a creature): a loop whose oldest member
        // depends on nothing outside, so again the Nexus applies first. Then Yavimaya depends
        // on Life and Limb, which would make the Bears a land: a loop in timestamp order.
        assert_eq!(
            out.applied_in("4"),
            vec![NEXUS, LIFE_AND_LIMB, YAVIMAYA],
            "forest: {with_forest}"
        );
        let p = out.o("plains");
        assert_eq!(p.card_types, vec![Land]);
        assert_eq!(basic_land_types(p), vec!["Plains", "Forest"]);
        assert_eq!(p.abilities.len(), 2);
        assert!(p.has_ability("{T}: Add {W}.") && p.has_ability("{T}: Add {G}."));
        let y = out.o("yavimaya");
        assert_eq!(y.card_types, vec![Land]);
        assert_eq!(basic_land_types(y), vec!["Forest"]);
        let bear = out.o("bear");
        assert!(bear.is(Creature) && bear.is(Land));
        assert!(bear.has_subtype("Elf") && bear.has_subtype("Saproling"));
        assert_eq!(basic_land_types(bear), vec!["Forest"]);
        assert_eq!(bear.pt(), Some((1, 1)));
        assert_eq!(bear.colors, vec![Green]);
        assert_eq!(names(bear), vec!["{T}: Add {G}."]);
        if with_forest {
            // A creature only after the Nexus has applied: a Saproling and nothing else.
            let f = out.o("forest");
            assert!(f.is(Creature) && f.is(Land));
            assert!(f.has_subtype("Saproling") && !f.has_subtype("Elf"));
            assert_eq!(f.pt(), Some((1, 1)));
        }
    }
}

#[test]
fn only_the_oldest_waiting_member_holds_a_loop_back() {
    cr!("613.8a", "613.8b", "613.8c");
    // "Each [from] is a [to] in addition to its other types."
    let adds = |id: &str, ts: u64, from: &str, to: &str| {
        perm(
            id,
            ts,
            Characteristics::card(id, "", &[Enchantment]).with_ability(Ability::static_(
                "adds",
                EffectSpec::new(
                    Affects::matching(Filter::subtype(from)),
                    vec![Modification::add_types(&[], &[to])],
                ),
            )),
        )
    };
    let creature =
        |id: &str, t: &str| perm(id, 10, Characteristics::creature(id, "{1}", &[t], 1, 1));
    // A, B and C form a loop, each depending on the one before it (A on C). C also depends on
    // E, outside the loop, and nothing concerns D.
    let applied = |ts: [u64; 5]| -> Vec<String> {
        let out = run(
            vec![
                adds("A", ts[0], "Elf", "Goblin"),
                adds("B", ts[1], "Goblin", "Orc"),
                adds("C", ts[2], "Orc", "Elf"),
                adds("D", ts[3], "Wall", "Treefolk"),
                adds("E", ts[4], "Zombie", "Orc"),
                creature("elf", "Elf"),
                creature("goblin", "Goblin"),
                creature("orc", "Orc"),
                creature("wall", "Wall"),
                creature("zombie", "Zombie"),
            ],
            vec![],
        );
        // C applies after E in every order.
        assert!(out.o("zombie").has_subtype("Orc") && out.o("zombie").has_subtype("Elf"));
        out.applied_in("4")
            .iter()
            .map(|e| e.trim_end_matches(":adds").to_string())
            .collect()
    };
    // C is the youngest member: A and B don't wait for E, and C applies after it.
    assert_eq!(applied([1, 2, 3, 4, 5]), ["A", "B", "D", "E", "C"]);
    // C is the oldest member: the whole loop waits for E (and so applies after D).
    assert_eq!(applied([2, 3, 1, 4, 5]), ["D", "E", "C", "A", "B"]);
}
