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
    // The type-setting effect is older than the creature's timestamp, but changeling (a
    // characteristic-defining ability) applies first.
    let out = run(
        vec![perm("colossus", 5, chameleon_colossus())],
        vec![eff(
            "to-elf",
            1,
            &["colossus"],
            vec![Modification::set_subtypes(&["Elf"])],
        )],
    );
    let c = out.o("colossus");
    assert!(!c.all_creature_types);
    assert_eq!(c.subtypes, vec!["Elf".to_string()]);
    assert!(c.has_ability("Changeling"));
}

#[test]
fn changeling_survives_losing_its_abilities() {
    ruling!("Maskwood Nexus", "If an effect causes a creature with changeling to lose all abilities, it will remain all creature types");
    ruling!(
        "Mistform Ultimus",
        "Mistform Ultimus has all creature types even if an effect removes its ability"
    );
    cr!("613.1d", "613.1f", "613.3");
    let out = run(
        vec![
            perm("humility", 1, humility()),
            perm("colossus", 2, chameleon_colossus()),
            perm("ultimus", 3, mistform_ultimus()),
        ],
        vec![],
    );
    for id in ["colossus", "ultimus"] {
        let c = out.o(id);
        assert!(c.abilities.is_empty(), "{id}");
        assert!(c.all_creature_types && c.has_subtype("Sliver"), "{id}");
    }
}

#[test]
fn every_creature_type_in_every_zone() {
    ruling!("Mistform Ultimus", "Like any creature, if Mistform Ultimus becomes another type as the result of a spell or ability, it will lose all its other creature types");
    ruling!(
        "Maskwood Nexus",
        "Changeling is a characteristic-defining ability. It functions in all zones"
    );
    cr!("604.3", "113.6a");
    let out = run(
        vec![
            card_in("ultimus", Zone::Hand, mistform_ultimus()),
            card_in("colossus", Zone::Graveyard, chameleon_colossus()),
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
    // Switch (oldest), set 0/4, then the CDA, counter: 7a 1/2, 7b 0/4, 7c 1/5, 7d 5/1.
    let out = run(
        mk(),
        vec![
            eff("switch", 1, &["goyf"], vec![Modification::SwitchPt]),
            eff("set04", 2, &["goyf"], vec![Modification::set_pt(0, 4)]),
        ],
    );
    assert_eq!(out.o("goyf").pt(), Some((5, 1)));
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
    cr!("613.7n", "611.2e");
    // The object's own "is blue" and a resolved "is red" get the same timestamp: the static
    // ability's effect is earlier, so red wins.
    let c = Characteristics::creature("Blue-ish", "{2}", &["Bear"], 2, 2).with_ability(
        Ability::static_(
            "This creature is blue.",
            EffectSpec::new(Affects::Source, vec![Modification::set_colors(&[Blue])]),
        ),
    );
    let out = run(
        vec![perm("x", 7, c)],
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
    cr!("205.1b", "208.5");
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
fn cant_have_blocks_later_grants() {
    cr!("113.11", "613.1f");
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
    cr!("306.5c", "306.5a", "310.4c");
    let pw = Characteristics::card("Jace Beleren", "{1}{U}{U}", &[Planeswalker])
        .with_subtypes(&["Jace"])
        .with_loyalty(3);
    let out = run(
        vec![
            perm("jace", 1, pw.clone()).with_counter("loyalty", 5),
            card_in("jace2", Zone::Hand, pw),
        ],
        vec![],
    );
    assert_eq!(out.o("jace").loyalty, Some(5));
    assert_eq!(out.o("jace2").loyalty, Some(3));
}
