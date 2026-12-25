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
//!   controller's to say: for one type to note, the type of the mana that paid the activation
//!   cost, as the cost is paid ([`choose_type`], interpretation `jeweled-amulet-several-types`);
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
/// activation cost ([`choose_type`]), as an index into `ManaType::ALL`.
const PAID_WITH_KEY: u16 = u16::MAX - 2;

/// The types among `spent`, in the order they're listed in.
fn types_of(spent: &[ManaType]) -> Vec<ManaType> {
    let all = ManaType::ALL.iter().copied();
    all.filter(|t| spent.contains(t)).collect()
}

/// As the ability `id` of `src` is activated, once its costs are paid: when mana of several
/// types was spent and the ability notes "the type of mana spent to pay this activation
/// cost", its controller says which of them paid that cost, rather than an increase of it.
pub(crate) fn choose_type(
    g: &mut Game,
    id: crate::types::ObjectId,
    src: crate::types::ObjectId,
    act: &ActivatedAbility,
) {
    let types = match g.obj(id).stack.as_deref() {
        Some(si) => types_of(&si.cast.mana_spent),
        None => return,
    };
    let notes_a_type = || {
        serde_json::to_string(&act.body)
            .is_ok_and(|s| s.contains("\"NoteManaSpent\":{\"amount\":false"))
    };
    if types.len() < 2 || !notes_a_type() {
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
}

/// [`crate::ability::Effect::NoteManaSpent`].
pub fn note(g: &mut Game, amount: bool, ctx: &mut Ctx) {
    let Some(src) = ctx.source else {
        return;
    };
    let si = ctx
        .stack_obj
        .and_then(|s| g.try_obj(s))
        .and_then(|o| o.stack.as_deref());
    let spent = si.map_or(vec![], |si| si.cast.mana_spent.clone());
    let paid_with = si.and_then(|si| si.chosen_values.get(&PAID_WITH_KEY).copied());
    if spent.is_empty() {
        // "X can be zero. This places a zero mana counter on the Cauldron." (nothing is
        // left to add later).
        if amount {
            set(g, src, vec![], ctx);
        }
        return;
    }
    let noted = if amount {
        leave_out_increase(g, src, spent, ctx)
    } else {
        // The type that paid the activation cost, chosen as it was paid ([`choose_type`]).
        let paid_with = paid_with.and_then(|k| ManaType::ALL.get(k as usize).copied());
        let t = paid_with.unwrap_or_else(|| types_of(&spent)[0]);
        vec![t]
    };
    g.log(|g| format!("{} notes {noted:?}", g.describe(src)));
    set(g, src, noted, ctx);
}

/// `spent` without the mana that paid for a cost increase: as much as was spent beyond the
/// activation cost printed on the ability (with the X chosen), of the types its controller
/// says.
fn leave_out_increase(
    g: &mut Game,
    src: crate::types::ObjectId,
    mut spent: Vec<ManaType>,
    ctx: &Ctx,
) -> Vec<ManaType> {
    let own = ctx
        .stack_obj
        .and_then(|s| g.try_obj(s))
        .and_then(|o| o.stack.as_deref())
        .and_then(|si| match &si.kind {
            StackKind::Activated { ability, .. } => match &ability.kind {
                AbilityKind::Activated(a) => {
                    let x = si.x.unwrap_or(0).max(0) as u32;
                    let mana = a.cost.mana.as_ref();
                    Some(mana.map_or(0, |m| m.mana_value_with_x(x)) as usize)
                }
                _ => None,
            },
            _ => None,
        })
        .unwrap_or(spent.len());
    while spent.len() > own {
        // Colorless first: the default leaves out what is worth least.
        let types: Vec<ManaType> = [ManaType::C]
            .into_iter()
            .chain(ManaType::ALL.iter().copied().filter(|t| *t != ManaType::C))
            .filter(|t| spent.contains(t))
            .collect();
        let i = if types.len() > 1 {
            let names = types.iter().map(|t| format!("{t:?}")).collect();
            let prompt = "Which mana spent paid for the cost increase (and isn't noted)?";
            g.ask_option(ctx.controller, Some(src), prompt, names)
        } else {
            0
        };
        let t = types[i.min(types.len() - 1)];
        if let Some(k) = spent.iter().position(|m| *m == t) {
            spent.remove(k);
        }
    }
    spent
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
