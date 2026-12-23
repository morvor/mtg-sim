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
//!   controller's to say: for one type to note, the type (interpretation
//!   `jeweled-amulet-several-types`); for an amount, the mana to leave out
//!   (`noted-mana-excludes-cost-increases`).
//! * [`crate::ability::ManaProduction::Noted`] adds the noted mana: one mana of the noted type, or each
//!   noted mana. With nothing noted, the ability adds no mana (CR 607.5a; Jeweled
//!   Amulet's ruling: a charge counter put there some other way gives no mana).

use crate::ability::AbilityKind;
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::ManaType;
use crate::object::StackKind;

/// [`crate::ability::Effect::NoteManaSpent`].
pub fn note(g: &mut Game, amount: bool, ctx: &mut Ctx) {
    let Some(src) = ctx.source else {
        return;
    };
    let spent: Vec<ManaType> = ctx
        .stack_obj
        .and_then(|s| g.try_obj(s))
        .and_then(|o| o.stack.as_deref())
        .map(|si| si.cast.mana_spent.clone())
        .unwrap_or_default();
    if spent.is_empty() {
        // "X can be zero. This places a zero mana counter on the Cauldron." (nothing is
        // left to add later).
        if amount {
            set(g, src, ctx.link, vec![]);
        }
        return;
    }
    let noted = if amount {
        leave_out_increase(g, src, spent, ctx)
    } else {
        let types: Vec<ManaType> = ManaType::ALL
            .iter()
            .copied()
            .filter(|t| spent.contains(t))
            .collect();
        let t = if types.len() > 1 {
            let names = types.iter().map(|t| format!("{t:?}")).collect();
            let i = g.ask_option(
                ctx.controller,
                Some(src),
                "Note which type of mana spent?",
                names,
            );
            types[i.min(types.len() - 1)]
        } else {
            types[0]
        };
        vec![t]
    };
    g.log(|g| format!("{} notes {noted:?}", g.describe(src)));
    set(g, src, ctx.link, noted);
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

fn set(g: &mut Game, src: crate::types::ObjectId, link: u16, mana: Vec<ManaType>) {
    g.objects[src.0 as usize]
        .linked_choices
        .entry(link)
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
