//! Rules about announcing and paying a cost that don't change the cost (CR 118.7: "what a
//! player actually needs to do to pay a cost may be changed"):
//!
//! - What the text of a spell or activated ability says about its own cost
//!   ([`CostChange::Rule`]): "X can't be 0." on a spell (CR 107.3a: X is announced within
//!   what the text allows; an activated ability's "X can't be 0" is a condition on the
//!   announced X, see `oracle/patterns/r107_x_cant_be_zero.rs`), "Spend only black mana
//!   on X." (the X in the cost is still generic mana, so cost reductions can reduce it and
//!   life can't pay it — Drain Life, Helm of Awakening and K'rrik rulings), and "You can't
//!   spend mana to cast this spell." (only other ways of paying its total cost can pay it,
//!   CR 601.2h: convoke, delve, and life for a symbol an effect lets be paid with life).
//! - A player modification of how they pay mana symbols ("For each {B} in a cost, you may
//!   pay 2 life rather than pay that mana.", [`PlayerModification::PayLifeForMana`]): it
//!   applies to every cost the player pays (spells, abilities, special actions, costs paid
//!   as a spell or ability resolves) and changes only how it's paid (CR 118.3b, 119.4).
//!   A symbol that can be paid in several ways is paid that way if the player chooses its
//!   half of that color ({B/R}, {2/B}); generic mana never can be.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::XSpend;
use crate::object::Characteristics;
use crate::types::*;

/// The rules the text of a spell (its static abilities that function on the stack) makes
/// about its own cost.
pub fn spell_rules(chars: &Characteristics) -> Vec<CostRule> {
    chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::CostModifier(CostModifier {
                    applies_to: CostTarget::ThisSpell,
                    change: CostChange::Rule(r),
                    ..
                }) => Some(r.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Whether an ability is an alternative cost of the spell that has it ("You may ... rather than
/// pay this spell's mana cost").
pub(crate) fn is_own_alternative_cost(a: &Ability) -> bool {
    matches!(&a.kind, AbilityKind::Static(s) if matches!(&s.effect,
    StaticEffect::CostModifier(CostModifier {
        applies_to: CostTarget::ThisSpell,
        change: CostChange::AlternativeCost(_) | CostChange::AlternativeCostWithFlash(_),
        ..
    })))
}

/// [`spell_rules`] for a spell cast with `method`: the rules that apply only when it's cast
/// a particular way ([`CostRule::CastThisWay`]) are included when it's cast that way.
pub fn spell_rules_for(
    chars: &Characteristics,
    method: &crate::object::CastMethod,
) -> Vec<CostRule> {
    use crate::object::CastMethod;
    let own_alt = |uid: u64| {
        chars
            .abilities
            .iter()
            .any(|a| a.uid == uid && is_own_alternative_cost(a))
    };
    spell_rules(chars)
        .into_iter()
        .filter_map(|r| match r {
            CostRule::CastThisWay { way, rule } => {
                let applies = match (&way, method) {
                    (CastWay::Keyword(k), CastMethod::Keyword(m)) => k == m,
                    (CastWay::OwnAlternativeCost, CastMethod::Alternative(uid)) => own_alt(*uid),
                    _ => false,
                };
                applies.then_some(*rule)
            }
            r => Some(r),
        })
        .collect()
}

/// The rules an activated ability's text makes about its own cost.
pub fn ability_rules(act: &ActivatedAbility) -> Vec<CostRule> {
    act.own_cost_changes
        .iter()
        .filter_map(|c| match &c.change {
            CostChange::Rule(r) => Some(r.clone()),
            _ => None,
        })
        .collect()
}

/// The least value that may be announced for X ("X can't be 0", CR 107.3a).
pub fn x_minimum(rules: &[CostRule]) -> i64 {
    rules
        .iter()
        .filter_map(|r| match r {
            CostRule::XAtLeast(n) => Some(*n as i64),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

/// The greatest value that may be announced for X ("X can't be greater than the number
/// of players in the game", CR 107.3a), evaluated as X is announced (Open the Way ruling).
pub fn x_maximum(g: &Game, rules: &[CostRule], ctx: &crate::eval::Ctx) -> Option<i64> {
    rules
        .iter()
        .filter_map(|r| match r {
            CostRule::XAtMost(v) => Some(g.eval_value(v, ctx).max(0)),
            _ => None,
        })
        .min()
}

/// The values X may be announced as when the text defines X for one of several players
/// ("X is the number of ... in an opponent's graveyard as you cast this spell", CR
/// 107.3c), evaluated as X is announced; `None` if the text doesn't define X so.
pub fn x_allowed(g: &Game, rules: &[CostRule], ctx: &crate::eval::Ctx) -> Option<Vec<i64>> {
    let mut out: Option<Vec<i64>> = None;
    for r in rules {
        let CostRule::XOneOf(f, v) = r else {
            continue;
        };
        let mut c = ctx.clone();
        let mut vals: Vec<i64> = g
            .players_in_game()
            .into_iter()
            .filter(|p| g.player_filter_matches(f, *p, ctx))
            .map(|p| {
                c.iter_player = Some(p);
                g.eval_value(v, &c).max(0)
            })
            .collect();
        vals.sort_unstable();
        vals.dedup();
        out = Some(match out {
            Some(prev) => prev.into_iter().filter(|x| vals.contains(x)).collect(),
            None => vals,
        });
    }
    out
}

/// "Spend only [colors] mana on X" for `amount` generic mana of the cost that X still
/// represents.
pub fn x_spend(rules: &[CostRule], amount: u32) -> Option<XSpend> {
    rules.iter().find_map(|r| match r {
        CostRule::XOnlyColors { colors, distinct } => Some(XSpend {
            amount,
            colors: *colors,
            distinct: *distinct,
        }),
        _ => None,
    })
}

/// "Spend only mana produced by basic lands to cast ~": the sources that may produce the
/// mana that pays the spell's total cost.
pub fn only_from(rules: &[CostRule]) -> Option<crate::mana::SpendFilter> {
    rules.iter().find_map(|r| match r {
        CostRule::OnlyManaFrom(f) => Some(f.clone()),
        _ => None,
    })
}

/// "Spend only mana of the chosen color to activate this ability.": the whole generic
/// mana of the cost `generic`, payable only with mana of the color chosen for `src` (as
/// "Spend only [color] mana on X" restricts the part X represents).
pub fn chosen_color_spend(
    g: &Game,
    src: ObjectId,
    rules: &[CostRule],
    generic: u32,
) -> Option<XSpend> {
    if !rules.contains(&CostRule::OnlyChosenColor) {
        return None;
    }
    let colors = g
        .try_obj(src)
        .and_then(|o| o.choices.color)
        .map_or(ColorSet::NONE, ColorSet::single);
    Some(XSpend {
        amount: generic,
        colors,
        distinct: false,
    })
}

/// "You can't spend mana to cast this spell."
pub fn no_mana(rules: &[CostRule]) -> bool {
    rules.contains(&CostRule::NoMana)
}

/// How much of a cost's generic mana X still represents after the generic mana it had
/// before reductions (`before`, X included) became `after`: a cost reduction, or a way of
/// paying generic mana other than with mana (convoke, delve), may apply to the X part
/// (Drain Life: "Cost reducers can be used to reduce the X part of the mana cost"), and the
/// player applies it there first: that leaves the most freedom in what mana pays the rest.
pub fn x_left(x: u32, before: u32, after: u32) -> u32 {
    x.saturating_sub(before.saturating_sub(after)).min(after)
}

/// The colors whose mana symbols `p` may pay with life instead of mana, and the life each
/// costs ([`PlayerModification::PayLifeForMana`]): the cheapest for each color.
pub fn life_for_mana(g: &Game, p: PlayerId) -> Vec<(Color, u32)> {
    let mut out: Vec<(Color, u32)> = Vec::new();
    for m in &g.player(p).mods {
        if let PlayerModification::PayLifeForMana { color, life } = m {
            match out.iter_mut().find(|(c, _)| c == color) {
                Some((_, n)) => *n = (*n).min(*life),
                None => out.push((*color, *life)),
            }
        }
    }
    out
}

/// How `m` lets a player pay costs, if it does: with life rather than mana ([`life_for_mana`]), or
/// with mana as though it were mana of another type (CR 609.4b).
fn way_to_pay(m: &PlayerModification) -> Option<String> {
    match m {
        PlayerModification::PayLifeForMana { .. } => Some(format!("{m:?}")),
        PlayerModification::Custom(n) => spends_as_though(n).then(|| n.to_string()),
        _ => None,
    }
}

fn spends_as_though(name: &str) -> bool {
    name == crate::as_though::SPEND_AS_ANY_COLOR || crate::kw::spend_rules::is_as_though(name)
}

/// The ways `p` may pay costs ([`way_to_pay`]) that only static abilities of permanents allow, each
/// with those permanents.
fn ways_permitted(g: &Game, p: PlayerId) -> Vec<(String, Vec<ObjectId>)> {
    let mut given: Vec<(String, ObjectId)> = Vec::new();
    let on_player: Vec<String> = g.player(p).mods.iter().filter_map(way_to_pay).collect();
    if !on_player.is_empty() {
        for (src, ctl, e) in &g.statics.other {
            if let StaticEffect::PlayerEffect { affected, effect } = e {
                let applies = || g.player_filter_matches(affected, p, &Ctx::new(Some(*src), *ctl));
                let way = way_to_pay(effect).filter(|_| applies());
                given.extend(way.map(|w| (w, *src)));
            }
        }
    }
    // (Not what a resolved spell or ability allows too: False Dawn.)
    let of = |all: &[String], w: &str| all.iter().filter(|x| *x == w).count();
    let by_statics: Vec<String> = given.iter().map(|(w, _)| w.clone()).collect();
    let mut lasting = on_player.clone();
    lasting.retain(|w| of(&on_player, w) > of(&by_statics, w));
    let customs = g.statics.customs.iter();
    let customs = customs.filter(|(_, ctl, n)| *ctl == p && spends_as_though(n));
    given.extend(customs.map(|(src, _, n)| (n.to_string(), *src)));
    let mut ways: Vec<(String, Vec<ObjectId>)> = Vec::new();
    for (way, src) in given {
        match ways.iter_mut().find(|(w, _)| *w == way) {
            Some((_, all)) => all.push(src),
            None => ways.push((way, vec![src])),
        }
    }
    let there = |o: &ObjectId| g.is_in_zone(*o, crate::object::Zone::Battlefield);
    ways.retain(|(w, from)| !lasting.contains(w) && from.iter().all(there));
    ways
}

/// A permanent for each way `p` may pay costs that nothing but permanents' static abilities allows
/// ("For each {B} in a cost, you may pay 2 life rather than pay that mana."): it must be on the
/// battlefield as a cost is paid that way, after the mana abilities are activated (CR 601.2g-h,
/// 611.3b).
pub(crate) fn permitting(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    let ways = ways_permitted(g, p).into_iter();
    ways.filter_map(|(_, from)| from.first().copied()).collect()
}

/// A copy of the game in which `p` may not pay costs in the ways that only permanents allow
/// ([`permitting`]).
pub(crate) fn without_permitted(g: &Game, p: PlayerId) -> Game {
    let ways = ways_permitted(g, p);
    let gone = |way: &str| ways.iter().any(|(w, _)| w == way);
    let mut then = crate::mana_abilities::looking_ahead(g);
    let mods = &mut then.players[p.idx()].mods;
    mods.retain(|m| !way_to_pay(m).is_some_and(|w| gone(&w)));
    then.statics
        .customs
        .retain(|(_, ctl, n)| *ctl != p || !gone(n));
    then
}

/// Records the mana spent on the X of the spell `spell`, limited to mana of particular
/// colors ("the amount of {B} spent on X").
pub fn record_x_mana(g: &mut Game, spell: ObjectId, mana: &[crate::mana::ManaType]) {
    let o = &mut g.objects[spell.0 as usize];
    if o.zone != crate::object::Zone::Stack {
        return;
    }
    if let Some(si) = o.stack.as_mut() {
        si.cast.mana_spent_on_x.extend_from_slice(mana);
    }
}

/// `Value::Custom` prefix: "the amount of {B} spent on X" (`"mana spent on X: B"`), the
/// mana of that type spent on the resolving spell's X ([`record_x_mana`]).
pub const MANA_SPENT_ON_X: &str = "mana spent on X: ";

/// `Value::Custom` name for "the amount of [type] mana spent on X".
pub fn mana_spent_on_x_value(t: crate::mana::ManaType) -> Value {
    Value::Custom(format!("{MANA_SPENT_ON_X}{t:?}").into())
}

struct ManaSpentOnX;

impl crate::kw::KeywordRules for ManaSpentOnX {
    fn kinds(&self) -> &'static [crate::keywords::KeywordKind] {
        &[]
    }

    fn custom_value(&self, g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<i64> {
        let t = name.strip_prefix(MANA_SPENT_ON_X)?;
        let t = crate::mana::ManaType::ALL
            .into_iter()
            .find(|x| format!("{x:?}") == t)?;
        Some(g.cast_info(ctx).map_or(0, |c| {
            c.mana_spent_on_x.iter().filter(|m| **m == t).count() as i64
        }))
    }
}

inventory::submit! { crate::kw::KeywordRegistration(&ManaSpentOnX) }
