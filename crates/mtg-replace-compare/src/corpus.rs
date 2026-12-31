//! Translation of our cards' replacement, prevention and "can't" effects into the
//! reference's [`Effect`] and [`Restriction`], per card, for a fixed corpus: the cards the
//! reference's own tests model (crates/mtg-replace-ref/README.md) and a few more. Each
//! translation follows the card's Oracle text the same way the reference's tests do.
//!
//! A card's effects are tied to our engine's candidates by `hint`, a lower-case piece of
//! the ability's text (`""`: any ability of that object).

use mtg_replace_ref::*;

/// One translated effect of a card.
pub struct CardEffect {
    /// Lower-case text our ability's text contains ("" matches any).
    pub hint: &'static str,
    pub kind: Kind,
}

pub enum Kind {
    Effect(Effect),
    Restriction(Restriction),
    /// Another candidate of ours for an effect already given (a part of one ability).
    Alias(EffectId),
}

/// Where a card's effects come from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    /// A static ability of an object on the battlefield.
    Battlefield,
    /// A static ability of the object itself as it enters ("this permanent ...").
    Entering,
    /// A static ability that functions from every zone (Progenitus).
    AnyZone,
}

/// The translated effects of `name` for an object `src` controlled (or owned) by `ctl`,
/// with effect ids from `next`. `None`: not in the corpus. `attached`: the object it's
/// attached to.
pub fn effects(
    name: &str,
    src: ObjectId,
    ctl: PlayerId,
    ts: u64,
    attached: Option<ObjectId>,
    wher: Where,
    next: &mut EffectId,
) -> Option<Vec<CardEffect>> {
    let mut id = || {
        *next += 1;
        *next
    };
    let st = |id: EffectId, pattern: Pattern, action: Action| {
        Effect::static_ability(id, src, ctl, pattern, action).at(ts)
    };
    let selfab = |id: EffectId, action: Action| {
        Effect::self_ability(id, src, ctl, Pattern::enters(ObjFilter::this()), action).at(ts)
    };
    let e = |hint: &'static str, eff: Effect| CardEffect {
        hint,
        kind: Kind::Effect(eff.named(name)),
    };
    let restr = |hint: &'static str, id: EffectId, pattern: Pattern| CardEffect {
        hint,
        kind: Kind::Restriction(Restriction {
            id,
            name: name.into(),
            source: Some(src),
            controller: ctl,
            origin: Origin::Static {
                self_only: false,
                zones: vec![Zone::Battlefield],
            },
            pattern,
        }),
    };
    let exile_instead = Action::ChangeDestination {
        counters: Default::default(),
        to: Zone::Exile,
    };
    let you_creature = ObjFilter::typed(CardType::Creature).controlled_by(PlayerRel::You);
    let opp_or_their_perm = RecipientFilter::either(
        PlayerRel::Opponent,
        ObjFilter::any().controlled_by(PlayerRel::Opponent),
    );
    let if_you_do = |id: EffectId, optional: bool, cost: Template| {
        selfab(
            id,
            Action::IfYouDo {
                optional,
                cost: vec![cost],
                otherwise_to: Zone::Graveyard,
            },
        )
    };
    // Which zone the card's abilities are looked for in.
    let entering_only = matches!(
        name,
        "Clone"
            | "Phyrexian Metamorph"
            | "Balduvian Trading Post"
            | "Heart of Yavimaya"
            | "Kjeldoran Outpost"
            | "Lake of the Dead"
            | "Lotus Vale"
            | "Mox Diamond"
            | "Scorched Ruins"
            | "Sheltered Valley"
            | "Soldevi Excavations"
            | "Breeding Pool"
            | "Stuffy Doll"
            | "Black Vise"
            | "Thunder-Thrash Elder"
    );
    let relevant = match wher {
        Where::Entering => entering_only,
        Where::Battlefield => !entering_only,
        Where::AnyZone => name == "Progenitus",
    };
    if !relevant {
        return is_corpus(name).then(Vec::new);
    }
    let v = match name {
        "Rest in Peace" => vec![e(
            "graveyard",
            st(
                id(),
                // "A card or token": not a copy of a spell.
                Pattern::to_graveyard(crate::translate::card_or_token()),
                exile_instead.clone(),
            ),
        )],
        "Leyline of the Void" => vec![e(
            "graveyard",
            st(
                id(),
                Pattern::to_graveyard(ObjFilter::any().token(false).owned_by(PlayerRel::Opponent)),
                exile_instead.clone(),
            ),
        )],
        "Anafenza, the Foremost" => {
            let creature_opp = ObjFilter::typed(CardType::Creature)
                .token(false)
                .owned_by(PlayerRel::Opponent);
            vec![e(
                "exile that card",
                st(
                    id(),
                    Pattern::AnyOf {
                        patterns: vec![
                            Pattern::dies(creature_opp.clone()),
                            Pattern::ZoneChange {
                                object_in_from_zone: false,
                                object: creature_opp,
                                from: vec![
                                    Zone::Library,
                                    Zone::Hand,
                                    Zone::Stack,
                                    Zone::Exile,
                                    Zone::Command,
                                ],
                                to: vec![Zone::Graveyard],
                                causes: vec![],
                                by: None,
                            },
                        ],
                    },
                    exile_instead.clone(),
                ),
            )]
        }
        "Kalitas, Traitor of Ghet" => vec![e(
            "zombie",
            st(
                id(),
                Pattern::dies(
                    ObjFilter::typed(CardType::Creature)
                        .token(false)
                        .controlled_by(PlayerRel::Opponent),
                ),
                Action::ReplaceWith {
                    events: vec![
                        Template::MoveEventObject { to: Zone::Exile },
                        Template::CreateTokens {
                            controller: PlayerExpr::You,
                            count: AmountExpr::Fixed(1),
                            token: TokenSpec {
                                chars: Chars {
                                    name: "Zombie".into(),
                                    types: vec![CardType::Creature],
                                    colors: vec![Color::Black],
                                    subtypes: vec!["Zombie".into()],
                                    power: Some(2),
                                    toughness: Some(2),
                                    ..Default::default()
                                },
                                ..Default::default()
                            },
                        },
                    ],
                },
            ),
        )],
        "Containment Priest" => vec![e(
            "wasn't cast",
            st(
                id(),
                Pattern::enters(
                    ObjFilter::typed(CardType::Creature)
                        .token(false)
                        .cast(false),
                ),
                exile_instead.clone(),
            ),
        )],
        "Doubling Season" => vec![
            e(
                "token",
                st(
                    id(),
                    Pattern::CreateTokens {
                        controller: PlayerRel::You,
                        effect_only: true,
                    },
                    Action::ModifyCount {
                        divide: 1,
                        multiply: 2,
                        add: 0,
                    },
                ),
            ),
            e(
                "counters",
                st(
                    id(),
                    Pattern::PutCounters {
                        by: None,
                        on: RecipientFilter::object(ObjFilter {
                            zone: Some(Zone::Battlefield),
                            ..ObjFilter::any().controlled_by(PlayerRel::You)
                        }),
                        counter: None,
                        effect_only: true,
                    },
                    Action::ModifyCount {
                        divide: 1,
                        multiply: 2,
                        add: 0,
                    },
                ),
            ),
        ],
        "Hardened Scales" => vec![e(
            "",
            st(
                id(),
                Pattern::counters(RecipientFilter::object(you_creature.clone()), Some("+1/+1")),
                Action::ModifyCount {
                    divide: 1,
                    multiply: 1,
                    add: 1,
                },
            ),
        )],
        "Vizier of Remedies" => vec![e(
            "",
            st(
                id(),
                Pattern::counters(RecipientFilter::object(you_creature.clone()), Some("-1/-1")),
                Action::ModifyCount {
                    divide: 1,
                    multiply: 1,
                    add: -1,
                },
            ),
        )],
        "Furnace of Rath" => vec![e(
            "",
            st(
                id(),
                Pattern::damage(ObjFilter::any(), RecipientFilter::any()),
                Action::MultiplyDamage { factor: 2 },
            ),
        )],
        "Torbran, Thane of Red Fell" => vec![e(
            "",
            st(
                id(),
                Pattern::damage(
                    ObjFilter::any()
                        .color(Color::Red)
                        .controlled_by(PlayerRel::You),
                    opp_or_their_perm.clone(),
                ),
                Action::AddDamage { amount: 2 },
            ),
        )],
        "Gisela, Blade of Goldnight" => vec![
            e(
                "double",
                st(
                    id(),
                    Pattern::damage(ObjFilter::any(), opp_or_their_perm.clone()),
                    Action::MultiplyDamage { factor: 2 },
                ),
            ),
            e(
                "half",
                st(
                    id(),
                    Pattern::damage(
                        ObjFilter::any(),
                        RecipientFilter::either(
                            PlayerRel::You,
                            ObjFilter::any().controlled_by(PlayerRel::You),
                        ),
                    ),
                    Action::Prevent {
                        amount: PreventAmount::HalfRoundedUp,
                        then: vec![],
                    },
                ),
            ),
        ],
        "Worship" | "Fortune Thief" => {
            let eff = st(
                id(),
                Pattern::LoseLife {
                    player: PlayerRel::You,
                    from_damage: Some(true),
                },
                Action::LifeFloor { floor: 1 },
            );
            let eff = if name == "Worship" {
                eff.when(Condition::YouControl {
                    filter: ObjFilter::typed(CardType::Creature),
                    at_least: 1,
                })
            } else {
                eff
            };
            vec![e("", eff)]
        }
        "Pariah" => match attached {
            Some(to) => vec![e(
                "",
                st(
                    id(),
                    Pattern::damage(ObjFilter::any(), RecipientFilter::player(PlayerRel::You)),
                    Action::Redirect {
                        to: Target::Object(to),
                    },
                ),
            )],
            None => vec![],
        },
        "Soul-Scar Mage" => vec![e(
            "noncombat",
            st(
                id(),
                Pattern::Damage {
                    source: ObjFilter::any().controlled_by(PlayerRel::You),
                    recipient: RecipientFilter::object(
                        ObjFilter::typed(CardType::Creature).controlled_by(PlayerRel::Opponent),
                    ),
                    combat: Some(false),
                },
                Action::ReplaceWith {
                    events: vec![Template::PutCounters {
                        on: RecipientExpr::EventRecipient,
                        counter: "-1/-1".into(),
                        amount: AmountExpr::EventAmount,
                    }],
                },
            ),
        )],
        "Spelunking" => vec![e(
            "untapped",
            st(
                id(),
                Pattern::enters(ObjFilter::typed(CardType::Land).controlled_by(PlayerRel::You)),
                Action::EnterTapped { tapped: false },
            ),
        )],
        "Essence of the Wild" => vec![e(
            "",
            st(
                id(),
                Pattern::enters(you_creature.clone()),
                Action::EnterAsCopy {
                    tapped: false,
                    of: ObjFilter::is(src),
                    optional: false,
                    add_types: vec![],
                },
            ),
        )],
        "Land Equilibrium" => vec![e(
            "",
            st(
                id(),
                Pattern::ZoneChange {
                    object_in_from_zone: false,
                    object: ObjFilter::typed(CardType::Land),
                    from: vec![],
                    to: vec![Zone::Battlefield],
                    causes: vec![],
                    by: Some(PlayerRel::Opponent),
                },
                Action::After {
                    events: vec![Template::Sacrifice {
                        player: PlayerExpr::Mover,
                        filter: ObjFilter::typed(CardType::Land),
                        count: Some(1),
                    }],
                },
            )
            .when(Condition::MoverControlsAtLeastAsManyAsYou {
                filter: ObjFilter::typed(CardType::Land),
            }),
        )],
        "Laboratory Maniac" => vec![e(
            "",
            st(
                id(),
                Pattern::Draw {
                    player: PlayerRel::You,
                    except_first_in_own_draw_step: false,
                },
                Action::ReplaceWith {
                    events: vec![Template::WinGame {
                        player: PlayerExpr::You,
                    }],
                },
            )
            .when(Condition::YourLibraryEmpty),
        )],
        "Notion Thief" => vec![e(
            "",
            st(
                id(),
                Pattern::Draw {
                    player: PlayerRel::Opponent,
                    except_first_in_own_draw_step: true,
                },
                Action::ReplaceWith {
                    events: vec![Template::Draw {
                        player: PlayerExpr::You,
                        count: AmountExpr::Fixed(1),
                    }],
                },
            ),
        )],
        "Underrealm Lich" => vec![e(
            "draw",
            st(
                id(),
                Pattern::Draw {
                    player: PlayerRel::You,
                    except_first_in_own_draw_step: false,
                },
                Action::ReplaceWith {
                    events: vec![Template::LookAtTopPutOneInHand {
                        player: PlayerExpr::You,
                        count: 3,
                    }],
                },
            ),
        )],
        "Thought Reflection" => vec![e(
            "",
            st(
                id(),
                Pattern::Draw {
                    player: PlayerRel::You,
                    except_first_in_own_draw_step: false,
                },
                Action::ReplaceWith {
                    events: vec![Template::Draw {
                        player: PlayerExpr::You,
                        count: AmountExpr::Fixed(2),
                    }],
                },
            ),
        )],
        "Progenitus" => vec![e(
            "graveyard",
            Effect {
                origin: Origin::Static {
                    self_only: true,
                    zones: vec![
                        Zone::Battlefield,
                        Zone::Library,
                        Zone::Hand,
                        Zone::Graveyard,
                        Zone::Stack,
                        Zone::Exile,
                        Zone::Command,
                    ],
                },
                ..st(
                    id(),
                    Pattern::to_graveyard(ObjFilter::this()),
                    Action::ChangeDestination {
                        counters: Default::default(),
                        to: Zone::Library,
                    },
                )
            },
        )],
        "Solemnity" => vec![
            restr(
                "players",
                id(),
                Pattern::counters(RecipientFilter::player(PlayerRel::Any), None),
            ),
            restr(
                "artifacts",
                id(),
                Pattern::counters(
                    RecipientFilter::object(ObjFilter {
                        types: vec![
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                        ],
                        zone: Some(Zone::Battlefield),
                        ..Default::default()
                    }),
                    None,
                ),
            ),
        ],
        "Melira, Sylvok Outcast" => vec![
            restr(
                "poison",
                id(),
                Pattern::counters(RecipientFilter::player(PlayerRel::You), Some("poison")),
            ),
            restr(
                "-1/-1",
                id(),
                Pattern::counters(RecipientFilter::object(you_creature.clone()), Some("-1/-1")),
            ),
        ],
        // ---- the entering object's own abilities ----
        "Clone" => vec![e(
            "copy",
            selfab(
                id(),
                Action::EnterAsCopy {
                    tapped: false,
                    of: ObjFilter::typed(CardType::Creature),
                    optional: true,
                    add_types: vec![],
                },
            ),
        )],
        "Phyrexian Metamorph" => vec![e(
            "copy",
            selfab(
                id(),
                Action::EnterAsCopy {
                    tapped: false,
                    of: ObjFilter::any().types(&[CardType::Artifact, CardType::Creature]),
                    optional: true,
                    add_types: vec![CardType::Artifact],
                },
            ),
        )],
        "Balduvian Trading Post"
        | "Heart of Yavimaya"
        | "Kjeldoran Outpost"
        | "Lake of the Dead"
        | "Soldevi Excavations" => {
            // "Sacrifice a Forest", "sacrifice an untapped Island".
            let land = |subtype: &str| ObjFilter::any().subtype(subtype);
            let (hint, filter) = match name {
                "Balduvian Trading Post" => ("untapped mountain", land("Mountain").tapped(false)),
                "Heart of Yavimaya" => ("sacrifice a forest", land("Forest")),
                "Kjeldoran Outpost" => ("sacrifice a plains", land("Plains")),
                "Lake of the Dead" => ("sacrifice a swamp instead", land("Swamp")),
                _ => ("untapped island", land("Island").tapped(false)),
            };
            vec![e(
                hint,
                if_you_do(
                    id(),
                    false,
                    Template::Sacrifice {
                        player: PlayerExpr::You,
                        filter,
                        count: Some(1),
                    },
                ),
            )]
        }
        "Lotus Vale" | "Scorched Ruins" => vec![e(
            "sacrifice two",
            if_you_do(
                id(),
                false,
                Template::Sacrifice {
                    player: PlayerExpr::You,
                    filter: ObjFilter::typed(CardType::Land).tapped(false),
                    count: Some(2),
                },
            ),
        )],
        "Mox Diamond" => vec![e(
            "discard",
            if_you_do(
                id(),
                true,
                Template::Discard {
                    player: PlayerExpr::You,
                    filter: ObjFilter::typed(CardType::Land),
                    count: 1,
                },
            ),
        )],
        "Sheltered Valley" => vec![e(
            "sacrifice each other",
            selfab(
                id(),
                Action::Before {
                    events: vec![Template::Sacrifice {
                        player: PlayerExpr::You,
                        filter: ObjFilter::any().named("Sheltered Valley").other(),
                        count: None,
                    }],
                },
            ),
        )],
        "Breeding Pool" => vec![e(
            "2 life",
            selfab(
                id(),
                Action::EnterOptionalCost {
                    cost: vec![Template::PayLife {
                        player: PlayerExpr::You,
                        amount: AmountExpr::Fixed(2),
                    }],
                },
            ),
        )],
        "Stuffy Doll" => vec![e(
            "choose a player",
            selfab(
                id(),
                Action::EnterChoose {
                    label: "player".into(),
                    options: ChoiceSet::Player,
                },
            ),
        )],
        "Black Vise" => vec![e(
            "opponent",
            selfab(
                id(),
                Action::EnterChoose {
                    label: "opponent".into(),
                    options: ChoiceSet::Opponent,
                },
            ),
        )],
        "Thunder-Thrash Elder" => vec![e(
            "devour 3",
            selfab(
                id(),
                Action::EnterMoveChosen {
                    filter: ObjFilter::typed(CardType::Creature).controlled_by(PlayerRel::You),
                    from: Zone::Battlefield,
                    to: Zone::Graveyard,
                    cause: Cause::Sacrifice,
                    min: 0,
                    max: None,
                    counters_each: Some(("+1/+1".into(), 3)),
                },
            ),
        )],
        _ => return None,
    };
    Some(v)
}

/// The corpus: cards whose effects are translated.
pub const CORPUS: &[&str] = &[
    "Rest in Peace",
    "Leyline of the Void",
    "Anafenza, the Foremost",
    "Kalitas, Traitor of Ghet",
    "Containment Priest",
    "Doubling Season",
    "Hardened Scales",
    "Vizier of Remedies",
    "Furnace of Rath",
    "Torbran, Thane of Red Fell",
    "Gisela, Blade of Goldnight",
    "Worship",
    "Fortune Thief",
    "Pariah",
    "Soul-Scar Mage",
    "Spelunking",
    "Essence of the Wild",
    "Land Equilibrium",
    "Laboratory Maniac",
    "Notion Thief",
    "Underrealm Lich",
    "Thought Reflection",
    "Progenitus",
    "Solemnity",
    "Melira, Sylvok Outcast",
    "Clone",
    "Phyrexian Metamorph",
    "Balduvian Trading Post",
    "Heart of Yavimaya",
    "Kjeldoran Outpost",
    "Lake of the Dead",
    "Lotus Vale",
    "Mox Diamond",
    "Scorched Ruins",
    "Sheltered Valley",
    "Soldevi Excavations",
    "Breeding Pool",
    "Stuffy Doll",
    "Black Vise",
    "Thunder-Thrash Elder",
    // Resolved effects (translated from the instance, see `translate`).
    "Fog",
    "Circle of Protection: Red",
    "Mending Hands",
    "Words of Wind",
    "Words of War",
    "Words of Waste",
    "Words of Wilding",
    "Words of Worship",
];

pub fn is_corpus(name: &str) -> bool {
    CORPUS.contains(&name)
}
