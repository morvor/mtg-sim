//! Every example of CR 707 that concerns characteristics (the others concern entering the
//! battlefield, casting or resolution; see the README for the list left out).

mod common;
use common::*;
use mtg_data::{cr, cr_example, ruling};

#[test]
fn clone_of_animated_chimeric_staff_is_just_an_artifact() {
    cr_example!("707.2", "chimeric staff is an artifact");
    cr!("707.2", "613.2c");
    let out = run(
        vec![
            perm("staff", 1, chimeric_staff()),
            perm("clone", 20, clone_card()),
        ],
        vec![
            chimeric_staff_effect("x5", 10, "staff", 5),
            copy_eff(
                "clone-copy",
                20,
                "clone",
                "staff",
                CopyExceptions::default(),
            ),
        ],
    );
    assert_eq!(out.o("staff").pt(), Some((5, 5)));
    let c = out.o("clone");
    assert_eq!(c.name.as_deref(), Some("Chimeric Staff"));
    assert_eq!(c.card_types, vec![Artifact]);
    assert!(c.subtypes.is_empty());
    assert_eq!(c.pt(), None);
    assert!(c.has_ability(
        "{X}: This artifact becomes an X/X Construct artifact creature until end of turn."
    ));
}

#[test]
fn clone_of_face_down_creature() {
    cr_example!(
        "707.2",
        "clone enters the battlefield as a copy of a face-down grinning demon"
    );
    cr!("707.2", "708.2a", "613.2b");
    let out = run(
        vec![
            perm("demon", 1, grinning_demon()).face_down(),
            perm("clone", 20, clone_card()),
        ],
        vec![copy_eff(
            "clone-copy",
            20,
            "clone",
            "demon",
            CopyExceptions::default(),
        )],
    );
    let c = out.o("clone");
    assert!(!c.face_down);
    assert_eq!(c.name, None);
    assert_eq!(c.mana_cost, None);
    assert!(c.colors.is_empty());
    assert!(c.subtypes.is_empty());
    assert!(c.abilities.is_empty());
    assert_eq!(c.card_types, vec![Creature]);
    assert_eq!(c.pt(), Some((2, 2)));
}

#[test]
fn clone_of_vesuvan_doppelganger_copying_runeclaw_bear() {
    cr_example!(
        "707.3",
        "vesuvan doppelganger enters the battlefield as a copy of runeclaw bear"
    );
    cr!("707.3", "707.9a", "707.9c");
    let out = run(
        vec![
            perm("bear", 1, runeclaw_bear()),
            perm("vesuvan", 5, vesuvan_doppelganger()),
            perm("clone", 20, clone_card()),
        ],
        vec![
            copy_eff("vesuvan-copy", 5, "vesuvan", "bear", vesuvan_exceptions()),
            copy_eff(
                "clone-copy",
                20,
                "clone",
                "vesuvan",
                CopyExceptions::default(),
            ),
        ],
    );
    for id in ["vesuvan", "clone"] {
        let c = out.o(id);
        assert_eq!(c.name.as_deref(), Some("Runeclaw Bear"), "{id}");
        assert_eq!(c.colors, vec![Blue], "{id}");
        assert_eq!(c.subtypes, vec!["Bear".to_string()], "{id}");
        assert_eq!(c.pt(), Some((2, 2)), "{id}");
        assert!(c.has_ability(VESUVAN_TRIGGER), "{id}");
    }
}

#[test]
fn flipped_tomoya_copies_unflipped_shortfang() {
    cr_example!(
        "707.3",
        "tomoya the revealer (a flipped flip card) becomes a copy of nezumi shortfang"
    );
    cr!("707.3", "710.2", "710.1c");
    let mut tomoya = perm("tomoya", 1, jushi_apprentice());
    tomoya.flipped = true;
    let out = run(
        vec![tomoya.clone(), perm("nezumi", 2, nezumi_shortfang())],
        vec![],
    );
    assert_eq!(out.o("tomoya").name.as_deref(), Some("Tomoya the Revealer"));
    assert_eq!(out.o("nezumi").name.as_deref(), Some("Nezumi Shortfang"));
    let out = run(
        vec![tomoya, perm("nezumi", 2, nezumi_shortfang())],
        vec![copy_eff(
            "copy",
            10,
            "tomoya",
            "nezumi",
            CopyExceptions::default(),
        )],
    );
    let t = out.o("tomoya");
    assert_eq!(t.name.as_deref(), Some("Stabwhisker the Odious"));
    assert_eq!(t.pt(), Some((3, 3)));
    assert!(t.has_supertype(Legendary));
    assert!(t.has_subtype("Shaman") && !t.has_subtype("Rogue"));
    // Color and mana cost are the normal half's (710.1c).
    assert_eq!(t.mana_cost.as_deref(), Some("{1}{B}"));
    assert_eq!(t.colors, vec![Black]);
}

#[test]
fn face_down_demon_copies_branchsnap_lorian() {
    cr_example!("707.3", "becomes a copy of a face-up branchsnap lorian");
    cr!("707.3", "708.10", "708.8", "613.2b");
    let objs = |face_down: bool| {
        let mut d = perm("demon", 1, grinning_demon());
        d.face_down = face_down;
        vec![d, perm("lorian", 2, branchsnap_lorian())]
    };
    let copy = || {
        vec![copy_eff(
            "copy",
            10,
            "demon",
            "lorian",
            CopyExceptions::default(),
        )]
    };
    let out = run(objs(true), copy());
    let d = out.o("demon");
    assert_eq!((d.name.clone(), d.pt()), (None, Some((2, 2))));
    assert!(d.colors.is_empty() && d.abilities.is_empty() && d.mana_cost.is_none());
    // Its copiable values are those of the face-down status (708.10).
    assert_eq!(d.copiable.name, None);
    // Turned face up, it has Branchsnap Lorian's characteristics.
    let out = run(objs(false), copy());
    let d = out.o("demon");
    assert_eq!(d.name.as_deref(), Some("Branchsnap Lorian"));
    assert_eq!(d.pt(), Some((4, 1)));
    assert_eq!(d.colors, vec![Green]);
    assert!(d.has_ability("Trample") && d.has_ability("Morph {G}"));
}

#[test]
fn face_down_demon_copies_wandering_ones() {
    cr_example!("707.3", "becomes a copy of wandering ones");
    cr!("707.3", "708.10");
    let objs = |face_down: bool| {
        let mut d = perm("demon", 1, grinning_demon());
        d.face_down = face_down;
        vec![d, perm("ones", 2, wandering_ones())]
    };
    let copy = || {
        vec![copy_eff(
            "copy",
            10,
            "demon",
            "ones",
            CopyExceptions::default(),
        )]
    };
    let d = run(objs(true), copy()).o("demon").clone();
    assert_eq!((d.name.clone(), d.pt()), (None, Some((2, 2))));
    assert!(!d.has_ability("Morph {2}{B}{B}"));
    let d = run(objs(false), copy()).o("demon").clone();
    assert_eq!(d.name.as_deref(), Some("Wandering Ones"));
    assert_eq!(d.pt(), Some((1, 1)));
    assert_eq!(d.colors, vec![Blue]);
}

#[test]
fn unstable_shapeshifter_keeps_giant_growth() {
    cr_example!("707.4", "unstable shapeshifter reads");
    cr!("707.4", "613.4c");
    let out = run(
        vec![
            perm("uss", 1, unstable_shapeshifter()),
            perm("wurm", 30, craw_wurm()),
        ],
        vec![
            giant_growth("growth", 20, "uss"),
            copy_eff("becomes", 30, "uss", "wurm", unstable_exceptions()),
        ],
    );
    let u = out.o("uss");
    assert_eq!(u.name.as_deref(), Some("Craw Wurm"));
    assert_eq!(u.pt(), Some((9, 7)));
    assert!(u.has_ability(UNSTABLE_TRIGGER));
}

#[test]
fn clone_of_skyshroud_behemoth_has_its_entering_abilities() {
    cr!("707.2a");
    // 707.5's Skyshroud Behemoth example is about entering (tapped, with fade counters),
    // which this crate doesn't model; only the copied abilities that would do it are checked.
    let out = run(
        vec![
            perm("behemoth", 1, skyshroud_behemoth()),
            perm("clone", 20, clone_card()),
        ],
        vec![copy_eff(
            "clone-copy",
            20,
            "clone",
            "behemoth",
            CopyExceptions::default(),
        )],
    );
    let c = out.o("clone");
    assert!(c.has_ability("Fading 2"));
    assert!(c.has_ability("This creature enters tapped."));
    assert!(!c.has_ability(
        "You may have this creature enter as a copy of any creature on the battlefield."
    ));
}

#[test]
fn clone_of_wall_of_omens_has_its_trigger() {
    // 707.5's Wall of Omens example (the trigger) isn't modelled; only the copied ability is.
    cr!("707.2a");
    let out = run(
        vec![
            perm("wall", 1, wall_of_omens()),
            perm("clone", 20, clone_card()),
        ],
        vec![copy_eff(
            "clone-copy",
            20,
            "clone",
            "wall",
            CopyExceptions::default(),
        )],
    );
    assert!(out
        .o("clone")
        .has_ability("When this creature enters, draw a card."));
    assert_eq!(out.o("clone").pt(), Some((0, 4)));
}

#[test]
fn clone_of_adaptive_automaton_makes_its_own_choice() {
    cr_example!("707.6", "adaptive automaton reads");
    cr!("707.6", "707.2");
    let out = run(
        vec![
            perm("auto", 1, adaptive_automaton()).with_choice("creature_type", "Elf"),
            perm("clone", 20, clone_card()).with_choice("creature_type", "Goblin"),
            perm("elf", 2, quirion_elves()),
            perm("goblin", 3, raging_goblin()),
        ],
        vec![copy_eff(
            "clone-copy",
            20,
            "clone",
            "auto",
            CopyExceptions::default(),
        )],
    );
    let c = out.o("clone");
    assert!(c.has_subtype("Construct") && c.has_subtype("Goblin"));
    assert!(!c.has_subtype("Elf"));
    assert!(out.o("auto").has_subtype("Elf"));
    // Each one pumps its own chosen type.
    assert_eq!(out.o("elf").pt(), Some((2, 2)));
    assert_eq!(out.o("goblin").pt(), Some((2, 2)));
}

#[test]
fn clone_copies_the_ability_unstable_shapeshifter_gave_itself() {
    cr_example!(
        "707.9a",
        "quirion elves enters the battlefield and an unstable shapeshifter copies it"
    );
    cr!("707.9a", "707.3");
    let out = run(
        vec![
            perm("uss", 1, unstable_shapeshifter()),
            perm("elves", 10, quirion_elves()),
            perm("clone", 20, clone_card()),
        ],
        vec![
            copy_eff("uss-copy", 10, "uss", "elves", unstable_exceptions()),
            copy_eff("clone-copy", 20, "clone", "uss", CopyExceptions::default()),
        ],
    );
    for id in ["uss", "clone"] {
        let c = out.o(id);
        assert_eq!(c.name.as_deref(), Some("Quirion Elves"), "{id}");
        assert!(c.has_ability("{T}: Add {G}."), "{id}");
        assert!(c.has_ability(UNSTABLE_TRIGGER), "{id}");
    }
    assert!(out
        .o("clone")
        .copiable
        .abilities
        .iter()
        .any(|a| a.name == UNSTABLE_TRIGGER));
}

#[test]
fn copy_artifact_of_juggernaut_is_also_an_enchantment() {
    cr_example!("707.9b", "copy artifact is an enchantment");
    cr!("707.9b");
    let out = run(
        vec![
            perm("jugg", 1, juggernaut()),
            perm("ca", 10, copy_artifact()),
        ],
        vec![copy_eff(
            "ca-copy",
            10,
            "ca",
            "jugg",
            copy_artifact_exceptions(),
        )],
    );
    let c = out.o("ca");
    assert_eq!(c.card_types, vec![Artifact, Creature, Enchantment]);
    assert_eq!(c.copiable.card_types, vec![Artifact, Creature, Enchantment]);
    assert_eq!(c.pt(), Some((5, 3)));
    assert!(c.colors.is_empty());
}

#[test]
fn quicksilver_gargantuan_doesnt_copy_tarmogoyf_cda() {
    cr_example!(
        "707.9d",
        "quicksilver gargantuan enters the battlefield as a copy of tarmogoyf"
    );
    cr!("707.9d", "707.9b", "613.4a");
    let out = run(
        vec![
            perm("goyf", 1, tarmogoyf()),
            perm("qg", 10, quicksilver_gargantuan()),
            card_in("gy1", Zone::Graveyard, grizzly_bears()),
            card_in("gy2", Zone::Graveyard, sol_ring()),
        ],
        vec![copy_eff(
            "qg-copy",
            10,
            "qg",
            "goyf",
            quicksilver_exceptions(),
        )],
    );
    assert_eq!(out.o("goyf").pt(), Some((2, 3)));
    let q = out.o("qg");
    assert_eq!(q.name.as_deref(), Some("Tarmogoyf"));
    assert_eq!(q.pt(), Some((7, 7)));
    assert!(q.abilities.is_empty());
}

#[test]
fn glasspool_mimic_copies_changeling() {
    cr_example!(
        "707.9d",
        "glasspool mimic enters as a copy of a creature with changeling"
    );
    cr!("707.9d", "702.73a");
    let out = run(
        vec![
            perm("colossus", 1, chameleon_colossus()),
            perm("mimic", 10, glasspool_mimic()),
        ],
        vec![copy_eff(
            "mimic-copy",
            10,
            "mimic",
            "colossus",
            glasspool_exceptions(),
        )],
    );
    let m = out.o("mimic");
    assert!(m.has_ability("Changeling"));
    assert!(m.all_creature_types);
    assert!(m.has_subtype("Goblin") && m.has_subtype("Rogue"));
    assert_eq!(m.pt(), Some((4, 4)));
}

#[test]
fn moritte_copying_an_animated_land_doesnt_get_changeling() {
    cr_example!("707.9f", "moritte of the frost says");
    cr!("707.9f", "707.9b");
    let land = perm("vault", 1, mutavault());
    let out = run(
        vec![land.clone(), perm("moritte", 10, moritte())],
        vec![
            mutavault_effect("animate", 5, "vault"),
            copy_eff("m-copy", 10, "moritte", "vault", moritte_exceptions()),
        ],
    );
    let m = out.o("moritte");
    assert_eq!(m.card_types, vec![Land]);
    assert!(m.has_supertype(Legendary) && m.has_supertype(Snow));
    assert!(!m.has_ability("Changeling"));
    assert!(!m.all_creature_types);
    // Copying a creature, it has changeling.
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("moritte", 10, moritte()),
        ],
        vec![copy_eff(
            "m-copy",
            10,
            "moritte",
            "bear",
            moritte_exceptions(),
        )],
    );
    let m = out.o("moritte");
    assert!(m.has_ability("Changeling"));
    assert!(m.has_subtype("Elf") && m.has_supertype(Legendary));
}

#[test]
fn moritte_is_judged_on_the_resulting_permanent() {
    ruling!("Moritte of the Frost", "Use the characteristics of Moritte as it enters the battlefield, not of the copied permanent");
    cr!("707.9f", "611.3c", "613.1d");
    // "Consider what the resulting permanent's characteristics would be": copying a non-Aura
    // enchantment while Opalescence is on the battlefield, Moritte is a creature, so it has
    // changeling...
    let out = run(
        vec![
            perm("opal", 1, opalescence()),
            perm("worship", 2, worship()),
            perm("moritte", 10, moritte()),
        ],
        vec![copy_eff(
            "m-copy",
            10,
            "moritte",
            "worship",
            moritte_exceptions(),
        )],
    );
    let m = out.o("moritte");
    assert!(m.is(Creature) && m.is(Enchantment));
    assert!(m.has_ability("Changeling"));
    assert_eq!(m.name.as_deref(), Some("Worship"));
    // ...while copying a God whose (copied) ability keeps it from being a creature, it isn't
    // one, so it doesn't.
    let god = |id: &str, ts: u64| {
        perm(
            id,
            ts,
            Characteristics::creature("Heliod, God of the Sun", "{3}{W}", &["God"], 5, 6)
                .with_types(&[Enchantment, Creature])
                .with_supertypes(&[Legendary])
                .with_ability(kw("Indestructible"))
                .with_ability(Ability::static_(
                    "As long as your devotion to white is less than five, Heliod isn't a creature.",
                    EffectSpec::new(
                        Affects::Source,
                        vec![Modification::RemoveCardTypes(vec![Creature])],
                    )
                    .when(Condition::Const(true)),
                )),
        )
    };
    let out = run(
        vec![god("heliod", 1), perm("moritte", 10, moritte())],
        vec![copy_eff(
            "m-copy",
            10,
            "moritte",
            "heliod",
            moritte_exceptions(),
        )],
    );
    let m = out.o("moritte");
    assert_eq!(m.card_types, vec![Enchantment]);
    assert!(!m.has_ability("Changeling"));
    // A decision given by the caller is used as is.
    let mut decided = moritte_exceptions();
    decided.if_card_type.as_mut().unwrap().decided = Some(true);
    let out = run(
        vec![god("heliod", 1), perm("moritte", 10, moritte())],
        vec![copy_eff("m-copy", 10, "moritte", "heliod", decided)],
    );
    assert!(out.o("moritte").has_ability("Changeling"));
}

#[test]
fn fork_copy_of_emerald_charm_is_red() {
    cr_example!("707.10", "a player casts fork, targeting an emerald charm");
    cr!("707.10", "707.9b");
    let out = run(
        vec![
            card_in("charm", Zone::Stack, emerald_charm()),
            card_in("fork-copy", Zone::Stack, Characteristics::default()),
        ],
        vec![copy_eff(
            "fork",
            10,
            "fork-copy",
            "charm",
            CopyExceptions {
                set: Some(CharOverride {
                    colors: Some(vec![Red]),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )],
    );
    let c = out.o("fork-copy");
    assert_eq!(c.name.as_deref(), Some("Emerald Charm"));
    assert_eq!(c.colors, vec![Red]);
    assert_eq!(c.card_types, vec![Instant]);
    assert_eq!(out.o("charm").colors, vec![Green]);
}

#[test]
fn copy_values_are_fixed_when_the_copy_effect_begins() {
    cr!("707.2b");
    // Clone copies the Doppelganger while it's a Runeclaw Bear; the Doppelganger later
    // becomes a copy of Craw Wurm. The Clone stays a Runeclaw Bear.
    let out = run(
        vec![
            perm("bear", 1, runeclaw_bear()),
            perm("wurm", 2, craw_wurm()),
            perm("vesuvan", 5, vesuvan_doppelganger()),
            perm("clone", 10, clone_card()),
        ],
        vec![
            copy_eff("vesuvan-copy", 5, "vesuvan", "bear", vesuvan_exceptions()),
            copy_eff(
                "clone-copy",
                10,
                "clone",
                "vesuvan",
                CopyExceptions::default(),
            ),
            copy_eff(
                "vesuvan-upkeep",
                20,
                "vesuvan",
                "wurm",
                vesuvan_exceptions(),
            ),
        ],
    );
    assert_eq!(out.o("vesuvan").name.as_deref(), Some("Craw Wurm"));
    assert_eq!(out.o("vesuvan").colors, vec![Blue]);
    assert_eq!(out.o("clone").name.as_deref(), Some("Runeclaw Bear"));
    assert_eq!(out.o("clone").pt(), Some((2, 2)));
}
