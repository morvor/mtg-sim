//! Combat procedures and the rules around them (CR 506–511), as grammar:
//!
//! - "Rather than the attacking player, you assign the combat damage of each creature
//!   attacking you. You can divide that creature's combat damage as you choose among any of
//!   the creatures blocking it." ([`GameRule::AssignsCombatDamageOf`], CR 702.22j's way).
//! - "If ~ is unblocked, you may have it assign its combat damage to a creature defending
//!   player controls.", "You may assign ~'s combat damage divided as you choose among
//!   defending player and/or any number of creatures they control."
//!   ([`GameRule::AssignsCombatDamageAmong`], exceptions to CR 510.1b–c).
//! - "Whenever ~ and another creature attack different players"
//!   ([`TriggerCond::AttackDifferentPlayers`]).
//! - "if that player has another opponent who isn't being attacked" (an intervening "if"
//!   about the attacking player, CR 603.4; [`another_opponent_not_attacked`]).
//! - "Creatures can't attack a player unless that player cast a spell or put a nontoken
//!   permanent onto the battlefield during their last turn." (a
//!   [`Restriction::CantAttackPlayer`] whose players are described by what they did during
//!   their last turn, [`TriggerCond::PutOntoBattlefield`]).
//! - "This turn and next turn, creatures can't attack, and players and permanents can't be
//!   the targets of spells or activated abilities." ([`Duration::ThisTurnAndNextTurn`],
//!   [`TargetRestriction::SpellsOrActivatedAbilities`]).
//! - "[destroy all ...], except for creatures that couldn't attack"
//!   ([`Filter::CouldAttackThisTurn`]).

use super::{EffectPattern, StaticPattern, TriggerPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

fn rule(r: GameRule, text: &str) -> Vec<Ability> {
    vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Rule(r))),
        text,
    )]
}

fn not_spell(ctx: &CompileContext) -> Option<()> {
    (!ctx.is_spell()).then_some(())
}

/// The attacking creatures "each creature attacking you" describes.
pub(crate) fn creatures_attacking_you() -> Filter {
    Filter::and(vec![
        Filter::creature(),
        Filter::AttackingPlayer(PlayerRel::You),
    ])
}

/// "Rather than the attacking player, you assign the combat damage of each creature
/// attacking you. You can divide that creature's combat damage as you choose among any of
/// the creatures blocking it." (Defensive Formation).
fn s_assigns_combat_damage_of(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let rest = end(l)
        .trim()
        .strip_prefix("rather than the attacking player, you assign the combat damage of each ")?;
    let (who, rest) = rest.split_once(". ")?;
    if rest
        != "you can divide that creature's combat damage as you choose among any of the creatures blocking it"
    {
        return None;
    }
    let f = match who {
        "creature attacking you" => creatures_attacking_you(),
        _ => return None,
    };
    Some(rule(GameRule::AssignsCombatDamageOf(f), text))
}

inventory::submit! { StaticPattern { name: "combat procedures: rather than the attacking player, you assign the combat damage of [creatures]", priority: 100, parse: s_assigns_combat_damage_of } }

/// "If ~ is unblocked, you may have it assign its combat damage to a creature defending
/// player controls." (Cunning Giant), "You may assign ~'s combat damage divided as you
/// choose among defending player and/or any number of creatures they control." (Butcher
/// Orgg).
fn s_assigns_combat_damage_among(
    l: &str,
    text: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let r = match end(l).trim() {
        "if ~ is unblocked, you may have it assign its combat damage to a creature defending player controls" => {
            GameRule::AssignsCombatDamageAmong {
                what: Filter::Source,
                player: false,
                divided: false,
                unblocked_only: true,
            }
        }
        "you may assign ~'s combat damage divided as you choose among defending player and/or any number of creatures they control" => {
            GameRule::AssignsCombatDamageAmong {
                what: Filter::Source,
                player: true,
                divided: true,
                unblocked_only: false,
            }
        }
        _ => return None,
    };
    Some(rule(r, text))
}

inventory::submit! { StaticPattern { name: "combat procedures: ~ may assign its combat damage to [defending player's creatures]", priority: 100, parse: s_assigns_combat_damage_among } }

/// "~ and another creature attack different players" (after "whenever").
fn t_attack_different_players(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let other = end(r)
        .trim()
        .strip_prefix("~ and another ")?
        .strip_suffix(" attack different players")?;
    let other = match other {
        "creature" => Filter::creature(),
        _ => return None,
    };
    Some((
        TriggerCond::AttackDifferentPlayers {
            what: Filter::Source,
            other,
        },
        Sel::This,
        PlayerRef::TriggerPlayer,
    ))
}

inventory::submit! { TriggerPattern { name: "combat procedures: ~ and another creature attack different players", priority: 100, parse: t_attack_different_players } }

/// The players "[that player] has another opponent who isn't being attacked" is true of:
/// opponents of `of` other than you that no creature is attacking (attacking their
/// planeswalkers or battles doesn't count: Suppressor Skyguard's ruling, CR 506.2).
pub(crate) fn other_opponents_not_attacked(of: PlayerRef) -> PlayerFilter {
    PlayerFilter::And(vec![
        PlayerFilter::OpponentOf(Box::new(of)),
        PlayerFilter::NotYou,
        PlayerFilter::Not(Box::new(PlayerFilter::AttackRelation {
            attacking: false,
            other: Box::new(PlayerFilter::Any),
            past: false,
            planeswalkers: false,
        })),
    ])
}

/// "that player has another opponent who isn't being attacked" (an intervening "if" after
/// "whenever a player attacks you": that player is the attacking player).
pub(crate) fn another_opponent_not_attacked(c: &str, b: &mut Builder) -> Option<Condition> {
    if end(c).trim() != "that player has another opponent who isn't being attacked" {
        return None;
    }
    if !matches!(b.it_player, PlayerRef::AttackingPlayer) {
        return None;
    }
    Some(Condition::PlayerMatches(
        PlayerRef::Each(other_opponents_not_attacked(PlayerRef::AttackingPlayer)),
        PlayerFilter::Any,
    ))
}

/// One thing a player did during their last turn: "cast a spell", "put a nontoken
/// permanent onto the battlefield" (the player who put it there, Arboria's ruling).
fn did(action: &str) -> Option<TriggerCond> {
    Some(match action.trim() {
        "cast a spell" => TriggerCond::CastSpell {
            who: PlayerRel::Iterated,
            filter: Filter::Any,
        },
        "put a nontoken permanent onto the battlefield" => TriggerCond::PutOntoBattlefield {
            who: PlayerRel::Iterated,
            what: Filter::and(vec![Filter::Permanent, Filter::not(Filter::Token)]),
        },
        _ => return None,
    })
}

/// The condition about the iterated player "[did A] or [did B] during their last turn".
pub(crate) fn did_during_their_last_turn(s: &str) -> Option<Condition> {
    let acts = end(s).trim().strip_suffix(" during their last turn")?;
    let conds: Vec<Condition> = acts
        .split(" or ")
        .map(|a| {
            Some(Condition::Compare(
                Value::EventsDuring(
                    HistoryWindow::PlayersLastTurn(PlayerRef::Iterated),
                    Box::new(did(a)?),
                    Tally::Events,
                ),
                Cmp::Ge,
                Value::Const(1),
            ))
        })
        .collect::<Option<_>>()?;
    Some(match conds.len() {
        1 => conds.into_iter().next()?,
        _ => Condition::Or(conds),
    })
}

/// "Creatures can't attack a player unless that player cast a spell or put a nontoken
/// permanent onto the battlefield during their last turn." (Arboria): only the players
/// (not planeswalkers or battles, Arboria's ruling) who did none of it.
fn s_cant_attack_player_unless_did(
    l: &str,
    text: &str,
    ctx: &CompileContext,
) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let (subject, c) = end(l)
        .trim()
        .split_once(" can't attack a player unless that player ")?;
    let attackers = match subject {
        "creatures" => Filter::creature(),
        _ => return None,
    };
    let cond = did_during_their_last_turn(c)?;
    let r = Restriction::CantAttackPlayer {
        attackers,
        defender: PlayerFilter::Not(Box::new(PlayerFilter::History(Box::new(cond)))),
        planeswalkers: false,
        battles: false,
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Restriction(r))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "combat procedures: creatures can't attack a player unless that player [did] during their last turn", priority: 100, parse: s_cant_attack_player_unless_did } }

/// "players and permanents can't be the targets of spells or activated abilities" (a
/// clause of an effect).
fn targeting_restrictions(c: &str) -> Option<Vec<Restriction>> {
    let (who, by) = c.split_once(" can't be the targets of ")?;
    let by = match by {
        "spells or activated abilities" => TargetRestriction::SpellsOrActivatedAbilities,
        _ => return None,
    };
    let players = || Restriction::PlayerCantBeTargeted {
        who: PlayerFilter::Any,
        by: by.clone(),
    };
    let permanents = || Restriction::CantBeTargeted {
        what: Filter::Permanent,
        by: by.clone(),
    };
    Some(match who {
        "players and permanents" => vec![players(), permanents()],
        "players" => vec![players()],
        "permanents" => vec![permanents()],
        _ => return None,
    })
}

/// "This turn and next turn, creatures can't attack, and players and permanents can't be
/// the targets of spells or activated abilities." (Peace Talks): restrictions for this
/// turn and the next one (CR 611.2a).
fn p_this_turn_and_next_turn(l: &str, b: &mut Builder) -> Option<Effect> {
    let rest = end(l).trim().strip_prefix("this turn and next turn, ")?;
    let clauses: Vec<&str> = rest
        .split(", and ")
        .flat_map(|c| c.split(", "))
        .collect();
    let saved = b.targets.len();
    let mut out = Vec::new();
    for c in clauses {
        if let Some(rs) = targeting_restrictions(c) {
            out.extend(rs.into_iter().map(|restriction| Effect::AddRestriction {
                restriction,
                duration: Duration::ThisTurnAndNextTurn,
            }));
            continue;
        }
        // "creatures can't attack": a class of objects (CR 611.2c), as "this turn".
        let e = crate::oracle::effects::parse_clause(&format!("{c} this turn"), b);
        match e {
            Some(Effect::AddRestriction {
                restriction,
                duration: Duration::EndOfTurn | Duration::ThisTurn,
            }) if matches!(restriction, Restriction::CantAttack(_)) => {
                out.push(Effect::AddRestriction {
                    restriction,
                    duration: Duration::ThisTurnAndNextTurn,
                })
            }
            _ => {
                b.targets.truncate(saved);
                return None;
            }
        }
    }
    if b.targets.len() != saved || out.is_empty() {
        b.targets.truncate(saved);
        return None;
    }
    Some(Effect::seq(out))
}

inventory::submit! { EffectPattern { name: "combat procedures: this turn and next turn, [restrictions]", priority: 100, parse: p_this_turn_and_next_turn } }

/// "[destroy all untapped creatures that didn't attack this turn], except for creatures
/// that couldn't attack" (Season of the Witch): only creatures that could have been
/// declared as attackers this turn (its rulings).
fn p_except_couldnt_attack(l: &str, b: &mut Builder) -> Option<Effect> {
    let x = end(l)
        .trim()
        .strip_suffix(", except for creatures that couldn't attack")?;
    let saved = b.targets.len();
    let e = crate::oracle::effects::parse_clause(x, b);
    match e {
        Some(Effect::Destroy {
            what: Sel::All(f),
            no_regen,
        }) => Some(Effect::Destroy {
            what: Sel::All(Filter::and(vec![f, Filter::CouldAttackThisTurn])),
            no_regen,
        }),
        _ => {
            b.targets.truncate(saved);
            None
        }
    }
}

inventory::submit! { EffectPattern { name: "combat procedures: [destroy all ...], except for creatures that couldn't attack", priority: 100, parse: p_except_couldnt_attack } }
