//! Noted mana (CR 607.2e): "Note the type of mana spent to pay this activation cost." with
//! "Add one mana of ~'s last noted type." (Jeweled Amulet), and "note the type and amount
//! of mana spent to pay this activation cost" with "Add ~'s last noted type and amount of
//! mana." (Ice Cauldron).
//!
//! * [`crate::ability::Effect::NoteManaSpent`] notes, as the ability resolves, the mana spent to pay its
//!   cost (recorded on the ability on the stack as it was paid), for the abilities linked
//!   to it: the note is kept on the source object (a new object after a zone change has
//!   none, CR 400.7), and noting again replaces it ("the last noted"). Only mana spent on
//!   this ability counts (Ice Cauldron's ruling: it doesn't see the value of X), and of that
//!   only what paid the activation cost itself, not a cost increase (CR 602.2b, 601.2f;
//!   Suppression Field's {2} is another cost). Which mana paid for which part is its
//!   controller's to say as the cost is paid ([`choose_paid`]): for one type to note, the type
//!   of the mana that paid the activation cost (interpretation `jeweled-amulet-several-types`);
//!   for an amount, the mana to leave out (`noted-mana-excludes-cost-increases`).
//! * [`crate::ability::ManaProduction::Noted`] adds the noted mana: one mana of the noted type, or each
//!   noted mana. With nothing noted, the ability adds no mana (CR 607.5a; Jeweled
//!   Amulet's ruling: a charge counter put there some other way gives no mana).

use crate::ability::{AbilityKind, ActivatedAbility};
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::ManaType;
use crate::object::StackKind;

/// Key in `StackInfo::chosen_values` recording the type of mana that paid an ability's
/// activation cost ([`choose_paid`]), as an index into `ManaType::ALL`.
const PAID_WITH_KEY: u16 = u16::MAX - 2;

/// Keys in `StackInfo::chosen_values`, one for each type of `ManaType::ALL` (this one plus the
/// type's index): how much of the mana of that type paid an increase of the activation cost,
/// for an ability that notes the amount ([`choose_paid`]).
const PAID_INCREASE_KEY: u16 = 0x7a00;

/// The types among `spent`, in the order they're listed in.
fn types_of(spent: &[ManaType]) -> Vec<ManaType> {
    let all = ManaType::ALL.iter().copied();
    all.filter(|t| spent.contains(t)).collect()
}

/// As the ability `id` of `src` is activated, once its costs are paid: when it notes the mana
/// "spent to pay this activation cost" and an increase was paid too, its controller says which
/// of the mana spent paid the activation cost. An opponent who responds knows it.
pub(crate) fn choose_paid(
    g: &mut Game,
    id: crate::types::ObjectId,
    src: crate::types::ObjectId,
    act: &ActivatedAbility,
) {
    let Some(si) = g.obj(id).stack.as_deref() else {
        return;
    };
    let spent = si.cast.mana_spent.clone();
    let Some(amount) = notes_amount(act) else {
        return;
    };
    if amount {
        let x = si.x.unwrap_or(0).max(0) as u32;
        let own = act.cost.mana.as_ref();
        let own = own.map_or(0, |m| m.mana_value_with_x(x)) as usize;
        choose_increase(g, id, src, spent, own);
    } else {
        choose_type(g, id, src, &spent);
    }
}

/// Whether the ability notes the mana spent to activate it, and if so whether it notes the
/// amount as well as the type.
fn notes_amount(act: &ActivatedAbility) -> Option<bool> {
    let body = serde_json::to_string(&act.body).ok()?;
    let (_, rest) = body.split_once("\"NoteManaSpent\":{\"amount\":")?;
    Some(rest.starts_with("true"))
}

/// For "the type of mana spent": the type of the mana that paid the activation cost.
fn choose_type(
    g: &mut Game,
    id: crate::types::ObjectId,
    src: crate::types::ObjectId,
    spent: &[ManaType],
) {
    let types = types_of(spent);
    if types.len() < 2 {
        return;
    }
    let names = types.iter().map(|t| format!("{t:?}")).collect();
    let prompt = "Which type of mana paid the activation cost (and is noted)?";
    let p = g.obj(id).controller;
    let i = g.ask_option(p, Some(src), prompt, names);
    let t = types[i.min(types.len() - 1)];
    let k = ManaType::ALL.iter().position(|x| *x == t).unwrap_or(0);
    if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
        si.chosen_values.insert(PAID_WITH_KEY, k as i64);
    }
    g.log(|g| format!("{p} says {t:?} paid {}'s activation cost", g.describe(src)));
}

/// For "the type and amount of mana spent": the mana that paid an increase, which is as much as
/// was spent beyond `own`, the activation cost printed on the ability (with the X chosen).
fn choose_increase(
    g: &mut Game,
    id: crate::types::ObjectId,
    src: crate::types::ObjectId,
    mut spent: Vec<ManaType>,
    own: usize,
) {
    let p = g.obj(id).controller;
    let mut increase: Vec<ManaType> = vec![];
    while spent.len() > own {
        // Colorless first: the default leaves out what is worth least.
        let types: Vec<ManaType> = [ManaType::C]
            .into_iter()
            .chain(ManaType::ALL.iter().copied().filter(|t| *t != ManaType::C))
            .filter(|t| spent.contains(t))
            .collect();
        // (With X = 0 all of it paid the increase: nothing to choose.)
        let i = if types.len() > 1 && own > 0 {
            let names = types.iter().map(|t| format!("{t:?}")).collect();
            let prompt = "Which mana spent paid for the cost increase (and isn't noted)?";
            g.ask_option(p, Some(src), prompt, names)
        } else {
            0
        };
        let t = types[i.min(types.len() - 1)];
        if let Some(k) = spent.iter().position(|m| *m == t) {
            increase.push(spent.remove(k));
        }
    }
    if increase.is_empty() {
        return;
    }
    if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
        for (k, t) in ManaType::ALL.iter().enumerate() {
            let n = increase.iter().filter(|m| *m == t).count();
            if n > 0 {
                let key = PAID_INCREASE_KEY + k as u16;
                si.chosen_values.insert(key, n as i64);
            }
        }
    }
    g.log(|g| {
        let what = g.describe(src);
        format!("{spent:?} paid {what}'s activation cost, {increase:?} its increase")
    });
}

/// The mana spent to activate the ability `id` on the stack that it notes: one mana of the type
/// that paid the activation cost, or with `amount` all the mana that did, as its controller said
/// as they paid ([`choose_paid`]).
fn paid(g: &Game, id: crate::types::ObjectId, amount: bool) -> Vec<ManaType> {
    let Some(si) = g.try_obj(id).and_then(|o| o.stack.as_deref()) else {
        return vec![];
    };
    let said = |key: u16| si.chosen_values.get(&key).copied();
    let mut noted = si.cast.mana_spent.clone();
    // (No mana was spent to activate a copy of the ability, CR 707.10.)
    if noted.is_empty() {
        return noted;
    }
    if !amount {
        let said = said(PAID_WITH_KEY).and_then(|k| ManaType::ALL.get(k as usize).copied());
        return said
            .or_else(|| types_of(&noted).first().copied())
            .into_iter()
            .collect();
    }
    for (k, t) in ManaType::ALL.iter().enumerate() {
        for _ in 0..said(PAID_INCREASE_KEY + k as u16).unwrap_or(0) {
            if let Some(i) = noted.iter().position(|m| m == t) {
                noted.remove(i);
            }
        }
    }
    noted
}

/// The mana the ability `id` on the stack is about to note, known to every player since its
/// controller paid; `None` for other spells and abilities.
pub fn to_be_noted(g: &Game, id: crate::types::ObjectId) -> Option<Vec<ManaType>> {
    let si = g.try_obj(id)?.stack.as_deref()?;
    let StackKind::Activated { ability, .. } = &si.kind else {
        return None;
    };
    let AbilityKind::Activated(act) = &ability.kind else {
        return None;
    };
    Some(paid(g, id, notes_amount(act)?))
}

/// [`crate::ability::Effect::NoteManaSpent`].
pub fn note(g: &mut Game, amount: bool, ctx: &mut Ctx) {
    let Some(src) = ctx.source else {
        return;
    };
    let noted = ctx.stack_obj.map_or(vec![], |id| paid(g, id, amount));
    // "X can be zero. This places a zero mana counter on the Cauldron." (nothing is left to add
    // later); a type is noted only if mana was spent.
    if noted.is_empty() && !amount {
        return;
    }
    g.log(|g| format!("{} notes {noted:?}", g.describe(src)));
    set(g, src, noted, ctx);
}

fn set(g: &mut Game, src: crate::types::ObjectId, mana: Vec<ManaType>, ctx: &mut Ctx) {
    crate::choices::own_choice(ctx, |then| then.mana = mana.clone());
    g.objects[src.0 as usize]
        .linked_choices
        .entry(ctx.link)
        .or_default()
        .mana = mana;
}

/// [`crate::ability::ManaProduction::Noted`]: the mana the ability adds.
pub fn produced(g: &Game, amount: bool, ctx: &Ctx) -> Vec<ManaType> {
    let noted = g
        .linked_choice(ctx)
        .map(|c| c.mana.clone())
        .unwrap_or_default();
    if amount {
        noted
    } else {
        noted.into_iter().take(1).collect()
    }
}
