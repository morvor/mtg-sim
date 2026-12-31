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

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::Illegal;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{ManaCost, SpendContext};
use crate::types::*;

pub struct Assist;

/// What the spell's controller is asked: whom they choose to help.
pub const CHOOSE_HELPER: &str = "Choose a player to assist";
/// What that player is asked, by its beginning.
pub const PAY_HOW_MUCH: &str = "Assist: pay how much of the ";

/// The spending context of mana spent on `spell` (by any player).
fn spend_for(g: &Game, spell: ObjectId) -> SpendContext {
    let chars = &g.obj(spell).chars;
    // "Spend only mana produced by creatures to cast this spell" is about all of it.
    let method = g.obj(spell).stack.as_deref().map(|si| &si.cast.method);
    let only_from = method.and_then(|m| {
        let rules = crate::payment_rules::spell_rules_for(chars, m);
        crate::payment_rules::only_from(&rules)
    });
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
        only_from,
        ..Default::default()
    }
}

/// How much of `generic` mana of the total cost of `spell` the player `q` could pay, with mana
/// that may be spent on it.
fn payable_by(g: &Game, q: PlayerId, spell: ObjectId, generic: u32) -> u32 {
    let most = generic.min(g.max_mana_available(q));
    let spend = spend_for(g, spell);
    let pays = |n: &u32| {
        crate::mana_abilities::payable_by(g, q, &ManaCost::generic(*n), &spend, Some(spell))
    };
    (1..=most).rev().find(pays).unwrap_or(0)
}

/// The players `p` may choose to help: any other within their range of influence (CR 801.5a).
fn helpers(g: &Game, p: PlayerId) -> Vec<PlayerId> {
    let near = |q: PlayerId| crate::multiplayer::range::player_in_range(g, p, q);
    g.player_ids()
        .into_iter()
        .filter(|q| *q != p && g.player(*q).in_game() && near(*q))
        .collect()
}

/// The most mana another player could pay for a spell of `p`'s with assist. Whether an opponent
/// would isn't known until they're asked.
pub(super) fn most_help(g: &Game, p: PlayerId) -> u32 {
    let most = helpers(g, p).into_iter().map(|q| g.max_mana_available(q));
    most.max().unwrap_or(0)
}

/// What `find` finds of a spell with assist counting on as much help as another player could give.
/// (For what can't be paid for without: by default no opponent helps.)
pub(crate) fn counting_on_help<T>(g: &mut Game, find: impl FnOnce(&mut Game) -> T) -> T {
    let before = std::mem::replace(&mut g.special.counts_on_help, true);
    let found = find(g);
    g.special.counts_on_help = before;
    found
}

impl KeywordRules for Assist {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Assist]
    }

    fn pay_mana_otherwise(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        _kw: &Keyword,
        cost: &mut Cost,
    ) -> Result<(), Illegal> {
        let generic = cost.mana.as_ref().map_or(0, |m| m.generic_amount());
        if generic == 0 {
            return Ok(());
        }
        let others = helpers(g, p);
        if others.is_empty() {
            return Ok(());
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
            .find(|q| payable_by(g, *q, spell, generic) > 0);
        let chosen = match g.ask(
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
        };
        let Some(helper) = chosen else {
            return Ok(());
        };
        let can = payable_by(g, helper, spell, generic);
        let prompt = format!("{PAY_HOW_MUCH}{generic} generic mana?");
        if can == 0 {
            // Without mana there's no choice (register `questions-only-for-a-choice`).
            g.ask_number(helper, Some(spell), &prompt, 0, 0);
            return Ok(());
        }
        let default = if teammates.contains(&helper) { can } else { 0 };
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
            return Ok(());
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
                // That mana was spent to cast the spell too (e.g. "the amount of mana spent
                // to cast this spell").
                if let Some(si) = g.objects[spell.0 as usize].stack.as_mut() {
                    si.cast.mana_spent.extend(paid.mana_spent.iter().cloned());
                }
                g.log(|g| format!("{helper} assists with {n} mana for {}", g.describe(spell)));
            }
            Err(_) => {
                // The helper couldn't pay after all: nothing was paid.
                g.roll_back(snapshot);
            }
        }
        Ok(())
    }

    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        _card: ObjectId,
        _chars: &crate::object::Characteristics,
        _kw: &Keyword,
        _method: &crate::object::CastMethod,
        cost: &mut Cost,
    ) {
        // CR 702.132a: any other player may help, an opponent too. Whether they would isn't
        // known until they're asked; if they don't, the casting is reversed (CR 734.1;
        // register `castability-is-optimistic`).
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(most_help(g, p));
        }
    }
}

inventory::submit! { KeywordRegistration(&Assist) }
