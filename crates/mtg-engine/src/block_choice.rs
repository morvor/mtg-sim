//! Effects that give another player the declaration of blockers: "you choose which
//! creatures block this combat and how those creatures block" (Odric, Master Tactician;
//! Master Warcraft; Melee), "creatures your opponents control block this turn if able, and
//! you choose how those creatures block" (Brutal Hordechief).
//!
//! The player the effect names makes the defending players' declaration of blockers
//! (CR 509.1) in their place. The declaration still follows the rules for blocking: only
//! creatures the defending players control block, restrictions and requirements apply
//! (CR 509.1a–c), and the player may choose that a creature won't block. If several such
//! effects apply to a defending player's creatures, the one that began last wins.

use crate::game::Game;
use crate::types::PlayerId;

/// `Restriction::Custom` name of a rule-modifying effect: its controller chooses which
/// creatures block and how they block.
pub const CHOOSES_BLOCKS: &str = "combat: controller chooses how creatures block";

/// `Restriction::Custom` name of a rule-modifying effect: its controller chooses how the
/// creatures their opponents control block.
pub const CHOOSES_OPPONENTS_BLOCKS: &str =
    "combat: controller chooses how opponents' creatures block";

/// `Restriction::Custom` name of a static ability: the attacking player chooses how each
/// creature blocks each combat (Invasion Plans): they declare blockers instead of the
/// defending players.
pub const ATTACKING_PLAYER_CHOOSES_BLOCKS: &str =
    "combat: attacking player chooses how creatures block";

/// Whether the players who'd pay the costs to block of a declaration `decider` made agree
/// to pay them: a player may decline to pay the costs of blocks another player chose for
/// their creatures (then a new set of blocks must be proposed). The decider's own costs
/// are accepted.
pub fn costs_accepted(
    g: &mut Game,
    decider: PlayerId,
    decl: &[(crate::types::ObjectId, crate::types::ObjectId)],
) -> bool {
    for (p, cost) in crate::combat::block_costs_by_player(g, decl) {
        if p == decider {
            continue;
        }
        let prompt = format!(
            "{} for the blocks another player chose?",
            crate::prompts::cost_to_pay(&cost)
        );
        if !g.ask_yes_no(p, None, &prompt, true) {
            return false;
        }
    }
    true
}

/// The player who declares blockers instead of the defending players `defenders`, if an
/// effect says so: the controller of the latest such effect that applies to all their
/// creatures and whose controller is still in the game. "The attacking player" is the
/// active player (CR 506.2), even one out of range of the effect's controller (CR 801.5c);
/// with shared team turns, the attacking player the effect's controller chooses (CR 805.10c).
pub fn block_decider(g: &mut Game, defenders: &[PlayerId]) -> Option<PlayerId> {
    let (source, controller, attacking) = crate::prohibitions::customs_on(g, defenders)
        .rev()
        .find_map(|(name, source, by)| {
            let theirs = || defenders.iter().all(|d| g.are_opponents(by, *d));
            let attacking = match name {
                CHOOSES_BLOCKS => false,
                CHOOSES_OPPONENTS_BLOCKS if theirs() => false,
                ATTACKING_PLAYER_CHOOSES_BLOCKS => true,
                _ => return None,
            };
            (attacking || g.player(by).in_game()).then_some((source, by, attacking))
        })?;
    if !attacking {
        return Some(controller);
    }
    let ctx = crate::eval::Ctx::new(source, controller);
    let candidates = crate::teams::attacking_player_candidates(g, &ctx);
    crate::teams::choose_one_attacking_player(g, controller, source, &candidates)
        .filter(|p| g.player(*p).in_game())
}
