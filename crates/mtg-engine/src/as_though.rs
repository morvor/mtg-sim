//! "As though" effects (CR 609.4): a player may do something as though a condition were
//! true, for the purposes of that effect only.

use crate::ability::PlayerModification;
use crate::game::Game;
use crate::mana::{ManaCost, ManaSymbol};
use crate::object::Zone;
use crate::types::*;

/// "Players may spend mana as though it were mana of any color."
pub const SPEND_AS_ANY_COLOR: &str = "spend mana as though any color";
/// "You may play lands and cast spells from other players' graveyards as though those
/// cards were in your graveyard."
pub const OTHER_GRAVEYARDS_AS_YOURS: &str = "other graveyards as though yours";

fn has(g: &Game, p: PlayerId, name: &str) -> bool {
    g.player(p)
        .has_mod(|m| matches!(m, PlayerModification::Custom(n) if n == name))
}

/// Whether `p` may spend mana as though it were mana of any color (CR 609.4b).
pub fn spends_as_any_color(g: &Game, p: PlayerId) -> bool {
    has(g, p, SPEND_AS_ANY_COLOR)
}

/// The mana a player needs to pay for a cost. If they may spend mana as though it were
/// mana of any color, any mana can pay a colored symbol — but the cost itself and the
/// mana actually spent don't change (CR 609.4b): the symbol isn't generic mana, and one of
/// whose colors `p` may pay with life rather than mana ("For each {B} in a cost, you may pay
/// 2 life rather than pay that mana", K'rrik, Son of Yawgmoth) can still be paid with that
/// life ([`ManaSymbol::paid_with_any_mana_by`]). The symbols stay as they are for a player
/// who may spend other mana "only as though it were colorless mana"
/// ([`crate::kw::spend_rules::limits_other_mana`]).
pub fn payment_cost(g: &Game, p: PlayerId, cost: &ManaCost) -> ManaCost {
    if !has(g, p, SPEND_AS_ANY_COLOR) || crate::kw::spend_rules::limits_other_mana(g, p) {
        return cost.clone();
    }
    let mut c = cost.clone();
    for s in c.symbols.iter_mut() {
        if matches!(
            s,
            ManaSymbol::Colored(_)
                | ManaSymbol::Hybrid(..)
                | ManaSymbol::TwoHybrid(_)
                | ManaSymbol::ColorlessHybrid(_)
        ) {
            *s = s.paid_with_any_mana_by().unwrap_or(ManaSymbol::Generic(1));
        }
    }
    c
}

/// Whether `card` is in player `p`'s graveyard for the purposes of playing it: it is, or
/// it's in another player's graveyard and `p` may play cards from there as though they
/// were in their own graveyard.
pub fn in_graveyard_for(g: &Game, p: PlayerId, card: crate::types::ObjectId) -> bool {
    match g.obj(card).zone {
        Zone::Graveyard(q) => q == p || has(g, p, OTHER_GRAVEYARDS_AS_YOURS),
        _ => false,
    }
}

/// Cards in other players' graveyards that `p` may play as though they were in their
/// own graveyard.
pub fn other_graveyard_cards(g: &Game, p: PlayerId) -> Vec<crate::types::ObjectId> {
    if !has(g, p, OTHER_GRAVEYARDS_AS_YOURS) {
        return vec![];
    }
    g.players
        .iter()
        .filter(|q| q.id != p)
        .flat_map(|q| q.graveyard.iter().copied())
        .collect()
}

/// What a creature would do as though it had haste (CR 302.6 with 609.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HasteUse {
    /// Attack (CR 508.1a): `Some(target)` attacking that player, planeswalker, or battle;
    /// `None` attacking anything at all.
    Attack(Option<crate::types::Entity>),
    /// `p` activates its {T}/{Q} abilities (see `activation_costs::as_though_haste`).
    Activate(PlayerId),
}

/// CR 302.6: whether `o` is a creature whose {T} and {Q} abilities `p` can't activate yet: it
/// came under its controller's control this turn, and neither has haste nor may be used as though
/// it had (CR 609.4).
pub(crate) fn summoning_sick(g: &Game, p: PlayerId, o: &crate::object::GameObject) -> bool {
    o.is_creature()
        && o.summoning_sick
        && !o.has_keyword(crate::keywords::KeywordKind::Haste)
        && !as_though_haste(g, o.id, HasteUse::Activate(p))
}

/// Whether an effect lets `creature` do something as though it had haste: attack
/// ("can attack as though it had haste", `Restriction::AttackAsThoughHaste`) or activate
/// its {T}/{Q} abilities ("you may activate abilities of creatures you control as though
/// those creatures had haste", `ActivationPermission::as_though_haste`). It doesn't have
/// haste (Frenzied Saddlebrute ruling): only the summoning sickness rule (CR 302.6) is
/// waived for that action.
pub fn as_though_haste(g: &Game, creature: crate::types::ObjectId, what: HasteUse) -> bool {
    use crate::ability::Restriction;
    use crate::eval::Ctx;
    use crate::types::Entity;
    let target = match what {
        HasteUse::Activate(p) => return crate::activation_costs::as_though_haste(g, p, creature),
        HasteUse::Attack(t) => t,
    };
    g.all_restrictions().iter().any(|(s, c, r, locked)| {
        let Restriction::AttackAsThoughHaste {
            attackers,
            defender,
        } = r
        else {
            return false;
        };
        let ctx = Ctx::new(*s, *c);
        if !g.restriction_applies(creature, attackers, &ctx, locked) {
            return false;
        }
        let (Some(pf), Some(t)) = (defender, target) else {
            return true;
        };
        // "... your opponents and planeswalkers your opponents control".
        let player = match t {
            Entity::Player(p) => p,
            Entity::Object(o) if g.obj(o).is(CardType::Planeswalker) => g.obj(o).controller,
            Entity::Object(_) => return false,
        };
        g.player_filter_matches(pf, player, &ctx)
    })
}
