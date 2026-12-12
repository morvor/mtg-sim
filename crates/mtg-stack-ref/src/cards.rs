//! Cards the tests use, encoded by hand from their Oracle text
//! (data/oracle_cards.jsonl.gz). Costs, and effects outside targeting, are left out or
//! logged as notes.

use crate::model::CardType::*;
use crate::model::Color::*;
use crate::model::*;

fn spell(name: &str, types: &[CardType], colors: &[Color], mv: i32) -> Characteristics {
    Characteristics::new(name, types, colors).mv(mv)
}
fn creature() -> Pred {
    Pred::Type(Creature)
}
fn perm(p: Pred) -> Filter {
    Filter::Permanent(p)
}
fn def(name: &str, slots: Vec<TargetSlot>, instrs: Vec<Instr>) -> SpellDef {
    SpellDef {
        name: name.to_string(),
        slots,
        instrs,
        ..Default::default()
    }
}
fn modal(mut d: SpellDef, modes: usize, min: usize, max: usize) -> SpellDef {
    d.modes = modes;
    d.mode_min = min;
    d.mode_max = max;
    d
}
fn dmg(slot: usize, n: i32) -> Instr {
    Instr::Damage {
        to: Who::Slot(slot),
        amount: Amount::Fixed(n),
    }
}
fn instant_or_sorcery() -> Pred {
    Pred::Or(vec![Pred::Type(Instant), Pred::Type(Sorcery)])
}

pub type Card = (Characteristics, SpellDef);

// ----- damage and removal -----------------------------------------------------------------

/// "Lightning Bolt deals 3 damage to any target."
pub fn lightning_bolt() -> Card {
    (
        spell("Lightning Bolt", &[Instant], &[Red], 1),
        def(
            "Lightning Bolt",
            vec![TargetSlot::one(Filter::AnyTarget)],
            vec![dmg(0, 3)],
        ),
    )
}
/// "Shock deals 2 damage to any target."
pub fn shock() -> Card {
    (
        spell("Shock", &[Instant], &[Red], 1),
        def(
            "Shock",
            vec![TargetSlot::one(Filter::AnyTarget)],
            vec![dmg(0, 2)],
        ),
    )
}
/// "Electrolyze deals 2 damage divided as you choose among one or two targets. Draw a card."
pub fn electrolyze() -> Card {
    (
        spell("Electrolyze", &[Instant], &[Blue, Red], 3),
        def(
            "Electrolyze",
            vec![TargetSlot::range(Filter::AnyTarget, 1, Some(2)).divided(Amount::Fixed(2))],
            vec![
                Instr::DamageDivided { slot: 0 },
                Instr::Draw {
                    who: Who::You,
                    n: 1,
                },
            ],
        ),
    )
}
/// "Arc Lightning deals 3 damage divided as you choose among one, two, or three targets."
pub fn arc_lightning() -> Card {
    (
        spell("Arc Lightning", &[Sorcery], &[Red], 3),
        def(
            "Arc Lightning",
            vec![TargetSlot::range(Filter::AnyTarget, 1, Some(3)).divided(Amount::Fixed(3))],
            vec![Instr::DamageDivided { slot: 0 }],
        ),
    )
}
/// "Fiery Justice deals 5 damage divided as you choose among any number of targets. Target
/// opponent gains 5 life."
pub fn fiery_justice() -> Card {
    (
        spell("Fiery Justice", &[Sorcery], &[Red, Green, White], 3),
        def(
            "Fiery Justice",
            vec![
                TargetSlot::range(Filter::AnyTarget, 0, None).divided(Amount::Fixed(5)),
                TargetSlot::one(Filter::Player(PlayerPred::Opponent)),
            ],
            vec![
                Instr::DamageDivided { slot: 0 },
                Instr::GainLife {
                    who: Who::Slot(1),
                    amount: Amount::Fixed(5),
                },
            ],
        ),
    )
}
/// "Fire Covenant deals X damage divided as you choose among any number of target
/// creatures." (X is life paid as an additional cost.)
pub fn fire_covenant() -> Card {
    (
        spell("Fire Covenant", &[Instant], &[Black, Red], 3),
        def(
            "Fire Covenant",
            vec![TargetSlot::range(perm(creature()), 0, None).divided(Amount::X)],
            vec![Instr::DamageDivided { slot: 0 }],
        ),
    )
}
/// "Meteor Swarm deals 8 damage divided as you choose among X target creatures and/or
/// planeswalkers." The number of targets is X, so the card is built for a given X.
pub fn meteor_swarm(x: usize) -> Card {
    (
        spell("Meteor Swarm", &[Sorcery], &[Red], 3 + x as i32),
        def(
            "Meteor Swarm",
            vec![TargetSlot::range(
                perm(Pred::Or(vec![creature(), Pred::Type(Planeswalker)])),
                x,
                Some(x),
            )
            .divided(Amount::Fixed(8))],
            vec![Instr::DamageDivided { slot: 0 }],
        ),
    )
}
/// "Fireball deals X damage divided evenly, rounded down, among any number of targets."
/// (Its cost increase is left out.)
pub fn fireball() -> Card {
    (
        spell("Fireball", &[Sorcery], &[Red], 1),
        def(
            "Fireball",
            vec![TargetSlot::range(Filter::AnyTarget, 0, None)],
            vec![Instr::DamageDividedEvenly {
                slot: 0,
                amount: Amount::X,
            }],
        ),
    )
}
/// "As an additional cost to cast this spell, sacrifice a creature. / Fling deals damage equal
/// to the sacrificed creature's power to any target." (The caller sacrifices the creature and
/// announces it with `Announcement::sacrificed`.)
pub fn fling() -> Card {
    (
        spell("Fling", &[Instant], &[Red], 2),
        def(
            "Fling",
            vec![TargetSlot::one(Filter::AnyTarget)],
            vec![Instr::Damage {
                to: Who::Slot(0),
                amount: Amount::SacrificedPower,
            }],
        ),
    )
}
/// "Psionic Blast deals 4 damage to any target and 2 damage to you."
pub fn psionic_blast() -> Card {
    (
        spell("Psionic Blast", &[Instant], &[Blue], 3),
        def(
            "Psionic Blast",
            vec![TargetSlot::one(Filter::AnyTarget)],
            vec![
                dmg(0, 4),
                Instr::Damage {
                    to: Who::You,
                    amount: Amount::Fixed(2),
                },
            ],
        ),
    )
}
/// "Sorin's Thirst deals 2 damage to target creature and you gain 2 life."
pub fn sorins_thirst() -> Card {
    (
        spell("Sorin's Thirst", &[Instant], &[Black], 2),
        def(
            "Sorin's Thirst",
            vec![TargetSlot::one(perm(creature()))],
            vec![
                dmg(0, 2),
                Instr::GainLife {
                    who: Who::You,
                    amount: Amount::Fixed(2),
                },
            ],
        ),
    )
}
/// "Arc Trail deals 2 damage to any target and 1 damage to any other target."
pub fn arc_trail() -> Card {
    (
        spell("Arc Trail", &[Sorcery], &[Red], 2),
        def(
            "Arc Trail",
            vec![
                TargetSlot::one(Filter::AnyTarget),
                TargetSlot::one(Filter::AnyTarget).other_than(0),
            ],
            vec![dmg(0, 2), dmg(1, 1)],
        ),
    )
}
/// "Multikicker {1} / Choose any target, then choose another target for each time this spell
/// was kicked. Comet Storm deals X damage to each of them." One instance with one more target
/// than the number of kicks, all different.
pub fn comet_storm() -> Card {
    let mut slot = TargetSlot::one(Filter::AnyTarget);
    slot.one_plus_kicks = true;
    (
        spell("Comet Storm", &[Instant], &[Red], 2),
        def(
            "Comet Storm",
            vec![slot],
            vec![Instr::Damage {
                to: Who::Slot(0),
                amount: Amount::X,
            }],
        ),
    )
}
/// "Destroy target artifact, target creature, target enchantment, and target land."
pub fn decimate() -> Card {
    (
        spell("Decimate", &[Sorcery], &[Red, Green], 4),
        def(
            "Decimate",
            vec![
                TargetSlot::one(perm(Pred::Type(Artifact))),
                TargetSlot::one(perm(creature())),
                TargetSlot::one(perm(Pred::Type(Enchantment))),
                TargetSlot::one(perm(Pred::Type(Land))),
            ],
            vec![Instr::Destroy {
                slots: vec![0, 1, 2, 3],
            }],
        ),
    )
}
/// "Destroy six target creatures."
pub fn hex() -> Card {
    (
        spell("Hex", &[Sorcery], &[Black], 6),
        def(
            "Hex",
            vec![TargetSlot::range(perm(creature()), 6, Some(6))],
            vec![Instr::Destroy { slots: vec![0] }],
        ),
    )
}
/// "Destroy target nonblack creature and target land. They can't be regenerated."
/// (Regeneration isn't modelled.)
pub fn plague_spores() -> Card {
    (
        spell("Plague Spores", &[Sorcery], &[Black, Red], 6),
        def(
            "Plague Spores",
            vec![
                TargetSlot::one(perm(Pred::And(vec![
                    creature(),
                    Pred::not(Pred::Color(Black)),
                ]))),
                TargetSlot::one(perm(Pred::Type(Land))),
            ],
            vec![Instr::Destroy { slots: vec![0, 1] }],
        ),
    )
}
/// "Exile target creature. Its controller gains life equal to its power."
pub fn swords_to_plowshares() -> Card {
    (
        spell("Swords to Plowshares", &[Instant], &[White], 1),
        def(
            "Swords to Plowshares",
            vec![TargetSlot::one(perm(creature()))],
            vec![
                Instr::Exile { slot: 0 },
                Instr::GainLife {
                    who: Who::ControllerOf(0),
                    amount: Amount::PowerOf(0),
                },
            ],
        ),
    )
}
/// "Target creature gets +1/+1 until end of turn." three times.
pub fn seeds_of_strength() -> Card {
    let slot = || TargetSlot::one(perm(creature()));
    let pump = |s| Instr::Pump {
        slot: s,
        power: 1,
        toughness: 1,
    };
    (
        spell("Seeds of Strength", &[Instant], &[Green, White], 2),
        def(
            "Seeds of Strength",
            vec![slot(), slot(), slot()],
            vec![pump(0), pump(1), pump(2)],
        ),
    )
}
/// "Target creature gets +2/+2 until end of turn. You gain 2 life."
pub fn moment_of_triumph() -> Card {
    (
        spell("Moment of Triumph", &[Instant], &[White], 1),
        def(
            "Moment of Triumph",
            vec![TargetSlot::one(perm(creature()))],
            vec![
                Instr::Pump {
                    slot: 0,
                    power: 2,
                    toughness: 2,
                },
                Instr::GainLife {
                    who: Who::You,
                    amount: Amount::Fixed(2),
                },
            ],
        ),
    )
}

// ----- kicker -------------------------------------------------------------------------------

/// "Destroy target artifact or enchantment. If this spell was kicked, it deals damage equal
/// to that permanent's mana value to target creature."
pub fn orims_thunder() -> Card {
    (
        spell("Orim's Thunder", &[Instant], &[White], 3),
        def(
            "Orim's Thunder",
            vec![
                TargetSlot::one(perm(Pred::Or(vec![
                    Pred::Type(Artifact),
                    Pred::Type(Enchantment),
                ]))),
                TargetSlot::one(perm(creature())).kicked(),
            ],
            vec![
                Instr::Destroy { slots: vec![0] },
                Instr::IfKicked(Box::new(Instr::Damage {
                    to: Who::Slot(1),
                    amount: Amount::ManaValueOf(0),
                })),
            ],
        ),
    )
}
/// "Return target nonland permanent to its owner's hand. If this spell was kicked, return
/// another target nonland permanent to its owner's hand."
pub fn rushing_river() -> Card {
    let nonland = || perm(Pred::not(Pred::Type(Land)));
    (
        spell("Rushing River", &[Instant], &[Blue], 3),
        def(
            "Rushing River",
            vec![
                TargetSlot::one(nonland()),
                TargetSlot::one(nonland()).kicked().other_than(0),
            ],
            vec![
                Instr::ReturnToHand { slot: 0 },
                Instr::IfKicked(Box::new(Instr::ReturnToHand { slot: 1 })),
            ],
        ),
    )
}

// ----- "up to", "any number", per-player and relational targets ---------------------------

/// "Return up to two target creatures to their owners' hands. Scry 1. The Ring tempts you."
pub fn horses_of_the_bruinen() -> Card {
    (
        spell("Horses of the Bruinen", &[Sorcery], &[Blue], 5),
        def(
            "Horses of the Bruinen",
            vec![TargetSlot::range(perm(creature()), 0, Some(2))],
            vec![
                Instr::ReturnToHand { slot: 0 },
                Instr::Note("scry 1".into()),
                Instr::Note("the Ring tempts you".into()),
            ],
        ),
    )
}
/// "Return up to two target permanent cards from your graveyard to your hand."
pub fn regenesis() -> Card {
    let permanent_card = Pred::Or(
        [Artifact, Battle, Creature, Enchantment, Land, Planeswalker]
            .into_iter()
            .map(Pred::Type)
            .collect(),
    );
    (
        spell("Regenesis", &[Instant], &[Green], 5),
        def(
            "Regenesis",
            vec![TargetSlot::range(
                Filter::CardInGraveyard {
                    yours: true,
                    pred: permanent_card,
                },
                0,
                Some(2),
            )],
            vec![Instr::ReturnToHand { slot: 0 }],
        ),
    )
}
/// "Return target creature card from your graveyard to your hand."
pub fn raise_dead() -> Card {
    (
        spell("Raise Dead", &[Sorcery], &[Black], 1),
        def(
            "Raise Dead",
            vec![TargetSlot::one(Filter::CardInGraveyard {
                yours: true,
                pred: creature(),
            })],
            vec![Instr::ReturnToHand { slot: 0 }],
        ),
    )
}
/// "For each opponent, gain control of target permanent that player controls."
pub fn blatant_thievery() -> Card {
    (
        spell("Blatant Thievery", &[Sorcery], &[Blue], 7),
        def(
            "Blatant Thievery",
            vec![TargetSlot::one(perm(Pred::ControlledByBound)).each_opponent()],
            vec![Instr::GainControl { slot: 0 }],
        ),
    )
}
/// "For each opponent, destroy up to one target artifact or enchantment that player controls."
/// (Its cycling and "when you cycle" abilities are left out.)
pub fn dismantling_wave() -> Card {
    (
        spell("Dismantling Wave", &[Sorcery], &[White], 3),
        def(
            "Dismantling Wave",
            vec![TargetSlot::range(
                perm(Pred::And(vec![
                    Pred::Or(vec![Pred::Type(Artifact), Pred::Type(Enchantment)]),
                    Pred::ControlledByBound,
                ])),
                0,
                Some(1),
            )
            .each_opponent()],
            vec![Instr::Destroy { slots: vec![0] }],
        ),
    )
}
/// "Exile any number of target creatures controlled by different players. For each creature
/// exiled this way, its controller reveals cards ..." (the reveal is a note).
pub fn chaos_mutation() -> Card {
    (
        spell("Chaos Mutation", &[Instant], &[Blue, Red], 5),
        def(
            "Chaos Mutation",
            vec![TargetSlot::range(perm(creature()), 0, None)
                .relation(Relation::DifferentControllers)],
            vec![
                Instr::Exile { slot: 0 },
                Instr::Note("reveal until a creature card".into()),
            ],
        ),
    )
}
/// "Exchange control of two target permanents that share a card type."
pub fn shifting_loyalties() -> Card {
    (
        spell("Shifting Loyalties", &[Sorcery], &[Blue], 6),
        def(
            "Shifting Loyalties",
            vec![TargetSlot::range(perm(Pred::Any), 2, Some(2)).relation(Relation::ShareCardType)],
            vec![Instr::ExchangeControl { slot: 0 }],
        ),
    )
}

// ----- modal ----------------------------------------------------------------------------------

/// "Choose one — • Exile target creature with power 3 or greater. • You draw two cards and
/// you lose 2 life. • Distribute two +1/+1 counters among one or two target creatures."
pub fn abzan_charm() -> Card {
    (
        spell("Abzan Charm", &[Instant], &[White, Black, Green], 3),
        modal(
            def(
                "Abzan Charm",
                vec![
                    TargetSlot::one(perm(Pred::And(vec![creature(), Pred::PowerAtLeast(3)])))
                        .in_mode(0),
                    TargetSlot::range(perm(creature()), 1, Some(2))
                        .divided(Amount::Fixed(2))
                        .in_mode(2),
                ],
                vec![
                    Instr::InMode(0, Box::new(Instr::Exile { slot: 0 })),
                    Instr::InMode(
                        1,
                        Box::new(Instr::Draw {
                            who: Who::You,
                            n: 2,
                        }),
                    ),
                    Instr::InMode(
                        1,
                        Box::new(Instr::LoseLife {
                            who: Who::You,
                            amount: Amount::Fixed(2),
                        }),
                    ),
                    Instr::InMode(2, Box::new(Instr::DistributeCounters { slot: 1 })),
                ],
            ),
            3,
            1,
            1,
        ),
    )
}
/// "Choose two — • Counter target spell. • Return target permanent to its owner's hand.
/// • Tap all creatures your opponents control. • Draw a card."
pub fn cryptic_command() -> Card {
    (
        spell("Cryptic Command", &[Instant], &[Blue], 4),
        modal(
            def(
                "Cryptic Command",
                vec![
                    TargetSlot::one(Filter::Spell(Pred::Any)).in_mode(0),
                    TargetSlot::one(perm(Pred::Any)).in_mode(1),
                ],
                vec![
                    Instr::InMode(0, Box::new(Instr::Counter { slot: 0 })),
                    Instr::InMode(1, Box::new(Instr::ReturnToHand { slot: 1 })),
                    Instr::InMode(
                        2,
                        Box::new(Instr::TapAll(Pred::And(vec![
                            creature(),
                            Pred::not(Pred::YouControl),
                        ]))),
                    ),
                    Instr::InMode(
                        3,
                        Box::new(Instr::Draw {
                            who: Who::You,
                            n: 1,
                        }),
                    ),
                ],
            ),
            4,
            2,
            2,
        ),
    )
}
/// "Choose one or both — • Branching Bolt deals 3 damage to target creature with flying.
/// • Branching Bolt deals 3 damage to target creature without flying."
pub fn branching_bolt() -> Card {
    (
        spell("Branching Bolt", &[Instant], &[Red, Green], 3),
        modal(
            def(
                "Branching Bolt",
                vec![
                    TargetSlot::one(perm(Pred::And(vec![creature(), Pred::Flying]))).in_mode(0),
                    TargetSlot::one(perm(Pred::And(vec![creature(), Pred::not(Pred::Flying)])))
                        .in_mode(1),
                ],
                vec![
                    Instr::InMode(0, Box::new(dmg(0, 3))),
                    Instr::InMode(1, Box::new(dmg(1, 3))),
                ],
            ),
            2,
            1,
            2,
        ),
    )
}
/// "Choose one — • Untap target permanent. • Destroy target non-Aura enchantment. • Target
/// creature loses flying until end of turn." (the last is a note).
pub fn emerald_charm() -> Card {
    (
        spell("Emerald Charm", &[Instant], &[Green], 1),
        modal(
            def(
                "Emerald Charm",
                vec![
                    TargetSlot::one(perm(Pred::Any)).in_mode(0),
                    TargetSlot::one(perm(Pred::And(vec![
                        Pred::Type(Enchantment),
                        Pred::not(Pred::Subtype("Aura".into())),
                    ])))
                    .in_mode(1),
                    TargetSlot::one(perm(creature())).in_mode(2),
                ],
                vec![
                    Instr::InMode(0, Box::new(Instr::Untap { slot: 0 })),
                    Instr::InMode(1, Box::new(Instr::Destroy { slots: vec![1] })),
                    Instr::InMode(2, Box::new(Instr::Note("loses flying".into()))),
                ],
            ),
            3,
            1,
            1,
        ),
    )
}

// ----- the stack: countering, changing targets, copying ----------------------------------

/// "Counter target spell."
pub fn cancel() -> Card {
    (
        spell("Cancel", &[Instant], &[Blue], 3),
        def(
            "Cancel",
            vec![TargetSlot::one(Filter::Spell(Pred::Any))],
            vec![Instr::Counter { slot: 0 }],
        ),
    )
}
/// "You may choose new targets for target spell."
pub fn redirect() -> Card {
    (
        spell("Redirect", &[Instant], &[Blue], 2),
        def(
            "Redirect",
            vec![TargetSlot::one(Filter::Spell(Pred::Any))],
            vec![Instr::ChangeTargets {
                slot: 0,
                kind: ChangeKind::ChooseNew,
            }],
        ),
    )
}
/// "Change the target of target spell with a single target."
pub fn deflection() -> Card {
    (
        spell("Deflection", &[Instant], &[Blue], 4),
        def(
            "Deflection",
            vec![TargetSlot::one(Filter::Spell(Pred::SingleTarget))],
            vec![Instr::ChangeTargets {
                slot: 0,
                kind: ChangeKind::TheTargets,
            }],
        ),
    )
}
/// Misdirection: "Change the target of target spell with a single target." (its
/// alternative cost is left out).
pub fn misdirection() -> Card {
    let (_, mut d) = deflection();
    d.name = "Misdirection".into();
    (spell("Misdirection", &[Instant], &[Blue], 5), d)
}
/// "Change the target of target spell or ability with a single target." (its cost
/// reduction is left out).
pub fn bolt_bend() -> Card {
    (
        spell("Bolt Bend", &[Instant], &[Red], 4),
        def(
            "Bolt Bend",
            vec![TargetSlot::one(Filter::SpellOrAbility(Pred::SingleTarget))],
            vec![Instr::ChangeTargets {
                slot: 0,
                kind: ChangeKind::TheTargets,
            }],
        ),
    )
}
/// Willbender, and its "When this creature is turned face up, change the target of target
/// spell or ability with a single target." (Morph and turning it face up aren't modelled: the
/// tests put the trigger on the stack.)
pub fn willbender() -> Characteristics {
    Characteristics::creature("Willbender", &[Blue], 1, 2).mv(2)
}
pub fn willbender_trigger() -> SpellDef {
    def(
        "Willbender trigger",
        vec![TargetSlot::one(Filter::SpellOrAbility(Pred::SingleTarget))],
        vec![Instr::ChangeTargets {
            slot: 0,
            kind: ChangeKind::TheTargets,
        }],
    )
}
/// Spellskite, and "{U/P}: Change a target of target spell or ability to this creature."
pub fn spellskite() -> Characteristics {
    let mut c = Characteristics::creature("Spellskite", &[], 0, 4).mv(2);
    c.types = vec![Artifact, Creature];
    c
}
pub fn spellskite_ability() -> SpellDef {
    def(
        "Spellskite ability",
        vec![TargetSlot::one(Filter::SpellOrAbility(Pred::Any))],
        vec![Instr::ChangeTargets {
            slot: 0,
            kind: ChangeKind::ATargetToSource,
        }],
    )
}
fn copier(name: &str, colors: &[Color], mv: i32, color: Option<Color>) -> Card {
    (
        spell(name, &[Instant], colors, mv),
        def(
            name,
            vec![TargetSlot::one(Filter::Spell(instant_or_sorcery()))],
            vec![Instr::Copy {
                slot: 0,
                new_targets: true,
                color,
            }],
        ),
    )
}
/// "Copy target instant or sorcery spell. You may choose new targets for the copy."
pub fn twincast() -> Card {
    copier("Twincast", &[Blue], 2, None)
}
/// "Copy target instant or sorcery spell. You may choose new targets for the copy."
pub fn reverberate() -> Card {
    copier("Reverberate", &[Red], 2, None)
}
/// "Copy target instant or sorcery spell, except that the copy is red. You may choose new
/// targets for the copy."
pub fn fork() -> Card {
    copier("Fork", &[Red], 2, Some(Red))
}

// ----- Auras --------------------------------------------------------------------------------

/// Pacifism: "Enchant creature" (its "can't attack or block" is left out).
pub fn pacifism() -> Card {
    let mut d = def("Pacifism", vec![TargetSlot::one(perm(creature()))], vec![]);
    d.aura = true;
    (
        spell("Pacifism", &[Enchantment], &[White], 2).subtype("Aura"),
        d,
    )
}
/// Curse of the Pierced Heart: "Enchant player" (its upkeep trigger is left out).
pub fn curse_of_the_pierced_heart() -> Card {
    let mut d = def(
        "Curse of the Pierced Heart",
        vec![TargetSlot::one(Filter::Player(PlayerPred::Any))],
        vec![],
    );
    d.aura = true;
    (
        spell("Curse of the Pierced Heart", &[Enchantment], &[Red], 2)
            .subtype("Aura")
            .subtype("Curse"),
        d,
    )
}

// ----- abilities ------------------------------------------------------------------------------

/// Prodigal Pyromancer, and "{T}: This creature deals 1 damage to any target."
pub fn prodigal_pyromancer() -> Characteristics {
    Characteristics::creature("Prodigal Pyromancer", &[Red], 1, 1).mv(3)
}
pub fn pyromancer_ability() -> SpellDef {
    def(
        "Prodigal Pyromancer ability",
        vec![TargetSlot::one(Filter::AnyTarget)],
        vec![dmg(0, 1)],
    )
}
/// Odric, Lunarch Marshal's trigger, modelled for one keyword of its list (hexproof),
/// assuming a creature its controller controls has it (the tests give its controller a
/// hexproof creature): "creatures you control gain hexproof until end of turn". It has no
/// targets.
pub fn odric() -> Characteristics {
    Characteristics::creature("Odric, Lunarch Marshal", &[White], 3, 3).mv(4)
}
pub fn odric_trigger() -> SpellDef {
    def(
        "Odric trigger",
        vec![],
        vec![Instr::GainKeywordAll {
            pred: Pred::And(vec![creature(), Pred::YouControl]),
            keyword: "hexproof".into(),
        }],
    )
}

/// Knight of Autumn, and "When this creature enters, choose one — • Put two +1/+1 counters on
/// this creature. • Destroy target artifact or enchantment. • You gain 4 life." (the counters
/// are a note).
pub fn knight_of_autumn() -> Characteristics {
    Characteristics::creature("Knight of Autumn", &[Green, White], 2, 1)
        .mv(3)
        .subtype("Dryad")
        .subtype("Knight")
}
pub fn knight_of_autumn_trigger() -> SpellDef {
    modal(
        def(
            "Knight of Autumn trigger",
            vec![TargetSlot::one(perm(Pred::Or(vec![
                Pred::Type(Artifact),
                Pred::Type(Enchantment),
            ])))
            .in_mode(1)],
            vec![
                Instr::InMode(
                    0,
                    Box::new(Instr::Note("two +1/+1 counters on this creature".into())),
                ),
                Instr::InMode(1, Box::new(Instr::Destroy { slots: vec![0] })),
                Instr::InMode(
                    2,
                    Box::new(Instr::GainLife {
                        who: Who::You,
                        amount: Amount::Fixed(4),
                    }),
                ),
            ],
        ),
        3,
        1,
        1,
    )
}

/// Sawblade Slinger, and "When this creature enters, choose up to one — • Destroy target
/// artifact an opponent controls. • This creature fights target Zombie an opponent
/// controls." (The fight is a note.)
pub fn sawblade_slinger() -> Characteristics {
    Characteristics::creature("Sawblade Slinger", &[Green], 4, 3)
        .mv(4)
        .subtype("Human")
        .subtype("Archer")
}
pub fn sawblade_slinger_trigger() -> SpellDef {
    let theirs = |p: Pred| perm(Pred::And(vec![p, Pred::not(Pred::YouControl)]));
    modal(
        def(
            "Sawblade Slinger trigger",
            vec![
                TargetSlot::one(theirs(Pred::Type(Artifact))).in_mode(0),
                TargetSlot::one(theirs(Pred::Subtype("Zombie".into()))).in_mode(1),
            ],
            vec![
                Instr::InMode(0, Box::new(Instr::Destroy { slots: vec![0] })),
                Instr::InMode(
                    1,
                    Box::new(Instr::Note("this creature fights the Zombie".into())),
                ),
            ],
        ),
        2,
        0,
        1,
    )
}
/// Scavenging Ooze, and "{G}: Exile target card from a graveyard. If it was a creature card,
/// put a +1/+1 counter on this creature and you gain 1 life." (The rider is a note.)
pub fn scavenging_ooze() -> Characteristics {
    Characteristics::creature("Scavenging Ooze", &[Green], 2, 2).mv(2)
}
pub fn scavenging_ooze_ability() -> SpellDef {
    def(
        "Scavenging Ooze ability",
        vec![TargetSlot::one(Filter::CardInGraveyard {
            yours: false,
            pred: Pred::Any,
        })],
        vec![
            Instr::Exile { slot: 0 },
            Instr::Note("if it was a creature card: a +1/+1 counter and 1 life".into()),
        ],
    )
}

// ----- permanents -----------------------------------------------------------------------------

pub fn grizzly_bears() -> Characteristics {
    Characteristics::creature("Grizzly Bears", &[Green], 2, 2).mv(2)
}
pub fn runeclaw_bear() -> Characteristics {
    Characteristics::creature("Runeclaw Bear", &[Green], 2, 2).mv(2)
}
pub fn llanowar_elves() -> Characteristics {
    Characteristics::creature("Llanowar Elves", &[Green], 1, 1).mv(1)
}
/// "Hexproof"
pub fn gladecover_scout() -> Characteristics {
    Characteristics::creature("Gladecover Scout", &[Green], 1, 1)
        .mv(1)
        .hexproof()
}
/// "Flying, trample / Shroud" (trample left out).
pub fn simic_sky_swallower() -> Characteristics {
    Characteristics::creature("Simic Sky Swallower", &[Green, Blue], 6, 6)
        .mv(7)
        .flying()
        .shroud()
}
/// "First strike, protection from black and from red"
pub fn paladin_en_vec() -> Characteristics {
    let mut c = Characteristics::creature("Paladin en-Vec", &[White], 2, 2)
        .mv(3)
        .protection(Quality::Color(Black))
        .protection(Quality::Color(Red));
    c.first_strike = true;
    c
}
/// "First strike / Hexproof from black" (its +1/+0 while any player controls a black
/// permanent is left out).
pub fn knight_of_grace() -> Characteristics {
    let mut c = Characteristics::creature("Knight of Grace", &[White], 2, 2)
        .mv(2)
        .hexproof_from(Quality::Color(Black));
    c.first_strike = true;
    c
}
/// "This creature can't be the target of blue or black spells."
pub fn karplusan_strider() -> Characteristics {
    Characteristics::creature("Karplusan Strider", &[Green], 3, 4)
        .mv(4)
        .ban(TargetBan {
            qualities: vec![Quality::Color(Blue), Quality::Color(Black)],
            spells: true,
            abilities: false,
        })
}
/// Dennick, Pious Apprentice (front face): "Lifelink / Cards in graveyards can't be the
/// targets of spells or abilities. / Disturb {2}{W}{U}" (lifelink and disturb are left out).
pub fn dennick_pious_apprentice() -> Characteristics {
    Characteristics::creature("Dennick, Pious Apprentice", &[White, Blue], 2, 3)
        .mv(2)
        .subtype("Human")
        .subtype("Soldier")
        .zone_ban(
            Zone::Graveyard,
            TargetBan {
                qualities: vec![Quality::Everything],
                spells: true,
                abilities: true,
            },
        )
}
/// "Flying / Ward {2}"
pub fn waterfall_aerialist() -> Characteristics {
    Characteristics::creature("Waterfall Aerialist", &[Blue], 3, 1)
        .mv(4)
        .flying()
        .ward("{2}")
}
/// "Whenever this creature attacks or becomes the target of a spell an opponent controls,
/// choose one — ..." (only whether it triggers on becoming a target is modelled).
pub fn tectonic_giant() -> Characteristics {
    let mut c = Characteristics::creature("Tectonic Giant", &[Red], 3, 4).mv(4);
    c.target_triggers.push(TargetTrigger {
        name: "Tectonic Giant".into(),
        opponents_only: true,
        spells_only: true,
    });
    c
}
pub fn ornithopter() -> Characteristics {
    let mut c = Characteristics::creature("Ornithopter", &[], 0, 2).flying();
    c.types = vec![Artifact, Creature];
    c
}
/// A green land creature.
pub fn dryad_arbor() -> Characteristics {
    let mut c = Characteristics::creature("Dryad Arbor", &[Green], 1, 1)
        .subtype("Forest")
        .subtype("Dryad");
    c.types = vec![Land, Creature];
    c
}
pub fn mind_stone() -> Characteristics {
    Characteristics::new("Mind Stone", &[Artifact], &[]).mv(2)
}
pub fn forest() -> Characteristics {
    Characteristics::new("Forest", &[Land], &[]).subtype("Forest")
}
/// Leyline of Sanctity on the battlefield: "You have hexproof." Set
/// `game.players[p].hexproof` for its controller.
pub fn leyline_of_sanctity() -> Characteristics {
    Characteristics::new("Leyline of Sanctity", &[Enchantment], &[White]).mv(4)
}
