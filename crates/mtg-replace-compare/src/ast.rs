//! Translation of our replacement and prevention effects into the reference's by the
//! shape of their definition (`ReplacementDef`, the ability language of `ability.rs`),
//! not card by card: the event it watches (a zone change, damage, a draw, life, counters,
//! tokens, a destruction, a loss of the game, a step beginning) with its filters, and what
//! it does (another destination, how a permanent enters, prevention, a multiplied or
//! increased amount, regeneration, a life floor, instructions instead of the event or
//! after it). A definition with any part outside that vocabulary isn't translated (`None`)
//! and its group is skipped as before, under its source's name.
//!
//! The corpus (`corpus.rs`) still translates the cards whose effects need more (entering
//! costs, "as enters" choices, conditions); this module covers the rest.

use mtg_engine::ability::{
    self as ab, ChoiceKind, Destination, Effect as AEffect, Filter, PlayerFilter, PlayerRef,
    ReplacementAction, ReplacementDef, ReplacementEvent, Sel, StepKind, Value, ZoneKind,
};
use mtg_engine::procedures::Procedure;
use mtg_engine::types::{CardType as ACardType, Color as AColor};
use mtg_replace_ref::{
    Action, AmountExpr, CardType, Chars, ChoiceSet, Color, Effect, EffectId, ObjExpr, ObjFilter,
    Origin, Pattern, PlayerExpr, PlayerRel, PlayersExpr, PreventAmount, RecipientExpr,
    RecipientFilter, Step, Template, TokenSpec, Zone,
};

/// What a definition is translated against.
#[derive(Clone, Copy, Debug)]
pub struct Cx {
    /// The effect's source.
    pub src: u32,
    /// The object the source is attached to ("enchanted creature"), and its controller.
    pub attached: Option<(u32, u32)>,
    /// Whether an instruction to transform the source would, if known: the reference has no
    /// transforming, so what depends on it is said here.
    pub can_transform: Option<bool>,
}

/// Where the effect comes from.
#[derive(Clone, Copy, Debug)]
pub enum From<'a> {
    /// A static ability of a permanent (or of a permanent as it enters, for its own
    /// "this permanent ..." abilities).
    Static,
    /// A resolved spell's or ability's effect, with its remaining uses and shield.
    Instance {
        uses: Option<u32>,
        remaining: Option<u32>,
        /// The objects the effect was locked to as it was created ("regenerate target
        /// creature": the event's object, or the damage's or counters' recipient, must be
        /// one of them).
        locked: Option<&'a [u32]>,
    },
}

pub fn card_type(t: ACardType) -> Option<CardType> {
    Some(match t {
        ACardType::Artifact => CardType::Artifact,
        ACardType::Battle => CardType::Battle,
        ACardType::Creature => CardType::Creature,
        ACardType::Enchantment => CardType::Enchantment,
        ACardType::Instant => CardType::Instant,
        ACardType::Kindred => CardType::Kindred,
        ACardType::Land => CardType::Land,
        ACardType::Planeswalker => CardType::Planeswalker,
        ACardType::Sorcery => CardType::Sorcery,
        _ => return None,
    })
}

fn color(c: AColor) -> Color {
    match c {
        AColor::White => Color::White,
        AColor::Blue => Color::Blue,
        AColor::Black => Color::Black,
        AColor::Red => Color::Red,
        AColor::Green => Color::Green,
    }
}

pub fn zone(z: ZoneKind) -> Option<Zone> {
    Some(match z {
        ZoneKind::Library => Zone::Library,
        ZoneKind::Hand => Zone::Hand,
        ZoneKind::Battlefield => Zone::Battlefield,
        ZoneKind::Graveyard => Zone::Graveyard,
        ZoneKind::Stack => Zone::Stack,
        ZoneKind::Exile => Zone::Exile,
        ZoneKind::Command => Zone::Command,
        _ => return None,
    })
}

/// "You", "an opponent", "a player".
pub fn player_filter(p: &PlayerFilter) -> Option<PlayerRel> {
    Some(match p {
        PlayerFilter::Any => PlayerRel::Any,
        PlayerFilter::You | PlayerFilter::Controller => PlayerRel::You,
        // (Without teams, "a player other than you" is an opponent.)
        PlayerFilter::Opponent | PlayerFilter::NotYou => PlayerRel::Opponent,
        PlayerFilter::Is(p) => PlayerRel::Is(p.0 as u32),
        _ => return None,
    })
}

fn player_rel(p: &ab::PlayerRel) -> Option<PlayerRel> {
    Some(match p {
        ab::PlayerRel::You => PlayerRel::You,
        ab::PlayerRel::Opponent | ab::PlayerRel::NotYou => PlayerRel::Opponent,
        ab::PlayerRel::Any => PlayerRel::Any,
        _ => return None,
    })
}

/// Adds `b`'s constraints to `a`; `None` when the two can't be said in one filter (two
/// different card types, "artifact creature", say: the reference's lists are "any of").
fn merge(a: &mut ObjFilter, b: ObjFilter) -> Option<()> {
    fn one<T: PartialEq + Clone>(a: &mut Vec<T>, b: Vec<T>) -> Option<()> {
        if b.is_empty() {
            return Some(());
        }
        if a.is_empty() || *a == b {
            *a = b;
            return Some(());
        }
        None
    }
    fn opt<T: PartialEq>(a: &mut Option<T>, b: Option<T>) -> Option<()> {
        match (a.as_ref(), b) {
            (_, None) => Some(()),
            (None, Some(x)) => {
                *a = Some(x);
                Some(())
            }
            (Some(x), Some(y)) => (*x == y).then_some(()),
        }
    }
    one(&mut a.types, b.types)?;
    a.not_types.extend(b.not_types);
    a.not_subtypes.extend(b.not_subtypes);
    one(&mut a.colors, b.colors)?;
    one(&mut a.subtypes, b.subtypes)?;
    opt(&mut a.name, b.name)?;
    opt(&mut a.token, b.token)?;
    opt(&mut a.controller, b.controller)?;
    opt(&mut a.owner, b.owner)?;
    opt(&mut a.is, b.is)?;
    a.not_is.extend(b.not_is);
    a.this |= b.this;
    a.other |= b.other;
    opt(&mut a.cast, b.cast)?;
    opt(&mut a.tapped, b.tapped)?;
    opt(&mut a.zone, b.zone)?;
    opt(&mut a.has_counter, b.has_counter)?;
    Some(())
}

/// An object filter. `entering`: the filter is about a permanent entering the battlefield
/// ("a permanent" is then no constraint; elsewhere it's an object on the battlefield).
pub fn filter(f: &Filter, cx: &Cx, entering: bool) -> Option<ObjFilter> {
    let mut o = ObjFilter::any();
    match f {
        Filter::Any => {}
        Filter::And(v) => {
            for x in v {
                merge(&mut o, filter(x, cx, entering)?)?;
            }
        }
        // "A permanent your team controls" (Pir, Imaginative Rascal; CR 102.4): yours, in a game
        // without teams (`translate` leaves the effect out of one with them).
        Filter::Or(v)
            if matches!(
                v.as_slice(),
                [
                    Filter::ControlledBy(ab::PlayerRel::You),
                    Filter::ControlledBy(ab::PlayerRel::Teammate)
                ]
            ) =>
        {
            o.controller = Some(PlayerRel::You);
        }
        // "A card or token" (Festival of Embers): anything but a copy of a spell.
        Filter::Or(v) if matches!(v.as_slice(), [Filter::Card, Filter::Token]) => {
            o = crate::translate::card_or_token();
        }
        Filter::Or(v) => {
            // Only a list of card types, of subtypes or of colors.
            let parts: Vec<ObjFilter> = v
                .iter()
                .map(|x| filter(x, cx, entering))
                .collect::<Option<_>>()?;
            let only = |p: &ObjFilter, f: fn(&ObjFilter) -> bool| {
                let mut q = p.clone();
                q.types.clear();
                q.subtypes.clear();
                q.colors.clear();
                q == ObjFilter::any() && f(p)
            };
            if parts.iter().all(|p| {
                only(p, |p| {
                    p.types.len() == 1 && p.subtypes.is_empty() && p.colors.is_empty()
                })
            }) {
                o.types = parts.iter().flat_map(|p| p.types.clone()).collect();
            } else if parts.iter().all(|p| {
                only(p, |p| {
                    p.subtypes.len() == 1 && p.types.is_empty() && p.colors.is_empty()
                })
            }) {
                o.subtypes = parts.iter().flat_map(|p| p.subtypes.clone()).collect();
            } else if parts.iter().all(|p| {
                only(p, |p| {
                    p.colors.len() == 1 && p.types.is_empty() && p.subtypes.is_empty()
                })
            }) {
                o.colors = parts.iter().flat_map(|p| p.colors.clone()).collect();
            } else {
                return None;
            }
        }
        Filter::Not(inner) => match inner.as_ref() {
            Filter::Type(t) => o.not_types.push(card_type(*t)?),
            Filter::Token => o.token = Some(false),
            Filter::Card => o.token = Some(true),
            Filter::Source => o.other = true,
            // "non-Human" (reference: `not_subtypes`).
            Filter::Subtype(t) => o.not_subtypes.push(t.to_string()),
            _ => return None,
        },
        Filter::Type(t) => o.types.push(card_type(*t)?),
        Filter::Subtype(s) => o.subtypes.push(s.to_string()),
        Filter::Color(c) => o.colors.push(color(*c)),
        Filter::Token => o.token = Some(true),
        Filter::Card => o.token = Some(false),
        Filter::ControlledBy(p) => o.controller = Some(player_rel(p)?),
        Filter::OwnedBy(p) => o.owner = Some(player_rel(p)?),
        Filter::Source => o.this = true,
        Filter::Other => o.other = true,
        Filter::Permanent => {
            if !entering {
                o.zone = Some(Zone::Battlefield);
            }
        }
        Filter::Tapped => o.tapped = Some(true),
        Filter::Untapped => o.tapped = Some(false),
        Filter::Named(n) => o.name = Some(n.to_string()),
        Filter::HasCounter(Some(k)) => o.has_counter = Some(k.to_string()),
        Filter::InZone(z) => o.zone = Some(zone(*z)?),
        // A card or a copy on the stack (CR 112.1); the source of an ability's damage is
        // never the ability (CR 113.7).
        Filter::Spell => o.zone = Some(Zone::Stack),
        Filter::In(sel) => match sel.as_ref() {
            Sel::This => o.this = true,
            Sel::AttachedTo => o.is = Some(cx.attached?.0),
            _ => return None,
        },
        Filter::Objects(ids) if ids.len() == 1 => o.is = Some(ids[0].0),
        // "Enchanted creature" (as `In(AttachedTo)`).
        Filter::AttachedToSource => o.is = Some(cx.attached?.0),
        _ => return None,
    }
    Some(o)
}

/// Whether the filter is "this permanent" alone.
fn is_source(f: &Filter) -> bool {
    match f {
        Filter::Source => true,
        Filter::In(s) => matches!(s.as_ref(), Sel::This),
        Filter::And(v) => {
            v.iter().any(is_source)
                && v.iter()
                    .all(|x| is_source(x) || matches!(x, Filter::Permanent | Filter::Type(_)))
        }
        _ => false,
    }
}

fn recipient(
    players: &Option<PlayerFilter>,
    objects: &Option<Filter>,
    cx: &Cx,
) -> Option<RecipientFilter> {
    if players.is_none() && objects.is_none() {
        return Some(RecipientFilter::any());
    }
    Some(RecipientFilter {
        player: match players {
            Some(p) => Some(player_filter(p)?),
            None => None,
        },
        object: match objects {
            Some(f) => Some(filter(f, cx, false)?),
            None => None,
        },
    })
}

/// What counters are put on: a player, or a permanent ("a creature" is one on the battlefield,
/// CR 109.2, not a suspended creature card). One entering with counters (CR 122.6) is taken as it
/// would exist there (CR 614.12).
fn counters_on(
    players: &Option<PlayerFilter>,
    objects: &Option<Filter>,
    cx: &Cx,
) -> Option<RecipientFilter> {
    let mut on = recipient(players, objects, cx)?;
    if let Some(o) = &mut on.object {
        o.zone.get_or_insert(Zone::Battlefield);
    }
    Some(on)
}

/// The events a definition watches, and whether it affects only its own object ("this
/// permanent ...", which also applies as that permanent enters, CR 614.12).
pub fn pattern(e: &ReplacementEvent, cx: &Cx) -> Option<(Pattern, bool)> {
    let zones = |z: &Option<ZoneKind>| -> Option<Vec<Zone>> {
        Some(match z {
            Some(z) => vec![zone(*z)?],
            None => vec![],
        })
    };
    Some(match e {
        ReplacementEvent::EntersBattlefield(f) => {
            (Pattern::enters(filter(f, cx, true)?), is_source(f))
        }
        ReplacementEvent::ZoneChange {
            filter: f,
            from,
            to,
        } => {
            let entering = *to == Some(ZoneKind::Battlefield);
            (
                Pattern::ZoneChange {
                    object_in_from_zone: false,
                    object: filter(f, cx, entering)?,
                    from: zones(from)?,
                    to: zones(to)?,
                    causes: vec![],
                    by: None,
                },
                is_source(f),
            )
        }
        ReplacementEvent::Dies(f) => (Pattern::dies(filter(f, cx, false)?), is_source(f)),
        // "If a player would discard this card" (madness, CR 702.35a): a card put from a
        // hand into a graveyard by a discard, wherever it would go.
        ReplacementEvent::Discard(p, f) => (
            Pattern::ZoneChange {
                object_in_from_zone: false,
                object: filter(f, cx, false)?,
                from: vec![Zone::Hand],
                to: vec![],
                causes: vec![mtg_replace_ref::Cause::Discard],
                by: match p {
                    PlayerFilter::Any => None,
                    p => Some(player_filter(p)?),
                },
            },
            is_source(f),
        ),
        ReplacementEvent::Draw(p) => (
            Pattern::Draw {
                player: player_filter(p)?,
                except_first_in_own_draw_step: false,
            },
            false,
        ),
        ReplacementEvent::Damage {
            source,
            to_players,
            to_objects,
            combat_only,
        } => (
            Pattern::Damage {
                source: filter(source, cx, false)?,
                recipient: recipient(to_players, to_objects, cx)?,
                combat: combat_only.then_some(true),
            },
            false,
        ),
        ReplacementEvent::NoncombatDamage {
            source,
            to_players,
            to_objects,
        } => (
            Pattern::Damage {
                source: filter(source, cx, false)?,
                recipient: recipient(to_players, to_objects, cx)?,
                combat: Some(false),
            },
            false,
        ),
        ReplacementEvent::GainLife(p) => (
            Pattern::GainLife {
                player: player_filter(p)?,
            },
            false,
        ),
        ReplacementEvent::LoseLife(p) => (
            Pattern::LoseLife {
                player: player_filter(p)?,
                from_damage: None,
            },
            false,
        ),
        ReplacementEvent::LifeLossFromDamage(p) => (
            Pattern::LoseLife {
                player: player_filter(p)?,
                from_damage: Some(true),
            },
            false,
        ),
        ReplacementEvent::PutCounters {
            on_objects,
            on_players,
            kind,
        } => (
            Pattern::PutCounters {
                by: None,
                on: counters_on(on_players, on_objects, cx)?,
                counter: kind.as_ref().map(|k| k.to_string()),
                effect_only: false,
            },
            false,
        ),
        ReplacementEvent::PutCountersMatching {
            on_objects,
            on_players,
            kind,
            by,
            effect_only,
        } => (
            Pattern::PutCounters {
                // (Who puts them, CR 122.6a: Vorinclex's ruling.)
                by: match by {
                    Some(p) => Some(player_rel(p)?),
                    None => None,
                },
                on: counters_on(on_players, on_objects, cx)?,
                counter: kind.as_ref().map(|k| k.to_string()),
                effect_only: *effect_only,
            },
            false,
        ),
        // "If you would put one or more counters on a permanent or player" (Vorinclex): a
        // suspended card in exile is neither (CR 110.1).
        ReplacementEvent::PutCountersBy { by, kind } => (
            Pattern::PutCounters {
                by: Some(player_rel(by)?),
                on: RecipientFilter::either(
                    PlayerRel::Any,
                    ObjFilter {
                        zone: Some(Zone::Battlefield),
                        ..ObjFilter::any()
                    },
                ),
                counter: kind.as_ref().map(|k| k.to_string()),
                effect_only: false,
            },
            false,
        ),
        // The reference tells no creator from the player under whose control the tokens are
        // created: they're the same but for Crafty Cutpurse, whose effect isn't translated.
        ReplacementEvent::CreateTokens(p)
        | ReplacementEvent::TokensCreatedBy {
            who: p,
            tokens: Filter::Any,
        } => (
            Pattern::CreateTokens {
                controller: player_filter(p)?,
                effect_only: false,
            },
            false,
        ),
        // "If an effect would create one or more tokens under your control" (CR 614.16).
        ReplacementEvent::CreateTokensByEffect(p) => (
            Pattern::CreateTokens {
                controller: player_filter(p)?,
                effect_only: true,
            },
            false,
        ),
        // "If your life total would be reduced to 0 or less" (Enduring Angel).
        ReplacementEvent::LifeReducedTo { who, to } => (
            Pattern::LifeReduced {
                player: player_filter(who)?,
                to: i64::from(*to),
            },
            false,
        ),
        // "If an opponent would mill one or more cards" (The Water Crystal).
        ReplacementEvent::Action {
            kind: ab::ReplaceableAction::Mill,
            who,
            objects: None,
        } => (
            Pattern::Mill {
                player: player_filter(who)?,
            },
            false,
        ),
        ReplacementEvent::Destroy(f) => (Pattern::destroyed(filter(f, cx, false)?), is_source(f)),
        ReplacementEvent::LoseGame(p) => (
            Pattern::LoseGame {
                player: player_filter(p)?,
            },
            false,
        ),
        ReplacementEvent::SkipStep { step, whose } => {
            let player = player_rel(whose)?;
            match step {
                StepKind::Untap => (
                    Pattern::BeginStep {
                        player,
                        step: Step::Untap,
                    },
                    false,
                ),
                StepKind::Upkeep => (
                    Pattern::BeginStep {
                        player,
                        step: Step::Upkeep,
                    },
                    false,
                ),
                StepKind::Draw => (
                    Pattern::BeginStep {
                        player,
                        step: Step::Draw,
                    },
                    false,
                ),
                StepKind::Turn => (Pattern::BeginTurn { player }, false),
                _ => return None,
            }
        }
        _ => return None,
    })
}

fn fixed(v: &Value) -> Option<u32> {
    v.as_const().and_then(|n| u32::try_from(n).ok())
}

/// "It": the object the replaced event is about.
fn is_event_object(s: &Sel) -> bool {
    matches!(s, Sel::TriggerObject | Sel::TriggerLki)
}

/// The instructions an effect performs instead of (or after) the event, `damage` or another,
/// in order.
pub fn templates(e: &AEffect, damage: bool) -> Option<Vec<Template>> {
    let mut env = Env {
        you: PlayerExpr::You,
        vars: vec![],
        damage,
    };
    env.templates(e)
}

/// What the instructions' words refer to: "you" (the effect's controller, or the event's
/// player inside "that player [does ...]"), and the numbers stored earlier ("that many").
struct Env {
    you: PlayerExpr,
    vars: Vec<(ab::Var, AmountExpr)>,
    /// The event is damage: "that creature" is the one it would be dealt to.
    damage: bool,
}

impl Env {
    fn player(&self, p: &PlayerRef) -> Option<PlayerExpr> {
        Some(match p {
            PlayerRef::You => self.you,
            PlayerRef::TriggerPlayer => PlayerExpr::EventPlayer,
            PlayerRef::Player(p) => PlayerExpr::Is(p.0 as u32),
            _ => return None,
        })
    }

    fn amount(&self, v: &Value) -> Option<AmountExpr> {
        Some(match v {
            Value::EventAmount => AmountExpr::EventAmount,
            // "Prevent that damage. Each opponent mills that many cards": the damage, whether or
            // not it could be prevented (CR 615.12).
            Value::Var(mtg_engine::prevention::THAT_DAMAGE) if self.damage => {
                AmountExpr::EventDamage
            }
            Value::Var(x) => self.vars.iter().find(|(k, _)| k == x)?.1,
            _ => AmountExpr::Fixed(fixed(v)?),
        })
    }

    fn templates(&mut self, e: &AEffect) -> Option<Vec<Template>> {
        Some(match e {
            AEffect::Noop => vec![],
            AEffect::Seq(v) => {
                let mut out = vec![];
                for x in v {
                    out.extend(self.templates(x)?);
                }
                out
            }
            AEffect::StoreValue { var, value } => {
                let a = self.amount(value)?;
                self.vars.push((*var, a));
                vec![]
            }
            // "That player [does ...]": "you" in it is the event's player.
            AEffect::AsPlayer {
                who: PlayerRef::TriggerPlayer,
                effect,
            } => {
                let outer = std::mem::replace(&mut self.you, PlayerExpr::EventPlayer);
                let out = self.templates(effect);
                self.you = outer;
                out?
            }
            AEffect::Draw { who, n } => vec![Template::Draw {
                player: self.player(who)?,
                count: self.amount(n)?,
            }],
            AEffect::GainLife { who, n } => vec![Template::GainLife {
                player: self.player(who)?,
                amount: self.amount(n)?,
            }],
            AEffect::LoseLife { who, n } => vec![Template::LoseLife {
                player: self.player(who)?,
                amount: self.amount(n)?,
            }],
            // "Each opponent mills that many cards" (The Mindskinner).
            AEffect::Mill {
                who: PlayerRef::EachOpponent,
                n,
            } if matches!(self.you, PlayerExpr::You) => vec![Template::ForEach {
                players: PlayersExpr::EachOpponent,
                template: Box::new(Template::Mill {
                    player: PlayerExpr::Each,
                    count: self.amount(n)?,
                }),
            }],
            AEffect::Mill { who, n } => vec![Template::Mill {
                player: self.player(who)?,
                count: self.amount(n)?,
            }],
            // "For each 1 damage prevented this way, create a 3/1 red Elemental Shaman creature
            // token with haste." (Hostility): that many tokens.
            AEffect::Repeat { times, effect } if creates_one(effect) => {
                let count = self.amount(times)?;
                let mut out = self.templates(effect)?;
                let [Template::CreateTokens { count: n, .. }] = out.as_mut_slice() else {
                    return None;
                };
                *n = count;
                out
            }
            AEffect::Exile {
                what,
                face_down: false,
                ..
            } if is_event_object(what) => vec![Template::MoveEventObject { to: Zone::Exile }],
            AEffect::Exile {
                what: Sel::TopOfLibrary(p, n),
                face_down: false,
                ..
            } => vec![Template::ExileTop {
                player: self.player(p)?,
                count: self.amount(n)?,
            }],
            AEffect::Move { what, to } if is_event_object(what) && simple(to) => {
                vec![Template::MoveEventObject { to: zone(to.zone)? }]
            }
            AEffect::RemoveCounters {
                what: Sel::This,
                kind: Some(k),
                n,
            } => vec![Template::RemoveCounters {
                on: RecipientExpr::Object(ObjExpr::Source),
                counter: k.to_string(),
                amount: self.amount(n)?,
            }],
            AEffect::AddCounters {
                what: Sel::This,
                kind,
                n,
            } => vec![Template::PutCounters {
                on: RecipientExpr::Object(ObjExpr::Source),
                counter: kind.to_string(),
                amount: self.amount(n)?,
            }],
            AEffect::AddCounters { what, kind, n } if self.damage && is_event_object(what) => {
                vec![Template::PutCounters {
                    on: RecipientExpr::EventRecipient,
                    counter: kind.to_string(),
                    amount: self.amount(n)?,
                }]
            }
            // Umbra armor (CR 702.89a): "instead remove all damage marked on it and destroy
            // this Aura".
            AEffect::Custom(c) if c.as_str() == mtg_engine::kw::umbra_armor::REMOVE_DAMAGE => {
                vec![Template::RemoveAllDamage {
                    object: ObjExpr::EventObject,
                }]
            }
            AEffect::Destroy {
                what: Sel::This,
                no_regen: false,
            } => vec![Template::Destroy {
                object: ObjExpr::Source,
            }],
            // "Sacrifice a creature" (the player chooses).
            AEffect::Sacrifice {
                who,
                filter: f,
                count,
            } => vec![Template::Sacrifice {
                player: self.player(who)?,
                filter: filter(
                    f,
                    &Cx {
                        src: 0,
                        attached: None,
                        can_transform: None,
                    },
                    false,
                )
                .filter(|o| !o.this && !o.other && o.is.is_none())?,
                count: Some(fixed(count)?),
            }],
            AEffect::SetLife { who, n } => vec![Template::SetLife {
                player: self.player(who)?,
                amount: self.amount(n)?,
            }],
            // "Shuffle your hand, your graveyard, and all permanents you own into your
            // library": every object its player owns in those zones.
            AEffect::ShuffleIntoLibrary {
                what,
                library: PlayerRef::You,
            } => vec![Template::MoveAll {
                player: self.you,
                zones: owned_zones(what)?,
                to: Zone::Library,
            }],
            AEffect::CreateToken {
                spec,
                count,
                controller,
                tapped: false,
                attacking: false,
            } if only_keywords(spec) => vec![Template::CreateTokens {
                controller: self.player(controller)?,
                count: self.amount(count)?,
                token: token_spec(spec)?,
            }],
            _ => return None,
        })
    }
}

/// Whether `e` creates one token.
fn creates_one(e: &AEffect) -> bool {
    matches!(e, AEffect::CreateToken { count, .. } if fixed(count) == Some(1))
}

/// Whether a token has no abilities but keywords (the reference is told those it looks at,
/// [`token_spec`]).
fn only_keywords(s: &ab::TokenSpec) -> bool {
    s.abilities
        .iter()
        .all(|a| matches!(a.kind, ab::AbilityKind::Keyword(_)))
}

/// What Enduring Angel's effect does instead: "transform this creature and your life total
/// becomes 3. Then if this creature didn't transform this way, you lose the game." The
/// reference has no transforming (no event, and it doesn't look at what the permanent is
/// afterwards), so the last sentence is there if the permanent can't.
fn life_becomes(e: &AEffect, cx: &Cx) -> Option<Vec<Template>> {
    let AEffect::Seq(v) = e else { return None };
    let [AEffect::Transform { what: Sel::This }, life @ AEffect::SetLife { .. }, AEffect::If {
        cond: ab::Condition::Not(c),
        then,
        otherwise,
    }] = v.as_slice()
    else {
        return None;
    };
    let transformed = matches!(c.as_ref(), ab::Condition::SelMatches(Sel::This, Filter::In(s))
        if matches!(s.as_ref(), Sel::Var(mtg_engine::transform_rules::TRANSFORMED_THIS_WAY)));
    let loses = matches!(
        then.as_ref(),
        AEffect::LoseGame {
            who: PlayerRef::You
        }
    );
    if !transformed || !loses || !matches!(otherwise.as_ref(), AEffect::Noop) {
        return None;
    }
    let mut out = templates(life, false)?;
    if !cx.can_transform? {
        out.push(Template::LoseGame {
            player: PlayerExpr::You,
        });
    }
    Some(out)
}

/// The zones of "[all the cards in] your hand, your graveyard, all permanents you own":
/// a union of "every object you own in [a zone]" (`None` for anything else).
fn owned_zones(s: &Sel) -> Option<Vec<Zone>> {
    let one = |f: &Filter| -> Option<Zone> {
        let Filter::And(v) = f else { return None };
        let mut z = None;
        let mut owned = false;
        for x in v {
            match x {
                Filter::OwnedBy(ab::PlayerRel::You) => owned = true,
                Filter::InZone(k) => z = Some(zone(*k)?),
                Filter::Permanent => z = Some(Zone::Battlefield),
                _ => return None,
            }
        }
        z.filter(|_| owned)
    };
    match s {
        Sel::All(f) => Some(vec![one(f)?]),
        Sel::Union(v) => {
            let mut out = vec![];
            for x in v {
                out.extend(owned_zones(x)?);
            }
            Some(out)
        }
        _ => None,
    }
}

fn token_spec(s: &ab::TokenSpec) -> Option<TokenSpec> {
    let keywords = || {
        s.abilities.iter().filter_map(|a| match &a.kind {
            ab::AbilityKind::Keyword(k) => Some(k),
            _ => None,
        })
    };
    Some(TokenSpec {
        chars: Chars {
            name: s.name.to_string(),
            types: s
                .card_types
                .iter()
                .map(|t| card_type(*t))
                .collect::<Option<_>>()?,
            subtypes: s.subtypes.iter().map(|t| t.to_string()).collect(),
            colors: s.colors.iter().map(color).collect(),
            keywords: keywords()
                .map(|k| format!("{:?}", k.kind).to_lowercase())
                .collect(),
            toxic: keywords()
                .filter(|k| k.kind == mtg_engine::keywords::KeywordKind::Toxic)
                .filter_map(|k| u32::try_from(k.n?).ok())
                .sum(),
            power: s.power.map(i64::from),
            toughness: s.toughness.map(i64::from),
            ..Default::default()
        },
        ..Default::default()
    })
}

/// A destination the reference can say: a zone (its position in a library, face up), with
/// counters of fixed numbers on the card there (`with_counters`).
fn simple(d: &Destination) -> bool {
    d.zone != ZoneKind::Battlefield
        && !d.face_down
        && with_counters(d).is_some()
        && !d.noted_counters
        && d.attached_to.is_none()
        && d.with_mods.is_empty()
}

/// "Exile it with a void counter on it" (Dauthi Voidwalker): the counters the card has in
/// its new zone, `None` when a number isn't a constant.
fn with_counters(d: &Destination) -> Option<std::collections::BTreeMap<String, u32>> {
    let mut m = std::collections::BTreeMap::new();
    for (k, v) in &d.with_counters {
        *m.entry(k.to_string()).or_insert(0) += fixed(v)?;
    }
    Some(m)
}

/// What the effect does to an event of `pat`.
pub fn action(
    a: &ReplacementAction,
    pat: &Pattern,
    from: From<'_>,
    cx: &Cx,
) -> Option<(Action, Option<u32>)> {
    let damage = matches!(pat, Pattern::Damage { .. });
    let counting = matches!(
        pat,
        Pattern::PutCounters { .. } | Pattern::CreateTokens { .. } | Pattern::Mill { .. }
    ) || matches!(pat, Pattern::ZoneChange { to, .. } if to == &[Zone::Battlefield]);
    let life = matches!(pat, Pattern::GainLife { .. } | Pattern::LoseLife { .. });
    let mut shield = None;
    let act = match a {
        ReplacementAction::EnterTapped if entering(pat) => Action::EnterTapped { tapped: true },
        ReplacementAction::EnterUntapped if entering(pat) => Action::EnterTapped { tapped: false },
        // ("For each kind of counter on ~, ... a counter of that kind": not a kind.)
        ReplacementAction::EnterWithCounters(k, _)
            if k.as_str() == mtg_engine::ability::EACH_KIND_ON_SOURCE =>
        {
            return None
        }
        ReplacementAction::EnterWithCounters(k, v) if entering(pat) => Action::EnterWithCounters {
            counter: k.to_string(),
            amount: fixed(v)?,
        },
        ReplacementAction::EnterUnderControl(PlayerRef::You) if entering(pat) => {
            Action::EnterUnderYourControl
        }
        ReplacementAction::EnterTransformed if entering(pat) => Action::EnterBackFaceUp,
        // ("... enter tapped as a copy ...", Vesuva: tapped only if a copy is chosen; the
        // candidates on the battlefield, or in another zone, "any creature card in a
        // graveyard", Body Double, or one given card, "that card", Dynamic Cloner: the
        // reference's `of.zone` and `of.is`.)
        ReplacementAction::EnterAsCopy {
            filter: f,
            optional,
            tapped,
        } if entering(pat) => Action::EnterAsCopy {
            tapped: *tapped,
            of: filter(
                f,
                &Cx {
                    src: 0,
                    attached: None,
                    can_transform: None,
                },
                false,
            )?,
            optional: *optional,
            add_types: vec![],
        },
        // ("Reveal it and shuffle it into its owner's library instead": the same event,
        // another destination, CR 701.20a.)
        ReplacementAction::MoveInstead(d) | ReplacementAction::RevealAndMoveInstead(d)
            if simple(d) =>
        {
            Action::ChangeDestination {
                counters: with_counters(d)?,
                to: zone(d.zone)?,
            }
        }
        // "... instead. Return it at the beginning of the next end step." / "When you do,
        // ...": what follows is a delayed or reflexive triggered ability (CR 603.7, 603.12),
        // which happens after the event; the event's replacement is the action.
        // (Madness's "When this card is exiled this way, its owner may cast it", CR 702.35a,
        // our engine's custom effect: a triggered ability's.)
        ReplacementAction::Then(inner, e)
            if matches!(
                e.as_ref(),
                AEffect::DelayedTrigger { .. } | AEffect::Reflexive { .. } | AEffect::AtNext { .. }
            ) || matches!(e.as_ref(), AEffect::Custom(c) if c.starts_with("madness_exiled")) =>
        {
            return action(inner, pat, from, cx)
        }
        ReplacementAction::Redirect(sel) if damage => Action::Redirect {
            to: match sel {
                Sel::This => mtg_replace_ref::Target::Object(cx.src),
                Sel::All(Filter::Objects(v)) if v.len() == 1 => {
                    mtg_replace_ref::Target::Object(v[0].0)
                }
                Sel::Players(PlayerRef::Player(p)) => mtg_replace_ref::Target::Player(p.0 as u32),
                // ("All damage that would be dealt to enchanted creature is dealt to its
                // controller instead", Treacherous Link.)
                Sel::Players(PlayerRef::ControllerOf(of)) if matches!(**of, Sel::AttachedTo) => {
                    mtg_replace_ref::Target::Player(cx.attached?.1)
                }
                _ => return None,
            },
        },
        // "The next N damage ... is dealt to [target] instead" (Harm's Way, CR 614.9): a
        // redirection with a remaining amount.
        ReplacementAction::RedirectNext(sel, v) if damage => {
            let From::Instance { remaining, .. } = from else {
                return None;
            };
            shield = Some(remaining.or(fixed(v))?);
            Action::RedirectNext {
                to: match sel {
                    Sel::This => mtg_replace_ref::Target::Object(cx.src),
                    Sel::All(Filter::Objects(v)) if v.len() == 1 => {
                        mtg_replace_ref::Target::Object(v[0].0)
                    }
                    Sel::Players(PlayerRef::Player(p)) => {
                        mtg_replace_ref::Target::Player(p.0 as u32)
                    }
                    _ => return None,
                },
            }
        }
        // "Half that many ..., rounded down" (Vorinclex): that many minus half, rounded up.
        ReplacementAction::Subtract(Value::Div(n, 2, true))
            if counting && matches!(n.as_ref(), Value::EventAmount) =>
        {
            Action::ModifyCount {
                multiply: 1,
                divide: 2,
                add: 0,
            }
        }
        ReplacementAction::Prevent => match pat {
            // (A "can't" effect: `cant_of`.)
            Pattern::PutCounters { .. } => return None,
            Pattern::Damage { .. } => Action::Prevent {
                amount: PreventAmount::All,
                then: vec![],
            },
            Pattern::BeginStep { .. } | Pattern::BeginTurn { .. } => Action::Skip,
            _ => Action::ReplaceWith { events: vec![] },
        },
        ReplacementAction::PreventAmount(v) if damage => match from {
            From::Instance { remaining, .. } => {
                shield = Some(remaining.or(fixed(v))?);
                Action::Prevent {
                    amount: PreventAmount::Shield,
                    then: vec![],
                }
            }
            From::Static => Action::Prevent {
                amount: PreventAmount::Up(fixed(v)?),
                then: vec![],
            },
        },
        ReplacementAction::PreventAndThen(None, e) if damage => Action::Prevent {
            amount: PreventAmount::All,
            then: templates(e, true)?,
        },
        ReplacementAction::Multiply(k) if damage => Action::MultiplyDamage {
            factor: u32::try_from(*k).ok()?,
        },
        ReplacementAction::Multiply(k) if counting => Action::ModifyCount {
            divide: 1,
            multiply: u32::try_from(*k).ok()?,
            add: 0,
        },
        ReplacementAction::Add(v) if damage => Action::AddDamage { amount: fixed(v)? },
        ReplacementAction::Add(v) if counting => Action::ModifyCount {
            divide: 1,
            multiply: 1,
            add: i64::from(fixed(v)?),
        },
        ReplacementAction::Subtract(v) if counting => Action::ModifyCount {
            divide: 1,
            multiply: 1,
            add: -i64::from(fixed(v)?),
        },
        ReplacementAction::Regenerate => Action::Regenerate,
        ReplacementAction::LifeFloor(v) => Action::LifeFloor {
            floor: i64::from(v.as_const()?),
        },
        ReplacementAction::AsEnters(e) if entering(pat) => {
            let mut v = as_enters(e)?;
            if v.len() == 1 {
                v.pop()?
            } else {
                Action::All { actions: v }
            }
        }
        ReplacementAction::Multiply(k) if life => Action::ModifyCount {
            divide: 1,
            multiply: u32::try_from(*k).ok()?,
            add: 0,
        },
        // ("If you would gain life, you gain that much life plus 1 instead.")
        ReplacementAction::Add(v) if life => Action::ModifyCount {
            divide: 1,
            multiply: 1,
            add: i64::from(fixed(v)?),
        },
        ReplacementAction::Instead(e) if matches!(pat, Pattern::LifeReduced { .. }) => {
            Action::ReplaceWith {
                events: life_becomes(e, cx)?,
            }
        }
        ReplacementAction::Instead(e) => Action::ReplaceWith {
            events: templates(e, damage)?,
        },
        ReplacementAction::Also(e) => Action::After {
            events: templates(e, damage)?,
        },
        _ => return None,
    };
    Some((act, shield))
}

fn entering(p: &Pattern) -> bool {
    matches!(p, Pattern::ZoneChange { to, .. } if to == &[Zone::Battlefield])
}

/// "As this enters, ..." (CR 614.1c, 614.12a): the modifications of how it enters and the
/// choices made as it enters, in order.
fn as_enters(e: &AEffect) -> Option<Vec<Action>> {
    Some(match e {
        // "As this enters, you may pay N life. If you don't, it enters tapped." (CR 614.12a)
        AEffect::Seq(v) if optional_cost(v).is_some() => {
            vec![Action::EnterOptionalCost {
                cost: optional_cost(v)?,
            }]
        }
        // (A branch of "if [condition], ..." that does nothing, `def_with_logged`.)
        AEffect::Noop => vec![],
        // "... and with trample": a continuous effect from the moment it enters, on its
        // abilities, which the reference's events don't show.
        AEffect::OnEntry(inner) if grants_abilities_only(inner) => vec![],
        AEffect::Seq(v) => {
            let mut out = vec![];
            for x in v {
                out.extend(as_enters(x)?);
            }
            out
        }
        AEffect::EnterTapped => vec![Action::EnterTapped { tapped: true }],
        AEffect::EnterWithCounters { kind, n } => vec![Action::EnterWithCounters {
            counter: kind.to_string(),
            amount: fixed(n)?,
        }],
        // "... as a copy of ..., except it enters with X additional +1/+1 counters on it"
        // (Altered Ego, CR 707.9e): the counters go with the copy effect, in one
        // `Action::All` with it (`effect_of_parts`). Where they depend on what's copied
        // ("if it's a creature", "the same number and kinds of counters the copied permanent
        // has") the reference, given a number and a kind, can't say them.
        AEffect::EnterCopyExtra {
            only_if: None,
            mods,
            effect,
        } if mods.is_empty() => match effect.as_ref() {
            AEffect::EnterWithCounters { kind, n } if kind.as_str() != ab::EACH_KIND_ON_COPIED => {
                vec![Action::EnterWithCounters {
                    counter: kind.to_string(),
                    amount: fixed(n)?,
                }]
            }
            _ => return None,
        },
        // "You may exile two creature cards from graveyards. If you do, it enters as a copy
        // of one of those cards with a number of additional +1/+1 counters on it equal to
        // the power of the other card." (The Mimeoplasm.)
        AEffect::Procedure(p) => match p.as_ref() {
            Procedure::EnterAsCopyOfOneExiled { what, counter } => {
                let cx = Cx {
                    src: 0,
                    attached: None,
                    can_transform: None,
                };
                vec![Action::EnterAsCopyOfOneExiled {
                    of: filter(what, &cx, false)?,
                    optional: true,
                    counter: counter.to_string(),
                }]
            }
            _ => return None,
        },
        AEffect::Choose {
            who: PlayerRef::You,
            kind,
        } => vec![Action::EnterChoose {
            label: format!("{kind:?}"),
            options: choice_set(kind)?,
        }],
        _ => return None,
    })
}

/// "You may pay N life. If you don't, it enters tapped": the cost (as the reference's
/// instructions), or `None` for anything else.
fn optional_cost(v: &[AEffect]) -> Option<Vec<Template>> {
    let [AEffect::PayOptional {
        who: PlayerRef::You,
        cost,
        then,
        otherwise,
    }, AEffect::If {
        cond: ab::Condition::Not(c),
        then: tapped,
        otherwise: none,
    }] = v
    else {
        return None;
    };
    if !matches!(c.as_ref(), ab::Condition::PrevHappened)
        || !matches!(tapped.as_ref(), AEffect::EnterTapped)
        || !matches!(none.as_ref(), AEffect::Noop)
        || !matches!(then.as_ref(), AEffect::Noop)
        || !matches!(otherwise.as_ref(), AEffect::Noop)
        || cost.mana.is_some()
        || cost.parts.is_empty()
    {
        return None;
    }
    let cx = Cx {
        src: 0,
        attached: None,
        can_transform: None,
    };
    cost.parts
        .iter()
        .map(|p| match p {
            ab::CostPart::PayLife(n) => Some(Template::PayLife {
                player: PlayerExpr::You,
                amount: AmountExpr::Fixed(fixed(n)?),
            }),
            // "You may reveal a Plains or Island card from your hand" (CR 701.20).
            ab::CostPart::RevealFromHand { filter: f, count } if fixed(count) == Some(1) => {
                Some(Template::Reveal {
                    player: PlayerExpr::You,
                    filter: filter(f, &cx, false)?,
                    behold: false,
                })
            }
            // "You may behold a [quality]" (CR 701.4a: reveal it from your hand or choose
            // it among the permanents you control).
            ab::CostPart::Effect(e) => match e.as_ref() {
                AEffect::KeywordAction {
                    action: ab::KeywordAction::Behold,
                    who: PlayerRef::You,
                    what: Sel::All(f),
                    n,
                } if fixed(n) == Some(1) => Some(Template::Reveal {
                    player: PlayerExpr::You,
                    filter: filter(f, &cx, false)?,
                    behold: true,
                }),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// A continuous effect that only gives the permanent keywords or abilities.
fn grants_abilities_only(e: &AEffect) -> bool {
    match e {
        AEffect::Modify {
            what: Sel::This,
            mods,
            ..
        } => mods.iter().all(|m| {
            matches!(
                m,
                ab::Modification::AddKeyword(_) | ab::Modification::AddAbility(_)
            )
        }),
        _ => false,
    }
}

/// The options of an "as this enters, choose ..." choice (CR 614.12a).
fn choice_set(k: &ChoiceKind) -> Option<ChoiceSet> {
    let words = |v: &[&str]| ChoiceSet::Labels(v.iter().map(|s| s.to_string()).collect());
    Some(match k {
        ChoiceKind::Color => ChoiceSet::Color,
        ChoiceKind::Player => ChoiceSet::Player,
        ChoiceKind::Opponent => ChoiceSet::Opponent,
        ChoiceKind::OneOf(v) | ChoiceKind::Word(v) => ChoiceSet::Labels(v.clone()),
        ChoiceKind::BasicLandType => words(&["Plains", "Island", "Swamp", "Mountain", "Forest"]),
        // The card types (CR 300.1).
        ChoiceKind::CardType => ChoiceSet::Labels(
            ACardType::ALL
                .iter()
                .map(|t| t.word().to_string())
                .collect(),
        ),
        // The creature types (CR 205.3m), as the game's data lists them.
        ChoiceKind::CreatureType => {
            ChoiceSet::Labels(mtg_engine::types::subtype_lists().creature.clone())
        }
        ChoiceKind::OddOrEven => words(&["odd", "even"]),
        // A card name, or a number: our engine asks them as decisions the comparison
        // doesn't replay (`Decision::NameCard`, a number), and what's chosen doesn't change
        // the events the reference shows: one placeholder option, no decision on either
        // side.
        ChoiceKind::CardName | ChoiceKind::CardNameFiltered(_) => words(&["(a card name)"]),
        ChoiceKind::Number { .. } => words(&["(a number)"]),
        ChoiceKind::CreatureTypeOtherThan(except) => ChoiceSet::Labels(
            mtg_engine::types::subtype_lists()
                .creature
                .iter()
                .filter(|t| !except.contains(t))
                .cloned()
                .collect(),
        ),
        _ => return None,
    })
}

/// The reference's effect for one of our definitions, or `None` when some part of it is
/// outside the vocabulary above.
pub fn effect(
    def: &ReplacementDef,
    id: EffectId,
    controller: u32,
    timestamp: u64,
    cx: &Cx,
    from: From<'_>,
) -> Option<Effect> {
    let (mut pattern, self_only) = pattern(&def.event, cx)?;
    // A self-replacement effect of a resolving spell (CR 614.15) is the spell's. The parts of
    // a permanent's own "enter as a copy" ability that our ability language keeps as "as this
    // enters" effects marked as ones, to have them applied before the copy effect they
    // complete ("except ...", "if you do, it ..."), are static abilities of the permanent for
    // the rules, translated as such.
    if def.self_replacement
        && !(matches!(from, From::Static)
            && self_only
            && matches!(def.action, ReplacementAction::AsEnters(_)))
    {
        return None;
    }
    if let From::Instance {
        locked: Some(ids), ..
    } = from
    {
        // (One object: the reference's filter names one.)
        let [id] = ids else { return None };
        lock(&mut pattern, *id)?;
    }
    let (action, shield) = action(&def.action, &pattern, from, cx)?;
    // "You may": only where the reference's action has the choice.
    let action = match action {
        Action::Redirect { to } if def.optional => Action::MayRedirect { to },
        Action::EnterAsCopy { .. } => action,
        _ if def.optional => return None,
        _ => action,
    };
    let mut e = Effect::static_ability(id, cx.src, controller, pattern, action).at(timestamp);
    match from {
        From::Static => {
            e.origin = Origin::Static {
                self_only,
                zones: vec![Zone::Battlefield],
            }
        }
        From::Instance { uses, .. } => {
            e.origin = Origin::Resolved;
            e.uses = uses;
            e.shield = shield;
        }
    }
    Some(e)
}

/// Whether a static ability's effect, by its `text` in lower case, is about a source dealing
/// damage ("If a source you control would deal damage to an opponent"), not something being
/// dealt damage.
fn about_a_source(text: &str) -> bool {
    text.contains("would deal") && !text.contains("would be dealt")
}

/// "If a source (a spell, a creature) would deal damage ..., prevent that damage and [do
/// something]": the rest happens for each source's damage to each recipient (Nine Lives's,
/// Ironscale Hydra's and The Mindskinner's rulings; the reference's reading 26), where "If
/// damage would be dealt to ..." happens once for all of it (Phantom Tiger's). By the words of a
/// static ability's `text` in lower case.
pub fn prevent_each(e: &mut Effect, text: &str) {
    if let (true, Action::Prevent { amount, then }) = (about_a_source(text), &e.action) {
        e.action = Action::PreventEach {
            amount: *amount,
            then: then.clone(),
        };
    }
}

/// What damage dealt at the same time a static ability's effect is applied to at once, by the
/// words of its `text` in lower case (the reference's reading 32): "if a source would deal
/// damage to you" is each source's, "if damage would be dealt to you", all of it. Said only
/// where the reference would take it otherwise from the shape alone.
pub fn once_for(e: &mut Effect, text: &str) {
    if !matches!(e.pattern, Pattern::Damage { .. })
        || !matches!(
            e.action,
            Action::ReplaceWith { .. } | Action::Redirect { .. } | Action::MayRedirect { .. }
        )
    {
        return;
    }
    let each_source = about_a_source(text);
    let usual = e.damage_extent();
    if usual.each_source != each_source {
        e.once_for = Some(mtg_replace_ref::OnceFor {
            each_source,
            ..usual
        });
    }
}

/// The reference's effect for the parts one printed ability was compiled into ("~ enters
/// tapped with three stun counters on it": one replacement effect, CR 614.1c, which our
/// pipeline offers as one option): one effect doing all of them (`Action::All`), when
/// they watch the same events and each modifies the event.
pub fn effect_of_parts(
    defs: &[ReplacementDef],
    id: EffectId,
    controller: u32,
    timestamp: u64,
    cx: &Cx,
    from: From<'_>,
) -> Option<Effect> {
    // "... enter as a copy of X, except [exceptions]" (CR 707.9b): our ability language
    // says the exceptions as a part of their own; the reference's copy takes the card
    // types it adds ("except it's an artifact in addition to its other types"). Exceptions
    // to its subtypes, supertypes, keywords and abilities change nothing its events show
    // (an effect looking at those types on the entering copy would, and would show as a
    // disagreement); any other exception isn't translated.
    let (exceptions, defs): (Vec<&ReplacementDef>, Vec<&ReplacementDef>) =
        defs.iter().partition(|d| {
            matches!(&d.action, ReplacementAction::AsEnters(e)
                if matches!(e.as_ref(), AEffect::EnterCopyExceptions(_)))
        });
    let mut add_types: Vec<CardType> = Vec::new();
    for d in &exceptions {
        let ReplacementAction::AsEnters(e) = &d.action else {
            return None;
        };
        let AEffect::EnterCopyExceptions(mods) = e.as_ref() else {
            return None;
        };
        for m in mods {
            match m {
                ab::Modification::AddTypes(v) => {
                    for t in v {
                        add_types.push(card_type(*t)?);
                    }
                }
                ab::Modification::AddSubtypes(_)
                | ab::Modification::AllCreatureTypes
                | ab::Modification::AddSupertypes(_)
                | ab::Modification::RemoveSupertypes(_)
                | ab::Modification::AddKeyword(_)
                | ab::Modification::AddAbility(_) => {}
                _ => return None,
            }
        }
    }
    let mut parts = defs
        .iter()
        .map(|d| effect(d, id, controller, timestamp, cx, from))
        .collect::<Option<Vec<Effect>>>()?;
    if !exceptions.is_empty() {
        let mut copies = parts.iter_mut().filter_map(|p| match &mut p.action {
            Action::EnterAsCopy { add_types, .. } => Some(add_types),
            _ => None,
        });
        let (Some(a), None) = (copies.next(), copies.next()) else {
            return None;
        };
        a.extend(add_types);
    }
    // In an `Action::All` with a copy, the counters are the copy effect's (CR 707.9e; the
    // reference's reading 29): only the counters our language says are, `EnterCopyExtra`'s.
    let copy_extra = |d: &ReplacementDef| {
        matches!(&d.action, ReplacementAction::AsEnters(e)
            if matches!(e.as_ref(), AEffect::EnterCopyExtra { .. }))
    };
    let copy = |a: &Action| matches!(a, Action::EnterAsCopy { .. });
    let with_copy = parts.iter().filter(|p| copy(&p.action)).count() == 1
        && defs
            .iter()
            .zip(&parts)
            .all(|(d, p)| copy(&p.action) || copy_extra(d));
    if !with_copy && defs.iter().any(|d| copy_extra(d)) {
        return None;
    }
    if parts.len() == 1 {
        return parts.pop();
    }
    let first = parts[0].clone();
    let modifies = |a: &Action| {
        (with_copy && copy(a))
            || matches!(
                a,
                Action::EnterTapped { .. }
                    | Action::EnterWithCounters { .. }
                    | Action::EnterUnderYourControl
                    | Action::EnterBackFaceUp
                    | Action::ChangeDestination { .. }
            )
    };
    if parts
        .iter()
        .any(|p| p.pattern != first.pattern || p.origin != first.origin || !modifies(&p.action))
    {
        return None;
    }
    let mut e = first;
    e.action = Action::All {
        actions: parts.into_iter().map(|p| p.action).collect(),
    };
    Some(e)
}

/// Restricts a pattern's object (the object moving, the damage's or counters' recipient)
/// to `id`.
fn lock(p: &mut Pattern, id: u32) -> Option<()> {
    let set = |f: &mut ObjFilter| match f.is {
        Some(x) if x != id => None,
        _ => {
            f.is = Some(id);
            Some(())
        }
    };
    match p {
        Pattern::ZoneChange { object, .. } => set(object),
        Pattern::Damage { recipient, .. } | Pattern::PutCounters { on: recipient, .. } => {
            match recipient.object.as_mut() {
                Some(o) => set(o),
                None => Some(()),
            }
        }
        Pattern::AnyOf { patterns } => {
            for q in patterns {
                lock(q, id)?;
            }
            Some(())
        }
        _ => Some(()),
    }
}

/// "Counters can't be put on ..." (Solemnity, Blightbeetle), which our ability language
/// says as an effect preventing the counters: a "can't" effect (CR 614.17), not a
/// replacement effect. The events it stops, and whether they are only about the permanent with
/// the ability ("~ can't have counters put on it", Tatterkite), which holds for a copy of it as
/// that enters (CR 614.12); or `None` for any other definition.
pub fn cant_of(def: &ReplacementDef, cx: &Cx) -> Option<(Pattern, bool)> {
    if def.self_replacement || def.optional || !matches!(def.action, ReplacementAction::Prevent) {
        return None;
    }
    let of_itself = match &def.event {
        ReplacementEvent::PutCounters {
            on_objects: Some(f),
            on_players: None,
            ..
        } => is_source(f),
        _ => false,
    };
    match pattern(&def.event, cx)? {
        (p @ Pattern::PutCounters { .. }, _) => Some((p, of_itself)),
        _ => None,
    }
}

/// The definition of a logged ability or effect.
pub fn def_of(v: &serde_json::Value) -> Option<ReplacementDef> {
    serde_json::from_value(v.clone()).ok()
}

/// The effects counters on a permanent create (CR 122.1c, 122.1h), with the name and hint
/// of our candidates for them ("Shield counter: ...", "Finality counter: ...").
pub fn counter_effects(
    o: &mtg_engine::replace_log::ObjSnap,
    next: &mut EffectId,
) -> Vec<(Effect, (&'static str, &'static str))> {
    let ctl = o.controller as u32;
    let has = |k: &str| o.counters.get(k).is_some_and(|n| *n > 0);
    let mut out = Vec::new();
    let mut id = || {
        *next += 1;
        *next
    };
    if has("shield") {
        let this = ObjFilter {
            has_counter: Some("shield".into()),
            ..ObjFilter::this()
        };
        let remove = vec![Template::RemoveCounters {
            on: RecipientExpr::Object(ObjExpr::Source),
            counter: "shield".into(),
            amount: AmountExpr::Fixed(1),
        }];
        // "If this permanent would be destroyed as the result of an effect, instead
        // remove a shield counter from it."
        out.push((
            Effect::self_ability(
                id(),
                o.id,
                ctl,
                Pattern::destroyed_by_effect(this.clone()),
                Action::ReplaceWith {
                    events: remove.clone(),
                },
            )
            .at(o.timestamp)
            .named("Shield counter"),
            ("Shield counter", "destroyed"),
        ));
        // "If damage would be dealt to this permanent, prevent that damage and remove a
        // shield counter from it."
        out.push((
            Effect::self_ability(
                id(),
                o.id,
                ctl,
                Pattern::damage(ObjFilter::any(), RecipientFilter::object(this)),
                Action::Prevent {
                    amount: PreventAmount::All,
                    then: remove,
                },
            )
            .at(o.timestamp)
            .named("Shield counter"),
            ("Shield counter", "prevent"),
        ));
    }
    if has("finality") {
        // "If this permanent would be put into a graveyard from the battlefield, exile it
        // instead."
        out.push((
            Effect::self_ability(
                id(),
                o.id,
                ctl,
                Pattern::dies(ObjFilter::this()),
                Action::ChangeDestination {
                    counters: Default::default(),
                    to: Zone::Exile,
                },
            )
            .at(o.timestamp)
            .named("Finality counter"),
            ("Finality counter", "exile"),
        ));
    }
    out
}

/// [`def_of`], with an "enters with N counters" amount that isn't a constant replaced by
/// the number our log evaluated for it as the event was proposed (X, kicker, ...).
pub fn def_with_amount(v: &serde_json::Value, amount: Option<i64>) -> Option<ReplacementDef> {
    def_with_logged(v, amount, None)
}

/// [`def_with_amount`], with an "as this enters, if [condition], ..." definition reduced
/// to the branch our log says its condition takes as the event is proposed
/// (`ReplSnap::cond`: kicker, escape, "if you control a Swamp"): the reference has no
/// language for those conditions, so it's given the instruction that happens.
pub fn def_with_logged(
    v: &serde_json::Value,
    amount: Option<i64>,
    cond: Option<bool>,
) -> Option<ReplacementDef> {
    let mut d = def_of(v)?;
    if let (ReplacementAction::EnterWithCounters(_, n), Some(a)) = (&mut d.action, amount) {
        *n = Value::Const(i32::try_from(a).ok()?);
    }
    if let (ReplacementAction::AsEnters(e), Some(a)) = (&mut d.action, amount) {
        if let AEffect::EnterCopyExtra { effect, .. } = e.as_mut() {
            if let AEffect::EnterWithCounters { n, .. } = effect.as_mut() {
                *n = Value::Const(i32::try_from(a).ok()?);
            }
        }
    }
    if let (ReplacementAction::AsEnters(e), Some(holds)) = (&mut d.action, cond) {
        if let AEffect::If {
            then, otherwise, ..
        } = e.as_ref()
        {
            let branch = if holds { then } else { otherwise };
            *e = branch.clone();
        }
    }
    Some(d)
}

/// What one of our "can't" effects (CR 614.17) is for the reference.
pub enum Cant {
    /// A restriction on the events matching this pattern.
    Pattern(Pattern),
    /// Already part of the events as logged ("damage can't be prevented" is the damage
    /// event's `preventable`, CR 615.12), or about nothing the reference's events are
    /// (attacking, casting, untapping ...).
    Elsewhere,
}

/// Our restriction as the reference's, by its shape. `locked`: the objects a resolved
/// effect's restriction was locked to. `None`: not translated.
pub fn restriction(r: &ab::Restriction, cx: &Cx, locked: Option<&[u32]>) -> Option<Cant> {
    use ab::Restriction as R;
    let mut p = match r {
        R::CantGainLife(p) => Pattern::GainLife {
            player: player_filter(p)?,
        },
        R::CantLoseLife(p) => Pattern::LoseLife {
            player: player_filter(p)?,
            from_damage: None,
        },
        R::CantLoseGame(p) => Pattern::LoseGame {
            player: player_filter(p)?,
        },
        R::CantWinGame(p) => Pattern::WinGame {
            player: player_filter(p)?,
        },
        // ("Can't enter the battlefield", CR 614.17d, isn't in the reference's model: it's
        // checked against the permanent as replacement effects have it enter.)
        R::CantBeSacrificed(f) => Pattern::ZoneChange {
            object_in_from_zone: false,
            object: filter(f, cx, false)?,
            from: vec![Zone::Battlefield],
            to: vec![],
            causes: vec![mtg_replace_ref::Cause::Sacrifice],
            by: None,
        },
        // "Creature cards in graveyards and libraries can't enter the battlefield" (CR
        // 614.17d; Grafdigger's Cage's ruling: the card as it is in that zone).
        R::CantEnterFrom { what, zones } => Pattern::ZoneChange {
            object: filter(what, cx, false)?,
            from: zones.iter().map(|z| zone(*z)).collect::<Option<_>>()?,
            to: vec![Zone::Battlefield],
            causes: vec![],
            by: None,
            object_in_from_zone: true,
        },
        // "[Permanents] can't enter the battlefield": checked against the permanent as it
        // would exist there (CR 614.17d).
        R::CantEnter(f) | R::CantEnterBattlefield(f) => Pattern::ZoneChange {
            object: filter(f, cx, true)?,
            from: vec![],
            to: vec![Zone::Battlefield],
            causes: vec![],
            by: None,
            object_in_from_zone: false,
        },
        R::DamageCantBePrevented
        | R::SourceDamageCantBePrevented(_)
        | R::CombatDamageCantBePrevented(_) => return Some(Cant::Elsewhere),
        _ => return None,
    };
    if let Some(ids) = locked {
        let [id] = ids else { return None };
        lock(&mut p, *id)?;
    }
    Some(Cant::Pattern(p))
}
