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
//! - "Merfolk tapped this turn to pay for its abilities"
//!   ([`Filter::TappedToPayForAbilitiesOf`]).
//! - "If each of those creatures could be blocked by all creatures that the other is
//!   blocked by, each creature that's blocking exactly one of those attacking creatures
//!   stops blocking it and is blocking the other attacking creature.", "If each of those
//!   creatures could block all creatures that the other is blocking, remove both of them
//!   from combat. Each one then blocks all creatures the other was blocking."
//!   ([`Effect::SwapBlocks`]).
//! - "choose a player or planeswalker that opponent is attacking. ~ is attacking that
//!   player or planeswalker." ([`Effect::ChooseAttackedBy`], [`Effect::BecomeAttacking`]).
//! - "[Choose N target creatures.] For each of those creatures, its controller may pay {A}
//!   or {B}. If that player doesn't, [X]. If that player pays only {A}, [Y]." (a choice of
//!   three payments for each creature).
//! - "This turn, instead of declaring blockers, each defending player ... piles ..."
//!   ([`GameRule::BlockersByRandomPiles`]).
//! - "That creature deals damage equal to its power divided as its controller chooses among
//!   any number of those Wolves." ([`Effect::DealDamageDividedAmong`]).
//! - "Whenever [trigger], each defending player divides all creatures without flying they
//!   control into a "left" pile and a "right" pile. Then, ..." ([`Effect::LeftRightPiles`]).
//! - "you may have defending player activate a mana ability of each land they control and
//!   lose all unspent mana", "the amount of mana that player lost this way"
//!   ([`vars::MANA_LOST`]).

use super::{
    AbilityPattern, EffectPattern, FilterSuffixPattern, FollowupPattern, StaticPattern,
    TriggerPattern,
};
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
            this_combat: false,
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
    let clauses: Vec<&str> = rest.split(", and ").flat_map(|c| c.split(", ")).collect();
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

/// "tapped this turn to pay for its abilities" (after a noun: "all Merfolk tapped this turn
/// to pay for its abilities").
fn f_tapped_to_pay_for_its_abilities<'a>(s: &'a str, _f: &Filter) -> Option<(Filter, &'a str)> {
    let rest = s
        .strip_prefix("tapped this turn to pay for its abilities")
        .or_else(|| s.strip_prefix("tapped this turn to pay for ~'s abilities"))?;
    Some((Filter::TappedToPayForAbilitiesOf(Box::new(Sel::This)), rest))
}

inventory::submit! { FilterSuffixPattern { name: "combat procedures: tapped this turn to pay for its abilities", priority: 100, parse: f_tapped_to_pay_for_its_abilities } }

/// The two targets "those creatures" are: the last target slot, which chooses two.
fn last_two_targets(b: &Builder) -> Option<Sel> {
    let i = b.targets.len().checked_sub(1)?;
    let t = &b.targets[i];
    (matches!(t.what, TargetKind::Object(_)) && matches!(t.max, Value::Const(2)))
        .then_some(Sel::Target(i as u8))
}

/// "If each of those creatures could be blocked by all creatures that the other is
/// blocked by, each creature that's blocking exactly one of those attacking creatures
/// stops blocking it and is blocking the other attacking creature." (General Jarkeld),
/// "If each of those creatures could block all creatures that the other is blocking,
/// remove both of them from combat." (Sorrow's Path, with "Each one then blocks all
/// creatures the other was blocking.", [`f_each_one_then_blocks`]).
fn p_swap_blocks(l: &str, b: &mut Builder) -> Option<Effect> {
    let attackers = match end(l).trim() {
        "if each of those creatures could be blocked by all creatures that the other is blocked by, each creature that's blocking exactly one of those attacking creatures stops blocking it and is blocking the other attacking creature" => true,
        "if each of those creatures could block all creatures that the other is blocking, remove both of them from combat" => false,
        _ => return None,
    };
    Some(Effect::SwapBlocks {
        what: last_two_targets(b)?,
        attackers,
    })
}

inventory::submit! { EffectPattern { name: "combat procedures: two creatures exchange their blocks", priority: 100, parse: p_swap_blocks } }

/// "Each one then blocks all creatures the other was blocking." after Sorrow's Path's
/// first sentence: part of the same exchange.
fn f_each_one_then_blocks(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    end(l).trim() == "each one then blocks all creatures the other was blocking"
        && matches!(
            prev,
            Effect::SwapBlocks {
                attackers: false,
                ..
            }
        )
}

inventory::submit! { FollowupPattern { name: "combat procedures: each one then blocks all creatures the other was blocking", priority: 100, apply: f_each_one_then_blocks } }

/// "choose a player or planeswalker that opponent is attacking" (that opponent: the
/// trigger's player).
fn p_choose_attacked_by(l: &str, b: &mut Builder) -> Option<Effect> {
    let who = end(l)
        .trim()
        .strip_prefix("choose a player or planeswalker ")?
        .strip_suffix(" is attacking")?;
    let attacker = match who {
        "that opponent" | "that player" if matches!(b.it_player, PlayerRef::TriggerPlayer) => {
            PlayerRef::TriggerPlayer
        }
        _ => return None,
    };
    Some(Effect::ChooseAttackedBy {
        attacker,
        store: vars::CHOSEN_ATTACKED,
    })
}

inventory::submit! { EffectPattern { name: "combat procedures: choose a player or planeswalker that opponent is attacking", priority: 100, parse: p_choose_attacked_by } }

/// "~ is attacking that player or planeswalker" (after [`p_choose_attacked_by`]).
fn p_become_attacking(l: &str, _b: &mut Builder) -> Option<Effect> {
    let subject = end(l)
        .trim()
        .strip_suffix(" is attacking that player or planeswalker")?;
    let what = match subject {
        "~" => Sel::This,
        _ => return None,
    };
    Some(Effect::BecomeAttacking {
        what,
        target: vars::CHOSEN_ATTACKED,
    })
}

inventory::submit! { EffectPattern { name: "combat procedures: ~ is attacking that player or planeswalker", priority: 100, parse: p_become_attacking } }

/// A mana payment "{1}", "{2}".
fn mana_cost(s: &str) -> Option<Cost> {
    let m = crate::mana::ManaCost::parse(s.trim())?;
    (format!("{m}") == s.trim()).then_some(Cost {
        mana: Some(m),
        parts: vec![],
    })
}

/// "[Choose N target creatures.] For each of those creatures, its controller may pay {A}
/// or {B}. If that player doesn't, [X]. If that player pays only {A}, [Y]." (Winter's
/// Chill): for each target, its controller pays {B} (nothing happens), only {A} ([Y]), or
/// nothing ([X]), chosen as the spell resolves (its rulings). The controller is asked
/// about {B} first.
fn a_three_way_payment(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (first, rest) = block
        .trim()
        .split_once(". For each of those creatures, its controller may pay ")?;
    let (a, rest) = rest.split_once(" or ")?;
    let (bb, rest) = rest.split_once(". If that player doesn't, ")?;
    let (x, rest) = rest.split_once(&format!(". If that player pays only {a}, "))?;
    let y = rest.strip_suffix('.')?;
    let (cost_a, cost_b) = (mana_cost(a)?, mana_cost(bb)?);
    // "pays only {A}": {A} is the smaller payment, part of what {B} would pay.
    if cost_a.mana.as_ref()?.mana_value() >= cost_b.mana.as_ref()?.mana_value() {
        return None;
    }
    let mut abilities = crate::oracle::parse_ability(&format!("{first}."), ctx)?;
    let [ab] = abilities.as_mut_slice() else {
        return None;
    };
    let ab = std::sync::Arc::make_mut(ab);
    let AbilityKind::Spell(SpellAbility { body }) = &mut ab.kind else {
        return None;
    };
    let [TargetSpec {
        what: TargetKind::Object(_),
        ..
    }] = body.targets.as_slice()
    else {
        return None;
    };
    if !matches!(body.effect, Effect::Noop) {
        return None;
    }
    let mut b = Builder::new(ctx);
    b.targets = body.targets.clone();
    b.it = Sel::Var(vars::EACH_ATTACKER);
    b.it_player = PlayerRef::ControllerOf(Box::new(Sel::Var(vars::EACH_ATTACKER)));
    let lx = x.to_lowercase();
    let ly = y.to_lowercase();
    let ex = crate::oracle::effects::parse_clause(&lx, &mut b)?;
    let ey = crate::oracle::effects::parse_clause(&ly, &mut b)?;
    if b.targets.len() != 1 {
        return None;
    }
    let who = PlayerRef::ControllerOf(Box::new(Sel::Var(vars::EACH_ATTACKER)));
    body.effect = Effect::ForEach {
        sel: Sel::Target(0),
        var: vars::EACH_ATTACKER,
        effect: Box::new(Effect::PayOptional {
            who: who.clone(),
            cost: cost_b,
            then: Box::new(Effect::Noop),
            otherwise: Box::new(Effect::PayOptional {
                who,
                cost: cost_a,
                then: Box::new(ey),
                otherwise: Box::new(ex),
            }),
        }),
    };
    ab.text = block.to_string();
    Some(abilities)
}

inventory::submit! { AbilityPattern { name: "combat procedures: for each of those creatures, its controller may pay {A} or {B}", priority: 100, parse: a_three_way_payment } }

/// "This turn, instead of declaring blockers, each defending player chooses any number of
/// creatures they control and divides them into a number of piles equal to the number of
/// attacking creatures for whom that player is the defending player. Creatures those
/// players control that can block additional creatures may likewise be put into
/// additional piles. Assign each pile to a different one of those attacking creatures at
/// random. Each creature in a pile that can block the creature that pile is assigned to
/// does so." (Camouflage).
fn a_blockers_by_random_piles(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !ctx.is_spell() {
        return None;
    }
    let l = block.trim().to_lowercase();
    let rest = l.strip_prefix("this turn, ")?;
    if rest.trim_end_matches('.')
        != "instead of declaring blockers, each defending player chooses any number of creatures they control and divides them into a number of piles equal to the number of attacking creatures for whom that player is the defending player. creatures those players control that can block additional creatures may likewise be put into additional piles. assign each pile to a different one of those attacking creatures at random. each creature in a pile that can block the creature that pile is assigned to does so"
    {
        return None;
    }
    let effect = Effect::AddPlayerEffect {
        who: PlayerRef::You,
        effect: PlayerModification::Rule {
            rule: GameRule::BlockersByRandomPiles,
            condition: None,
            once: false,
        },
        duration: Duration::EndOfTurn,
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Spell(SpellAbility {
            body: Body::effect(effect),
        }),
        block,
    )])
}

inventory::submit! { AbilityPattern { name: "combat procedures: this turn, instead of declaring blockers, ... piles", priority: 100, parse: a_blockers_by_random_piles } }

/// "That creature deals damage equal to its power divided as its controller chooses among
/// any number of those Wolves." after "[Each Wolf tapped this way] deals damage equal to
/// its power to target creature.": the target deals damage back to the group that dealt it
/// damage (Master of the Wild Hunt).
fn f_deals_damage_divided_back(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let Some(noun) = end(l).trim().strip_prefix(
        "that creature deals damage equal to its power divided as its controller chooses among any number of those ",
    ) else {
        return false;
    };
    let Effect::DealDamage {
        source: Sel::All(group),
        to: Sel::Target(t),
        ..
    } = prev
    else {
        return false;
    };
    // "those Wolves": the group that dealt the damage, named by its subtype.
    let named = match group {
        Filter::And(v) => v.iter().any(|f| {
            matches!(f, Filter::Subtype(st) if crate::oracle::render::plural(st).to_lowercase() == noun)
        }),
        _ => false,
    };
    if !named {
        return false;
    }
    let target = Sel::Target(*t);
    let back = Effect::DealDamageDividedAmong {
        source: target.clone(),
        amount: Value::PowerOf(Box::new(target.clone())),
        among: Sel::All(group.clone()),
        chooser: PlayerRef::ControllerOf(Box::new(target)),
    };
    *prev = Effect::Seq(vec![prev.clone(), back]);
    true
}

inventory::submit! { FollowupPattern { name: "combat procedures: that creature deals damage divided among those [creatures]", priority: 100, apply: f_deals_damage_divided_back } }

/// "you may have defending player activate a mana ability of each land they control and
/// lose all unspent mana" (Pygmy Hippo; CR 605, 106.4): "that player" is then the
/// defending player.
fn p_may_have_drain(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l).trim();
    // "you may [have ...]": the optional instruction may already be taken apart.
    let (may, rest) = match l.strip_prefix("you may have ") {
        Some(r) => (true, r),
        None => (false, l.strip_prefix("have ")?),
    };
    let who = rest.strip_suffix(
        " activate a mana ability of each land they control and lose all unspent mana",
    )?;
    let who = match who {
        "defending player" => PlayerRef::DefendingPlayer,
        _ => return None,
    };
    b.it_player = who.clone();
    let drain = Effect::Seq(vec![
        Effect::ActivateManaAbilities {
            who: who.clone(),
            filter: Filter::Type(crate::types::CardType::Land),
        },
        Effect::LoseUnspentMana { who, to: None },
    ]);
    Some(if may {
        Effect::May {
            who: PlayerRef::You,
            effect: Box::new(drain),
        }
    } else {
        drain
    })
}

inventory::submit! { EffectPattern { name: "combat procedures: you may have defending player activate a mana ability of each land they control and lose all unspent mana", priority: 100, parse: p_may_have_drain } }

/// "the amount of mana that player lost this way" (after "[that player] loses all unspent
/// mana").
pub(crate) fn value_phrase(s: &str, b: &Builder) -> Option<(Value, String)> {
    let rest = s.strip_prefix("the amount of mana that player lost this way")?;
    if !matches!(
        b.it_player,
        PlayerRef::DefendingPlayer | PlayerRef::Target(_)
    ) {
        return None;
    }
    Some((Value::Var(vars::MANA_LOST), rest.to_string()))
}

/// "[Whenever ...], each defending player divides all creatures without flying they control
/// into a "left" pile and a "right" pile. Then, for each attacking creature you control,
/// choose "left" or "right." That creature can't be blocked this combat except by
/// creatures with flying and creatures in a pile with the chosen label." (Raging River).
/// (The renderer has its own copy of the wording: the round trip compares two independent
/// texts.)
fn a_left_right_piles(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    const BODY: &str = "each defending player divides all creatures without flying they control into a \"left\" pile and a \"right\" pile. then, for each attacking creature you control, choose \"left\" or \"right.\" that creature can't be blocked this combat except by creatures with flying and creatures in a pile with the chosen label";
    not_spell(ctx)?;
    let lower = block.trim().to_lowercase();
    let trigger = lower.strip_suffix(&format!(", {BODY}."))?;
    if !trigger.starts_with("whenever ") {
        return None;
    }
    let (cond, _, _) = crate::oracle::triggers::parse_trigger_condition(trigger)?;
    let t = TriggeredAbility::new(cond, Body::effect(Effect::LeftRightPiles));
    Some(vec![AbilityDef::new(AbilityKind::Triggered(t), block)])
}

inventory::submit! { AbilityPattern { name: "combat procedures: each defending player divides ... into a left pile and a right pile", priority: 100, parse: a_left_right_piles } }
