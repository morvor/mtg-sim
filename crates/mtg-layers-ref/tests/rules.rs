//! Rules of 613 without worked examples, and the rules that feed the layer system
//! (205, 208, 305.7, 604.3, 612, 702.26, 708).

mod common;
use common::*;
use mtg_data::{cr, ruling};

#[test]
fn layers_apply_in_order_whatever_the_timestamps() {
    cr!("613.1", "613.1d", "613.1g", "613.4b");
    // The P/T-setting effect is older than the type change that makes the artifact a
    // creature; layer order still applies the type change first.
    let out = run(
        vec![perm("ring", 1, sol_ring())],
        vec![
            eff("set33", 5, &["ring"], vec![Modification::set_pt(3, 3)]),
            eff(
                "animate",
                6,
                &["ring"],
                vec![Modification::add_types(&[Creature], &[])],
            ),
        ],
    );
    assert_eq!(out.o("ring").pt(), Some((3, 3)));
    // A noncreature permanent has no power or toughness, though the effect exists.
    let out = run(
        vec![perm("ring", 1, sol_ring())],
        vec![eff("set33", 5, &["ring"], vec![Modification::set_pt(3, 3)])],
    );
    assert_eq!(out.o("ring").pt(), None);
}

#[test]
fn characteristic_defining_abilities_apply_first() {
    ruling!("Moritte of the Frost", "If an effect causes a creature with changeling to become a new creature type, it will be only that new creature type");
    cr!("613.3", "604.3", "702.73a");
    // The type-setting effects are older than the creatures' timestamps, but changeling (a
    // characteristic-defining ability) applies first.
    let out = run(
        vec![
            perm("colossus", 5, chameleon_colossus()),
            perm("moritte", 6, moritte()),
        ],
        vec![
            eff(
                "to-elf",
                1,
                &["colossus"],
                vec![Modification::set_subtypes(&["Elf"])],
            ),
            eff(
                "to-frog",
                2,
                &["moritte"],
                vec![Modification::set_subtypes(&["Frog"])],
            ),
        ],
    );
    let c = out.o("colossus");
    assert!(!c.all_creature_types);
    assert_eq!(c.subtypes, vec!["Elf".to_string()]);
    assert!(c.has_ability("Changeling"));
    let m = out.o("moritte");
    assert!(!m.all_creature_types && !m.has_subtype("Shapeshifter"));
    assert_eq!(m.subtypes, vec!["Frog".to_string()]);
    assert!(m.has_ability("Changeling"));
}

#[test]
fn changeling_survives_losing_its_abilities() {
    ruling!("Maskwood Nexus", "If an effect causes a creature with changeling to lose all abilities, it will remain all creature types");
    ruling!(
        "Mistform Ultimus",
        "Mistform Ultimus has all creature types even if an effect removes its ability"
    );
    cr!("613.1d", "613.1f");
    let out = run(
        vec![
            perm("humility", 1, humility()),
            perm("colossus", 2, chameleon_colossus()),
            perm("ultimus", 3, mistform_ultimus()),
            card_in("nexus", Zone::Graveyard, maskwood_nexus()),
            maskwood_token("token", 4),
        ],
        vec![],
    );
    for id in ["colossus", "ultimus", "token"] {
        let c = out.o(id);
        assert!(c.abilities.is_empty(), "{id}");
        assert!(c.all_creature_types && c.has_subtype("Sliver"), "{id}");
    }
}

#[test]
fn maskwood_nexus_tokens_keep_every_creature_type() {
    ruling!("Maskwood Nexus", "The tokens created by the activated ability will continue to have all creature types if Maskwood Nexus leaves the battlefield because those tokens have changeling. Other creatures you control will revert to their usual creature types");
    cr!("613.1d", "611.3b");
    let objs = |nexus_zone: Zone| {
        let mut nexus = perm("nexus", 1, maskwood_nexus());
        nexus.zone = nexus_zone;
        vec![
            nexus,
            maskwood_token("token", 2),
            perm("bear", 3, grizzly_bears()),
        ]
    };
    let out = run(objs(Zone::Battlefield), vec![]);
    assert!(out.o("bear").all_creature_types && out.o("bear").has_subtype("Goblin"));
    let out = run(objs(Zone::Graveyard), vec![]);
    assert!(out.o("token").all_creature_types && out.o("token").has_subtype("Goblin"));
    assert!(!out.o("bear").all_creature_types);
    assert_eq!(out.o("bear").subtypes, vec!["Bear".to_string()]);
}

#[test]
fn every_creature_type_in_every_zone() {
    ruling!("Mistform Ultimus", "Like any creature, if Mistform Ultimus becomes another type as the result of a spell or ability, it will lose all its other creature types");
    ruling!(
        "Moritte of the Frost",
        "Changeling is a characteristic-defining ability. It functions in all zones"
    );
    cr!("604.3", "113.6a");
    let out = run(
        vec![
            card_in("ultimus", Zone::Hand, mistform_ultimus()),
            card_in("colossus", Zone::Graveyard, chameleon_colossus()),
            card_in("moritte", Zone::Exile, moritte()),
            perm("ultimus2", 1, mistform_ultimus()),
        ],
        vec![eff(
            "frog",
            5,
            &["ultimus2"],
            vec![Modification::set_subtypes(&["Frog"])],
        )],
    );
    assert!(out.o("ultimus").has_subtype("Goblin"));
    assert!(out.o("colossus").has_subtype("Elf"));
    assert!(out.o("moritte").all_creature_types && out.o("moritte").has_subtype("Dwarf"));
    assert_eq!(out.o("ultimus2").subtypes, vec!["Frog".to_string()]);
    assert!(!out.o("ultimus2").has_subtype("Illusion"));
}

#[test]
fn power_toughness_sublayers_in_order() {
    ruling!("Twisted Image", "Effects that switch a creature's power and toughness apply after all other effects, regardless of when those effects began to apply");
    ruling!("Lignify", "Lignify overwrites characteristic-defining abilities that specify the enchanted creature's power or toughness");
    cr!("613.4", "613.4a", "613.4b", "613.4c", "613.4d", "208.2a");
    let mk = || {
        vec![
            perm("goyf", 5, tarmogoyf()).with_counter("+1/+1", 1),
            card_in("gy", Zone::Graveyard, sol_ring()),
        ]
    };
    // CDA alone: one card type in graveyards -> 1/2, plus the counter.
    assert_eq!(run(mk(), vec![]).o("goyf").pt(), Some((2, 3)));
    // Switch (oldest), then Lignify (0/4) over the CDA, the counter: 7a 1/2, 7b 0/4, 7c 1/5,
    // 7d 5/1.
    let mut objs = mk();
    objs.push(perm("lignify", 6, lignify()).attached_to("goyf"));
    let out = run(
        objs,
        vec![eff("switch", 1, &["goyf"], vec![Modification::SwitchPt])],
    );
    assert_eq!(out.o("goyf").pt(), Some((5, 1)));
    assert!(out.o("goyf").abilities.is_empty());
    // The Twisted Image ruling's example: a 1/2 switched, then given +2/+0 later: 2/3.
    let out = run(
        vec![perm(
            "c",
            1,
            Characteristics::creature("Small", "{1}", &["Bear"], 1, 2),
        )],
        vec![
            eff("twisted", 5, &["c"], vec![Modification::SwitchPt]),
            eff("plus20", 6, &["c"], vec![Modification::modify_pt(2, 0)]),
        ],
    );
    assert_eq!(out.o("c").pt(), Some((2, 3)));
}

#[test]
fn keyword_counters_have_timestamps() {
    cr!("613.7c", "122.1b", "613.1f");
    let bear =
        |counter_ts: u64| perm("bear", 1, grizzly_bears()).with_counter_at("flying", 1, counter_ts);
    let lose = || {
        eff(
            "lose",
            5,
            &["bear"],
            vec![Modification::remove_abilities(&["Flying"])],
        )
    };
    assert!(run(vec![bear(10)], vec![lose()])
        .o("bear")
        .has_ability("Flying"));
    assert!(!run(vec![bear(3)], vec![lose()])
        .o("bear")
        .has_ability("Flying"));
}

#[test]
fn own_static_ability_before_simultaneous_resolved_effect() {
    cr!("613.7n");
    // The object's own "is blue" and a resolved "is red" get the same timestamp: the static
    // ability's effect is earlier, so red wins.
    let c = Characteristics::creature("Blue-ish", "{2}", &["Bear"], 2, 2).with_ability(
        Ability::static_(
            "This creature is blue.",
            EffectSpec::new(Affects::Source, vec![Modification::set_colors(&[Blue])]),
        ),
    );
    // (Another object and ability come first in the input, so input position alone would put
    // the resolved effect first.)
    let c = Characteristics {
        abilities: [vec![kw("Vigilance")], c.abilities].concat(),
        ..c
    };
    let out = run(
        vec![perm("other", 1, grizzly_bears()), perm("x", 7, c)],
        vec![eff(
            "red",
            7,
            &["x"],
            vec![Modification::set_colors(&[Red])],
        )],
    );
    assert_eq!(out.o("x").colors, vec![Red]);
}

#[test]
fn phased_out_permanents_are_treated_as_nonexistent() {
    cr!("702.26b", "702.26e");
    let mut honor = perm("honor", 1, honor_of_the_pure());
    honor.phased_out = true;
    let white = || {
        let mut c = grizzly_bears();
        c.colors = Some(vec![White]);
        c
    };
    let out = run(vec![honor, perm("w", 2, white())], vec![]);
    assert_eq!(out.o("w").pt(), Some((2, 2)));
    let mut w = perm("w", 2, white());
    w.phased_out = true;
    let out = run(
        vec![
            perm("honor", 1, honor_of_the_pure()),
            w,
            perm("w2", 3, white()),
        ],
        vec![eff_all(
            "all",
            10,
            creatures(),
            vec![Modification::modify_pt(0, 5)],
        )],
    );
    assert!(out.o("w").phased_out);
    assert_eq!(out.o("w").pt(), Some((2, 2)));
    assert_eq!(out.o("w2").pt(), Some((3, 8)));
}

#[test]
fn setting_card_types_keeps_instant_and_removes_unrelated_subtypes() {
    cr!("205.1a", "205.3d");
    let out = run(
        vec![
            card_in(
                "spell",
                Zone::Stack,
                Characteristics::card("Lava Spike", "{R}", &[Sorcery]).with_subtypes(&["Arcane"]),
            ),
            perm("bear", 1, grizzly_bears()),
        ],
        vec![
            eff(
                "spell-artifact",
                5,
                &["spell"],
                vec![Modification::SetCardTypes(vec![Artifact])],
            ),
            eff(
                "bear-land",
                5,
                &["bear"],
                vec![Modification::SetCardTypes(vec![Land])],
            ),
            eff(
                "bear-forest",
                6,
                &["bear"],
                vec![Modification::add_types(&[], &["Forest", "Elf"])],
            ),
        ],
    );
    let s = out.o("spell");
    assert_eq!(s.card_types, vec![Artifact, Sorcery]);
    assert!(s.has_subtype("Arcane"));
    let b = out.o("bear");
    assert_eq!(b.card_types, vec![Land]);
    // A changeling that stops being a creature has no creature types either.
    let out2 = run(
        vec![
            perm("colossus", 1, chameleon_colossus()),
            perm("song", 2, song_of_the_dryads()).attached_to("colossus"),
        ],
        vec![],
    );
    assert!(!out2.o("colossus").all_creature_types && !out2.o("colossus").has_subtype("Elf"));
    // The Bear type went with the creature type; Elf can't be gained by a non-creature.
    assert_eq!(b.subtypes, vec!["Forest".to_string()]);
    assert_eq!(b.pt(), None);
}

#[test]
fn becoming_an_artifact_creature_keeps_other_types() {
    ruling!("March of the Machines", "If a noncreature artifact is also another card type, such as enchantment or land, it will retain those types");
    ruling!(
        "March of the Machines",
        "Each artifact land has a mana value of 0"
    );
    cr!("205.1b");
    let ancient_den = Characteristics::card("Ancient Den", "", &[Artifact, Land])
        .with_ability(kw("{T}: Add {W}."));
    let out = run(
        vec![
            perm("march", 1, march_of_the_machines()),
            perm("den", 2, ancient_den),
        ],
        vec![],
    );
    let d = out.o("den");
    assert_eq!(d.card_types, vec![Artifact, Creature, Land]);
    assert_eq!(d.pt(), Some((0, 0)));
}

#[test]
fn a_creature_with_no_power_or_toughness_has_zero() {
    cr!("208.5", "208.3");
    // An artifact made a creature by an effect that gives it no power or toughness.
    let out = run(
        vec![perm("ring", 1, sol_ring())],
        vec![eff(
            "animate",
            5,
            &["ring"],
            vec![Modification::add_types(&[Creature], &[])],
        )],
    );
    assert_eq!(out.o("ring").pt(), Some((0, 0)));
    // A +1/+1 from another effect adds to 0.
    let out = run(
        vec![perm("ring", 1, sol_ring())],
        vec![
            eff(
                "animate",
                5,
                &["ring"],
                vec![Modification::add_types(&[Creature], &[])],
            ),
            eff("pump", 6, &["ring"], vec![Modification::modify_pt(1, 1)]),
        ],
    );
    assert_eq!(out.o("ring").pt(), Some((1, 1)));
    // A noncreature card elsewhere keeps no power or toughness at all.
    let out = run(vec![card_in("ring", Zone::Hand, sol_ring())], vec![]);
    assert_eq!(out.o("ring").pt(), None);
}

#[test]
fn power_toughness_counters_count_only_on_creatures() {
    cr!("122.1a", "208.3");
    // A Vehicle card in a graveyard has its printed power and toughness; a +1/+1 counter on
    // it (not a creature card) doesn't change them. On a creature card it does.
    let vehicle = Characteristics::card("Smuggler's Copter", "{2}", &[Artifact])
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3);
    let out = run(
        vec![
            card_in("copter", Zone::Graveyard, vehicle).with_counter("+1/+1", 1),
            card_in("bear", Zone::Graveyard, grizzly_bears()).with_counter("+1/+1", 1),
        ],
        vec![],
    );
    assert_eq!(out.o("copter").pt(), Some((3, 3)));
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
}

#[test]
fn characteristic_defining_needs_the_criteria_of_604_3a() {
    cr!("604.3a", "113.6a");
    // Flagged as characteristic-defining, but conditional (604.3a(5)) or affecting other
    // objects (604.3a(3)): an ordinary static ability, functioning only on the battlefield.
    let conditional = Characteristics::creature("Odd Shifter", "{2}", &["Shapeshifter"], 2, 2)
        .with_ability(Ability::static_(
            "As long as it's your turn, this creature is every creature type.",
            EffectSpec::cda(vec![Modification::AllCreatureTypes]).when(Condition::Const(true)),
        ));
    let lord = Characteristics::creature("Odd Lord", "{2}", &["Elf"], 2, 2).with_ability(
        Ability::static_(
            "Other creatures are Elves in addition to their other types.",
            EffectSpec {
                affects: Affects::matching_in(Filter::not(Filter::Source), &Zone::ALL),
                ..EffectSpec::cda(vec![Modification::add_types(&[], &["Elf"])])
            },
        ),
    );
    let out = run(
        vec![
            card_in("shifter", Zone::Graveyard, conditional),
            card_in("lord", Zone::Graveyard, lord),
            card_in("bear", Zone::Graveyard, grizzly_bears()),
        ],
        vec![],
    );
    assert!(!out.o("shifter").all_creature_types);
    assert!(!out.o("bear").has_subtype("Elf"));
    // A real one (changeling) functions there.
    let out = run(
        vec![card_in("colossus", Zone::Graveyard, chameleon_colossus())],
        vec![],
    );
    assert!(out.o("colossus").all_creature_types);
}

#[test]
fn song_of_the_dryads_makes_a_colorless_forest() {
    ruling!("Song of the Dryads", "It gains “{T}: Add {G}” and loses all other abilities from its rules text. It will still have any abilities it gained from other effects");
    cr!("305.7", "305.6", "205.1a");
    let out = run(
        vec![
            perm("angel", 1, serra_angel()),
            perm("song", 5, song_of_the_dryads()).attached_to("angel"),
        ],
        vec![eff(
            "lifelink",
            3,
            &["angel"],
            vec![Modification::add_keywords(&["Lifelink"])],
        )],
    );
    let a = out.o("angel");
    assert_eq!(a.card_types, vec![Land]);
    assert_eq!(a.subtypes, vec!["Forest".to_string()]);
    assert!(a.colors.is_empty());
    assert_eq!(a.name.as_deref(), Some("Serra Angel"));
    assert_eq!(a.ability_names(), vec!["{T}: Add {G}.", "Lifelink"]);
    assert_eq!(a.pt(), None);
}

#[test]
fn sea_s_claim_on_dryad_arbor() {
    ruling!("Dryad Arbor", "If Dryad Arbor is changed into another basic land type, it continues to be a green Dryad creature");
    cr!("305.7", "205.1a");
    let out = run(
        vec![
            perm("arbor", 1, dryad_arbor()),
            perm("claim", 5, seas_claim()).attached_to("arbor"),
        ],
        vec![],
    );
    let a = out.o("arbor");
    assert!(a.is(Creature) && a.is(Land));
    assert!(a.has_subtype("Island") && a.has_subtype("Dryad") && !a.has_subtype("Forest"));
    assert_eq!(a.colors, vec![Green]);
    assert_eq!(a.ability_names(), vec!["{T}: Add {U}."]);
}

#[test]
fn humility_removes_the_mana_ability_of_an_animated_land() {
    ruling!(
        "Humility",
        "Animated lands will also lose the ability to tap for mana"
    );
    cr!("305.6", "613.1f");
    let out = run(
        vec![perm("humility", 1, humility()), perm("forest", 2, forest())],
        vec![eff(
            "animate",
            10,
            &["forest"],
            vec![
                Modification::add_types(&[Creature], &[]),
                Modification::set_pt(3, 3),
            ],
        )],
    );
    let f = out.o("forest");
    assert!(f.abilities.is_empty());
    // Both set P/T in 7b; the animation is later.
    assert_eq!(f.pt(), Some((3, 3)));
    // A non-animated Forest keeps it.
    let out = run(
        vec![perm("humility", 1, humility()), perm("forest", 2, forest())],
        vec![],
    );
    assert!(out.o("forest").has_ability("{T}: Add {G}."));
}

#[test]
fn face_down_with_listed_characteristics_and_effects_that_stay() {
    cr!("708.2", "708.8", "702.168a");
    let disguised = || {
        let mut o = perm("d", 1, grinning_demon()).face_down();
        o.face_down_characteristics = Some(
            Characteristics::card("", "", &[Creature])
                .with_pt(2, 2)
                .with_ability(kw("Ward {2}")),
        );
        o.face_down_characteristics.as_mut().unwrap().name = None;
        o
    };
    let out = run(vec![disguised()], vec![giant_growth("growth", 5, "d")]);
    let d = out.o("d");
    assert_eq!(d.ability_names(), vec!["Ward {2}"]);
    assert_eq!(d.pt(), Some((5, 5)));
    // Turned face up, the Giant Growth still applies.
    let mut up = disguised();
    up.face_down = false;
    let out = run(vec![up], vec![giant_growth("growth", 5, "d")]);
    assert_eq!(out.o("d").pt(), Some((9, 9)));
    assert_eq!(out.o("d").name.as_deref(), Some("Grinning Demon"));
}

#[test]
fn control_magic_changes_controller_and_what_you_control() {
    cr!("613.1b", "110.2");
    let theirs = || {
        let mut c = grizzly_bears();
        c.colors = Some(vec![White]);
        Object::new("bear", 1, 2, c)
    };
    let out = run(
        vec![
            perm("honor", 1, honor_of_the_pure()),
            theirs(),
            perm("cm", 5, control_magic()).attached_to("bear"),
        ],
        vec![],
    );
    assert_eq!(out.o("bear").controller, Some(0));
    assert_eq!(out.o("bear").owner, 1);
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
    // A later control effect wins.
    let out = run(
        vec![
            perm("honor", 1, honor_of_the_pure()),
            theirs(),
            perm("cm", 5, control_magic()).attached_to("bear"),
        ],
        vec![ContinuousEffect::resolved(
            "back",
            1,
            9,
            Affects::objects(&["bear"]),
            vec![Modification::Control(PlayerRef::You)],
        )],
    );
    assert_eq!(out.o("bear").controller, Some(1));
    assert_eq!(out.o("bear").pt(), Some((2, 2)));
}

#[test]
fn listed_static_effects_follow_their_sources_controller() {
    cr!("613.1b", "611.3a");
    // A static ability given as a listed effect: "you" is its source's controller after
    // layer 2, like an ability on the object.
    let anthem = perm(
        "anthem",
        1,
        Characteristics::card("Anthem", "{2}", &[Enchantment])
            .with_ability(kw("Creatures you control get +1/+1.")),
    )
    .controlled_by(1);
    let listed = ContinuousEffect {
        id: "anthem-effect".into(),
        source: Some("anthem".into()),
        controller: 1,
        timestamp: 1,
        duration: None,
        kind: EffectKind::Static,
        source_ability: Some("Creatures you control get +1/+1.".into()),
        cda: false,
        affects: Affects::matching(Filter::and(vec![creatures(), you_control()])),
        mods: vec![Modification::modify_pt(1, 1)],
    };
    let mut theirs = perm("their-bear", 3, grizzly_bears());
    theirs.owner = 1;
    let objs = || {
        vec![
            anthem.clone(),
            perm("bear", 2, grizzly_bears()),
            theirs.clone(),
        ]
    };
    let out = run(objs(), vec![listed.clone()]);
    assert_eq!(out.o("bear").pt(), Some((2, 2)));
    assert_eq!(out.o("their-bear").pt(), Some((3, 3)));
    let steal = ContinuousEffect::resolved(
        "steal",
        0,
        5,
        Affects::objects(&["anthem"]),
        vec![Modification::Control(PlayerRef::You)],
    );
    let out = run(objs(), vec![listed, steal]);
    assert_eq!(out.o("anthem").controller, Some(0));
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
    assert_eq!(out.o("their-bear").pt(), Some((2, 2)));
}

#[test]
fn cant_have_blocks_later_grants() {
    cr!("113.11", "613.1f", "702.11d", "702.11e");
    let out = run(
        vec![perm("angel", 1, serra_angel())],
        vec![
            eff(
                "no-flying",
                5,
                &["angel"],
                vec![Modification::CantHave(vec!["Flying".into()])],
            ),
            eff(
                "grant",
                9,
                &["angel"],
                vec![Modification::add_keywords(&["Flying", "Trample"])],
            ),
        ],
    );
    let a = out.o("angel");
    assert!(!a.has_ability("Flying"));
    assert!(a.has_ability("Trample") && a.has_ability("Vigilance"));
    // "Hexproof from [quality]" is a hexproof ability: an object that can't have hexproof
    // loses it and can't gain it.
    let out = run(
        vec![perm(
            "bear",
            1,
            grizzly_bears().with_ability(kw("Hexproof from black")),
        )],
        vec![
            eff(
                "no-hexproof",
                5,
                &["bear"],
                vec![Modification::CantHave(vec!["Hexproof".into()])],
            ),
            eff(
                "grant",
                9,
                &["bear"],
                vec![Modification::add_keywords(&["Hexproof from blue", "Reach"])],
            ),
        ],
    );
    assert_eq!(out.o("bear").ability_names(), vec!["Reach"]);
    // And an effect looking for hexproof finds "hexproof from [quality]".
    let anthem =
        Characteristics::card("Anthem", "{2}", &[Enchantment]).with_ability(Ability::static_(
            "Creatures with hexproof get +1/+1.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures(),
                    Filter::HasAbility("Hexproof".into()),
                ])),
                vec![Modification::modify_pt(1, 1)],
            ),
        ));
    let out = run(
        vec![
            perm("anthem", 1, anthem),
            perm(
                "bear",
                2,
                grizzly_bears().with_ability(kw("Hexproof from black")),
            ),
            perm("ogre", 3, gray_ogre()),
        ],
        vec![],
    );
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
    assert_eq!(out.o("ogre").pt(), Some((2, 2)));
}

#[test]
fn self_perpetuating_inputs_stay_bounded() {
    cr!("613.2a", "707.2");
    // A (hypothetical) static ability "This object is a copy of [itself]": each application
    // re-creates the ability. The computation stops and says so in the trace.
    let mut c = Characteristics::creature("Mirror Loop", "{U}", &["Illusion"], 1, 1);
    c.abilities.push(Ability::static_(
        "This creature is a copy of itself.",
        EffectSpec::new(Affects::Source, vec![Modification::copy_of("loop")]),
    ));
    let out = run(vec![perm("loop", 1, c)], vec![]);
    assert_eq!(out.o("loop").name.as_deref(), Some("Mirror Loop"));
    assert!(out
        .trace
        .iter()
        .any(|t| t.layer == "1a" && t.effect.starts_with("(stopped")));
    // Extreme values saturate rather than overflow.
    let out = run(
        vec![perm("bear", 1, grizzly_bears()).with_counter("+1/+1", i64::MAX)],
        vec![eff(
            "pump",
            5,
            &["bear"],
            vec![Modification::modify_pt(i64::MAX, 1)],
        )],
    );
    assert_eq!(out.o("bear").pt(), Some((i64::MAX, i64::MAX)));
}

#[test]
fn hone_counters_pump_the_equipped_creature() {
    cr!("122.1j", "613.4c");
    let sword = Characteristics::card("Plain Sword", "{1}", &[Artifact])
        .with_subtypes(&["Equipment"])
        .with_ability(kw("Equip {1}"));
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("sword", 2, sword)
                .attached_to("bear")
                .with_counter("hone", 2),
        ],
        vec![],
    );
    assert_eq!(out.o("bear").pt(), Some((4, 2)));
}

#[test]
fn loyalty_and_defense_on_the_battlefield_are_counters() {
    cr!("306.5c", "306.5a", "310.4c", "310.4a");
    let pw = Characteristics::card("Jace Beleren", "{1}{U}{U}", &[Planeswalker])
        .with_subtypes(&["Jace"])
        .with_loyalty(3);
    let mut battle =
        Characteristics::card("Invasion of Ravnica", "{5}", &[Battle]).with_subtypes(&["Siege"]);
    battle.defense = Some(4);
    let out = run(
        vec![
            perm("jace", 1, pw.clone()).with_counter("loyalty", 5),
            card_in("jace2", Zone::Hand, pw),
            perm("battle", 2, battle.clone()).with_counter("defense", 2),
            card_in("battle2", Zone::Library, battle),
        ],
        vec![],
    );
    assert_eq!(out.o("jace").loyalty, Some(5));
    assert_eq!(out.o("jace2").loyalty, Some(3));
    assert_eq!(out.o("battle").defense, Some(2));
    assert_eq!(out.o("battle2").defense, Some(4));
}

/// Defense is a copiable value (CR 707.2, whose list names it since the CR of 2026-11-06).
#[test]
fn a_copy_of_a_battle_copies_its_defense() {
    cr!("707.2", "613.2c", "310.4c");
    let mut battle =
        Characteristics::card("Invasion of Ravnica", "{5}", &[Battle]).with_subtypes(&["Siege"]);
    battle.defense = Some(4);
    let out = run(
        vec![
            // Two of its defense counters are gone: counters aren't copied.
            perm("battle", 1, battle).with_counter("defense", 2),
            perm("moritte", 2, moritte()).with_counter("defense", 4),
        ],
        vec![copy_eff(
            "moritte-copy",
            2,
            "moritte",
            "battle",
            moritte_exceptions(),
        )],
    );
    let m = out.o("moritte");
    assert_eq!(m.card_types, [Battle]);
    assert_eq!(m.copiable.defense, Some(4));
    assert_eq!(m.defense, Some(4));
    assert_eq!(out.o("battle").copiable.defense, Some(4));
    assert_eq!(out.o("battle").defense, Some(2));
}

/// A station card's power and toughness are part of a station symbol's ability, so the card
/// has none where that ability doesn't function (CR 208.3's "that isn't part of any of its
/// abilities", 722.2c) nor before it has the counters.
#[test]
fn a_station_card_has_the_power_and_toughness_of_its_ability_only() {
    cr!("208.3", "722.2", "722.2b", "722.2c", "205.3g");
    let rammer = Characteristics::card("Wedgelight Rammer", "{3}{W}", &[Artifact])
        .with_subtypes(&["Spacecraft"])
        .with_ability(kw("Station"))
        .with_ability(Ability::static_(
            "9+ | Flying, first strike [3/4]",
            EffectSpec::new(
                Affects::Source,
                vec![
                    Modification::add_types(&[Creature], &[]),
                    Modification::add_keywords(&["Flying", "First strike"]),
                    Modification::set_pt(3, 4),
                ],
            )
            .when(Condition::CountAtLeast {
                filter: Filter::and(vec![
                    Filter::Source,
                    Filter::Compare {
                        left: Box::new(Value::CountersOn {
                            object: ObjRef::Source,
                            kind: Some("charge".into()),
                        }),
                        cmp: Cmp::Ge,
                        right: Box::new(Value::Fixed(9)),
                    },
                ]),
                zones: None,
                n: 1,
            }),
        ));
    let out = run(
        vec![
            card_in("hand", Zone::Hand, rammer.clone()),
            perm("eight", 1, rammer.clone()).with_counter("charge", 8),
            perm("nine", 2, rammer).with_counter("charge", 9),
        ],
        vec![],
    );
    for id in ["hand", "eight"] {
        assert_eq!(out.o(id).card_types, [Artifact], "{id}");
        assert_eq!(out.o(id).pt(), None, "{id}");
    }
    let nine = out.o("nine");
    assert_eq!(nine.card_types, [Artifact, Creature]);
    assert_eq!(nine.pt(), Some((3, 4)));
    assert!(nine.has_ability("Flying"));
    for id in ["hand", "eight", "nine"] {
        assert_eq!(out.o(id).subtypes, ["Spacecraft"], "{id}");
    }
}

/// Found by the differential harness (nversion-layers-2): an effect whose ability-adding
/// part is given as two modifications ("Enchanted creature gets +1/+1 and has menace and
/// trample", Demonic Ruckus) added only the first: the second's abilities had the same keys.
#[test]
fn each_ability_adding_part_of_one_effect_adds_its_abilities() {
    cr!("613.1f");
    let out = run(
        vec![perm("bear", 1, grizzly_bears())],
        vec![eff(
            "ruckus",
            2,
            &["bear"],
            vec![
                Modification::modify_pt(1, 1),
                Modification::AddAbilities(vec![kw("Menace")]),
                Modification::AddAbilities(vec![kw("Trample")]),
            ],
        )],
    );
    let b = out.o("bear");
    assert!(
        b.has_ability("Menace") && b.has_ability("Trample"),
        "{:?}",
        b.ability_names()
    );
    assert_eq!(b.pt(), Some((3, 3)));
}

/// Found by the differential harness (nversion-layers-2): two keyword counters of one kind
/// gave one instance of the keyword.
#[test]
fn each_keyword_counter_is_an_instance_of_its_keyword() {
    cr!("122.1b", "613.1f");
    ruling!(
        "Emissary of Soulfire",
        "A creature with multiple exalted counters will have that many instances of exalted."
    );
    let out = run(
        vec![perm("bear", 1, grizzly_bears()).with_counter("exalted", 2)],
        vec![],
    );
    let names = out.o("bear").ability_names();
    assert_eq!(
        names.iter().filter(|n| **n == "Exalted").count(),
        2,
        "{names:?}"
    );
}

/// Found by the differential harness (user-decisions-dec23-d): counters of variants of a
/// keyword gave nothing. Super-Adaptoid choosing Thrasta, Tempest's Roar (trample, haste and
/// trample over planeswalkers) gets a counter for each variant of trample (CR 702.1c).
#[test]
fn a_counter_of_a_keywords_variant_gives_that_variant() {
    cr!("122.1b", "613.1f", "702.11d", "702.19c");
    ruling!(
        "Kathril, Aspect Warper",
        "a counter of each variant kind will be put onto a creature"
    );
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears())
                .with_counter("haste", 1)
                .with_counter("trample", 1)
                .with_counter("trample over planeswalkers", 1),
            perm("ogre", 2, gray_ogre())
                .with_counter("hexproof", 1)
                .with_counter("hexproof from white", 1)
                .with_counter("hexproof from black", 1),
            perm("angel", 3, serra_angel()).with_counter("trample over planeswalkers", 1),
        ],
        vec![eff(
            "ogre-loses-hexproof-from-white",
            9,
            &["ogre"],
            vec![Modification::RemoveAbilities(vec![
                "Hexproof from white".into()
            ])],
        )],
    );
    let sorted = |id: &str| {
        let mut names = out.o(id).ability_names();
        names.sort();
        names
    };
    assert_eq!(
        sorted("bear"),
        ["Haste", "Trample", "Trample over planeswalkers"]
    );
    assert_eq!(sorted("ogre"), ["Hexproof", "Hexproof from black"]);
    // The variant alone doesn't give the plain keyword.
    let angel = out.o("angel");
    assert!(angel.has_ability("Trample over planeswalkers") && !angel.has_ability("Trample"));
}

/// Found by the differential harness (nversion-layers-2): a land with its own "{T}: Add {G}."
/// that gains the Forest type didn't get the Forest's intrinsic ability too.
#[test]
fn a_land_gaining_a_basic_type_gets_its_intrinsic_ability_beside_an_identical_own_one() {
    cr!("305.6");
    let pendelhaven = Characteristics::card("Pendelhaven", "", &[Land])
        .with_supertypes(&[Supertype::Legendary])
        .with_ability(kw("{T}: Add {G}."))
        .with_ability(kw("{T}: Target 1/1 creature gets +1/+2 until end of turn."));
    let out = run(
        vec![perm("p", 1, pendelhaven)],
        vec![eff(
            "nylea",
            2,
            &["p"],
            vec![Modification::add_types(&[], &["Forest"])],
        )],
    );
    let names = out.o("p").ability_names();
    assert_eq!(
        names.iter().filter(|n| **n == "{T}: Add {G}.").count(),
        2,
        "{names:?}"
    );
}

/// diff-triage-3: a counter named for a variant of a keyword gave nothing.
#[test]
fn a_counter_named_for_a_variant_gives_that_variant() {
    cr!("122.1b", "613.1f", "702.11d", "702.19c");
    ruling!(
        "Kathril, Aspect Warper",
        "a counter of each variant kind will be put onto a creature"
    );
    let out = run(
        vec![perm("bear", 1, grizzly_bears())
            .with_counter("hexproof", 1)
            .with_counter("hexproof from white", 1)
            .with_counter("Hexproof From Black", 2)
            .with_counter("trample over planeswalkers", 1)
            .with_counter("hexproof from Dragons", 0)],
        vec![],
    );
    let bear = out.o("bear");
    // Each is named as a printed one is, one instance for each counter.
    assert_eq!(
        bear.ability_names(),
        vec![
            "Hexproof",
            "Hexproof from white",
            "Hexproof from Black",
            "Hexproof from Black",
            "Trample over planeswalkers",
        ]
    );
    assert!(bear.has_ability("Hexproof from black"));
    // A variant is an instance of its keyword.
    let keywords: Vec<&str> = bear
        .abilities
        .iter()
        .map(|a| a.keyword.as_deref().unwrap())
        .collect();
    assert_eq!(
        keywords,
        vec!["Hexproof", "Hexproof", "Hexproof", "Hexproof", "Trample"]
    );
}

#[test]
fn a_counter_that_names_no_keyword_or_variant_gives_nothing() {
    cr!("122.1b");
    ruling!(
        "Kathril, Aspect Warper",
        "a counter of each variant kind will be put onto a creature"
    );
    for kind in [
        "flying carpet",
        "first strike from white",
        "hexproof from",
        "hexproof fromage",
        "hexproofing",
        "trample over",
        "trample over creatures",
        "trample over planeswalkers twice",
        "super haste",
        "protection from black",
        "stun",
    ] {
        let out = run(
            vec![perm("bear", 1, grizzly_bears())
                .with_counter(kind, 1)
                .with_counter("hexproof from white", 1)],
            vec![],
        );
        assert_eq!(
            out.o("bear").ability_names(),
            vec!["Hexproof from white"],
            "{kind}"
        );
    }
}

/// The abilities left on a bear with a counter of `kind`, put on it at 3 or at 10, that is
/// affected by `m` from 5 on.
fn counter_against(kind: &str, m: Modification) -> [Vec<String>; 2] {
    [3, 10].map(|counter_ts| {
        run(
            vec![perm("bear", 1, grizzly_bears()).with_counter_at(kind, 1, counter_ts)],
            vec![eff("m", 5, &["bear"], vec![m.clone()])],
        )
        .o("bear")
        .ability_names()
        .into_iter()
        .map(String::from)
        .collect()
    })
}

#[test]
fn counters_of_variants_against_effects_that_remove_abilities() {
    cr!("113.11", "122.1b", "613.1f", "613.7c", "702.11e", "702.19c");
    for (kind, name, keyword) in [
        ("hexproof from black", "Hexproof from black", "Hexproof"),
        (
            "trample over planeswalkers",
            "Trample over planeswalkers",
            "Trample",
        ),
    ] {
        let none = Vec::<String>::new;
        let kept = || vec![name.to_string()];
        // An older counter's ability is lost, a newer one's isn't (613.7c).
        for m in [
            Modification::RemoveAllAbilities,
            Modification::remove_abilities(&[keyword]),
            Modification::remove_abilities(&[name]),
        ] {
            assert_eq!(
                counter_against(kind, m.clone()),
                [none(), kept()],
                "{kind}, {m:?}"
            );
        }
        // "It's also impossible for an effect or keyword counter to add that ability."
        for x in [keyword, name] {
            let m = Modification::CantHave(vec![x.into()]);
            assert_eq!(counter_against(kind, m), [none(), none()], "{kind}, {x}");
        }
        // Effects naming another keyword or another variant leave it alone.
        for x in ["Flying", "Hexproof from white", "Trample over"] {
            for m in [
                Modification::remove_abilities(&[x]),
                Modification::CantHave(vec![x.into()]),
            ] {
                assert_eq!(
                    counter_against(kind, m.clone()),
                    [kept(), kept()],
                    "{kind}, {m:?}"
                );
            }
        }
        // And an effect naming the variant leaves the keyword itself.
        let m = Modification::remove_abilities(&[name]);
        assert_eq!(
            counter_against(keyword, m),
            [vec![keyword.to_string()], vec![keyword.to_string()]]
        );
    }
}

/// Reading 30: trample over planeswalkers, "a variant of trample" (702.19c), is a trample
/// ability for effects that name trample, as hexproof from [quality] is one of hexproof.
#[test]
fn effects_naming_trample_mean_trample_over_planeswalkers_too() {
    cr!("702.1c", "702.1d", "702.19c");
    ruling!(
        "Odric, Blood-Cursed",
        "Variants of an ability are counted as that ability"
    );
    ruling!(
        "Akroma, Vision of Ixidor",
        "if a creature has multiple variants of the same keyword"
    );
    // Thrasta, Tempest's Roar has both, printed.
    let thrasta = || {
        Characteristics::creature("Thrasta, Tempest's Roar", "{10}{G}{G}", &["Dinosaur"], 7, 7)
            .with_ability(kw("Trample").keyword("Trample"))
            .with_ability(kw("Haste").keyword("Haste"))
            .with_ability(kw("Trample over planeswalkers").keyword("Trample"))
    };
    for m in [
        Modification::remove_abilities(&["Trample"]),
        Modification::CantHave(vec!["Trample".into()]),
    ] {
        let out = run(
            vec![perm("thrasta", 1, thrasta())],
            vec![eff("m", 5, &["thrasta"], vec![m])],
        );
        assert_eq!(out.o("thrasta").ability_names(), vec!["Haste"]);
    }
    // "Creatures with trample get +1/+1" and "has trample as long as a creature has it":
    // a counter's variant counts, and is the ability gained.
    let anthem = Characteristics::card("Anthem", "{2}", &[Enchantment])
        .with_ability(Ability::static_(
            "Creatures with trample get +1/+1.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures(),
                    Filter::HasAbility("Trample".into()),
                ])),
                vec![Modification::modify_pt(1, 1)],
            ),
        ))
        .with_ability(Ability::static_(
            "This has trample as long as a creature has trample.",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::AddKeywordsOf {
                    keywords: vec!["Trample".into()],
                    filter: creatures(),
                    zones: None,
                }],
            ),
        ));
    let out = run(
        vec![
            perm("anthem", 1, anthem),
            perm("bear", 2, grizzly_bears()).with_counter("trample over planeswalkers", 1),
            perm("ogre", 3, gray_ogre()).with_counter("trample over creatures", 1),
        ],
        vec![],
    );
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
    assert_eq!(out.o("ogre").pt(), Some((2, 2)));
    let gained = out.o("anthem");
    assert!(gained.has_ability("Trample over planeswalkers"));
    assert!(!gained.has_ability("Trample"));
}
