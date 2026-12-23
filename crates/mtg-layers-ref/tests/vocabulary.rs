//! The input vocabulary added for the differential harness's third round (nversion-layers-3):
//! values, filters and modifications the engine's states use. Each construct is tested on
//! real cards modelled from their Oracle text, citing the rules and rulings it follows.

mod common;
use common::*;
use mtg_data::{cr, ruling};
use std::collections::BTreeMap;

fn lands_you_control() -> Filter {
    Filter::and(vec![is(Land), you_control()])
}

fn creatures_you_control() -> Filter {
    Filter::and(vec![creatures(), you_control()])
}

fn count(filter: Filter) -> Value {
    Value::Count {
        filter,
        zones: None,
    }
}

fn plains() -> Characteristics {
    Characteristics::card("Plains", "", &[Land])
        .with_supertypes(&[Basic])
        .with_subtypes(&["Plains"])
}

fn equipment(name: &str) -> Characteristics {
    Characteristics::card(name, "{1}", &[Artifact]).with_subtypes(&["Equipment"])
}

fn aura(name: &str) -> Characteristics {
    Characteristics::card(name, "{W}", &[Enchantment]).with_subtypes(&["Aura"])
}

/// Mirror Box: "Each nontoken creature you control gets +1/+1 for each other creature you
/// control with the same name as that creature."
fn mirror_box() -> Characteristics {
    let same_name = Filter::and(vec![
        creatures_you_control(),
        Filter::not(Filter::Is(ObjRef::Affected)),
        Filter::SameNameAs(ObjRef::Affected),
    ]);
    Characteristics::card("Mirror Box", "{3}", &[Artifact]).with_ability(Ability::static_(
        "Mirror Box",
        EffectSpec::new(
            Affects::matching(Filter::and(vec![
                creatures_you_control(),
                Filter::not(Filter::Token),
            ])),
            vec![Modification::ModifyPt {
                power: count(same_name.clone()),
                toughness: count(same_name),
            }],
        ),
    ))
}

#[test]
fn a_value_can_refer_to_the_object_it_is_applied_to() {
    cr!("201.2a", "613.4c");
    ruling!(
        "Mirror Box",
        "A face-down creature has no name, so it doesn't have the same name as anything else."
    );
    ruling!(
        "Mirror Box",
        "tokens that are copies of nontoken creatures improve the bonus those creatures get"
    );
    let mut token = perm("token", 3, grizzly_bears());
    token.token = true;
    let out = run(
        vec![
            perm("box", 1, mirror_box()),
            perm("bear", 2, grizzly_bears()),
            token,
            perm("fd1", 4, grinning_demon()).face_down(),
            perm("fd2", 5, grinning_demon()).face_down(),
        ],
        vec![],
    );
    // The nontoken Bears count the token copy; the token gets nothing.
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
    assert_eq!(out.o("token").pt(), Some((2, 2)));
    // Nameless face-down creatures share no name.
    assert_eq!(out.o("fd1").pt(), Some((2, 2)));
    assert_eq!(out.o("fd2").pt(), Some((2, 2)));
}

/// Alpha Status: "Enchanted creature gets +2/+2 for each other creature on the battlefield
/// that shares a creature type with it."
fn alpha_status() -> Characteristics {
    let sharing = Filter::and(vec![
        creatures(),
        Filter::not(Filter::Is(ObjRef::Attached)),
        Filter::SharesCreatureTypeWith(ObjRef::Attached),
    ]);
    let n = Value::Product(vec![Value::Fixed(2), count(sharing)]);
    aura("Alpha Status").with_ability(Ability::static_(
        "Alpha Status",
        EffectSpec::new(
            Affects::Attached,
            vec![Modification::ModifyPt {
                power: n.clone(),
                toughness: n,
            }],
        ),
    ))
}

#[test]
fn sharing_a_creature_type_counts_each_creature_once() {
    cr!("205.3m", "702.73a");
    ruling!(
        "Alpha Status",
        "counts each creature once if that creature shares at least one creature type"
    );
    let elf_warrior =
        |name: &str| Characteristics::creature(name, "{G}", &["Elf", "Warrior"], 1, 1);
    let out = run(
        vec![
            perm("ew", 1, elf_warrior("Elvish Warrior")),
            perm("ew2", 2, elf_warrior("Elvish Warrior")),
            perm(
                "druid",
                3,
                Characteristics::creature("Llanowar Elves", "{G}", &["Elf", "Druid"], 1, 1),
            ),
            perm("colossus", 4, chameleon_colossus()),
            perm("goblin", 5, raging_goblin()),
            perm("status", 6, alpha_status()).attached_to("ew"),
        ],
        vec![],
    );
    // The other Elf Warrior (once, though it shares two types), the Elf Druid and the
    // changeling: 3 × +2/+2.
    assert_eq!(out.o("ew").pt(), Some((7, 7)));
}

/// Awakened Amalgam: "power and toughness are each equal to the number of differently named
/// lands you control."
fn awakened_amalgam() -> Characteristics {
    let n = Value::Among {
        what: AmongKind::Names,
        filter: lands_you_control(),
        zones: None,
    };
    Characteristics::card("Awakened Amalgam", "{4}", &[Artifact, Creature])
        .with_subtypes(&["Golem"])
        .with_ability(Ability::static_(
            "Awakened Amalgam",
            EffectSpec::cda(vec![Modification::set_pt_values(n.clone(), n)]),
        ))
}

#[test]
fn differently_named_objects_are_counted_once_per_name() {
    cr!("201.2b");
    ruling!("Awakened Amalgam", "if you control four lands named Plains, two named Island, and one named Drowned Catacomb, Awakened Amalgam is a 3/3 creature");
    let mut objects = vec![perm("amalgam", 1, awakened_amalgam())];
    for i in 0..4 {
        objects.push(perm(&format!("plains{i}"), 2, plains()));
    }
    for i in 0..2 {
        objects.push(perm(&format!("island{i}"), 2, island()));
    }
    objects.push(perm(
        "catacomb",
        2,
        Characteristics::card("Drowned Catacomb", "", &[Land]),
    ));
    let out = run(objects, vec![]);
    assert_eq!(out.o("amalgam").pt(), Some((3, 3)));
}

/// Matca Rioters: "Domain — power and toughness are each equal to the number of basic land
/// types among lands you control."
fn matca_rioters() -> Characteristics {
    let n = Value::Among {
        what: AmongKind::BasicLandTypes,
        filter: lands_you_control(),
        zones: None,
    };
    Characteristics::creature("Matca Rioters", "{2}{G}", &["Human", "Warrior"], 0, 0).with_ability(
        Ability::static_(
            "Matca Rioters",
            EffectSpec::cda(vec![Modification::set_pt_values(n.clone(), n)]),
        ),
    )
}

#[test]
fn domain_counts_basic_land_types_as_layers_leave_them() {
    cr!("205.3i", "613.1d", "613.4a");
    ruling!("Matca Rioters", "Land types other than basic land types (such as Desert) don't contribute to domain abilities.");
    ruling!("Matca Rioters", "Domain abilities count the number of basic land types among lands you control, not how many lands you control");
    let desert = Characteristics::card("Desert", "", &[Land]).with_subtypes(&["Desert"]);
    let out = run(
        vec![
            perm("rioters", 1, matca_rioters()),
            perm("f1", 2, forest()),
            perm("f2", 3, forest()),
            perm("desert", 4, desert.clone()),
        ],
        vec![],
    );
    assert_eq!(out.o("rioters").pt(), Some((1, 1)));
    // Urborg makes each land a Swamp in layer 4, before the CDA counts in layer 7a.
    let out = run(
        vec![
            perm("rioters", 1, matca_rioters()),
            perm("f1", 2, forest()),
            perm("desert", 4, desert),
            perm("urborg", 5, urborg()),
        ],
        vec![],
    );
    assert_eq!(out.o("rioters").pt(), Some((2, 2)));
}

/// Necrotic Ooze: "As long as this creature is on the battlefield, it has all activated
/// abilities of all creature cards in all graveyards."
fn necrotic_ooze() -> Characteristics {
    Characteristics::creature("Necrotic Ooze", "{2}{B}{B}", &["Ooze"], 4, 3).with_ability(
        Ability::static_(
            "Necrotic Ooze",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::AddAbilitiesOf {
                    filter: creatures(),
                    zones: Some(vec![Zone::Graveyard]),
                    kinds: vec!["activated".into()],
                    only: None,
                    except: None,
                }],
            ),
        ),
    )
}

#[test]
fn abilities_of_other_objects_are_those_of_the_selected_kinds() {
    cr!("113.10", "613.1f");
    ruling!("Necrotic Ooze", "Necrotic Ooze gains only activated abilities. It doesn't gain keyword abilities (unless those keyword abilities are activated), triggered abilities, or static abilities.");
    ruling!("Necrotic Ooze", "Some keywords are activated abilities");
    let regen = |c: &str| {
        Ability::named(&format!("{{{c}}}: Regenerate this creature.")).of_kinds(&["activated"])
    };
    let troll = Characteristics::creature("Cudgel Troll", "{2}{G}{G}", &["Troll"], 4, 3)
        .with_ability(regen("G"));
    let abomination =
        Characteristics::creature("Twisted Abomination", "{5}{B}", &["Zombie", "Mutant"], 5, 3)
            .with_ability(regen("B"))
            .with_ability(
                kw("Swampcycling {2}")
                    .keyword("Typecycling")
                    .of_kinds(&["activated"]),
            );
    let omens = Characteristics::creature("Wall of Omens", "{1}{W}", &["Wall"], 0, 4)
        .with_ability(kw("Defender").keyword("Defender"))
        .with_ability(
            Ability::named("When this creature enters, draw a card.").of_kinds(&["triggered"]),
        );
    let out = run(
        vec![
            perm("ooze", 1, necrotic_ooze()),
            card_in("troll", Zone::Graveyard, troll),
            card_in("abom", Zone::Graveyard, abomination),
            card_in("omens", Zone::Graveyard, omens),
        ],
        vec![],
    );
    let mut names: Vec<String> = out
        .o("ooze")
        .abilities
        .iter()
        .map(|a| a.name.clone())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Necrotic Ooze",
            "Swampcycling {2}",
            "{B}: Regenerate this creature.",
            "{G}: Regenerate this creature."
        ]
    );
}

#[test]
fn abilities_of_other_objects_wait_for_abilities_granted_to_them() {
    cr!("613.8a", "613.8b");
    // An effect with a later timestamp gives the graveyard card an activated ability: the
    // Ooze's effect depends on it (it changes what the Ooze's effect does) and applies after.
    let troll = Characteristics::creature("Cudgel Troll", "{2}{G}{G}", &["Troll"], 4, 3);
    let pump =
        Ability::named("{1}: This creature gets +1/+1 until end of turn.").of_kinds(&["activated"]);
    let out = run(
        vec![
            perm("ooze", 1, necrotic_ooze()),
            card_in("troll", Zone::Graveyard, troll),
        ],
        vec![eff(
            "grant",
            5,
            &["troll"],
            vec![Modification::AddAbilities(vec![pump])],
        )],
    );
    assert!(out
        .o("ooze")
        .has_ability("{1}: This creature gets +1/+1 until end of turn."));
}

/// Spy Kit: "Equipped creature gets +1/+1 and has all names of nonlegendary creature cards in
/// addition to its name."
fn spy_kit() -> Characteristics {
    equipment("Spy Kit").with_ability(Ability::static_(
        "Spy Kit",
        EffectSpec::new(
            Affects::Attached,
            vec![
                Modification::modify_pt(1, 1),
                Modification::AllCreatureNames,
            ],
        ),
    ))
}

#[test]
fn all_names_of_creature_cards_is_kept_beside_the_name_until_a_name_is_set() {
    cr!("612.7", "612.8", "613.1c");
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("kit", 2, spy_kit()).attached_to("bear"),
        ],
        vec![],
    );
    let b = out.o("bear");
    assert!(b.all_creature_names);
    assert_eq!(b.name.as_deref(), Some("Grizzly Bears"));
    assert_eq!(b.pt(), Some((3, 3)));
    // A later name-setting effect: the object loses any names it had.
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("kit", 2, spy_kit()).attached_to("bear"),
        ],
        vec![eff(
            "name",
            5,
            &["bear"],
            vec![Modification::SetName("Bob".into())],
        )],
    );
    assert!(!out.o("bear").all_creature_names);
    assert_eq!(out.o("bear").name.as_deref(), Some("Bob"));
}

/// Sword of the Squeak: "Equipped creature gets +1/+1 for each creature you control with
/// base power or toughness 1."
fn sword_of_the_squeak() -> Characteristics {
    let base_one = Filter::and(vec![
        creatures_you_control(),
        Filter::or(vec![
            Filter::Compare {
                left: Box::new(Value::BasePower),
                cmp: Cmp::Eq,
                right: Box::new(Value::Fixed(1)),
            },
            Filter::Compare {
                left: Box::new(Value::BaseToughness),
                cmp: Cmp::Eq,
                right: Box::new(Value::Fixed(1)),
            },
        ]),
    ]);
    equipment("Sword of the Squeak").with_ability(Ability::static_(
        "Sword of the Squeak",
        EffectSpec::new(
            Affects::Attached,
            vec![Modification::ModifyPt {
                power: count(base_one.clone()),
                toughness: count(base_one),
            }],
        ),
    ))
}

#[test]
fn base_power_and_toughness_ignore_modifications() {
    cr!("208.4b", "613.4b", "613.4c");
    ruling!(
        "Sword of the Squeak",
        "If an effect modifies a creature's power and/or toughness witho"
    );
    ruling!(
        "Sword of the Squeak",
        "If a creature has a characteristic-defining ability that sets its power and toughness"
    );
    let goblin = || raging_goblin(); // 1/1
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("sword", 2, sword_of_the_squeak()).attached_to("bear"),
            perm("g1", 3, goblin()),
            perm("g2", 4, goblin()),
            perm("g3", 5, goblin()),
            // A 0/0 with a CDA counting lands: 1/1 with one land.
            perm("amalgam", 6, awakened_amalgam()),
            perm("plains", 7, plains()),
            // Horned Turtle, 1/4: counted by its base power alone.
            perm(
                "turtle",
                8,
                Characteristics::creature("Horned Turtle", "{2}{U}", &["Turtle"], 1, 4),
            ),
        ],
        // A Giant Growth on a Goblin or the Turtle doesn't change its base power; a set P/T
        // effect does.
        vec![
            giant_growth("growth", 10, "g1"),
            eff("set", 11, &["g2"], vec![Modification::set_pt(4, 4)]),
            giant_growth("growth2", 12, "turtle"),
        ],
    );
    // g1 (base 1/1), g3, the Amalgam, the Turtle (base 1/4): +4/+4.
    assert_eq!(out.o("bear").pt(), Some((6, 6)));
}

#[test]
fn a_creature_without_a_power_has_base_power_0_once_layer_7b_is_done() {
    cr!("208.4b", "208.5", "613.4c");
    // An artifact without power and toughness made a creature by an effect that doesn't set
    // them has base power and toughness 0/0 (208.5), also after an earlier 7c anthem gave it
    // +1/+1: a count of creatures with base power 0, applied after the anthem, counts it.
    let anthem =
        Characteristics::card("Anthem", "{W}", &[Enchantment]).with_ability(Ability::static_(
            "Anthem",
            EffectSpec::new(
                Affects::matching(creatures_you_control()),
                vec![Modification::modify_pt(1, 1)],
            ),
        ));
    let base_zero = Filter::and(vec![
        creatures_you_control(),
        Filter::Compare {
            left: Box::new(Value::BasePower),
            cmp: Cmp::Eq,
            right: Box::new(Value::Fixed(0)),
        },
    ]);
    let out = run(
        vec![
            perm("anthem", 1, anthem),
            perm("ring", 2, sol_ring()),
            perm("bear", 3, grizzly_bears()),
        ],
        vec![
            eff(
                "animate",
                4,
                &["ring"],
                vec![Modification::add_types(&[Creature], &[])],
            ),
            eff(
                "count",
                5,
                &["bear"],
                vec![Modification::ModifyPt {
                    power: count(base_zero),
                    toughness: Value::Fixed(0),
                }],
            ),
        ],
    );
    let ring = out.o("ring");
    assert_eq!((ring.base_power, ring.base_toughness), (Some(0), Some(0)));
    assert_eq!(ring.pt(), Some((1, 1)));
    // The Bears: 2/2, the anthem's +1/+1, and +1/+0 for the Ring.
    assert_eq!(out.o("bear").pt(), Some((4, 3)));
}

/// Red XIII, Proud Warrior: "Other modified creatures you control have vigilance and
/// trample."
fn red_xiii() -> Characteristics {
    Characteristics::creature(
        "Red XIII, Proud Warrior",
        "{1}{R}{G}",
        &["Beast", "Warrior"],
        3,
        3,
    )
    .with_supertypes(&[Legendary])
    .with_ability(Ability::static_(
        "Red XIII",
        EffectSpec::new(
            Affects::matching(Filter::and(vec![
                creatures_you_control(),
                other(),
                Filter::Modified,
            ])),
            vec![Modification::add_keywords(&["Vigilance", "Trample"])],
        ),
    ))
}

#[test]
fn modified_permanents_have_a_counter_an_equipment_or_their_controllers_aura() {
    cr!("700.9");
    ruling!(
        "Red XIII, Proud Warrior",
        "A creature that is equipped is considered modified no matter who controls the Equipment"
    );
    ruling!("Red XIII, Proud Warrior", "An Aura controlled by another player does not cause a creature you control to be modified.");
    ruling!("Red XIII, Proud Warrior", "A creature with a counter on it is considered modified no matter what kind of counter it is");
    let out = run(
        vec![
            perm("red", 1, red_xiii()),
            perm("equipped", 2, grizzly_bears()),
            perm("their_eq", 3, equipment("Bonesplitter"))
                .controlled_by(1)
                .attached_to("equipped"),
            perm("their_aura_on", 4, grizzly_bears()),
            perm("their_aura", 5, aura("Pacifism"))
                .controlled_by(1)
                .attached_to("their_aura_on"),
            perm("my_aura_on", 6, grizzly_bears()),
            perm("my_aura", 7, aura("Rancor")).attached_to("my_aura_on"),
            perm("countered", 8, grizzly_bears()).with_counter("stun", 1),
            perm("plain", 9, grizzly_bears()),
        ],
        vec![],
    );
    for id in ["equipped", "my_aura_on", "countered"] {
        assert!(out.o(id).has_ability("Trample"), "{id}");
    }
    // Not modified, and Red XIII itself ("other").
    for id in ["their_aura_on", "plain", "red"] {
        assert!(!out.o(id).has_ability("Trample"), "{id}");
    }
}

/// Cairn Wanderer: "As long as a creature card with flying is in a graveyard, this creature
/// has flying. The same is true for ... landwalk, ... protection, ..."
fn cairn_wanderer() -> Characteristics {
    Characteristics::creature("Cairn Wanderer", "{4}{B}", &["Shapeshifter"], 4, 4)
        .with_ability(changeling())
        .with_ability(Ability::static_(
            "Cairn Wanderer",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::AddKeywordsOf {
                    keywords: ["Flying", "Landwalk", "Protection", "Trample"]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                    filter: creatures(),
                    zones: Some(vec![Zone::Graveyard]),
                }],
            ),
        ))
}

#[test]
fn keywords_of_other_objects_include_each_variant_once() {
    cr!("702.1c");
    ruling!(
        "Cairn Wanderer",
        "It gains any landwalk abilities and any protection abilities."
    );
    let flier = |n: &str| {
        Characteristics::creature(n, "{1}{W}", &["Bird"], 1, 1)
            .with_ability(kw("Flying").keyword("Flying"))
    };
    let walker = Characteristics::creature("Lord of Atlantis", "{U}{U}", &["Merfolk"], 2, 2)
        .with_ability(kw("Islandwalk").keyword("Landwalk"))
        .with_ability(kw("Protection from red").keyword("Protection"))
        .with_ability(kw("Haste").keyword("Haste"));
    let out = run(
        vec![
            perm("wanderer", 1, cairn_wanderer()),
            card_in("b1", Zone::Graveyard, flier("Suntail Hawk")),
            card_in("b2", Zone::Graveyard, flier("Healer's Hawk")),
            card_in("walker", Zone::Graveyard, walker),
            // Not a creature card: doesn't count.
            card_in(
                "ench",
                Zone::Graveyard,
                Characteristics::card("Lure", "{1}{G}{G}", &[Enchantment])
                    .with_ability(kw("Trample").keyword("Trample")),
            ),
        ],
        vec![],
    );
    let w = out.o("wanderer");
    let count = |n: &str| w.abilities.iter().filter(|a| a.name == n).count();
    assert_eq!(count("Flying"), 1);
    assert_eq!(count("Islandwalk"), 1);
    assert_eq!(count("Protection from red"), 1);
    assert_eq!(count("Haste"), 0);
    assert_eq!(count("Trample"), 0);
}

/// Blood Sun: "All lands lose all abilities except mana abilities."
fn blood_sun() -> Characteristics {
    Characteristics::card("Blood Sun", "{2}{R}", &[Enchantment]).with_ability(Ability::static_(
        "Blood Sun",
        EffectSpec::new(
            Affects::matching(is(Land)),
            vec![Modification::RemoveAllAbilitiesExcept(vec!["mana".into()])],
        ),
    ))
}

#[test]
fn losing_all_abilities_except_mana_abilities() {
    cr!("605.1a", "613.1d", "613.1f");
    ruling!("Blood Sun", "If a land has an ability that continuously changes the types of other lands (such as Urborg, Tomb of Yawgmoth does), that ability will apply before Blood Sun removes that land");
    ruling!("Blood Sun", "If a land gains an ability after Blood Sun has entered the battlefield, it keeps that ability.");
    let passage = Characteristics::card("Rogue's Passage", "", &[Land])
        .with_ability(Ability::named("{T}: Add {C}.").of_kinds(&["activated", "mana"]))
        .with_ability(
            Ability::named("{4}, {T}: Target creature can't be blocked this turn.")
                .of_kinds(&["activated"]),
        );
    let out = run(
        vec![
            perm("sun", 1, blood_sun()),
            perm("urborg", 2, urborg()),
            perm("passage", 3, passage),
        ],
        vec![eff(
            "later",
            5,
            &["passage"],
            vec![Modification::AddAbilities(vec![Ability::named("Hexproof")])],
        )],
    );
    let p = out.o("passage");
    assert!(p.has_ability("{T}: Add {C}."));
    assert!(!p.has_ability("{4}, {T}: Target creature can't be blocked this turn."));
    // Urborg's type change applied in layer 4: a Swamp, with its intrinsic mana ability.
    assert!(p.has_subtype("Swamp"));
    assert!(p.has_ability("{T}: Add {B}."));
    // Gained after Blood Sun: kept.
    assert!(p.has_ability("Hexproof"));
    // Urborg loses its own (non-mana) ability but its effect already applied.
    assert!(!out
        .o("urborg")
        .abilities
        .iter()
        .any(|a| !a.kinds.iter().any(|k| k == "mana")));
}

/// Archpriest of Iona: "power is equal to the number of creatures in your party."
fn archpriest() -> Characteristics {
    let party = Value::PartySize {
        filter: creatures_you_control(),
        zones: None,
    };
    Characteristics::creature("Archpriest of Iona", "{W}", &["Human", "Cleric"], 0, 2).with_ability(
        Ability::static_(
            "Archpriest of Iona",
            EffectSpec::cda(vec![Modification::SetPt {
                power: Some(party),
                toughness: None,
            }]),
        ),
    )
}

#[test]
fn a_party_counts_each_creature_for_one_role_to_get_the_highest_result() {
    cr!("700.8", "700.8a", "700.8b");
    ruling!(
        "Archpriest of Iona",
        "if you control a Cleric and a Cleric Wizard, the number of creatures in your party is two"
    );
    ruling!(
        "Archpriest of Iona",
        "If Archpriest of Iona is on the battlefield, it will consider itself as a Cleric."
    );
    let cleric_wizard =
        Characteristics::creature("Cleric Wizard", "{U}", &["Human", "Cleric", "Wizard"], 1, 1);
    let out = run(
        vec![perm("arch", 1, archpriest()), perm("cw", 2, cleric_wizard)],
        vec![],
    );
    assert_eq!(out.o("arch").pt(), Some((2, 2)));
    // A changeling fills any role.
    let out = run(
        vec![
            perm("arch", 1, archpriest()),
            perm("colossus", 2, chameleon_colossus()),
            perm(
                "rogue",
                3,
                Characteristics::creature("Rogue", "{B}", &["Rogue"], 1, 1),
            ),
        ],
        vec![],
    );
    assert_eq!(out.o("arch").pt(), Some((3, 2)));
}

/// Muraganda Petroglyphs: "Creatures with no abilities get +2/+2."
fn muraganda_petroglyphs() -> Characteristics {
    Characteristics::card("Muraganda Petroglyphs", "{3}{G}", &[Enchantment]).with_ability(
        Ability::static_(
            "Muraganda Petroglyphs",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures(),
                    Filter::not(Filter::HasAbilities),
                ])),
                vec![Modification::modify_pt(2, 2)],
            ),
        ),
    )
}

#[test]
fn an_animated_basic_land_has_an_ability() {
    cr!("305.6", "613.4c");
    ruling!("Muraganda Petroglyphs", "If a land with a basic land type becomes a creature, the intrinsic mana ability it has stops Muraganda Petroglyphs from applying to it.");
    let out = run(
        vec![
            perm("glyphs", 1, muraganda_petroglyphs()),
            perm("bear", 2, grizzly_bears()),
            perm("forest", 3, forest()),
        ],
        vec![eff(
            "animate",
            5,
            &["forest"],
            vec![
                Modification::add_types(&[Creature], &[]),
                Modification::set_pt(1, 1),
            ],
        )],
    );
    assert_eq!(out.o("bear").pt(), Some((4, 4)));
    assert_eq!(out.o("forest").pt(), Some((1, 1)));
}

#[test]
fn losing_all_land_types_keeps_other_types() {
    cr!("205.3i", "305.6");
    ruling!("Lithoform Blight", "The enchanted land keeps any other card types (such as artifact) and supertypes (such as basic or legendary) when it loses its land types.");
    let blight = aura("Lithoform Blight").with_ability(Ability::static_(
        "Lithoform Blight",
        EffectSpec::new(
            Affects::Attached,
            vec![
                Modification::LoseAllLandTypes,
                Modification::RemoveAllAbilities,
                Modification::AddAbilities(vec![Ability::named("{T}: Add {C}.")]),
            ],
        ),
    ));
    let out = run(
        vec![
            perm("forest", 1, forest().with_supertypes(&[Basic])),
            perm("blight", 2, blight).attached_to("forest"),
        ],
        vec![],
    );
    let f = out.o("forest");
    assert!(f.subtypes.is_empty());
    assert!(f.is(Land) && f.supertypes.contains(&Basic));
    let names: Vec<&str> = f.abilities.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["{T}: Add {C}."]);
}

#[test]
fn a_comparison_is_made_for_each_object_tested() {
    cr!("611.3a", "613.4c");
    // "Each creature you control with toughness greater than its power gets +1/+0" (a
    // comparison of two numbers of the object tested), as layers stand when it applies:
    // after a P/T setting effect (7b) and an earlier P/T modification (7c, which it
    // depends on).
    let anthem =
        Characteristics::card("Anthem", "{W}", &[Enchantment]).with_ability(Ability::static_(
            "Anthem",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures_you_control(),
                    Filter::Compare {
                        left: Box::new(Value::Toughness),
                        cmp: Cmp::Gt,
                        right: Box::new(Value::Power),
                    },
                ])),
                vec![Modification::modify_pt(1, 0)],
            ),
        ));
    let wall = Characteristics::creature("Wall of Omens", "{1}{W}", &["Wall"], 0, 4);
    let out = run(
        vec![
            perm("anthem", 5, anthem),
            perm("wall", 1, wall.clone()),
            perm("bear", 2, grizzly_bears()),
            perm("ogre", 3, gray_ogre()),
        ],
        vec![
            eff("set", 1, &["bear"], vec![Modification::set_pt(1, 3)]),
            eff("shrink", 2, &["ogre"], vec![Modification::modify_pt(-2, 0)]),
        ],
    );
    assert_eq!(out.o("wall").pt(), Some((1, 4)));
    assert_eq!(out.o("bear").pt(), Some((2, 3)));
    // Gray Ogre 2/2 shrunk to 0/2 by an earlier 7c effect: 0 < 2 when the anthem applies.
    assert_eq!(out.o("ogre").pt(), Some((1, 2)));
}

#[test]
fn numbers_combine_and_a_caller_number_per_object() {
    cr!("107.1a", "107.1b", "613.4c");
    // Difference, product, greatest/least, division rounded down and up; and a number the
    // caller gives per object (how many times it attacked this turn). A calculation uses a
    // negative value as it is (107.1b); a negative result that determines an effect's
    // result ("+X/+0, where X is 1 minus 4") is 0, which the caller expresses as the
    // greatest of it and 0, as the engine compiles such an X.
    let mut per = BTreeMap::new();
    per.insert("bear".to_string(), 3);
    let v = |x: Value| Modification::ModifyPt {
        power: x,
        toughness: Value::Fixed(0),
    };
    let minus_three = || Value::Difference(Box::new(Value::Fixed(1)), Box::new(Value::Fixed(4)));
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("ogre", 2, gray_ogre()),
        ],
        vec![
            eff(
                "diff",
                3,
                &["bear", "ogre"],
                vec![v(Value::Max(vec![minus_three(), Value::Fixed(0)]))],
            ),
            eff(
                "in a sum",
                3,
                &["bear", "ogre"],
                vec![v(Value::Sum(vec![minus_three(), Value::Fixed(5)]))],
            ),
            eff(
                "max",
                4,
                &["bear", "ogre"],
                vec![v(Value::Max(vec![Value::Fixed(-2), Value::Fixed(2)]))],
            ),
            eff(
                "min",
                5,
                &["bear", "ogre"],
                vec![v(Value::Min(vec![Value::Fixed(5), Value::Fixed(1)]))],
            ),
            eff(
                "product",
                6,
                &["bear", "ogre"],
                vec![v(Value::Product(vec![Value::Fixed(-1), Value::Fixed(2)]))],
            ),
            eff(
                "down",
                7,
                &["bear", "ogre"],
                vec![v(Value::Divide {
                    value: Box::new(Value::Fixed(5)),
                    by: 2,
                    round_up: false,
                })],
            ),
            eff(
                "up",
                8,
                &["bear", "ogre"],
                vec![v(Value::Divide {
                    value: Box::new(Value::Fixed(5)),
                    by: 2,
                    round_up: true,
                })],
            ),
            eff("per", 9, &["bear", "ogre"], vec![v(Value::ByObject(per))]),
        ],
    );
    // 0 + 2 + 2 + 1 − 2 + 2 + 3 = +8 each, and +3 more for the Bears.
    assert_eq!(out.o("bear").pt(), Some((13, 2)));
    assert_eq!(out.o("ogre").pt(), Some((10, 2)));
}

#[test]
fn aggregates_and_counters_of_other_objects() {
    cr!("122.1", "202.3", "613.4c");
    // "the greatest mana value among artifacts you control", "the number of +1/+1 counters
    // on creatures you control", counters on the attached object; nothing to measure: 0.
    let artifacts = Filter::and(vec![is(Artifact), you_control()]);
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears().with_types(&[Creature])).with_counter("+1/+1", 2),
            perm("ring", 2, sol_ring()),
            perm("box", 3, mirror_box()),
            perm("ogre", 4, gray_ogre()).with_counter("+1/+1", 1),
        ],
        vec![
            eff(
                "greatest",
                5,
                &["ogre"],
                vec![Modification::ModifyPt {
                    power: Value::Aggregate {
                        op: AggOp::Max,
                        stat: Stat::ManaValue,
                        filter: artifacts.clone(),
                        zones: None,
                    },
                    toughness: Value::Aggregate {
                        op: AggOp::Min,
                        stat: Stat::ManaValue,
                        filter: artifacts,
                        zones: None,
                    },
                }],
            ),
            eff(
                "counters",
                6,
                &["ogre"],
                vec![Modification::ModifyPt {
                    power: Value::Aggregate {
                        op: AggOp::Sum,
                        stat: Stat::Counters(Some("+1/+1".into())),
                        filter: creatures_you_control(),
                        zones: None,
                    },
                    toughness: Value::CountersOn {
                        object: ObjRef::Id("bear".into()),
                        kind: None,
                    },
                }],
            ),
            eff(
                "none",
                7,
                &["ogre"],
                vec![Modification::ModifyPt {
                    power: Value::Aggregate {
                        op: AggOp::Max,
                        stat: Stat::Power,
                        filter: is(Planeswalker),
                        zones: None,
                    },
                    toughness: Value::Fixed(0),
                }],
            ),
        ],
    );
    // Gray Ogre 2/2 +1/+1 counter; +3/+1 (Mirror Box 3, Sol Ring 1); +3/+2.
    assert_eq!(out.o("ogre").pt(), Some((9, 6)));
}

/// Duplicant: "As long as a card exiled with this creature is a creature card, this
/// creature has the power, toughness, and creature types of the last creature card exiled
/// with it. It's still a Shapeshifter."
fn duplicant(exiled: &[&str]) -> Characteristics {
    let last = ObjRef::LastOf {
        ids: exiled.iter().map(|s| s.to_string()).collect(),
        filter: Box::new(creatures()),
    };
    Characteristics::creature("Duplicant", "{6}", &["Shapeshifter"], 2, 4)
        .with_types(&[Artifact, Creature])
        .with_ability(Ability::static_(
            "Duplicant",
            EffectSpec::new(
                Affects::Source,
                vec![
                    Modification::CreatureTypesOf(last.clone()),
                    Modification::add_types(&[], &["Shapeshifter"]),
                    Modification::SetPt {
                        power: Some(Value::PowerOf(last.clone())),
                        toughness: Some(Value::ToughnessOf(last)),
                    },
                ],
            ),
        ))
}

#[test]
fn the_last_matching_object_of_a_list_as_layers_stand() {
    cr!("613.1d", "613.4b", "604.3");
    ruling!("Duplicant", "Abilities that define a * in a creature's power and toughness apply while that card is in exile");
    ruling!("Duplicant", "Duplicant's base power and toughness change to the imprinted card's power and toughness. Counters and other effects that modify Duplicant's power and toughness still apply.");
    ruling!("Duplicant", "Duplicant's power and toughness are constantly updated if the exiled card's power and/or toughness change.");
    // Crusader of Odric: "power and toughness are each equal to the number of creatures you
    // control" (a CDA, functioning in exile).
    let n = count(creatures_you_control());
    let crusader =
        Characteristics::creature("Crusader of Odric", "{2}{W}", &["Human", "Soldier"], 0, 0)
            .with_ability(Ability::static_(
                "Crusader of Odric",
                EffectSpec::cda(vec![Modification::set_pt_values(n.clone(), n)]),
            ));
    let out = run(
        vec![
            perm("dup", 1, duplicant(&["crusader", "ring"])).with_counter("+1/+1", 1),
            card_in("crusader", Zone::Exile, crusader),
            // The last card exiled isn't a creature card: the Crusader is the last creature.
            card_in("ring", Zone::Exile, sol_ring()),
            perm("bear", 2, grizzly_bears()),
        ],
        vec![],
    );
    let d = out.o("dup");
    // Two creatures (Duplicant, the Bears): 2/2, base 2/2, plus its +1/+1 counter.
    assert_eq!((d.base_power, d.base_toughness), (Some(2), Some(2)));
    assert_eq!(d.pt(), Some((3, 3)));
    let mut st = d.subtypes.clone();
    st.sort();
    assert_eq!(st, ["Human", "Shapeshifter", "Soldier"]);
    // Two creature cards exiled: the last one's. Creature types an earlier effect gave
    // Duplicant are replaced too ("It's still a Shapeshifter" is the one it keeps).
    let out = run(
        vec![
            perm("dup", 1, duplicant(&["ogre", "goblin"])),
            card_in("ogre", Zone::Exile, gray_ogre()),
            card_in("goblin", Zone::Exile, raging_goblin()),
        ],
        vec![eff(
            "zombie",
            0,
            &["dup"],
            vec![Modification::add_types(&[], &["Zombie"])],
        )],
    );
    let d = out.o("dup");
    assert_eq!(d.pt(), Some((1, 1)));
    let mut st = d.subtypes.clone();
    st.sort();
    let mut goblin: Vec<String> = raging_goblin().subtypes.clone();
    goblin.push("Shapeshifter".into());
    goblin.sort();
    assert_eq!(st, goblin);
}

/// Takeno, Samurai General: "Each other Samurai creature you control gets +1/+1 for each
/// point of bushido it has."
#[test]
fn the_numbers_of_an_objects_keyword_instances() {
    cr!("702.45a", "613.1f", "613.4c");
    let bushido = Value::KeywordAmount {
        keyword: "Bushido".into(),
        object: ObjRef::Affected,
    };
    let takeno = Characteristics::creature(
        "Takeno, Samurai General",
        "{5}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .with_ability(kw("Bushido 2").keyword("Bushido").with_amount(2))
    .with_ability(Ability::static_(
        "Takeno",
        EffectSpec::new(
            Affects::matching(Filter::and(vec![
                creatures_you_control(),
                other(),
                Filter::subtype("Samurai"),
            ])),
            vec![Modification::ModifyPt {
                power: bushido.clone(),
                toughness: bushido,
            }],
        ),
    ));
    let samurai = Characteristics::creature("Samurai", "{1}{W}", &["Human", "Samurai"], 2, 2)
        .with_ability(kw("Bushido 1").keyword("Bushido").with_amount(1));
    let out = run(
        vec![perm("takeno", 1, takeno), perm("samurai", 2, samurai)],
        // A second instance of bushido granted in layer 6, before the bonus (7c) counts.
        vec![eff(
            "grant",
            3,
            &["samurai"],
            vec![Modification::AddAbilities(vec![kw("Bushido 2")
                .keyword("Bushido")
                .with_amount(2)])],
        )],
    );
    assert_eq!(out.o("samurai").pt(), Some((5, 5)));
    assert_eq!(out.o("takeno").pt(), Some((3, 3)));
}

#[test]
fn chroma_counts_each_creatures_own_mana_symbols_hybrid_included() {
    cr!("107.4e", "202.1");
    ruling!("Light from Within", "if you control a creature with mana cost {1}{W}{W} and a creature with mana cost {W/B}{W/B}{W/B}{W/B}{W/B}, the first creature gets +2/+2 and the second creature gets +5/+5");
    ruling!(
        "Light from Within",
        "Chroma abilities count hybrid mana symbols of the appropriate color."
    );
    // Light from Within: "Each creature you control gets +1/+1 for each white mana symbol in
    // its mana cost."
    let n = Value::Aggregate {
        op: AggOp::Sum,
        stat: Stat::ManaSymbols(White),
        filter: Filter::Is(ObjRef::Affected),
        zones: Some(all_zones()),
    };
    let light = Characteristics::card("Light from Within", "{2}{W}{W}", &[Enchantment])
        .with_ability(Ability::static_(
            "Light from Within",
            EffectSpec::new(
                Affects::matching(creatures_you_control()),
                vec![Modification::ModifyPt {
                    power: n.clone(),
                    toughness: n,
                }],
            ),
        ));
    let out = run(
        vec![
            perm("light", 1, light),
            perm(
                "a",
                2,
                Characteristics::creature("A", "{1}{W}{W}", &["Human"], 1, 1),
            ),
            perm(
                "b",
                3,
                Characteristics::creature("B", "{W/B}{W/B}{W/B}{W/B}{W/B}", &["Human"], 1, 1),
            ),
            perm("bear", 4, grizzly_bears()),
        ],
        vec![],
    );
    assert_eq!(out.o("a").pt(), Some((3, 3)));
    assert_eq!(out.o("b").pt(), Some((6, 6)));
    assert_eq!(out.o("bear").pt(), Some((2, 2)));
}

#[test]
fn an_object_doesnt_gain_its_own_abilities_again() {
    cr!("113.10", "613.1f");
    // README reading 23: "has all activated abilities of [objects]" when the object is one
    // of them (Manascape Refractor that has become a land): its own abilities aren't gained
    // a second time; another object's are.
    let refractor = Characteristics::card("Manascape Refractor", "{3}", &[Artifact, Land])
        .with_ability(
            Ability::named("{1}, {T}: Draw a card, then discard a card.").of_kinds(&["activated"]),
        )
        .with_ability(Ability::static_(
            "Manascape Refractor",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::AddAbilitiesOf {
                    filter: is(Land),
                    zones: None,
                    kinds: vec!["activated".into()],
                    only: None,
                    except: None,
                }],
            ),
        ));
    let passage = Characteristics::card("Rogue's Passage", "", &[Land]).with_ability(
        Ability::named("{4}, {T}: Target creature can't be blocked this turn.")
            .of_kinds(&["activated"]),
    );
    let out = run(
        vec![perm("r", 1, refractor), perm("passage", 2, passage)],
        vec![],
    );
    let r = out.o("r");
    let count = |n: &str| r.abilities.iter().filter(|a| a.name == n).count();
    assert_eq!(count("{1}, {T}: Draw a card, then discard a card."), 1);
    assert_eq!(
        count("{4}, {T}: Target creature can't be blocked this turn."),
        1
    );
}

#[test]
fn abilities_of_other_objects_of_a_class_only_or_except() {
    cr!("605.1a", "113.10");
    // "... has all activated abilities of [the land] except mana abilities", and "all
    // activated mana abilities of".
    let land = Characteristics::card("Rogue's Passage", "", &[Land])
        .with_ability(Ability::named("{T}: Add {C}.").of_kinds(&["activated", "mana"]))
        .with_ability(
            Ability::named("{4}, {T}: Target creature can't be blocked this turn.")
                .of_kinds(&["activated"]),
        );
    let gains = |only: Option<&str>, except: Option<&str>| {
        Characteristics::creature("Gainer", "{2}", &["Shapeshifter"], 2, 2).with_ability(
            Ability::static_(
                "Gainer",
                EffectSpec::new(
                    Affects::Source,
                    vec![Modification::AddAbilitiesOf {
                        filter: is(Land),
                        zones: None,
                        kinds: vec!["activated".into()],
                        only: only.map(String::from),
                        except: except.map(String::from),
                    }],
                ),
            ),
        )
    };
    let names = |out: &ComputedState| {
        let mut v: Vec<String> = out
            .o("g")
            .abilities
            .iter()
            .map(|a| a.name.clone())
            .filter(|n| n != "Gainer")
            .collect();
        v.sort();
        v
    };
    let out = run(
        vec![
            perm("g", 1, gains(None, Some("mana"))),
            perm("land", 2, land.clone()),
        ],
        vec![],
    );
    assert_eq!(
        names(&out),
        ["{4}, {T}: Target creature can't be blocked this turn."]
    );
    let out = run(
        vec![
            perm("g", 1, gains(Some("mana"), None)),
            perm("land", 2, land),
        ],
        vec![],
    );
    assert_eq!(names(&out), ["{T}: Add {C}."]);
}

#[test]
fn objects_attached_to_an_object_and_what_it_is_attached_to() {
    cr!("301.5", "613.4c");
    ruling!(
        "Golem-Skin Gauntlets",
        "Golem-Skin Gauntlets is counted by its own ability, so it gives at least +1/+0."
    );
    ruling!("Golem-Skin Gauntlets", "The bonus from Golem-Skin Gauntlets is in addition to whatever bonus the other Equipment gives it.");
    // Golem-Skin Gauntlets: "Equipped creature gets +1/+0 for each Equipment attached to it."
    let n = count(Filter::and(vec![
        Filter::subtype("Equipment"),
        Filter::AttachedTo(Box::new(Filter::Is(ObjRef::Attached))),
    ]));
    let gauntlets = equipment("Golem-Skin Gauntlets").with_ability(Ability::static_(
        "Golem-Skin Gauntlets",
        EffectSpec::new(
            Affects::Attached,
            vec![Modification::ModifyPt {
                power: n,
                toughness: Value::Fixed(0),
            }],
        ),
    ));
    let bonesplitter = equipment("Bonesplitter").with_ability(Ability::static_(
        "Bonesplitter",
        EffectSpec::new(Affects::Attached, vec![Modification::modify_pt(2, 0)]),
    ));
    // "Equipped creatures you control have vigilance" (an object attached to it is an
    // Equipment).
    let banner =
        Characteristics::card("Banner", "{2}", &[Artifact]).with_ability(Ability::static_(
            "Banner",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures_you_control(),
                    Filter::AttachedBy(Box::new(Filter::subtype("Equipment"))),
                ])),
                vec![Modification::add_keywords(&["Vigilance"])],
            ),
        ));
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("gauntlets", 2, gauntlets).attached_to("bear"),
            perm("splitter", 3, bonesplitter).attached_to("bear"),
            perm("ogre", 4, gray_ogre()),
            perm("banner", 5, banner),
            perm("rancor", 6, aura("Rancor")).attached_to("ogre"),
        ],
        vec![],
    );
    // +2/+0 (two Equipment) and +2/+0 (Bonesplitter).
    assert_eq!(out.o("bear").pt(), Some((6, 2)));
    assert!(out.o("bear").has_ability("Vigilance"));
    // Enchanted, not equipped.
    assert!(!out.o("ogre").has_ability("Vigilance"));
}

#[test]
fn a_name_as_layers_leave_it() {
    cr!("612.8", "613.1c");
    // Seven Dwarves: "This creature gets +1/+1 for each other creature named Seven Dwarves
    // you control." A Dwarf renamed isn't counted; a Bear named Seven Dwarves is.
    let n = count(Filter::and(vec![
        creatures_you_control(),
        other(),
        Filter::Named("Seven Dwarves".into()),
    ]));
    let dwarves = || {
        Characteristics::creature("Seven Dwarves", "{1}{R}", &["Dwarf"], 2, 2).with_ability(
            Ability::static_(
                "Seven Dwarves",
                EffectSpec::new(
                    Affects::Source,
                    vec![Modification::ModifyPt {
                        power: n.clone(),
                        toughness: n.clone(),
                    }],
                ),
            ),
        )
    };
    let out = run(
        vec![
            perm("d1", 1, dwarves()),
            perm("d2", 2, dwarves()),
            perm("d3", 3, dwarves()),
            perm("bear", 4, grizzly_bears()),
        ],
        vec![
            eff(
                "rename",
                5,
                &["d3"],
                vec![Modification::SetName("Bob".into())],
            ),
            eff(
                "dwarf",
                6,
                &["bear"],
                vec![Modification::SetName("Seven Dwarves".into())],
            ),
        ],
    );
    // d1: d2 and the Bear.
    assert_eq!(out.o("d1").pt(), Some((4, 4)));
    // d3 is named Bob, but its ability still counts the others.
    assert_eq!(out.o("d3").pt(), Some((5, 5)));
}

#[test]
fn colors_creature_types_and_mana_values_among_objects() {
    cr!("105.2", "105.2c", "202.3", "205.3m", "702.73a");
    // The cap: a non-Human with every creature type would get at most +10/+10 (Min).
    let capped = run(
        vec![perm(
            "w",
            1,
            Characteristics::creature("W", "{G}", &["Wall"], 0, 1),
        )],
        vec![eff(
            "n",
            2,
            &["w"],
            vec![Modification::ModifyPt {
                power: Value::Min(vec![Value::Fixed(290), Value::Fixed(10)]),
                toughness: Value::Fixed(0),
            }],
        )],
    );
    assert_eq!(capped.o("w").pt(), Some((10, 1)));
    ruling!(
        "Faeburrow Elder",
        "\"Gold,\" \"multicolor,\" and \"colorless\" aren't colors."
    );
    ruling!("Faeburrow Elder", "Since Faeburrow Elder is a green and white permanent, its middle ability usually gives it at least +2/+2");
    // Faeburrow Elder: "This creature gets +1/+1 for each color among permanents you
    // control."
    let colors = Value::Among {
        what: AmongKind::Colors,
        filter: you_control(),
        zones: None,
    };
    let elder =
        Characteristics::creature("Faeburrow Elder", "{1}{G}{W}", &["Treefolk", "Druid"], 2, 3)
            .with_ability(Ability::static_(
                "Faeburrow Elder",
                EffectSpec::new(
                    Affects::Source,
                    vec![Modification::ModifyPt {
                        power: colors.clone(),
                        toughness: colors,
                    }],
                ),
            ));
    // Diligent Zookeeper: "Each non-Human creature you control gets +1/+1 for each of its
    // creature types, to a maximum of 10."
    let types = Value::Min(vec![
        Value::Among {
            what: AmongKind::CreatureTypes,
            filter: Filter::Is(ObjRef::Affected),
            zones: Some(all_zones()),
        },
        Value::Fixed(10),
    ]);
    let zookeeper = Characteristics::creature(
        "Diligent Zookeeper",
        "{3}{G}",
        &["Human", "Citizen", "Ally"],
        4,
        4,
    )
    .with_ability(Ability::static_(
        "Diligent Zookeeper",
        EffectSpec::new(
            Affects::matching(Filter::and(vec![
                creatures_you_control(),
                Filter::not(Filter::subtype("Human")),
            ])),
            vec![Modification::ModifyPt {
                power: types.clone(),
                toughness: types,
            }],
        ),
    ));
    let out = run(
        vec![
            perm("elder", 1, elder),
            perm("zoo", 2, zookeeper),
            perm("ring", 3, sol_ring()),
            perm("goblin", 4, raging_goblin()),
            perm("colossus", 5, chameleon_colossus()),
        ],
        vec![eff(
            "mana values",
            6,
            &["ring"],
            vec![
                Modification::add_types(&[Creature], &[]),
                Modification::SetPt {
                    power: Some(Value::Among {
                        what: AmongKind::ManaValues,
                        filter: you_control(),
                        zones: None,
                    }),
                    toughness: Some(Value::Fixed(1)),
                },
            ],
        )],
    );
    // Green and white (Elder, Zookeeper), red (Goblin), green (Colossus); the colorless
    // Sol Ring adds none: three colors. And Treefolk Druid: +2/+2.
    assert_eq!(out.o("elder").pt(), Some((7, 8)));
    // Goblin Berserker: +2/+2; the changeling is every creature type, Human included, so
    // it gets nothing, nor does the Zookeeper (a Human).
    assert_eq!(out.o("goblin").pt(), Some((3, 3)));
    assert_eq!(out.o("colossus").pt(), Some((4, 4)));
    assert_eq!(out.o("zoo").pt(), Some((4, 4)));
    // Mana values among permanents you control: 3 (Elder), 4 (Zookeeper), 1 (Ring),
    // 1 (Goblin), 4 (Colossus): three different ones.
    assert_eq!(out.o("ring").pt(), Some((3, 1)));
    // "+1/+0 for each creature type among creatures you control": with a changeling, each
    // of the creature types of CR 205.3m (`subtype_lists.rs` checks how many); without one,
    // the Goblin Berserker's two.
    let types_among = |with_changeling: bool| {
        let mut objects = vec![perm("goblin", 1, raging_goblin())];
        if with_changeling {
            objects.push(perm("colossus", 2, chameleon_colossus()));
        }
        let out = run(
            objects,
            vec![eff(
                "types",
                3,
                &["goblin"],
                vec![Modification::ModifyPt {
                    power: Value::Among {
                        what: AmongKind::CreatureTypes,
                        filter: creatures_you_control(),
                        zones: None,
                    },
                    toughness: Value::Fixed(0),
                }],
            )],
        );
        out.o("goblin").pt()
    };
    assert_eq!(types_among(false), Some((3, 1)));
    let all = mtg_layers_ref::subtype_lists::CREATURE_TYPES.len() as i64;
    assert_eq!(types_among(true), Some((1 + all, 1)));
}

#[test]
fn sharing_a_color_or_a_card_type_and_a_mana_value_of_another_object() {
    cr!("105.2", "205.2a", "202.3");
    // "Enchanted creature gets +1/+1 for each other creature that shares a color with it,
    // +1/+0 for each other permanent that shares a card type with it, and +X/+0 where X is
    // its mana value."
    let sharing = |f: Filter| {
        count(Filter::and(vec![
            Filter::not(Filter::Is(ObjRef::Attached)),
            f,
        ]))
    };
    let aura = aura("Test Aura").with_ability(Ability::static_(
        "Test Aura",
        EffectSpec::new(
            Affects::Attached,
            vec![Modification::ModifyPt {
                power: Value::Sum(vec![
                    sharing(Filter::and(vec![
                        creatures(),
                        Filter::SharesColorWith(ObjRef::Attached),
                    ])),
                    sharing(Filter::SharesCardTypeWith(ObjRef::Attached)),
                    Value::ManaValueOf(ObjRef::Attached),
                ]),
                toughness: sharing(Filter::and(vec![
                    creatures(),
                    Filter::SharesColorWith(ObjRef::Attached),
                ])),
            }],
        ),
    ));
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("aura", 2, aura).attached_to("bear"),
            perm("elves", 3, quirion_elves()),
            perm("goblin", 4, raging_goblin()),
            perm("ring", 5, sol_ring()),
        ],
        vec![],
    );
    // Shares green with Quirion Elves (+1/+1); shares the creature type with the Elves and
    // the Goblin (+2/+0); mana value 2 (+2/+0).
    assert_eq!(out.o("bear").pt(), Some((7, 3)));
}
