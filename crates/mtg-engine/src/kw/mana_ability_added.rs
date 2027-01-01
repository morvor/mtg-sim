//! Mana added by abilities, as referents and triggers (CR 605.1b, 106.12):
//!
//! - "Whenever a land's ability causes you to add one or more mana of the chosen color,
//!   add an additional one mana of that color." (Caged Sun): `TriggerCond::Custom`
//!   [`trigger_name`] on `Event::AbilityAddedMana` (an ability of a land resolved and added
//!   mana to that player's pool: an activated mana ability, with or without {T} in its cost,
//!   or an ability that used the stack, such as Crumbling Vestige's; interpretation
//!   `caged-sun-hears-abilities-that-arent-mana-abilities`). It's a triggered mana ability
//!   (CR 605.1b), resolving at once.
//! - "Add one mana of any color. ~ becomes that color until end of turn." (Foraging
//!   Wickermaw): the colors of the mana an `AddMana` instruction just added are kept for the
//!   rest of the resolution ([`record_added`]), and the `Modification::Custom`
//!   [`BECOMES_COLOR_ADDED`] becomes those colors as the effect is created.

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::ManaType;
use crate::object::{EventInfo, ObjKind};
use crate::types::*;

/// `TriggerCond::Custom` prefix: `mana ability added:<card type>:<you|any>`.
pub const TRIGGER: &str = "mana ability added:";

/// The trigger's name for an ability of a permanent of `card_type` adding mana to `you`
/// (the trigger's controller) or to any player.
pub fn trigger_name(card_type: CardType, you: bool) -> String {
    format!("{TRIGGER}{card_type:?}:{}", if you { "you" } else { "any" })
}

/// Whether a `TriggerCond::Custom` name is this trigger (a triggered mana ability's
/// trigger, CR 605.1b).
pub fn is_mana_ability_trigger(name: &str) -> bool {
    name.starts_with(TRIGGER)
}

/// Whether the trigger named `name` ([`trigger_name`]), of an ability `ctl` controls, triggers
/// on an ability of `obj` adding mana to `p`'s mana pool.
pub fn triggers_on(g: &Game, name: &str, ctl: PlayerId, obj: ObjectId, p: PlayerId) -> bool {
    let Some((ty, who)) = name.strip_prefix(TRIGGER).and_then(|r| r.split_once(':')) else {
        return false;
    };
    let ty = CardType::ALL.iter().find(|t| format!("{t:?}") == ty);
    ty.is_some_and(|ty| g.try_obj(obj).is_some_and(|o| o.chars.is(*ty)))
        && (who == "any" || p == ctl)
}

/// `Modification::Custom`: the object becomes the color(s) of the mana just added.
pub const BECOMES_COLOR_ADDED: &str = "mana added:becomes that color";

/// The `Ctx::nums` key of the colors of the mana just added.
const ADDED_COLORS: crate::ability::Var = crate::ability::vars::USER + 14_300;

/// Records the colors of the mana an instruction added.
pub fn record_added(ctx: &mut Ctx, added: &[ManaType]) {
    let mut cs = ColorSet::NONE;
    for t in added {
        if let Some(c) = t.color() {
            cs.insert(c);
        }
    }
    ctx.nums.insert(ADDED_COLORS, cs.0 as i64);
}

/// The colors of the mana the last `AddMana` instruction added, if one did.
pub fn added_colors(ctx: &Ctx) -> Option<ColorSet> {
    ctx.nums
        .get(&ADDED_COLORS)
        .map(|n| ColorSet(*n as u8))
        .filter(|cs| !cs.is_colorless())
}

/// An ability on the stack resolving has added mana to `p`'s mana pool: kept until it has
/// resolved ([`resolved`]). (What mana abilities activated meanwhile add isn't its doing.)
pub fn by_resolving_ability(g: &mut Game, p: PlayerId, mana: &[ManaType], ctx: &Ctx) {
    let Some(id) = ctx.stack_obj.filter(|id| g.resolving == Some(*id)) else {
        return;
    };
    if g.obj(id).kind != ObjKind::StackAbility {
        return;
    }
    match g.resolving_ability_mana.iter_mut().find(|(q, _)| *q == p) {
        Some((_, m)) => m.extend_from_slice(mana),
        None => g.resolving_ability_mana.push((p, mana.to_vec())),
    }
}

/// An ability of `source` that used the stack has resolved: the mana each player added
/// because of it is reported, as that of an activated mana ability is.
pub fn resolved(g: &mut Game, source: ObjectId) {
    for (player, mana) in std::mem::take(&mut g.resolving_ability_mana) {
        g.emit(Event::AbilityAddedMana {
            obj: source,
            player,
            mana,
        });
    }
}

struct ManaAbilityAdded;

impl KeywordRules for ManaAbilityAdded {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_trigger(
        &self,
        g: &Game,
        name: &str,
        _src: ObjectId,
        ctl: PlayerId,
        ev: &Event,
    ) -> Option<Vec<EventInfo>> {
        if !is_mana_ability_trigger(name) {
            return None;
        }
        let Event::AbilityAddedMana { obj, player, mana } = ev else {
            return Some(vec![]);
        };
        Some(if triggers_on(g, name, ctl, *obj, *player) {
            vec![EventInfo {
                object: Some(*obj),
                player: Some(*player),
                mana: mana.clone(),
                ..Default::default()
            }]
        } else {
            vec![]
        })
    }
}

inventory::submit! { KeywordRegistration(&ManaAbilityAdded) }
