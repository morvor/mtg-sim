//! CR 702.132 Assist: a static ability that modifies the rules of paying for the spell
//! with assist (CR 601.2g–h). If the spell's total cost includes a generic mana component,
//! before its caster activates mana abilities they may choose another player, who may pay
//! for any amount of the generic mana in the total cost (with mana from their own mana
//! abilities and mana pool) before the caster begins to pay the rest (CR 702.132a).
//!
//! By default a teammate is chosen (if one could pay) and pays as much as they can; an
//! opponent pays nothing unless their agent says otherwise. For the check whether a spell
//! could be cast, the mana of any other player is counted. The mana the other player pays
//! is recorded as mana spent to cast the spell, with the caster's.
//!
//! No rule makes several instances of assist redundant (compare CR 702.51d), so each works on its
//! own (CR 113.2c): a spell with assist that Yume, Chronicler of Valor gives assist too can be
//! paid for by two other players.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::Illegal;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{ManaCost, SpendContext};
use crate::object::Characteristics;
use crate::types::*;

pub struct Assist;

/// What the spell's controller is asked: whom they choose to help.
pub const CHOOSE_HELPER: &str = "Choose a player to assist";
/// What that player is asked, by its beginning.
pub const PAY_HOW_MUCH: &str = "Assist: pay how much of the ";

/// The spending context of mana spent on `spell` (by any player).
fn spend_for(g: &Game, spell: ObjectId) -> SpendContext {
    let chars = &g.obj(spell).chars;
    SpendContext {
        is_spell: true,
        is_ability: false,
        card_types: chars.card_types,
        subtypes: chars.subtypes.to_vec(),
        all_creature_types: super::changeling::every_creature_type(chars),
        has_x: chars.mana_cost.as_ref().is_some_and(|m| m.has_x()),
        source: Some(spell),
        any_color: vec![],
        check_only: false,
        class_level: false,
        cost_of: Some(crate::rule_statics::payment::CostOf::Spell),
        ..Default::default()
    }
}

/// The players `p` may choose to help: any other within their range of influence (CR 801.5a).
fn helpers(g: &Game, p: PlayerId) -> Vec<PlayerId> {
    let near = |q: PlayerId| crate::multiplayer::range::player_in_range(g, p, q);
    g.player_ids()
        .into_iter()
        .filter(|q| *q != p && g.player(*q).in_game() && near(*q))
        .collect()
}

/// How many players a spell with the characteristics `chars` lets its controller choose: one for
/// each instance of assist.
fn instances(chars: &Characteristics) -> usize {
    let assist = |k: &&Keyword| k.kind == KeywordKind::Assist;
    chars.keywords().filter(assist).count()
}

/// The most mana that other players could pay for a spell of `p`'s with the characteristics
/// `chars`. Whether an opponent would isn't known until they're asked.
pub(super) fn most_help(g: &Game, p: PlayerId, chars: &Characteristics) -> u32 {
    let each = helpers(g, p).into_iter().map(|q| g.max_mana_available(q));
    let mut each: Vec<u32> = each.collect();
    each.sort_unstable_by_key(|n| std::cmp::Reverse(*n));
    each.into_iter().take(instances(chars)).sum()
}

/// What `find` finds of a spell with assist counting on as much help as another player could give.
/// (For what can't be paid for without: by default no opponent helps.)
pub(crate) fn counting_on_help<T>(g: &mut Game, find: impl FnOnce(&mut Game) -> T) -> T {
    let before = std::mem::replace(&mut g.special.counts_on_help, true);
    let found = find(g);
    g.special.counts_on_help = before;
    found
}

/// `p` chooses a player other than those in `chosen` to help pay for `spell`, if anyone.
fn choose_helper(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    chosen: &[PlayerId],
) -> Option<PlayerId> {
    let mut others = helpers(g, p);
    others.retain(|q| !chosen.contains(q));
    if others.is_empty() {
        return None;
    }
    let mut teammates = g.teammates(p);
    teammates.retain(|q| others.contains(q));
    // (An opponent helps only where what that could pay for is looked for.)
    if g.special.counts_on_help {
        teammates.clone_from(&others);
        teammates.sort_by_cached_key(|q| std::cmp::Reverse(g.max_mana_available(*q)));
    }
    let default_helper = teammates
        .iter()
        .copied()
        .find(|q| g.max_mana_available(*q) > 0);
    match g.ask(
        p,
        crate::decision::Decision::ChooseEntities {
            source: Some(spell),
            prompt: CHOOSE_HELPER.into(),
            candidates: others.iter().map(|q| Entity::Player(*q)).collect(),
            min: 0,
            max: 1,
        },
    ) {
        crate::decision::Answer::Entities(v) if v.len() <= 1 => v
            .first()
            .and_then(|e| e.player())
            .filter(|q| others.contains(q)),
        _ => default_helper,
    }
}

/// `helper`, chosen by `p`, may pay for any amount of the generic mana in `cost`.
fn help(g: &mut Game, p: PlayerId, helper: PlayerId, spell: ObjectId, cost: &mut Cost) {
    let generic = cost.mana.as_ref().map_or(0, |m| m.generic_amount());
    let can = generic.min(g.max_mana_available(helper));
    let prompt = format!("{PAY_HOW_MUCH}{generic} generic mana?");
    if can == 0 {
        // Without mana there's no choice (register `questions-only-for-a-choice`).
        g.ask_number(helper, Some(spell), &prompt, 0, 0);
        return;
    }
    let willing = g.special.counts_on_help || g.teammates(p).contains(&helper);
    let default = if willing { can } else { 0 };
    let n = match g.ask(
        helper,
        crate::decision::Decision::ChooseNumber {
            source: Some(spell),
            prompt,
            min: 0,
            max: can as i64,
        },
    ) {
        crate::decision::Answer::Number(n) if (0..=can as i64).contains(&n) => n as u32,
        _ => default,
    };
    if n == 0 {
        return;
    }
    let snapshot = g.clone();
    let spend = spend_for(g, spell);
    let ctx = Ctx::new(Some(spell), helper);
    match g.pay_total_cost(
        helper,
        &Cost::mana(ManaCost::generic(n)),
        Some(spell),
        &spend,
        &ctx,
    ) {
        Ok(paid) => {
            if let Some(m) = cost.mana.as_mut() {
                m.reduce_generic(n);
            }
            // That mana was spent to cast the spell too (e.g. "the amount of mana spent to
            // cast this spell").
            if let Some(si) = g.objects[spell.0 as usize].stack.as_mut() {
                si.cast.mana_spent.extend(paid.mana_spent.iter().cloned());
                si.cast.assisted_by.push(helper);
            }
            g.log(|g| format!("{helper} assists with {n} mana for {}", g.describe(spell)));
        }
        Err(_) => {
            // The helper couldn't pay after all: nothing was paid.
            g.roll_back(snapshot);
        }
    }
}

impl KeywordRules for Assist {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Assist]
    }

    /// (Called once for all instances of assist. Whom one of them chose isn't offered for
    /// another: they could pay it all for the first. Nor is anyone once no one is chosen.)
    fn pay_mana_otherwise(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        _kw: &Keyword,
        cost: &mut Cost,
    ) -> Result<(), Illegal> {
        let mut chosen = Vec::new();
        for _ in 0..instances(&g.obj(spell).chars) {
            if cost.mana.as_ref().is_none_or(|m| m.generic_amount() == 0) {
                break;
            }
            let Some(helper) = choose_helper(g, p, spell, &chosen) else {
                break;
            };
            chosen.push(helper);
            help(g, p, helper, spell, cost);
        }
        Ok(())
    }

    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        _card: ObjectId,
        chars: &Characteristics,
        _kw: &Keyword,
        _method: &crate::object::CastMethod,
        cost: &mut Cost,
    ) {
        // CR 702.132a: any other player may help, an opponent too. Whether they would isn't
        // known until they're asked; if they don't, the casting is reversed (CR 734.1;
        // register `castability-is-optimistic`).
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(most_help(g, p, chars));
        }
    }
}

inventory::submit! { KeywordRegistration(&Assist) }
