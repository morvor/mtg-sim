//! Every example of CR 613 (and the examples of 611 the layer system relies on).

mod common;
use common::*;
use mtg_data::{cr, cr_example};

fn test_creature(id: &str, p: i64, t: i64) -> Object {
    perm(
        id,
        1,
        Characteristics::creature("Test Creature", "{2}", &["Bear"], p, t),
    )
}

#[test]
fn switch_after_modify_then_more_modify() {
    cr_example!("613.4d", "its actual power and toughness is 4/6");
    cr!("613.4c", "613.4d");
    let base = vec![
        eff("plus01", 10, &["c"], vec![Modification::modify_pt(0, 1)]),
        eff("switch", 11, &["c"], vec![Modification::SwitchPt]),
    ];
    let out = run(vec![test_creature("c", 1, 3)], base.clone());
    assert_eq!(out.o("c").pt(), Some((4, 1)));
    let mut more = base;
    more.push(eff(
        "plus50",
        12,
        &["c"],
        vec![Modification::modify_pt(5, 0)],
    ));
    let out = run(vec![test_creature("c", 1, 3)], more);
    // Unswitched 6/4, so 4/6.
    assert_eq!(out.o("c").pt(), Some((4, 6)));
}

#[test]
fn switch_when_the_modifier_ends() {
    cr_example!(
        "613.4d",
        "if the +0/+1 effect ends before the switch effect ends"
    );
    cr!("613.4d");
    let out = run(
        vec![test_creature("c", 1, 3)],
        vec![eff("switch", 11, &["c"], vec![Modification::SwitchPt])],
    );
    assert_eq!(out.o("c").pt(), Some((3, 1)));
}

#[test]
fn two_switches_cancel() {
    cr_example!("613.4d", "the two switches essentially cancel each other");
    cr!("613.4d");
    let out = run(
        vec![test_creature("c", 1, 3)],
        vec![
            eff("plus01", 10, &["c"], vec![Modification::modify_pt(0, 1)]),
            eff("switch1", 11, &["c"], vec![Modification::SwitchPt]),
            eff("switch2", 12, &["c"], vec![Modification::SwitchPt]),
        ],
    );
    assert_eq!(out.o("c").pt(), Some((1, 4)));
}

#[test]
fn honor_of_the_pure_follows_color_changes() {
    cr_example!("613.5", "honor of the pure is an enchantment");
    cr!("613.5", "613.1e", "613.4c", "611.3a");
    let black_creature = || {
        perm(
            "c",
            2,
            Characteristics::creature("Black Creature", "{1}{B}", &["Zombie"], 2, 2),
        )
    };
    let honor = || perm("honor", 1, honor_of_the_pure());
    let out = run(vec![honor(), black_creature()], vec![]);
    assert_eq!(out.o("c").pt(), Some((2, 2)));
    let white = eff(
        "white",
        10,
        &["c"],
        vec![Modification::set_colors(&[White])],
    );
    let out = run(vec![honor(), black_creature()], vec![white.clone()]);
    assert_eq!(out.o("c").pt(), Some((3, 3)));
    let red = eff("red", 20, &["c"], vec![Modification::set_colors(&[Red])]);
    let out = run(vec![honor(), black_creature()], vec![white, red]);
    assert_eq!(out.o("c").colors, vec![Red]);
    assert_eq!(out.o("c").pt(), Some((2, 2)));
}

#[test]
fn gray_ogre_sublayers() {
    cr_example!("613.5", "gray ogre, a 2/2 creature, is on the battlefield");
    cr!("613.4b", "613.4c", "122.1a");
    let ogre = || perm("ogre", 1, gray_ogre()).with_counter_at("+1/+1", 1, 5);
    let anthem = || {
        perm(
            "anthem",
            30,
            Characteristics::card("Anthem", "{2}", &[Enchantment]).with_ability(Ability::static_(
                "Creatures you control get +0/+2.",
                EffectSpec::new(
                    Affects::matching(Filter::and(vec![creatures(), you_control()])),
                    vec![Modification::modify_pt(0, 2)],
                ),
            )),
        )
    };
    let pump = eff("pump", 20, &["ogre"], vec![Modification::modify_pt(4, 4)]);
    let set01 = eff("set01", 40, &["ogre"], vec![Modification::set_pt(0, 1)]);
    assert_eq!(run(vec![ogre()], vec![]).o("ogre").pt(), Some((3, 3)));
    assert_eq!(
        run(vec![ogre()], vec![pump.clone()]).o("ogre").pt(),
        Some((7, 7))
    );
    assert_eq!(
        run(vec![ogre(), anthem()], vec![pump.clone()])
            .o("ogre")
            .pt(),
        Some((7, 9))
    );
    let out = run(vec![ogre(), anthem()], vec![pump, set01]);
    assert_eq!(out.o("ogre").pt(), Some((5, 8)));
    assert_eq!(
        (out.o("ogre").base_power, out.o("ogre").base_toughness),
        (Some(0), Some(1))
    );
}

#[test]
fn one_effect_in_two_layers_color_then_pt() {
    cr_example!(
        "613.6",
        "becomes the color of your choice until end of turn"
    );
    cr!("613.6", "613.1e", "613.4c");
    // The +1/+1 part applies in 7c after the color part in layer 5, so Honor of the Pure
    // (which looks at color in 7c) sees the creature as white.
    let out = run(
        vec![
            perm("honor", 1, honor_of_the_pure()),
            perm(
                "c",
                2,
                Characteristics::creature("Black Creature", "{1}{B}", &["Zombie"], 2, 2),
            ),
        ],
        vec![eff(
            "e",
            10,
            &["c"],
            vec![
                Modification::modify_pt(1, 1),
                Modification::set_colors(&[White]),
            ],
        )],
    );
    assert_eq!(out.o("c").colors, vec![White]);
    assert_eq!(out.o("c").pt(), Some((4, 4)));
    assert_eq!(out.applied_in("5"), vec!["e"]);
    assert_eq!(
        out.applied_in("7c"),
        vec!["honor:White creatures you control get +1/+1.", "e"]
    );
}

#[test]
fn act_of_treason_control_then_haste() {
    cr_example!("613.6", "act of treason has an effect");
    cr!("613.6", "613.1b", "613.1f");
    let theirs = || {
        let mut c = Characteristics::creature("Their Knight", "{W}", &["Knight"], 2, 2);
        c.colors = None;
        Object::new("knight", 1, 2, c.with_color_indicator(&[White]))
    };
    let act = eff(
        "act",
        10,
        &["knight"],
        vec![
            Modification::Control(PlayerRef::You),
            Modification::add_keywords(&["Haste"]),
        ],
    )
    .until_end_of_turn();
    let out = run(
        vec![perm("honor", 1, honor_of_the_pure()), theirs()],
        vec![act.clone()],
    );
    assert_eq!(out.o("knight").controller, Some(0));
    assert!(out.o("knight").has_ability("Haste"));
    // Now controlled by player 0, it gets player 0's Honor of the Pure bonus.
    assert_eq!(out.o("knight").pt(), Some((3, 3)));
    let out = run(
        vec![perm("honor", 1, honor_of_the_pure()), theirs()],
        vec![],
    );
    assert_eq!(out.o("knight").controller, Some(1));
    assert_eq!(out.o("knight").pt(), Some((2, 2)));
}

#[test]
fn noncreature_artifacts_become_2_2_artifact_creatures() {
    cr_example!(
        "613.6",
        "all noncreature artifacts become 2/2 artifact creatures"
    );
    cr!("613.6", "611.2c", "613.1d", "613.4b");
    let out = run(
        vec![
            perm("ring", 1, sol_ring()),
            perm("jugg", 2, juggernaut()),
            perm("bear", 3, grizzly_bears()),
        ],
        vec![eff_all(
            "animate",
            10,
            Filter::and(vec![is(Artifact), Filter::not(creatures())]),
            vec![
                Modification::add_types(&[Artifact, Creature], &[]),
                Modification::set_pt(2, 2),
            ],
        )],
    );
    // The power/toughness part applies in 7b to the same permanents, even though they
    // aren't noncreature artifacts by then.
    assert!(out.o("ring").is(Creature));
    assert_eq!(out.o("ring").pt(), Some((2, 2)));
    assert_eq!(out.o("jugg").pt(), Some((5, 3)));
    assert_eq!(out.o("bear").pt(), Some((2, 2)));
    // The same effect from a static ability: its affected set isn't locked in (611.3a), yet
    // once its layer-4 part has applied, its 7b part applies to those same permanents. Its
    // description ("noncreature artifacts") no longer matches any of them in layer 7b.
    let out = run(
        vec![
            perm(
                "animator",
                1,
                Characteristics::card("Animator", "{3}", &[Enchantment]).with_ability(
                    Ability::static_(
                        "All noncreature artifacts are 2/2 artifact creatures.",
                        EffectSpec::new(
                            Affects::matching(Filter::and(vec![
                                is(Artifact),
                                Filter::not(creatures()),
                            ])),
                            vec![
                                Modification::add_types(&[Artifact, Creature], &[]),
                                Modification::set_pt(2, 2),
                            ],
                        ),
                    ),
                ),
            ),
            perm("ring", 2, sol_ring()),
            perm("jugg", 3, juggernaut()),
        ],
        vec![],
    );
    assert!(out.o("ring").is(Creature));
    assert_eq!(out.o("ring").pt(), Some((2, 2)));
    assert_eq!(out.o("jugg").pt(), Some((5, 3)));
    assert_eq!(
        out.applied_in("7b"),
        vec!["animator:All noncreature artifacts are 2/2 artifact creatures."]
    );
}

#[test]
fn svogthos_becomes_plant_zombie() {
    cr_example!(
        "613.6",
        "svogthos, the restless tomb, is on the battlefield"
    );
    cr!("613.6", "613.7a", "613.4b", "613.4c", "205.1b", "604.3a");
    let graveyard = |n: usize| -> Vec<Object> {
        (0..n)
            .map(|i| card_in(&format!("dead{i}"), Zone::Graveyard, grizzly_bears()))
            .collect()
    };
    let land_creature_33 = |id: &str, ts: u64| {
        eff(
            id,
            ts,
            &["svog"],
            vec![
                Modification::add_types(&[Creature], &[]),
                Modification::set_pt(3, 3),
            ],
        )
        .until_end_of_turn()
    };
    let pump = eff("pump", 11, &["svog"], vec![Modification::modify_pt(1, 1)]);
    let creature_cards_in_your_graveyard = || Value::Count {
        filter: Filter::and(vec![creatures(), Filter::Owner(PlayerRef::You)]),
        zones: Some(vec![Zone::Graveyard]),
    };
    let svogthos_ability = eff(
        "svogthos",
        12,
        &["svog"],
        vec![
            Modification::add_types(&[Creature], &[]),
            Modification::set_subtypes(&["Plant", "Zombie"]),
            Modification::set_colors(&[Black, Green]),
            Modification::AddAbilities(vec![Ability::static_(
                "This creature's power and toughness are each equal to the number of creature cards in your graveyard.",
                EffectSpec::new(
                    Affects::Source,
                    vec![Modification::set_pt_values(
                        creature_cards_in_your_graveyard(),
                        creature_cards_in_your_graveyard(),
                    )],
                ),
            )]),
        ],
    )
    .from_source("svog");

    let mut objs = vec![perm("svog", 1, svogthos())];
    objs.extend(graveyard(10));
    let out = run(
        objs.clone(),
        vec![land_creature_33("first", 10), pump.clone()],
    );
    assert_eq!(out.o("svog").pt(), Some((4, 4)));
    assert!(out.o("svog").is(Land) && out.o("svog").is(Creature));

    let effects = vec![
        land_creature_33("first", 10),
        pump.clone(),
        svogthos_ability.clone(),
    ];
    let out = run(objs.clone(), effects.clone());
    let s = out.o("svog");
    assert_eq!(s.pt(), Some((11, 11)));
    assert!(s.is(Land) && s.is(Creature));
    assert!(s.has_subtype("Plant") && s.has_subtype("Zombie"));
    assert_eq!(s.colors, vec![Black, Green]);

    // A creature card leaves the graveyard.
    let mut fewer = objs.clone();
    fewer[1].zone = Zone::Exile;
    assert_eq!(run(fewer, effects.clone()).o("svog").pt(), Some((10, 10)));

    // The first effect applied again (a new timestamp).
    let mut again = effects.clone();
    again.push(land_creature_33("first-again", 13));
    assert_eq!(run(objs.clone(), again).o("svog").pt(), Some((4, 4)));

    // The granted ability defines power and toughness, but an ability granted by an effect
    // (here one Svogthos grants itself) is never characteristic-defining (604.3a(2), (4)):
    // flagged as one, it still applies in layer 7b, not 7a.
    let mut flagged = effects;
    if let Modification::AddAbilities(abs) = &mut flagged[2].mods[3] {
        abs[0].effects[0].cda = true;
    } else {
        panic!("the Svogthos effect grants an ability");
    }
    let out = run(objs, flagged);
    assert_eq!(out.o("svog").pt(), Some((11, 11)));
    assert!(out.applied_in("7a").is_empty());
}

#[test]
fn rune_of_flight_on_colossus_hammer() {
    cr_example!("613.7a", "rune of flight is an aura");
    cr!("613.7a", "613.7e", "613.1f", "613.9");
    let objs = |hammer_ts: u64| {
        vec![
            perm("angel", 1, serra_angel()),
            perm("hammer", hammer_ts, colossus_hammer()).attached_to("angel"),
            perm("rune", 10, rune_of_flight()).attached_to("hammer"),
        ]
    };
    // Hammer attached before Rune of Flight entered.
    let out = run(objs(5), vec![]);
    assert!(out.o("hammer").has_ability("Equipped creature has flying."));
    assert!(out.o("angel").has_ability("Flying"));
    assert_eq!(out.o("angel").pt(), Some((14, 14)));
    // Hammer re-attached later: both its abilities get new timestamps, in the same order.
    let out = run(objs(20), vec![]);
    assert!(out.o("angel").has_ability("Flying"));
    assert_eq!(out.o("angel").pt(), Some((14, 14)));
    // Without the Rune, the Hammer's "loses flying" applies.
    let out = run(objs(20).into_iter().take(2).collect(), vec![]);
    assert!(!out.o("angel").has_ability("Flying"));
}

#[test]
fn has_flying_and_loses_flying_in_timestamp_order() {
    cr_example!("613.9", "enchanted creature loses flying");
    cr!("613.9", "613.7", "613.1f", "113.10c");
    let aura = |name: &str, ts: u64, m: Modification| {
        perm(
            name,
            ts,
            Characteristics::card(name, "{1}{U}", &[Enchantment])
                .with_subtypes(&["Aura"])
                .with_ability(Ability::static_(
                    name,
                    EffectSpec::new(Affects::Attached, vec![m]),
                )),
        )
        .attached_to("bear")
    };
    let gains = || aura("gains", 0, Modification::add_keywords(&["Flying"]));
    let loses = || aura("loses", 0, Modification::remove_abilities(&["Flying"]));
    let with_ts = |mut o: Object, ts: u64| {
        o.timestamp = ts;
        o
    };
    let bear = || perm("bear", 1, grizzly_bears());
    let out = run(
        vec![bear(), with_ts(gains(), 2), with_ts(loses(), 3)],
        vec![],
    );
    assert!(!out.o("bear").has_ability("Flying"));
    let out = run(
        vec![bear(), with_ts(gains(), 3), with_ts(loses(), 2)],
        vec![],
    );
    assert!(out.o("bear").has_ability("Flying"));
    // The same with a duration, or from a non-Aura source ("All creatures lose flying").
    let out = run(
        vec![bear(), with_ts(gains(), 3)],
        vec![eff_all(
            "all-lose",
            4,
            creatures(),
            vec![Modification::remove_abilities(&["Flying"])],
        )],
    );
    assert!(!out.o("bear").has_ability("Flying"));
    let out = run(
        vec![bear(), with_ts(gains(), 3)],
        vec![eff(
            "lose-eot",
            2,
            &["bear"],
            vec![Modification::remove_abilities(&["Flying"])],
        )],
    );
    assert!(out.o("bear").has_ability("Flying"));
}

#[test]
fn white_creatures_get_bonus_whatever_their_previous_color() {
    cr_example!("613.9", "enchanted creature is white");
    cr!("613.9", "613.1e", "613.4c");
    // The Aura making the creature white has a later timestamp than the anthem.
    let anthem = perm(
        "anthem",
        1,
        Characteristics::card("Anthem", "{2}", &[Enchantment]).with_ability(Ability::static_(
            "White creatures get +1/+1.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![creatures(), Filter::color(White)])),
                vec![Modification::modify_pt(1, 1)],
            ),
        )),
    );
    let aura = perm(
        "aura",
        5,
        Characteristics::card("Whitening Aura", "{W}", &[Enchantment])
            .with_subtypes(&["Aura"])
            .with_ability(Ability::static_(
                "Enchanted creature is white.",
                EffectSpec::new(Affects::Attached, vec![Modification::set_colors(&[White])]),
            )),
    )
    .attached_to("ogre");
    let out = run(vec![anthem, perm("ogre", 2, gray_ogre()), aura], vec![]);
    assert_eq!(out.o("ogre").colors, vec![White]);
    assert_eq!(out.o("ogre").pt(), Some((3, 3)));
}

#[test]
fn resolved_effect_locks_its_set_of_white_creatures() {
    cr_example!("611.2c", "all white creatures get +1/+1 until end of turn");
    cr!("611.2c", "613.7b");
    let white_bear = || {
        let mut c = grizzly_bears();
        c.colors = Some(vec![White]);
        perm("white", 1, c)
    };
    let out = run(
        vec![white_bear(), perm("green", 2, grizzly_bears())],
        vec![
            eff_all(
                "pump-white",
                10,
                Filter::and(vec![creatures(), Filter::color(White)]),
                vec![Modification::modify_pt(1, 1)],
            )
            .until_end_of_turn(),
            eff(
                "to-blue",
                20,
                &["white"],
                vec![Modification::set_colors(&[Blue])],
            ),
            eff(
                "to-white",
                21,
                &["green"],
                vec![Modification::set_colors(&[White])],
            ),
        ],
    );
    // Still gets the bonus after turning blue; the creature that turned white later doesn't.
    assert_eq!(out.o("white").pt(), Some((3, 3)));
    assert_eq!(out.o("green").pt(), Some((2, 2)));
}

#[test]
fn static_effect_follows_color() {
    cr_example!("611.3b", "all white creatures get +1/+1");
    cr!("611.3a", "611.3b");
    let anthem = || {
        perm(
            "anthem",
            1,
            Characteristics::card("Anthem", "{2}", &[Enchantment]).with_ability(Ability::static_(
                "All white creatures get +1/+1.",
                EffectSpec::new(
                    Affects::matching(Filter::and(vec![creatures(), Filter::color(White)])),
                    vec![Modification::modify_pt(1, 1)],
                ),
            )),
        )
    };
    let out = run(
        vec![anthem(), perm("bear", 2, grizzly_bears())],
        vec![eff(
            "to-white",
            20,
            &["bear"],
            vec![Modification::set_colors(&[White])],
        )],
    );
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
    let out = run(
        vec![anthem(), perm("bear", 2, grizzly_bears())],
        vec![
            eff(
                "to-white",
                20,
                &["bear"],
                vec![Modification::set_colors(&[White])],
            ),
            eff(
                "to-red",
                21,
                &["bear"],
                vec![Modification::set_colors(&[Red])],
            ),
        ],
    );
    assert_eq!(out.o("bear").pt(), Some((2, 2)));
}
