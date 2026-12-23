//! Shared helpers for the reference tests: a few builders and real cards modelled from their
//! Oracle text (data/oracle_cards.jsonl.gz).
#![allow(dead_code)]

pub use mtg_layers_ref::model::*;
pub use mtg_layers_ref::{compute, ComputedObject, ComputedState};
pub use CardType::*;
pub use Color::*;
pub use Supertype::*;

pub fn run(objects: Vec<Object>, effects: Vec<ContinuousEffect>) -> ComputedState {
    compute(&GameState {
        players: vec![],
        objects,
        effects,
    })
    .expect("valid state")
}

pub trait Get {
    fn o(&self, id: &str) -> &ComputedObject;
}

impl Get for ComputedState {
    fn o(&self, id: &str) -> &ComputedObject {
        self.get(id).unwrap_or_else(|| panic!("no object {id}"))
    }
}

/// An object on the battlefield controlled by player 0.
pub fn perm(id: &str, ts: u64, c: Characteristics) -> Object {
    Object::new(id, 0, ts, c)
}

pub fn card_in(id: &str, zone: Zone, c: Characteristics) -> Object {
    Object::new(id, 0, 0, c).in_zone(zone)
}

pub fn kw(name: &str) -> Ability {
    Ability::named(name)
}

pub fn creatures() -> Filter {
    Filter::CardType(Creature)
}

pub fn you_control() -> Filter {
    Filter::Controller(PlayerRef::You)
}

pub fn other() -> Filter {
    Filter::not(Filter::Source)
}

pub fn is(t: CardType) -> Filter {
    Filter::CardType(t)
}

/// An effect from a resolved spell or ability affecting the listed objects.
pub fn eff(id: &str, ts: u64, targets: &[&str], mods: Vec<Modification>) -> ContinuousEffect {
    ContinuousEffect::resolved(id, 0, ts, Affects::objects(targets), mods)
}

/// A resolved effect affecting every object matching `filter` when it begins (CR 611.2c).
pub fn eff_all(id: &str, ts: u64, filter: Filter, mods: Vec<Modification>) -> ContinuousEffect {
    ContinuousEffect::resolved(id, 0, ts, Affects::matching(filter), mods)
}

/// A copy effect from a replacement effect or resolved ability ("enter as a copy",
/// "becomes a copy").
pub fn copy_eff(
    id: &str,
    ts: u64,
    target: &str,
    source: &str,
    except: CopyExceptions,
) -> ContinuousEffect {
    eff(
        id,
        ts,
        &[target],
        vec![Modification::copy_with(source, except)],
    )
}

pub fn all_zones() -> Vec<Zone> {
    Zone::ALL.to_vec()
}

/// "Creatures you control ... The same is true for creature spells you control and creature
/// cards you own that aren't on the battlefield." (Conspiracy, Arcane Adaptation, Maskwood
/// Nexus).
pub fn your_creatures_everywhere() -> Affects {
    Affects::matching_in(
        Filter::or(vec![
            Filter::and(vec![
                creatures(),
                Filter::Zone(vec![Zone::Battlefield, Zone::Stack]),
                you_control(),
            ]),
            Filter::and(vec![
                creatures(),
                Filter::Zone(vec![
                    Zone::Graveyard,
                    Zone::Hand,
                    Zone::Library,
                    Zone::Exile,
                    Zone::Command,
                ]),
                Filter::Owner(PlayerRef::You),
            ]),
        ]),
        &Zone::ALL,
    )
}

pub fn changeling() -> Ability {
    Ability::static_(
        "Changeling",
        EffectSpec::cda(vec![Modification::AllCreatureTypes]),
    )
    .with_text("Changeling (This card is every creature type.)")
}

fn mv() -> Value {
    Value::ManaValue
}

// ----- vanilla and simple creatures -----

pub fn grizzly_bears() -> Characteristics {
    Characteristics::creature("Grizzly Bears", "{1}{G}", &["Bear"], 2, 2)
}

pub fn runeclaw_bear() -> Characteristics {
    Characteristics::creature("Runeclaw Bear", "{1}{G}", &["Bear"], 2, 2)
}

pub fn kobolds_of_kher_keep() -> Characteristics {
    Characteristics::creature("Kobolds of Kher Keep", "{0}", &["Kobold"], 0, 1)
        .with_color_indicator(&[Red])
}

pub fn gray_ogre() -> Characteristics {
    Characteristics::creature("Gray Ogre", "{2}{R}", &["Ogre"], 2, 2)
}

pub fn craw_wurm() -> Characteristics {
    Characteristics::creature("Craw Wurm", "{4}{G}{G}", &["Wurm"], 6, 4)
}

pub fn wandering_ones() -> Characteristics {
    Characteristics::creature("Wandering Ones", "{U}", &["Spirit"], 1, 1)
}

pub fn raging_goblin() -> Characteristics {
    Characteristics::creature("Raging Goblin", "{R}", &["Goblin", "Berserker"], 1, 1)
        .with_ability(kw("Haste"))
}

pub fn serra_angel() -> Characteristics {
    Characteristics::creature("Serra Angel", "{3}{W}{W}", &["Angel"], 4, 4)
        .with_ability(kw("Flying"))
        .with_ability(kw("Vigilance"))
}

pub fn white_knight() -> Characteristics {
    Characteristics::creature("White Knight", "{W}{W}", &["Human", "Knight"], 2, 2)
        .with_ability(kw("First strike"))
        .with_ability(kw("Protection from black"))
}

pub fn grinning_demon() -> Characteristics {
    Characteristics::creature("Grinning Demon", "{2}{B}{B}", &["Demon"], 6, 6)
        .with_ability(kw("At the beginning of your upkeep, you lose 2 life."))
        .with_ability(kw("Morph {2}{B}{B}"))
}

pub fn branchsnap_lorian() -> Characteristics {
    Characteristics::creature("Branchsnap Lorian", "{1}{G}{G}", &["Beast"], 4, 1)
        .with_ability(kw("Trample"))
        .with_ability(kw("Morph {G}"))
}

pub fn quirion_elves() -> Characteristics {
    Characteristics::creature("Quirion Elves", "{1}{G}", &["Elf", "Druid"], 1, 1)
        .with_ability(kw("As this creature enters, choose a color."))
        .with_ability(kw("{T}: Add {G}."))
        .with_ability(kw("{T}: Add one mana of the chosen color."))
}

pub fn juggernaut() -> Characteristics {
    Characteristics::creature("Juggernaut", "{4}", &["Juggernaut"], 5, 3)
        .with_types(&[Artifact, Creature])
        .with_ability(kw("This creature attacks each combat if able."))
        .with_ability(kw("This creature can't be blocked by Walls."))
}

pub fn skyshroud_behemoth() -> Characteristics {
    Characteristics::creature("Skyshroud Behemoth", "{5}{G}{G}", &["Beast"], 10, 10)
        .with_ability(kw("Fading 2"))
        .with_ability(kw("This creature enters tapped."))
}

pub fn wall_of_omens() -> Characteristics {
    Characteristics::creature("Wall of Omens", "{1}{W}", &["Wall"], 0, 4)
        .with_ability(kw("Defender"))
        .with_ability(kw("When this creature enters, draw a card."))
}

pub fn emerald_charm() -> Characteristics {
    Characteristics::card("Emerald Charm", "{G}", &[Instant])
        .with_ability(kw("Choose one — Untap target permanent; Destroy target non-Aura enchantment; Target creature loses flying until end of turn."))
}

/// Jushi Apprentice // Tomoya the Revealer (a flip card).
pub fn jushi_apprentice() -> Characteristics {
    let mut c = Characteristics::creature("Jushi Apprentice", "{1}{U}", &["Human", "Wizard"], 1, 2)
        .with_ability(kw(
            "{2}{U}, {T}: Draw a card. If you have nine or more cards in hand, flip this creature.",
        ));
    c.flip = Some(Box::new(FlipHalf {
        name: Some("Tomoya the Revealer".into()),
        card_types: vec![Creature],
        subtypes: vec!["Human".into(), "Wizard".into()],
        supertypes: vec![Legendary],
        abilities: vec![kw("{3}{U}{U}, {T}: Target player draws X cards, where X is the number of cards in your hand.")],
        power: Some(2),
        toughness: Some(3),
    }));
    c
}

/// Nezumi Shortfang // Stabwhisker the Odious (a flip card).
pub fn nezumi_shortfang() -> Characteristics {
    let mut c = Characteristics::creature("Nezumi Shortfang", "{1}{B}", &["Rat", "Rogue"], 1, 1)
        .with_ability(kw("{1}{B}, {T}: Target opponent discards a card. Then if that player has no cards in hand, flip this creature."));
    c.flip = Some(Box::new(FlipHalf {
        name: Some("Stabwhisker the Odious".into()),
        card_types: vec![Creature],
        subtypes: vec!["Rat".into(), "Shaman".into()],
        supertypes: vec![Legendary],
        abilities: vec![kw("At the beginning of each opponent's upkeep, that player loses 1 life for each card fewer than three in their hand.")],
        power: Some(3),
        toughness: Some(3),
    }));
    c
}

// ----- copy cards -----

pub fn clone_card() -> Characteristics {
    Characteristics::creature("Clone", "{3}{U}", &["Shapeshifter"], 0, 0).with_ability(kw(
        "You may have this creature enter as a copy of any creature on the battlefield.",
    ))
}

pub fn quicksilver_gargantuan() -> Characteristics {
    Characteristics::creature("Quicksilver Gargantuan", "{5}{U}{U}", &["Shapeshifter"], 7, 7)
        .with_ability(kw("You may have this creature enter as a copy of any creature on the battlefield, except it's 7/7."))
}

pub fn quicksilver_exceptions() -> CopyExceptions {
    CopyExceptions {
        set: Some(CharOverride {
            power: Some(7),
            toughness: Some(7),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub const VESUVAN_TRIGGER: &str = "At the beginning of your upkeep, you may have this creature become a copy of target creature, except it doesn't copy that creature's color and it has this ability.";

pub fn vesuvan_doppelganger() -> Characteristics {
    Characteristics::creature("Vesuvan Doppelganger", "{3}{U}{U}", &["Shapeshifter"], 0, 0)
        .with_ability(kw("You may have this creature enter as a copy of any creature on the battlefield, except it doesn't copy that creature's color and it has \"At the beginning of your upkeep, you may have this creature become a copy of target creature, except it doesn't copy that creature's color and it has this ability.\""))
}

pub fn vesuvan_exceptions() -> CopyExceptions {
    CopyExceptions {
        retain: vec![CharKind::Colors],
        add_abilities: vec![kw(VESUVAN_TRIGGER)],
        ..Default::default()
    }
}

pub const UNSTABLE_TRIGGER: &str =
    "Whenever another creature enters, this creature becomes a copy of that creature, except it has this ability.";

pub fn unstable_shapeshifter() -> Characteristics {
    Characteristics::creature("Unstable Shapeshifter", "{3}{U}", &["Shapeshifter"], 0, 1)
        .with_ability(kw(UNSTABLE_TRIGGER))
}

pub fn unstable_exceptions() -> CopyExceptions {
    CopyExceptions {
        add_abilities: vec![kw(UNSTABLE_TRIGGER)],
        ..Default::default()
    }
}

pub const PUCA_TRIGGER: &str = "Whenever a creature dies, you may pay {1}. If you do, this creature becomes a copy of that creature, except it has this ability.";

pub fn cemetery_puca() -> Characteristics {
    Characteristics::creature("Cemetery Puca", "{1}{U/B}{U/B}", &["Shapeshifter"], 1, 2)
        .with_ability(kw(PUCA_TRIGGER))
}

pub fn puca_exceptions() -> CopyExceptions {
    CopyExceptions {
        add_abilities: vec![kw(PUCA_TRIGGER)],
        ..Default::default()
    }
}

pub fn copy_artifact() -> Characteristics {
    Characteristics::card("Copy Artifact", "{1}{U}", &[Enchantment]).with_ability(kw(
        "You may have this enchantment enter as a copy of any artifact on the battlefield, except it's an enchantment in addition to its other types.",
    ))
}

pub fn copy_artifact_exceptions() -> CopyExceptions {
    CopyExceptions {
        add_types: Some(TypeAdd {
            card_types: vec![Enchantment],
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub fn glasspool_mimic() -> Characteristics {
    Characteristics::creature("Glasspool Mimic", "{2}{U}", &["Shapeshifter", "Rogue"], 0, 0).with_ability(kw(
        "You may have this creature enter as a copy of a creature you control, except it's a Shapeshifter Rogue in addition to its other types.",
    ))
}

pub fn glasspool_exceptions() -> CopyExceptions {
    CopyExceptions {
        add_types: Some(TypeAdd {
            subtypes: vec![SubtypeRef::lit("Shapeshifter"), SubtypeRef::lit("Rogue")],
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub fn moritte() -> Characteristics {
    Characteristics::creature("Moritte of the Frost", "{2}{G}{U}{U}", &["Shapeshifter"], 0, 0)
        .with_supertypes(&[Legendary, Snow])
        .with_ability(changeling())
        .with_ability(kw("You may have Moritte enter as a copy of a permanent you control, except it's legendary and snow in addition to its other types and, if it's a creature, it enters with two additional +1/+1 counters on it and has changeling."))
}

pub fn moritte_exceptions() -> CopyExceptions {
    CopyExceptions {
        add_types: Some(TypeAdd {
            supertypes: vec![Legendary, Snow],
            ..Default::default()
        }),
        if_card_type: Some(Box::new(ConditionalExceptions {
            card_type: Creature,
            then: CopyExceptions {
                add_abilities: vec![changeling()],
                ..Default::default()
            },
            decided: None,
        })),
        ..Default::default()
    }
}

pub fn chimeric_staff() -> Characteristics {
    Characteristics::card("Chimeric Staff", "{4}", &[Artifact]).with_ability(kw(
        "{X}: This artifact becomes an X/X Construct artifact creature until end of turn.",
    ))
}

/// The effect of Chimeric Staff's ability with the given X.
pub fn chimeric_staff_effect(id: &str, ts: u64, staff: &str, x: i64) -> ContinuousEffect {
    eff(
        id,
        ts,
        &[staff],
        vec![
            Modification::add_types(&[Artifact, Creature], &[]),
            Modification::set_subtypes(&["Construct"]),
            Modification::set_pt(x, x),
        ],
    )
    .from_source(staff)
    .until_end_of_turn()
}

pub fn mutavault() -> Characteristics {
    Characteristics::card("Mutavault", "", &[Land])
        .with_ability(kw("{T}: Add {C}."))
        .with_ability(kw("{1}: This land becomes a 2/2 creature with all creature types until end of turn. It's still a land."))
}

pub fn mutavault_effect(id: &str, ts: u64, target: &str) -> ContinuousEffect {
    eff(
        id,
        ts,
        &[target],
        vec![
            Modification::add_types(&[Creature], &[]),
            Modification::AllCreatureTypes,
            Modification::set_pt(2, 2),
        ],
    )
    .until_end_of_turn()
}

// ----- the layer-heavy cards -----

pub fn humility() -> Characteristics {
    Characteristics::card("Humility", "{2}{W}{W}", &[Enchantment]).with_ability(
        Ability::static_(
            "Humility",
            EffectSpec::new(
                Affects::matching(creatures()),
                vec![Modification::RemoveAllAbilities, Modification::set_pt(1, 1)],
            ),
        )
        .with_text("All creatures lose all abilities and have base power and toughness 1/1."),
    )
}

pub fn opalescence() -> Characteristics {
    Characteristics::card("Opalescence", "{2}{W}{W}", &[Enchantment]).with_ability(
        Ability::static_(
            "Opalescence",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    is(Enchantment),
                    Filter::not(Filter::subtype("Aura")),
                    other(),
                ])),
                vec![
                    Modification::add_types(&[Creature], &[]),
                    Modification::set_pt_values(mv(), mv()),
                ],
            ),
        )
        .with_text("Each other non-Aura enchantment is a creature in addition to its other types and has base power and base toughness each equal to its mana value."),
    )
}

pub fn worship() -> Characteristics {
    Characteristics::card("Worship", "{3}{W}", &[Enchantment]).with_ability(kw(
        "If you control a creature, damage that would reduce your life total to less than 1 reduces it to 1 instead.",
    ))
}

fn moon_ability() -> Ability {
    Ability::static_(
        "Nonbasic lands are Mountains.",
        EffectSpec::new(
            Affects::matching(Filter::and(vec![
                is(Land),
                Filter::not(Filter::Supertype(Basic)),
            ])),
            vec![Modification::set_subtypes(&["Mountain"])],
        ),
    )
}

pub fn blood_moon() -> Characteristics {
    Characteristics::card("Blood Moon", "{2}{R}", &[Enchantment]).with_ability(moon_ability())
}

pub fn magus_of_the_moon() -> Characteristics {
    Characteristics::creature("Magus of the Moon", "{2}{R}", &["Human", "Wizard"], 2, 2)
        .with_ability(moon_ability())
}

pub fn urborg() -> Characteristics {
    Characteristics::card("Urborg, Tomb of Yawgmoth", "", &[Land])
        .with_supertypes(&[Legendary])
        .with_ability(Ability::static_(
            "Each land is a Swamp in addition to its other land types.",
            EffectSpec::new(
                Affects::matching(is(Land)),
                vec![Modification::add_types(&[], &["Swamp"])],
            ),
        ))
}

pub fn forest() -> Characteristics {
    Characteristics::card("Forest", "", &[Land])
        .with_supertypes(&[Basic])
        .with_subtypes(&["Forest"])
}

pub fn island() -> Characteristics {
    Characteristics::card("Island", "", &[Land])
        .with_supertypes(&[Basic])
        .with_subtypes(&["Island"])
}

/// A nonbasic land with basic land types (Tropical Island: Land — Forest Island).
pub fn tropical_island() -> Characteristics {
    Characteristics::card("Tropical Island", "", &[Land]).with_subtypes(&["Forest", "Island"])
}

pub fn plains() -> Characteristics {
    Characteristics::card("Plains", "", &[Land])
        .with_supertypes(&[Basic])
        .with_subtypes(&["Plains"])
}

pub fn stomping_ground() -> Characteristics {
    Characteristics::card("Stomping Ground", "", &[Land])
        .with_subtypes(&["Mountain", "Forest"])
        .with_ability(kw(
            "As this land enters, you may pay 2 life. If you don't, it enters tapped.",
        ))
}

pub fn gavony_township() -> Characteristics {
    Characteristics::card("Gavony Township", "", &[Land])
        .with_ability(kw("{T}: Add {C}."))
        .with_ability(kw(
            "{2}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.",
        ))
}

pub fn yavimaya() -> Characteristics {
    Characteristics::card("Yavimaya, Cradle of Growth", "", &[Land])
        .with_supertypes(&[Legendary])
        .with_ability(Ability::static_(
            "Each land is a Forest in addition to its other land types.",
            EffectSpec::new(
                Affects::matching(is(Land)),
                vec![Modification::add_types(&[], &["Forest"])],
            ),
        ))
}

pub fn prismatic_omen() -> Characteristics {
    Characteristics::card("Prismatic Omen", "{1}{G}", &[Enchantment]).with_ability(
        Ability::static_(
            "Lands you control are every basic land type in addition to their other types.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![is(Land), you_control()])),
                vec![Modification::add_types(
                    &[],
                    &["Plains", "Island", "Swamp", "Mountain", "Forest"],
                )],
            ),
        ),
    )
}

pub fn svogthos() -> Characteristics {
    Characteristics::card("Svogthos, the Restless Tomb", "", &[Land])
        .with_ability(kw("{T}: Add {C}."))
        .with_ability(kw("{3}{B}{G}: Until end of turn, this land becomes a black and green Plant Zombie creature with \"This creature's power and toughness are each equal to the number of creature cards in your graveyard.\" It's still a land."))
}

pub fn dryad_arbor() -> Characteristics {
    Characteristics::card("Dryad Arbor", "", &[Land, Creature])
        .with_subtypes(&["Forest", "Dryad"])
        .with_color_indicator(&[Green])
        .with_pt(1, 1)
}

pub fn conspiracy() -> Characteristics {
    Characteristics::card("Conspiracy", "{3}{B}{B}", &[Enchantment])
        .with_ability(kw("As this enchantment enters, choose a creature type."))
        .with_ability(Ability::static_(
            "Creatures you control are the chosen type.",
            EffectSpec::new(
                your_creatures_everywhere(),
                vec![Modification::SetSubtypes(vec![SubtypeRef::chosen(
                    "creature_type",
                )])],
            ),
        ))
}

pub fn arcane_adaptation() -> Characteristics {
    Characteristics::card("Arcane Adaptation", "{2}{U}", &[Enchantment])
        .with_ability(kw("As this enchantment enters, choose a creature type."))
        .with_ability(Ability::static_(
            "Creatures you control are the chosen type in addition to their other types.",
            EffectSpec::new(
                your_creatures_everywhere(),
                vec![Modification::AddTypes(TypeAdd {
                    subtypes: vec![SubtypeRef::chosen("creature_type")],
                    ..Default::default()
                })],
            ),
        ))
}

pub fn maskwood_nexus() -> Characteristics {
    Characteristics::card("Maskwood Nexus", "{4}", &[Artifact])
        .with_ability(Ability::static_(
            "Creatures you control are every creature type.",
            EffectSpec::new(
                your_creatures_everywhere(),
                vec![Modification::AllCreatureTypes],
            ),
        ))
        .with_ability(kw(
            "{3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling.",
        ))
}

/// The token Maskwood Nexus's activated ability creates: "a 2/2 blue Shapeshifter creature
/// token with changeling".
pub fn maskwood_token(id: &str, ts: u64) -> Object {
    let mut c = Characteristics::creature("Shapeshifter Token", "", &["Shapeshifter"], 2, 2)
        .with_ability(changeling());
    c.colors = Some(vec![Blue]);
    let mut o = perm(id, ts, c);
    o.token = true;
    o
}

pub fn painters_servant() -> Characteristics {
    Characteristics::creature("Painter's Servant", "{2}", &["Scarecrow"], 1, 3)
        .with_types(&[Artifact, Creature])
        .with_ability(kw("As this creature enters, choose a color."))
        .with_ability(Ability::static_(
            "All cards that aren't on the battlefield, spells, and permanents are the chosen color in addition to their other colors.",
            EffectSpec::new(
                Affects::matching_in(Filter::Any, &Zone::ALL),
                vec![Modification::AddColors(vec![ColorRef::Chosen {
                    chosen: "color".into(),
                }])],
            ),
        ))
}

pub fn mycosynth_lattice() -> Characteristics {
    Characteristics::card("Mycosynth Lattice", "{6}", &[Artifact])
        .with_ability(Ability::static_(
            "All permanents are artifacts in addition to their other types.",
            EffectSpec::new(
                Affects::matching(Filter::Any),
                vec![Modification::add_types(&[Artifact], &[])],
            ),
        ))
        .with_ability(Ability::static_(
            "All cards that aren't on the battlefield, spells, and permanents are colorless.",
            EffectSpec::new(
                Affects::matching_in(Filter::Any, &Zone::ALL),
                vec![Modification::set_colors(&[])],
            ),
        ))
        .with_ability(kw(
            "Players may spend mana as though it were mana of any color.",
        ))
}

pub fn march_of_the_machines() -> Characteristics {
    Characteristics::card("March of the Machines", "{3}{U}", &[Enchantment]).with_ability(Ability::static_(
        "Each noncreature artifact is an artifact creature with power and toughness each equal to its mana value.",
        EffectSpec::new(
            Affects::matching(Filter::and(vec![is(Artifact), Filter::not(creatures())])),
            vec![
                Modification::add_types(&[Artifact, Creature], &[]),
                Modification::set_pt_values(mv(), mv()),
            ],
        ),
    ))
}

pub fn darksteel_mutation() -> Characteristics {
    Characteristics::card("Darksteel Mutation", "{1}{W}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(kw("Enchant creature"))
        .with_ability(Ability::static_(
            "Enchanted creature is an Insect artifact creature with base power and toughness 0/1 and has indestructible, and it loses all other abilities, card types, and creature types.",
            EffectSpec::new(
                Affects::Attached,
                vec![
                    Modification::SetCardTypes(vec![Artifact, Creature]),
                    Modification::set_subtypes(&["Insect"]),
                    Modification::RemoveAllAbilities,
                    Modification::add_keywords(&["Indestructible"]),
                    Modification::set_pt(0, 1),
                ],
            ),
        ))
}

pub fn lignify() -> Characteristics {
    Characteristics::card("Lignify", "{1}{G}", &[Kindred, Enchantment])
        .with_subtypes(&["Treefolk", "Aura"])
        .with_ability(kw("Enchant creature"))
        .with_ability(Ability::static_(
            "Enchanted creature is a Treefolk with base power and toughness 0/4 and loses all abilities.",
            EffectSpec::new(
                Affects::Attached,
                vec![
                    Modification::set_subtypes(&["Treefolk"]),
                    Modification::RemoveAllAbilities,
                    Modification::set_pt(0, 4),
                ],
            ),
        ))
}

/// Volrath's Shapeshifter; `top` is the id of the top card of its controller's graveyard.
pub fn volraths_shapeshifter(top: &str) -> Characteristics {
    Characteristics::creature("Volrath's Shapeshifter", "{1}{U}{U}", &["Phyrexian", "Shapeshifter"], 0, 1)
        .with_ability(Ability::static_(
            "As long as the top card of your graveyard is a creature card, this creature has the full text of that card and has the text \"{2}: Discard a card.\"",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::FullText {
                    of: top.to_string(),
                    plus_abilities: vec![kw("{2}: Discard a card.")],
                }],
            )
            .when(Condition::ObjectMatches {
                object: top.to_string(),
                filter: creatures(),
            }),
        ))
        .with_ability(kw("{2}: Discard a card."))
}

pub fn life_and_limb() -> Characteristics {
    Characteristics::card("Life and Limb", "{3}{G}", &[Enchantment]).with_ability(Ability::static_(
        "All Forests and all Saprolings are 1/1 green Saproling creatures and Forest lands in addition to their other types.",
        EffectSpec::new(
            Affects::matching(Filter::or(vec![Filter::subtype("Forest"), Filter::subtype("Saproling")])),
            vec![
                Modification::add_types(&[Creature, Land], &["Saproling", "Forest"]),
                Modification::set_colors(&[Green]),
                Modification::set_pt(1, 1),
            ],
        ),
    ))
}

pub fn saproling_token() -> Characteristics {
    let mut c = Characteristics::creature("Saproling Token", "", &["Saproling"], 1, 1);
    c.colors = Some(vec![Green]);
    c
}

pub fn ensoul_artifact() -> Characteristics {
    Characteristics::card("Ensoul Artifact", "{1}{U}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(kw("Enchant artifact"))
        .with_ability(Ability::static_(
            "Enchanted artifact is a creature with base power and toughness 5/5 in addition to its other types.",
            EffectSpec::new(
                Affects::Attached,
                vec![Modification::add_types(&[Creature], &[]), Modification::set_pt(5, 5)],
            ),
        ))
}

pub fn starfield_of_nyx() -> Characteristics {
    Characteristics::card("Starfield of Nyx", "{4}{W}", &[Enchantment])
        .with_ability(kw("At the beginning of your upkeep, you may return target enchantment card from your graveyard to the battlefield."))
        .with_ability(Ability::static_(
            "As long as you control five or more enchantments, each other non-Aura enchantment you control is a creature in addition to its other types and has base power and base toughness each equal to its mana value.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    is(Enchantment),
                    Filter::not(Filter::subtype("Aura")),
                    other(),
                    you_control(),
                ])),
                vec![
                    Modification::add_types(&[Creature], &[]),
                    Modification::set_pt_values(mv(), mv()),
                ],
            )
            .when(Condition::CountAtLeast {
                filter: Filter::and(vec![is(Enchantment), you_control()]),
                zones: None,
                n: 5,
            }),
        ))
}

pub fn song_of_the_dryads() -> Characteristics {
    Characteristics::card("Song of the Dryads", "{2}{G}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(kw("Enchant permanent"))
        .with_ability(Ability::static_(
            "Enchanted permanent is a colorless Forest land.",
            EffectSpec::new(
                Affects::Attached,
                vec![
                    Modification::SetCardTypes(vec![Land]),
                    Modification::set_subtypes(&["Forest"]),
                    Modification::set_colors(&[]),
                ],
            ),
        ))
}

pub fn seas_claim() -> Characteristics {
    Characteristics::card("Sea's Claim", "{U}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(kw("Enchant land"))
        .with_ability(Ability::static_(
            "Enchanted land is an Island.",
            EffectSpec::new(
                Affects::Attached,
                vec![Modification::set_subtypes(&["Island"])],
            ),
        ))
}

pub fn honor_of_the_pure() -> Characteristics {
    Characteristics::card("Honor of the Pure", "{1}{W}", &[Enchantment]).with_ability(
        Ability::static_(
            "White creatures you control get +1/+1.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures(),
                    Filter::color(White),
                    you_control(),
                ])),
                vec![Modification::modify_pt(1, 1)],
            ),
        ),
    )
}

pub fn goblin_king() -> Characteristics {
    Characteristics::creature("Goblin King", "{1}{R}{R}", &["Goblin"], 2, 2).with_ability(
        Ability::static_(
            "Other Goblins get +1/+1 and have mountainwalk.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![Filter::subtype("Goblin"), other()])),
                vec![
                    Modification::modify_pt(1, 1),
                    Modification::add_keywords(&["Mountainwalk"]),
                ],
            ),
        ),
    )
}

pub fn tarmogoyf() -> Characteristics {
    let types_in_graveyards = || Value::CardTypesAmong {
        filter: Filter::Any,
        zones: Some(vec![Zone::Graveyard]),
    };
    let mut c = Characteristics::card("Tarmogoyf", "{1}{G}", &[Creature])
        .with_subtypes(&["Lhurgoyf"])
        .with_ability(Ability::static_(
            "Tarmogoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.",
            EffectSpec::cda(vec![Modification::set_pt_values(
                types_in_graveyards(),
                Value::Sum(vec![types_in_graveyards(), Value::Fixed(1)]),
            )]),
        ));
    c.power = None;
    c.toughness = None;
    c
}

pub fn chameleon_colossus() -> Characteristics {
    Characteristics::creature("Chameleon Colossus", "{2}{G}{G}", &["Shapeshifter"], 4, 4)
        .with_ability(changeling())
        .with_ability(kw("Protection from black"))
        .with_ability(kw(
            "{2}{G}{G}: This creature gets +X/+X until end of turn, where X is its power.",
        ))
}

pub fn mistform_ultimus() -> Characteristics {
    Characteristics::creature("Mistform Ultimus", "{3}{U}", &["Illusion"], 3, 3)
        .with_supertypes(&[Legendary])
        .with_ability(Ability::static_(
            "Mistform Ultimus is every creature type (even if this card isn't on the battlefield).",
            EffectSpec::cda(vec![Modification::AllCreatureTypes]),
        ))
}

pub fn leyline_of_sanctity() -> Characteristics {
    Characteristics::card("Leyline of Sanctity", "{2}{W}{W}", &[Enchantment])
        .with_ability(kw("If this card is in your opening hand, you may begin the game with it on the battlefield."))
        .with_ability(Ability::static_(
            "You have hexproof.",
            EffectSpec::new(
                Affects::Players(PlayerSet::You),
                vec![Modification::PlayerAddAbilities(vec!["Hexproof".into()])],
            ),
        ))
}

pub fn colossus_hammer() -> Characteristics {
    Characteristics::card("Colossus Hammer", "{1}", &[Artifact])
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::static_(
            "Equipped creature gets +10/+10 and loses flying.",
            EffectSpec::new(
                Affects::Attached,
                vec![
                    Modification::modify_pt(10, 10),
                    Modification::remove_abilities(&["Flying"]),
                ],
            ),
        ))
        .with_ability(kw("Equip {8}"))
}

pub fn rune_of_flight() -> Characteristics {
    let equipped_has_flying = Ability::static_(
        "Equipped creature has flying.",
        EffectSpec::new(
            Affects::Attached,
            vec![Modification::add_keywords(&["Flying"])],
        ),
    );
    Characteristics::card("Rune of Flight", "{1}{U}", &[Enchantment])
        .with_subtypes(&["Aura", "Rune"])
        .with_ability(kw("Enchant permanent"))
        .with_ability(kw("When this Aura enters, draw a card."))
        .with_ability(Ability::static_(
            "As long as enchanted permanent is a creature, it has flying.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![Filter::AttachedToSource, creatures()])),
                vec![Modification::add_keywords(&["Flying"])],
            ),
        ))
        .with_ability(Ability::static_(
            "As long as enchanted permanent is an Equipment, it has \"Equipped creature has flying.\"",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![Filter::AttachedToSource, Filter::subtype("Equipment")])),
                vec![Modification::AddAbilities(vec![equipped_has_flying])],
            ),
        ))
}

pub fn control_magic() -> Characteristics {
    Characteristics::card("Control Magic", "{2}{U}{U}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(kw("Enchant creature"))
        .with_ability(Ability::static_(
            "You control enchanted creature.",
            EffectSpec::new(
                Affects::Attached,
                vec![Modification::Control(PlayerRef::You)],
            ),
        ))
}

pub fn adaptive_automaton() -> Characteristics {
    Characteristics::creature("Adaptive Automaton", "{3}", &["Construct"], 2, 2)
        .with_types(&[Artifact, Creature])
        .with_ability(kw("As this creature enters, choose a creature type."))
        .with_ability(Ability::static_(
            "This creature is the chosen type in addition to its other types.",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::AddTypes(TypeAdd {
                    subtypes: vec![SubtypeRef::chosen("creature_type")],
                    ..Default::default()
                })],
            ),
        ))
        .with_ability(Ability::static_(
            "Other creatures you control of the chosen type get +1/+1.",
            EffectSpec::new(
                Affects::matching(Filter::and(vec![
                    creatures(),
                    you_control(),
                    other(),
                    Filter::Subtype(SubtypeRef::chosen("creature_type")),
                ])),
                vec![Modification::modify_pt(1, 1)],
            ),
        ))
}

/// A plain enchantment with no continuous effects.
pub fn words_of_worship() -> Characteristics {
    Characteristics::card("Words of Worship", "{2}{W}", &[Enchantment]).with_ability(kw(
        "{1}: The next time you would draw a card this turn, you gain 5 life instead.",
    ))
}

pub fn sol_ring() -> Characteristics {
    Characteristics::card("Sol Ring", "{1}", &[Artifact]).with_ability(kw("{T}: Add {C}{C}."))
}

/// Giant Growth's effect.
pub fn giant_growth(id: &str, ts: u64, target: &str) -> ContinuousEffect {
    eff(id, ts, &[target], vec![Modification::modify_pt(3, 3)]).until_end_of_turn()
}

/// A text-changing effect (Magical Hack, Sleight of Mind, Artificial Evolution).
pub fn text_swap(id: &str, ts: u64, target: &str, from: Word, to: Word) -> ContinuousEffect {
    eff(id, ts, &[target], vec![Modification::TextSwap { from, to }])
}

pub fn subtype_word(s: &str) -> Word {
    Word::Subtype(s.to_string())
}
