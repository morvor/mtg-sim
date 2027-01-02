//! Prohibitions on what can happen to objects ([`Restriction::CantBe`]): "can't become
//! untapped" (no untapping at all, CR 701.26b), "can't phase in" (CR 702.26), "can't be
//! equipped" (CR 301.5c), "can't be enchanted by other Auras" (CR 303.4), "can't become
//! suspected" (CR 701.60); "can't be turned face up" is `rule_statics::face_up`. Each
//! check is a hook where the engine would otherwise perform that action.
//!
//! And the restrictions that go by a name ([`customs_on`]).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Zone;
use crate::types::{ObjectId, PlayerId};

/// The names of the custom restrictions ([`Restriction::Custom`]) on all of `players`, each
/// with its effect's source and controller: static abilities', then resolved effects' in the
/// order they began. Most of these effects name no player ("Players can't cycle cards.", "You
/// choose which creatures attack this turn."): they're on the players within range of the
/// effect's controller (CR 801.10).
pub fn customs_on<'a>(
    g: &'a Game,
    players: &'a [PlayerId],
) -> impl DoubleEndedIterator<Item = (&'a str, Option<ObjectId>, PlayerId)> {
    let statics = g.statics.restrictions.iter();
    let statics = statics.map(|(s, c, r)| (Some(*s), *c, r));
    let effects = g.rule_effects.iter();
    let effects = effects.map(|e| (e.source, e.controller, &e.restriction));
    statics.chain(effects).filter_map(move |(s, c, r)| {
        let Restriction::Custom(name) = r else {
            return None;
        };
        let reaches = |p: &PlayerId| crate::multiplayer::range::sees_player(g, c, s, *p);
        let on_all = players.iter().all(reaches);
        on_all.then_some((name.as_str(), s, c))
    })
}

/// The restrictions of this kind that apply to `id`: (source, controller).
fn applying(g: &Game, id: ObjectId, action: ObjectAction) -> Vec<Option<ObjectId>> {
    g.all_restrictions()
        .into_iter()
        .filter(|(s, c, r, locked)| match r {
            Restriction::CantBe { what, action: a } if *a == action => {
                g.restriction_applies(id, what, &Ctx::new(*s, *c), locked)
            }
            _ => false,
        })
        .map(|(s, ..)| s)
        .collect()
}

/// Whether `action` can't happen to `id`.
pub fn object_cant(g: &Game, id: ObjectId, action: ObjectAction) -> bool {
    if !g.is_live(id) {
        return false;
    }
    !applying(g, id, action).is_empty()
}

/// Whether the Aura `aura` can't enchant `target` because of "can't be enchanted by
/// other Auras" (an Aura with that ability can still enchant it).
pub fn aura_prohibited(g: &Game, aura: ObjectId, target: ObjectId) -> bool {
    if !g.is_live(target) {
        return false;
    }
    applying(g, target, ObjectAction::EnchantedByOtherAuras)
        .iter()
        .any(|s| *s != Some(aura))
}

/// Whether "can't be enchanted" (CR 303.4) stops an Aura from being attached to `target`
/// ([`ObjectAction::Enchanted`]; `newly`: also [`ObjectAction::NewlyEnchanted`], "This
/// effect doesn't remove Auras already attached", which stops only new attachments).
pub fn cant_be_enchanted(g: &Game, target: ObjectId, newly: bool) -> bool {
    object_cant(g, target, ObjectAction::Enchanted)
        || (newly && object_cant(g, target, ObjectAction::NewlyEnchanted))
}

/// Whether "other players can't gain control of [it]" stops `player` from gaining
/// control of `id` from `from`, its controller so far: a restriction controlled by `from`
/// applies to it (evaluated as `from` controls it). It's about permanents ("noncreature
/// artifacts you control", CR 109.2): a spell can change hands (Commandeer).
pub fn control_gain_prohibited(g: &Game, id: ObjectId, from: PlayerId, player: PlayerId) -> bool {
    if player == from || !g.is_live(id) || g.obj(id).zone != Zone::Battlefield {
        return false;
    }
    g.all_restrictions()
        .into_iter()
        .any(|(s, c, r, locked)| match r {
            Restriction::CantBe {
                what,
                action: ObjectAction::ControlGainedByOthers,
            } => {
                c == from
                    && c != player
                    && g.restriction_applies(id, &what, &Ctx::new(s, c), &locked)
            }
            _ => false,
        })
}

/// Whether spells and abilities `by` controls may target `id` as though it didn't have
/// `keyword` ([`Restriction::TargetableAsThoughNo`]).
pub fn targetable_as_though_no(
    g: &Game,
    id: ObjectId,
    by: PlayerId,
    keyword: crate::keywords::KeywordKind,
) -> bool {
    g.all_restrictions()
        .into_iter()
        .any(|(s, c, r, locked)| match r {
            Restriction::TargetableAsThoughNo {
                what,
                by: who,
                keyword: k,
            } if k == keyword => {
                let ctx = Ctx::new(s, c);
                g.player_filter_matches(&who, by, &ctx)
                    && g.restriction_applies(id, &what, &ctx, &locked)
            }
            _ => false,
        })
}
