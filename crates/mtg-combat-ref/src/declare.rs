//! Declarations of attackers and blockers, and the structured result of checking one.

use serde::{Deserialize, Serialize};

use crate::cost::{Cost, Resources};
use crate::model::{Filter, ObjectId, PlayerId, Target, Targets};

/// One creature declared as an attacker and what it attacks (508.1a-b).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredAttacker {
    pub creature: ObjectId,
    pub target: Target,
}

/// A proposed declaration of attackers (508.1).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttackDeclaration {
    #[serde(default)]
    pub attackers: Vec<DeclaredAttacker>,
    /// Bands announced (508.1e, 702.22c).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<Vec<ObjectId>>,
    /// The most the attacking player is able and willing to pay in total for costs to
    /// attack (508.1h), compared with the total's mana symbols; `None`: no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_payable: Option<u32>,
    /// What the paying players can pay with: each listed player's share of the total cost
    /// must be payable (508.1j). Players not listed aren't checked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<Resources>,
}

/// One creature declared as a blocker and the attacking creature(s) it blocks (509.1a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredBlocker {
    pub creature: ObjectId,
    pub attackers: Vec<ObjectId>,
}

/// A proposed declaration of blockers (509.1).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockDeclaration {
    /// The defending player declaring (802.4: each defending player declares separately
    /// when several are attacked). `None`: the only defending player, or the defending team
    /// under the shared team turns option (805.10d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<PlayerId>,
    #[serde(default)]
    pub blockers: Vec<DeclaredBlocker>,
    /// The most the declaring player(s) can and will pay for costs to block (509.1d),
    /// compared with the total's mana symbols.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_payable: Option<u32>,
    /// As for attacks: each listed player's share of the total cost must be payable (509.1f).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<Resources>,
}

/// One separately payable cost to attack or block (508.1h, 509.1d), and where it comes from:
/// an instance of the creature's own "can't attack/block unless" ability (by its position
/// among the creature's abilities: `{"own": 2}`), the same against one attacker it blocks
/// (Hipparion: `{"own_against": [2, attacker]}`), an attacker's "can't be blocked unless
/// defending player pays ... for each creature blocking it" (`{"attacker_ability": [attacker,
/// index]}`), or a tax effect (by its index in `State::effects`: `{"effect": 0}`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CostPart {
    Own(usize),
    OwnAgainst(usize, ObjectId),
    AttackerAbility(ObjectId, usize),
    Effect(usize),
}

/// A cost the declaration incurs: who pays it for which creature, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostItem {
    /// The attacking or blocking creature it's paid for.
    pub creature: ObjectId,
    /// That creature's controller, who pays it.
    pub player: PlayerId,
    /// What the attacker attacks (costs to attack).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    pub part: CostPart,
    pub cost: Cost,
}

/// A requirement (508.1d, 509.1c). Each instance counts once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "requirement")]
pub enum Requirement {
    /// "[creature] attacks each combat if able"
    Attacks { creature: ObjectId },
    /// "[creature] attacks [targets] if able": obeyed only by attacking one of the targets
    /// (goad's "attacks a player other than [goader]" is `{"player_other_than": [goader]}`).
    AttacksTarget {
        creature: ObjectId,
        targets: Targets,
    },
    /// "If [another creature matching `if_attacks`] attacks, [creature] attacks if able":
    /// obeyed unless the condition holds, the creature doesn't attack, and it could join the
    /// declaration (reading 24).
    AttacksIf {
        creature: ObjectId,
        if_attacks: Filter,
    },
    /// "[player] must attack [targets] with at least one creature if able" (Trove of
    /// Temptation): obeyed when any creature that player controls attacks one of them.
    PlayerAttacks { player: PlayerId, targets: Targets },
    /// "[creature] blocks each combat if able"
    Blocks { creature: ObjectId },
    /// "[creature] blocks [attacker] if able" (Lure, Crashing Boars, provoke)
    BlocksAttacker {
        creature: ObjectId,
        attacker: ObjectId,
    },
    /// "[attacker] must be blocked if able"
    IsBlocked { attacker: ObjectId },
    /// "[attacker] must be blocked by [filter / N or more / exactly one] if able": obeyed
    /// when `at_least` <= (declared blockers of it matching `filter`) <= `at_most`.
    IsBlockedBy {
        attacker: ObjectId,
        filter: Filter,
        at_least: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at_most: Option<u32>,
    },
}

/// Whether a declaration obeys a requirement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementStatus {
    pub requirement: Requirement,
    pub obeyed: bool,
}

/// Why a declaration is illegal. Each variant names the rule it comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "violation")]
pub enum Violation {
    /// 508.1a / 509.1a: the creature isn't controlled by the declaring player.
    NotControlledByDeclaringPlayer { creature: ObjectId },
    /// 506.3: only creatures attack or block.
    NotACreature { creature: ObjectId },
    /// 508.1a / 509.1a: battles can't attack or block.
    IsBattle { creature: ObjectId },
    /// 508.1a / 509.1a: must be untapped.
    Tapped { creature: ObjectId },
    /// 508.1a, 302.6: no haste and not controlled continuously since the turn began.
    SummoningSick { creature: ObjectId },
    /// The same creature is declared twice.
    DeclaredTwice { creature: ObjectId },
    /// 506.2, 508.1b, 310.9b, 801.3: not something this creature can attack.
    InvalidAttackTarget {
        creature: ObjectId,
        target: Target,
        reason: String,
    },
    /// "can't attack [targets]": its own ability (`effect: None`) or `state.effects[effect]`.
    CantAttackTarget {
        creature: ObjectId,
        target: Target,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        effect: Option<usize>,
    },
    /// 702.3b
    Defender { creature: ObjectId },
    /// "can't attack" (its own ability)
    CantAttack { creature: ObjectId },
    /// "can't attack" from `state.effects[effect]`
    CantAttackByEffect { creature: ObjectId, effect: usize },
    /// 506.5: "can't attack alone"
    CantAttackAlone { creature: ObjectId },
    /// "can only attack alone"
    CanOnlyAttackAlone { creature: ObjectId },
    /// "can't attack unless [N other creatures matching a filter] also attack"
    CantAttackUnlessOthersAttack { creature: ObjectId },
    /// "can't block unless [N other creatures matching a filter] also block"
    CantBlockUnlessOthersBlock { creature: ObjectId },
    /// "No more than N creatures can attack"
    TooManyAttackers { max: u32, declared: u32 },
    /// "No more than N creatures can attack [targets]" (`state.effects[effect]`)
    TooManyAttackersAt {
        effect: usize,
        max: u32,
        declared: u32,
    },
    /// "can't attack a player it has already attacked this turn"
    AlreadyAttackedPlayer {
        creature: ObjectId,
        player: PlayerId,
    },
    /// "No more than N creatures can attack [player]"
    TooManyAttackersAgainst {
        player: PlayerId,
        max: u32,
        declared: u32,
    },
    /// 702.22c: a band member isn't a declared attacker.
    BandMemberNotAttacking { creature: ObjectId },
    /// 702.22c: each creature may be a member of only one band.
    BandMemberInTwoBands { creature: ObjectId },
    /// 702.22c: not a legal band composition.
    IllegalBand { band: Vec<ObjectId>, reason: String },
    /// 702.22d: all creatures in a band attack the same player, planeswalker or battle.
    BandSplitTargets { band: Vec<ObjectId> },
    /// 509.1a: the creature it blocks isn't attacking (or isn't attacking this player).
    NotBlockable {
        blocker: ObjectId,
        attacker: ObjectId,
        reason: String,
    },
    /// 509.1a: a creature declared as a blocker must block a creature.
    BlocksNothing { blocker: ObjectId },
    /// The same attacker is listed twice for one blocker.
    BlocksSameAttackerTwice {
        blocker: ObjectId,
        attacker: ObjectId,
    },
    /// "can't block" (its own ability)
    CantBlock { creature: ObjectId },
    /// "can't block" from `state.effects[effect]`
    CantBlockByEffect { creature: ObjectId, effect: usize },
    /// 506.5: "can't block alone"
    CantBlockAlone { creature: ObjectId },
    /// 509.1a: blocks more creatures than it can (one, plus "can block an additional ...").
    TooManyAttackersBlocked {
        blocker: ObjectId,
        max: u32,
        declared: u32,
    },
    /// 702.9b
    Flying {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.28b (either direction)
    Shadow {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.31b
    Horsemanship {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.36b
    Fear {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.13b
    Intimidate {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.118b
    Skulk {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.14c: the defending player controls `land`.
    Landwalk {
        attacker: ObjectId,
        blocker: ObjectId,
        land: ObjectId,
    },
    /// 702.16f
    Protection {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// "can't be blocked"
    CantBeBlocked {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// "can't be blocked except by [filter]"
    CantBeBlockedExceptBy {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// "can't be blocked by [filter]"
    CantBeBlockedBy {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// "can be blocked only by creatures in the same sector" (702.158e)
    OtherSector {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// "can block only creatures with [filter]"
    CanBlockOnly {
        attacker: ObjectId,
        blocker: ObjectId,
    },
    /// 702.111b: blocked by fewer than two creatures.
    Menace { attacker: ObjectId, blockers: u32 },
    /// "can't be blocked except by N or more creatures"
    MinBlockers {
        attacker: ObjectId,
        min: u32,
        blockers: u32,
    },
    /// "can't be blocked by more than N creatures"
    MaxBlockers {
        attacker: ObjectId,
        max: u32,
        blockers: u32,
    },
    /// "can't be blocked unless all creatures defending player controls block it"
    NotAllCreaturesBlock {
        attacker: ObjectId,
        missing: Vec<ObjectId>,
    },
    /// "No more than N creatures can block"
    TooManyBlockers { max: u32, declared: u32 },
    /// 508.1h / 509.1d: the total cost is more than the player can pay.
    CostUnaffordable { total: u32, max_payable: u32 },
    /// 508.1j / 509.1f: the player can't pay their share of the total cost with the
    /// declaration's resources.
    CostUnpayable {
        player: PlayerId,
        total: Cost,
        reason: String,
    },
    /// 508.1d: fewer requirements obeyed than possible without violating a restriction
    /// (and without paying a cost this declaration doesn't pay); `witness` obeys `max`.
    AttackRequirementsNotMaximized {
        obeyed: u32,
        max: u32,
        witness: Vec<DeclaredAttacker>,
    },
    /// 509.1c: as above, for blockers.
    BlockRequirementsNotMaximized {
        obeyed: u32,
        max: u32,
        witness: Vec<DeclaredBlocker>,
    },
}

/// The result of checking a declaration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationCheck {
    pub legal: bool,
    /// Every violated restriction, the unaffordable cost and/or the unmaximized
    /// requirements; empty iff `legal`.
    pub violations: Vec<Violation>,
    /// Every requirement in effect and whether the declaration obeys it.
    pub requirements: Vec<RequirementStatus>,
    /// How many requirements the declaration obeys.
    pub obeyed: u32,
    /// The most requirements any declaration could obey without violating a restriction
    /// and without paying a cost this declaration doesn't pay (508.1d, 509.1c: a player is
    /// never required to pay a cost, but paying one doesn't excuse a creature from its
    /// requirements).
    pub max_obeyable: u32,
    /// The total cost to attack / block (508.1h, 509.1d): its mana symbols (for costs of
    /// generic mana alone, the generic mana).
    pub total_cost: u32,
    /// The whole total cost (508.1h, 509.1d).
    #[serde(default)]
    pub total: Cost,
    /// Each cost the declaration incurs, per creature (and attacker blocked), in declaration
    /// order.
    #[serde(default)]
    pub costs: Vec<CostItem>,
}

impl DeclarationCheck {
    pub(crate) fn finish(
        violations: Vec<Violation>,
        requirements: Vec<RequirementStatus>,
        max_obeyable: u32,
        costs: Vec<CostItem>,
    ) -> DeclarationCheck {
        let obeyed = requirements.iter().filter(|r| r.obeyed).count() as u32;
        let total = Cost::sum(costs.iter().map(|c| &c.cost));
        DeclarationCheck {
            legal: violations.is_empty(),
            violations,
            requirements,
            obeyed,
            max_obeyable,
            total_cost: total.mana_symbols(),
            total,
            costs,
        }
    }
}

/// The cost violations of a declaration (508.1h-j, 509.1d-f): the total's mana symbols
/// against `max_payable`, and each listed player's share against their resources.
pub(crate) fn cost_problems(
    state: &crate::model::State,
    costs: &[CostItem],
    max_payable: Option<u32>,
    resources: &[Resources],
    declared: &std::collections::BTreeSet<ObjectId>,
    tapped_by_attacking: &std::collections::BTreeSet<ObjectId>,
) -> Vec<Violation> {
    let mut v = vec![];
    let total = Cost::sum(costs.iter().map(|c| &c.cost));
    if let Some(max) = max_payable {
        if total.mana_symbols() > max {
            v.push(Violation::CostUnaffordable {
                total: total.mana_symbols(),
                max_payable: max,
            });
        }
    }
    for r in resources {
        let share = Cost::sum(
            costs
                .iter()
                .filter(|c| c.player == r.player)
                .map(|c| &c.cost),
        );
        if share.is_zero() {
            continue;
        }
        if let Err(reason) =
            crate::cost::payable(state, r.player, &share, r, declared, tapped_by_attacking)
        {
            v.push(Violation::CostUnpayable {
                player: r.player,
                total: share,
                reason,
            });
        }
    }
    v
}

/// The cap on the number of alternative declarations the requirement search enumerates.
pub const SEARCH_CAP: u128 = 1 << 22;
