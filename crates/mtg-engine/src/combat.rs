//! Combat (CR 506–511): declaring attackers and blockers, evasion and combat
//! restrictions/requirements (with requirement maximization, CR 508.1d / 509.1c), costs to
//! attack and block, combat damage assignment (including trample, first strike, double
//! strike, deathtouch), creatures put onto the battlefield attacking or blocking, removal
//! from combat, and combat timing windows (CR 506.8).

use crate::ability::*;
use crate::as_though::{as_though_haste, HasteUse};
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::{EventInfo, Zone};
use crate::turn::Step;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AttackerInfo {
    pub id: ObjectId,
    /// What it's attacking (player, planeswalker, or battle). `None` if that was removed
    /// from combat (CR 506.4c).
    pub target: Option<Entity>,
    /// What it was attacking when declared (CR 508.5, 508.7a).
    pub original_target: Option<Entity>,
    /// Declared as an attacker (vs put onto the battlefield attacking, CR 508.4).
    pub declared: bool,
    pub blocked: bool,
    /// Blocking creatures in the order they were declared.
    pub blockers: Vec<ObjectId>,
    /// Band this attacker is part of (CR 702.22).
    pub band: Option<u32>,
    /// The defending player for this creature (CR 508.5): the player it's attacking, the
    /// controller of the planeswalker it's attacking, or the protector of the battle it's
    /// attacking, as of the time it started attacking that player or permanent.
    pub defending_player: Option<PlayerId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlockerInfo {
    pub id: ObjectId,
    pub blocking: Vec<ObjectId>,
    pub declared: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CombatState {
    pub attacking_player: Option<PlayerId>,
    /// All attacking players (more than one with the shared team turns option, CR 506.2b).
    pub attacking_players: Vec<PlayerId>,
    pub defending_players: Vec<PlayerId>,
    pub attackers: Vec<AttackerInfo>,
    pub blockers: Vec<BlockerInfo>,
    /// A first-strike combat damage step has happened this combat.
    pub first_strike_step: bool,
    /// Creatures that had first strike or double strike as the first combat damage step began.
    pub first_strikers: Vec<ObjectId>,
    /// Creatures that "had to attack" (CR 506.7).
    pub had_to_attack: Vec<ObjectId>,
    pub attackers_declared: bool,
    pub blockers_declared: bool,
    /// A combat damage step began this combat (CR 506.8).
    pub damage_step_began: bool,
    /// Any creature was declared as an attacker or put onto the battlefield attacking this
    /// combat (CR 508.8).
    pub any_attackers: bool,
    /// Attackers as declared (CR 506.5, 506.6, 508.6, 508.7a).
    pub declared_attackers: Vec<(ObjectId, Entity)>,
    /// Creatures declared as blockers (CR 506.5).
    pub declared_blockers: Vec<ObjectId>,
    /// Attackers removed from combat, with the defending player they had (CR 508.5).
    pub removed_attackers: Vec<(ObjectId, PlayerId)>,
    /// Attackers removed from combat, with the player, planeswalker, or battle they were
    /// attacking (e.g. for ninjutsu, CR 702.49c).
    #[serde(default)]
    pub removed_attack_targets: Vec<(ObjectId, Entity)>,
    /// Who controlled each creature as it was declared as an attacker, and the power it had
    /// then ("if you attacked with creatures with total power 6 or greater this combat",
    /// "each opponent you attacked this combat"): in the order of `declared_attackers`.
    #[serde(default)]
    pub declared_by: Vec<(PlayerId, i32)>,
    /// Every (blocker, attacker) pair that existed this combat, in order (declared or by
    /// an effect), kept when creatures leave combat ("creatures that were blocked by that
    /// creature this combat"). Recorded by `kw/block_history.rs`.
    #[serde(default)]
    pub block_history: Vec<(ObjectId, ObjectId)>,
}

impl CombatState {
    pub fn attacker(&self, id: ObjectId) -> Option<&AttackerInfo> {
        self.attackers.iter().find(|a| a.id == id)
    }
    pub fn attack_target(&self, id: ObjectId) -> Option<Entity> {
        self.attacker(id).and_then(|a| a.target)
    }
    pub fn is_blocked(&self, id: ObjectId) -> bool {
        self.attacker(id).is_some_and(|a| a.blocked)
    }
    /// An unblocked creature: an attacking creature that isn't blocked, once blockers have
    /// been declared (CR 509.1h) or when it entered attacking after that (CR 508.4d).
    pub fn is_unblocked(&self, id: ObjectId) -> bool {
        self.blockers_declared && self.attacker(id).is_some_and(|a| !a.blocked)
    }
    pub fn blockers_of(&self, attacker: ObjectId) -> Vec<ObjectId> {
        self.attacker(attacker)
            .map(|a| a.blockers.clone())
            .unwrap_or_default()
    }
    pub fn blocking(&self, blocker: ObjectId) -> Vec<ObjectId> {
        self.blockers
            .iter()
            .find(|b| b.id == blocker)
            .map(|b| b.blocking.clone())
            .unwrap_or_default()
    }
    /// Defending player for an attacking creature (CR 508.5). If it's no longer attacking,
    /// the player it was attacking before it was removed from combat.
    pub fn defending_player_of(&self, g: &Game, attacker: ObjectId) -> Option<PlayerId> {
        let Some(a) = self.attacker(attacker) else {
            return self
                .removed_attackers
                .iter()
                .rev()
                .find(|(id, _)| *id == attacker)
                .map(|(_, p)| *p);
        };
        if let Some(p) = a.defending_player {
            return Some(p);
        }
        let t = a.target.or(a.original_target)?;
        Some(entity_defender(g, t))
    }
    /// Whether the creature was the only creature declared as an attacker (CR 506.5).
    pub fn attacked_alone(&self, id: ObjectId) -> bool {
        self.declared_attackers.len() == 1 && self.declared_attackers[0].0 == id
    }
}

/// The player an attack on `t` is directed at: the player, the planeswalker's controller,
/// or the battle's protector (CR 508.5).
pub fn entity_defender(g: &Game, t: Entity) -> PlayerId {
    match t {
        Entity::Player(p) => p,
        Entity::Object(o) => {
            let ob = g.obj(o);
            if ob.is(CardType::Battle) {
                crate::battle::protector(g, o).unwrap_or(ob.controller)
            } else {
                ob.controller
            }
        }
    }
}

impl Game {
    pub fn is_attacking(&self, id: ObjectId) -> bool {
        self.combat
            .as_ref()
            .is_some_and(|c| c.attackers.iter().any(|a| a.id == id))
    }
    pub fn is_blocking(&self, id: ObjectId) -> bool {
        self.combat
            .as_ref()
            .is_some_and(|c| c.blockers.iter().any(|b| b.id == id))
    }
    pub fn attackers(&self) -> Vec<ObjectId> {
        self.combat
            .as_ref()
            .map(|c| c.attackers.iter().map(|a| a.id).collect())
            .unwrap_or_default()
    }
    pub fn blockers(&self) -> Vec<ObjectId> {
        self.combat
            .as_ref()
            .map(|c| c.blockers.iter().map(|b| b.id).collect())
            .unwrap_or_default()
    }
    /// Whether the creature "had to attack" this combat (CR 506.7).
    pub fn had_to_attack(&self, id: ObjectId) -> bool {
        self.combat
            .as_ref()
            .is_some_and(|c| c.had_to_attack.contains(&id))
    }

    /// Restrictions from statics ([`Game::cant_effects`]) and resolved effects, with their
    /// contexts.
    pub fn all_restrictions(
        &self,
    ) -> Vec<(
        Option<ObjectId>,
        PlayerId,
        Restriction,
        Option<Vec<ObjectId>>,
    )> {
        let mut v: Vec<(
            Option<ObjectId>,
            PlayerId,
            Restriction,
            Option<Vec<ObjectId>>,
        )> = self
            .cant_effects()
            .iter()
            .map(|(s, c, r)| (Some(*s), *c, r.clone(), None))
            .collect();
        for e in &self.rule_effects {
            v.push((
                e.source,
                e.controller,
                e.restriction.clone(),
                e.objects.clone(),
            ));
        }
        v
    }

    /// Whether a restriction's object filter applies to `id`. Effects that named specific
    /// objects ("target creature can't block this turn") are locked onto those objects; the
    /// filter's references to targets/the source were resolved then.
    pub(crate) fn restriction_applies(
        &self,
        id: ObjectId,
        f: &Filter,
        ctx: &Ctx,
        locked: &Option<Vec<ObjectId>>,
    ) -> bool {
        match locked {
            Some(v) => v.contains(&id) && self.matches_unlocked_parts(id, f, ctx),
            None => self.matches(id, f, ctx),
        }
    }

    /// Matches the parts of a locked filter that don't refer to specific objects.
    fn matches_unlocked_parts(&self, id: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
        match f {
            Filter::In(_) | Filter::Source | Filter::AttachedToSource => true,
            Filter::And(v) => v.iter().all(|x| self.matches_unlocked_parts(id, x, ctx)),
            Filter::Or(v) => v.iter().any(|x| self.matches_unlocked_parts(id, x, ctx)),
            other => self.matches(id, other, ctx),
        }
    }

    /// Number of restrictions of a kind applying to `id`.
    fn count_restrictions(
        &self,
        id: ObjectId,
        pick: impl Fn(&Restriction) -> Option<&Filter>,
    ) -> u32 {
        self.all_restrictions()
            .iter()
            .filter(|(s, c, r, locked)| match pick(r) {
                Some(f) => self.restriction_applies(id, f, &Ctx::new(*s, *c), locked),
                None => false,
            })
            .count() as u32
    }

    pub(crate) fn restricted_obj(
        &self,
        id: ObjectId,
        pick: impl Fn(&Restriction) -> Option<&Filter>,
    ) -> bool {
        self.count_restrictions(id, pick) > 0
    }

    /// Whether a creature can be declared as an attacker at all (CR 508.1a, 508.1c).
    pub fn can_attack(&self, id: ObjectId) -> bool {
        let o = self.obj(id);
        if o.zone != Zone::Battlefield
            || o.phased_out
            || !o.is_creature()
            || o.is(CardType::Battle)
            || o.tapped
        {
            return false;
        }
        // CR 302.6, 508.1a, unless an effect lets it attack as though it had haste.
        if o.summoning_sick
            && !o.has_keyword(KeywordKind::Haste)
            && !as_though_haste(self, id, HasteUse::Attack(None))
        {
            return false;
        }
        // CR 702.3b, unless an effect lets it attack as though it didn't have defender.
        if o.has_keyword(KeywordKind::Defender)
            && !self.restricted_obj(id, |r| match r {
                Restriction::AttackDespiteDefender(f)
                | Restriction::AttackPlayersDespiteDefender { attackers: f, .. } => Some(f),
                _ => None,
            })
        {
            return false;
        }
        !self.restricted_obj(id, |r| match r {
            Restriction::CantAttack(f) | Restriction::CantAttackOrBlock(f) => Some(f),
            _ => None,
        })
    }

    /// Whether an "attack players who ... as though it didn't have defender" restriction
    /// lets the creature `id` attack `target` (a player it covers).
    fn defender_may_attack_player(&self, id: ObjectId, target: Entity) -> bool {
        let Entity::Player(p) = target else {
            return false;
        };
        self.all_restrictions().iter().any(|(s, c, r, locked)| {
            let Restriction::AttackPlayersDespiteDefender { attackers, players } = r else {
                return false;
            };
            let mut ctx = Ctx::new(*s, *c);
            if !self.restriction_applies(id, attackers, &ctx, locked) {
                return false;
            }
            ctx.iter_player = Some(p);
            self.eval_cond(players, &ctx)
        })
    }

    /// Whether a creature can attack a specific player/planeswalker/battle.
    pub fn can_attack_target(&self, id: ObjectId, target: Entity) -> bool {
        // An effect that lets it attack as though it had haste may cover only some
        // players and planeswalkers (Frenzied Saddlebrute).
        let o = self.obj(id);
        if o.summoning_sick
            && !o.has_keyword(KeywordKind::Haste)
            && !as_though_haste(self, id, HasteUse::Attack(Some(target)))
        {
            return false;
        }
        // "can't attack you (or planeswalkers you control)": the player, a planeswalker
        // they control, or a battle they protect: (player, planeswalker?, battle?).
        let defender = match target {
            Entity::Player(p) => Some((p, false, false)),
            Entity::Object(o) if self.obj(o).is(CardType::Battle) => {
                Some((entity_defender(self, target), false, true))
            }
            Entity::Object(o) if self.obj(o).is(CardType::Planeswalker) => {
                Some((self.obj(o).controller, true, false))
            }
            Entity::Object(_) => None,
        };
        // "Each player may attack only the nearest opponent in the chosen direction"
        // (CR 508.1c).
        if let Some((p, _, is_battle)) = defender {
            if !crate::seats::attack_allowed(self, o.controller, p, is_battle) {
                return false;
            }
        }
        // "can attack players who ... as though it didn't have defender": only those
        // players, unless it can attack as though it didn't have defender at all.
        if o.has_keyword(KeywordKind::Defender)
            && !self.restricted_obj(id, |r| match r {
                Restriction::AttackDespiteDefender(f) => Some(f),
                _ => None,
            })
            && !self.defender_may_attack_player(id, target)
        {
            return false;
        }
        // "You can't be attacked [except by ...]" (CR 508.1c).
        if let Entity::Player(p) = target {
            if crate::game_rules::player_cant_be_attacked_by(self, p, id) {
                return false;
            }
        }
        // "can't attack a player it has already attacked this turn" (CR 508.6).
        if let Entity::Player(p) = target {
            if self.restricted_obj(id, |r| match r {
                Restriction::CantAttackPlayerAgain(f) => Some(f),
                _ => None,
            }) && crate::kw::block_history::players_attacked_by(self, id).contains(&p)
            {
                return false;
            }
        }
        // Goaded creatures can't attack the goading player if able to attack another (CR 701.15b) — enforced as a requirement.
        !self
            .all_restrictions()
            .iter()
            .any(|(s, c, r, locked)| match r {
                Restriction::CantAttackPlayer {
                    attackers,
                    defender: pf,
                    planeswalkers,
                    battles,
                } => {
                    let ctx = Ctx::new(*s, *c);
                    defender.is_some_and(|(p, is_pw, is_battle)| {
                        (!is_pw || *planeswalkers)
                            && (!is_battle || *battles)
                            && self.restriction_applies(id, attackers, &ctx, locked)
                            && self.player_filter_matches(pf, p, &ctx)
                    })
                }
                // "can't attack a permanent you control": a planeswalker or battle that
                // player controls (not one they protect).
                Restriction::CantAttackPermanents { attackers, what } => {
                    let ctx = Ctx::new(*s, *c);
                    matches!(target, Entity::Object(o) if self.matches(o, what, &ctx))
                        && self.restriction_applies(id, attackers, &ctx, locked)
                }
                _ => false,
            })
    }

    /// The players a creature is goaded by: goad actions (CR 701.15a) and static "is
    /// goaded" effects, which goad it for their source's controller.
    pub fn goaders(&self, id: ObjectId) -> Vec<PlayerId> {
        let mut out = self.obj(id).goaded_by.clone();
        for (s, c, r, locked) in self.all_restrictions() {
            if let Restriction::Goaded(f) = &r {
                // CR 701.15d: the same player goading it again has no effect.
                if !out.contains(&c) && self.restriction_applies(id, f, &Ctx::new(s, c), &locked) {
                    out.push(c);
                }
            }
        }
        out
    }

    /// Whether a creature can block at all (CR 509.1a).
    pub fn can_block_at_all(&self, id: ObjectId) -> bool {
        let o = self.obj(id);
        if o.zone != Zone::Battlefield || o.phased_out || !o.is_creature() || o.is(CardType::Battle)
        {
            return false;
        }
        // "Tapped creatures you control can block as though they were untapped" waives
        // only the requirement that blockers be untapped (Masako the Humorless ruling).
        if o.tapped
            && !self.restricted_obj(id, |r| match r {
                Restriction::BlockAsThoughUntapped(f) => Some(f),
                _ => None,
            })
        {
            return false;
        }
        !self.restricted_obj(id, |r| match r {
            Restriction::CantBlock(f) | Restriction::CantAttackOrBlock(f) => Some(f),
            _ => None,
        })
    }

    /// Whether `blocker` may block `attacker`, considering evasion and restrictions on
    /// individual blocks (CR 509.1b).
    pub fn can_block(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        if !self.can_block_at_all(blocker) || !self.is_attacking(attacker) {
            return false;
        }
        if !self.could_block_pair(blocker, attacker) {
            return false;
        }
        let b = self.obj(blocker);
        let a = self.obj(attacker);
        let bk = &b.chars;
        let ak = &a.chars;
        // Flying (702.9b)
        if ak.has_keyword(KeywordKind::Flying)
            && !bk.has_keyword(KeywordKind::Flying)
            && !bk.has_keyword(KeywordKind::Reach)
            && !self.blocks_ignoring(blocker, attacker, KeywordKind::Flying)
        {
            return false;
        }
        // Shadow (702.28b): see `kw/shadow.rs`.
        // Horsemanship (702.31b)
        if ak.has_keyword(KeywordKind::Horsemanship) && !bk.has_keyword(KeywordKind::Horsemanship) {
            return false;
        }
        // Fear (702.36b)
        if ak.has_keyword(KeywordKind::Fear)
            && !(bk.is(CardType::Artifact) || bk.colors.contains(Color::Black))
        {
            return false;
        }
        // Intimidate (702.13b)
        if ak.has_keyword(KeywordKind::Intimidate)
            && !(bk.is(CardType::Artifact) || bk.colors.intersects(ak.colors))
        {
            return false;
        }
        // Skulk (702.118b)
        if ak.has_keyword(KeywordKind::Skulk) && b.power() > a.power() {
            return false;
        }
        // Landwalk (702.14c): the lands of the attacker's defending player (508.5), the
        // player it's attacking: with shared team turns, not necessarily the blocker's
        // controller, a teammate of that player (805.10d–e).
        let ignore_landwalk = self.blocks_ignoring(blocker, attacker, KeywordKind::Landwalk);
        let defending = self
            .combat
            .as_ref()
            .and_then(|c| c.defending_player_of(self, attacker))
            .unwrap_or(b.controller);
        for kw in ak.keywords_of(KeywordKind::Landwalk) {
            if ignore_landwalk || crate::kw::landwalk::landwalk_ignored(self, kw) {
                continue;
            }
            if let Some(f) = &kw.filter {
                let ctx = Ctx::new(Some(attacker), a.controller);
                if self.permanents().any(|o| {
                    o.controller == defending && o.chars.is_land() && self.matches(o.id, f, &ctx)
                }) {
                    return false;
                }
            }
        }
        // Protection (702.16e): can't be blocked by creatures with the quality.
        if self.protected_from(attacker, blocker) {
            return false;
        }
        // Restrictions from effects. ("can't be blocked by creatures with greater power":
        // greater than the attacker's, `vars::AFFECTED`.)
        for (s, c, r, locked) in self.all_restrictions() {
            let mut ctx = Ctx::new(s, c);
            ctx.set_var(vars::AFFECTED, vec![Entity::Object(attacker)]);
            match &r {
                Restriction::CantBeBlocked(f)
                    if self.restriction_applies(attacker, f, &ctx, &locked) =>
                {
                    return false
                }
                Restriction::CantBeBlockedBy {
                    attacker: af,
                    blocker: bf,
                } if self.restriction_applies(attacker, af, &ctx, &locked)
                    && self.matches(blocker, bf, &ctx) =>
                {
                    return false
                }
                Restriction::CanBlockOnly {
                    blocker: bf,
                    attackers: af,
                } if self.matches(blocker, bf, &ctx) && !self.matches(attacker, af, &ctx) => {
                    return false
                }
                _ => {}
            }
        }
        crate::keyword_impls::extra_block_restrictions(self, blocker, attacker)
    }

    /// Whether `blocker` can block `attacker` as though `attacker` didn't have the evasion
    /// ability `evasion` ("can block Dragons as though it had reach", CR 609.4).
    pub fn blocks_ignoring(
        &self,
        blocker: ObjectId,
        attacker: ObjectId,
        evasion: KeywordKind,
    ) -> bool {
        self.all_restrictions()
            .iter()
            .any(|(s, c, r, locked)| match r {
                Restriction::BlockIgnoringEvasion {
                    blocker: bf,
                    attackers,
                    evasion: e,
                } => {
                    let ctx = Ctx::new(*s, *c);
                    *e == evasion
                        && self.restriction_applies(blocker, bf, &ctx, locked)
                        && self.matches(attacker, attackers, &ctx)
                }
                _ => false,
            })
    }

    /// The blocker's controller must be defending against the attacker (CR 509.1a): the
    /// attacker is attacking them, a planeswalker they control, or a battle they protect.
    /// With shared team turns, any player on the defending team (CR 805.10d).
    pub(crate) fn could_block_pair(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        let Some(c) = &self.combat else { return false };
        let Some(dp) = c.defending_player_of(self, attacker) else {
            return false;
        };
        let bc = self.obj(blocker).controller;
        if shared_team_turns(self) {
            !self.are_opponents(dp, bc)
        } else {
            dp == bc
        }
    }

    /// Maximum number of attackers this creature can block (CR 509.1a; 702.? "can block
    /// an additional creature").
    pub fn max_blocks(&self, blocker: ObjectId) -> Option<u32> {
        let mut n = 1u32;
        for (s, c, r, locked) in self.all_restrictions() {
            if let Restriction::ExtraBlocks {
                blocker: bf,
                n: extra,
            } = &r
            {
                if self.restriction_applies(blocker, bf, &Ctx::new(s, c), &locked) {
                    match extra {
                        None => return None,
                        Some(k) => n += k,
                    }
                }
            }
            // "for each Equipment attached to ~": counted as blockers are declared.
            if let Restriction::ExtraBlocksCounted { blocker: bf, n: v } = &r {
                let ctx = Ctx::new(s, c);
                if self.restriction_applies(blocker, bf, &ctx, &locked) {
                    n += self.eval_value(v, &ctx).max(0) as u32;
                }
            }
        }
        Some(n)
    }

    /// Maximum number of creatures that can block an attacker ("can't be blocked by more
    /// than one creature"), if limited (CR 509.1b).
    pub fn max_blocked_by(&self, attacker: ObjectId) -> Option<u32> {
        let mut max: Option<u32> = None;
        for (s, c, r, locked) in self.all_restrictions() {
            if let Restriction::MaxBlockedBy { attacker: af, n } = &r {
                if locked.as_ref().is_none_or(|v| v.contains(&attacker))
                    && self.matches(attacker, af, &Ctx::new(s, c))
                {
                    max = Some(max.map_or(*n, |m| m.min(*n)));
                }
            }
        }
        max
    }

    /// Minimum number of blockers an attacker requires (menace etc.).
    pub fn min_blockers(&self, attacker: ObjectId) -> u32 {
        let mut n = 1;
        if self.obj(attacker).has_keyword(KeywordKind::Menace) {
            n = 2; // CR 702.111b
        }
        for (s, c, r, locked) in self.all_restrictions() {
            if let Restriction::MinBlockers { attacker: af, n: k } = &r {
                if self.restriction_applies(attacker, af, &Ctx::new(s, c), &locked) {
                    n = n.max(*k);
                }
            }
            // "can't be blocked unless all creatures defending player controls block it".
            if let Restriction::MinBlockersCounted { attacker: af, n: v } = &r {
                let ctx = Ctx::new(s, c);
                if self.restriction_applies(attacker, af, &ctx, &locked) {
                    n = n.max(self.eval_value(v, &ctx).max(0) as u32);
                }
            }
        }
        n
    }

    /// Whether `t` could currently be attacked by a creature entering attacking or having
    /// its attack reselected: a defending player in the game, or a planeswalker a
    /// defending player controls / battle a defending player protects (CR 506.3c, 508.4a).
    /// That a permanent "can't be attacked" doesn't matter: it's a restriction on the
    /// declaration of attackers (CR 508.4c, 508.7b; register
    /// `permanent-cant-be-attacked-at-declaration`).
    pub fn valid_attack_target(&self, t: Entity) -> bool {
        let defending = self
            .combat
            .as_ref()
            .map(|c| c.defending_players.clone())
            .unwrap_or_default();
        match t {
            Entity::Player(p) => self.player(p).in_game() && defending.contains(&p),
            Entity::Object(o) => {
                let ob = self.obj(o);
                if !self.is_live(o) || ob.zone != Zone::Battlefield || ob.phased_out {
                    return false;
                }
                (ob.is(CardType::Planeswalker) && defending.contains(&ob.controller))
                    || (ob.is(CardType::Battle)
                        && crate::battle::protector(self, o)
                            .is_some_and(|p| defending.contains(&p)))
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Beginning of combat
// ---------------------------------------------------------------------------

/// Whether the game uses the shared team turns option (CR 805; always used in
/// Two-Headed Giant, CR 810).
pub fn shared_team_turns(g: &Game) -> bool {
    (g.config.variant == Variant::TwoHeadedGiant || g.config.shared_team_turns)
        && g.config.teams.is_some()
        && crate::teams::teams_seated_together(g)
}

/// The attacking player(s) (CR 506.2, 506.2b): the active player, or with shared team
/// turns every player on the active team.
pub fn attacking_players(g: &Game) -> Vec<PlayerId> {
    if let Some(c) = &g.combat {
        if !c.attacking_players.is_empty() {
            return c.attacking_players.clone();
        }
    }
    active_team(g)
}

/// The active player, plus teammates with shared team turns (CR 805.4a).
fn active_team(g: &Game) -> Vec<PlayerId> {
    let ap = g.turn.active;
    let mut v = vec![ap];
    if shared_team_turns(g) {
        v.extend(g.teammates(ap));
    }
    v
}

/// Whether `b` is within `a`'s range of influence (CR 801.2): at most N seats away,
/// counting only players still in the game. Unlimited range if the option isn't used.
pub fn within_range(g: &Game, a: PlayerId, b: PlayerId) -> bool {
    crate::multiplayer::range::player_in_range(g, a, b)
}

/// Beginning of combat (CR 507): set up combat and choose the defending player.
pub fn begin_combat(g: &mut Game) {
    let ap = g.turn.active;
    let attacking = active_team(g);
    // CR 801.3, 803.1: only opponents within range of influence (and, with the attack left
    // or right option, seated on that side) can be attacked.
    let opponents: Vec<PlayerId> = g
        .opponents(ap)
        .into_iter()
        .filter(|p| {
            attacking
                .iter()
                .any(|a| crate::multiplayer::attack::may_attack_player(g, *a, *p))
        })
        .collect();
    let defending =
        if opponents.len() <= 1 || g.config.attack_multiple_players || shared_team_turns(g) {
            // CR 506.2, 802.2, 805.10a: all opponents are defending players.
            opponents.clone()
        } else {
            // CR 507.1 / 506.2a: the active player chooses one opponent.
            let cands: Vec<Entity> = opponents.iter().map(|p| Entity::Player(*p)).collect();
            g.ask_entities(ap, None, "Choose the defending player", cands, 1, 1)
                .into_iter()
                .filter_map(|e| e.player())
                .collect()
        };
    g.combat = Some(CombatState {
        attacking_player: Some(ap),
        attacking_players: attacking,
        defending_players: defending,
        ..Default::default()
    });
}

/// What creatures of the attacking player may be declared as attacking (CR 508.1b),
/// without the permanents that can't be attacked ([`crate::game_rules::cant_be_attacked`],
/// CR 508.1c).
pub fn attack_targets(g: &Game) -> Vec<Entity> {
    let mut targets = possible_attack_targets(g);
    targets.retain(|t| {
        t.object()
            .is_none_or(|o| !crate::game_rules::cant_be_attacked(g, o))
    });
    targets
}

/// What a creature can be attacking (CR 506.3c): the defending players, the planeswalkers
/// they control and the battles they protect.
fn possible_attack_targets(g: &Game) -> Vec<Entity> {
    let Some(c) = &g.combat else { return vec![] };
    let mut out = Vec::new();
    for p in &c.defending_players {
        if !g.player(*p).in_game() {
            continue;
        }
        out.push(Entity::Player(*p));
        for o in g.permanents() {
            if o.is(CardType::Planeswalker) && o.controller == *p {
                out.push(Entity::Object(o.id));
            }
            if o.is(CardType::Battle)
                && crate::battle::protector(g, o.id) == Some(*p)
                && !out.contains(&Entity::Object(o.id))
            {
                out.push(Entity::Object(o.id));
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Declare attackers (CR 508.1)
// ---------------------------------------------------------------------------

/// A requirement that applies to the declaration of attackers (CR 508.1d).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttackRequirement {
    /// "[creature] attacks (each combat) if able".
    Attacks(ObjectId),
    /// "[creature] attacks a player other than [players] if able" (goad, CR 701.15b).
    AttacksPlayerOtherThan(ObjectId, Vec<PlayerId>),
    /// "[creature] attacks [player] if able" (e.g. encore's tokens, CR 702.141a).
    AttacksPlayer(ObjectId, PlayerId),
    /// "[creature] attacks [planeswalker or battle] if able" (Gideon Jura).
    AttacksObject(ObjectId, ObjectId),
    /// "if one of [triggers] attacks, [creature] attacks if able": a requirement only of a
    /// declaration in which one of them attacks ([`requirements_in_force`]). The creature is
    /// one of them if its own attack meets the condition (War's Toll, Viashino Bey itself).
    AttacksIfAnyAttacks(ObjectId, Vec<ObjectId>),
    /// "[player] must attack [you or a planeswalker you control] with at least one creature
    /// if able": obeyed if a creature that player controls attacks (one of `targets`, if
    /// given).
    AttacksWithAny {
        player: PlayerId,
        targets: Option<Vec<Entity>>,
    },
}

impl AttackRequirement {
    /// The creature the requirement is about (none for a requirement on a player's
    /// declaration as a whole).
    pub fn creature(&self) -> Option<ObjectId> {
        match self {
            AttackRequirement::Attacks(c)
            | AttackRequirement::AttacksPlayerOtherThan(c, _)
            | AttackRequirement::AttacksPlayer(c, _)
            | AttackRequirement::AttacksObject(c, _)
            | AttackRequirement::AttacksIfAnyAttacks(c, _) => Some(*c),
            AttackRequirement::AttacksWithAny { .. } => None,
        }
    }
    /// Whether the requirement is one only of a declaration that meets its condition.
    fn conditional(&self) -> bool {
        matches!(self, AttackRequirement::AttacksIfAnyAttacks(..))
    }
    /// Whether the requirement is in force for `decl`: a conditional one if `decl` meets its
    /// condition.
    fn in_force(&self, decl: &[(ObjectId, Entity)]) -> bool {
        match self {
            AttackRequirement::AttacksIfAnyAttacks(_, triggers) => {
                decl.iter().any(|(a, _)| triggers.contains(a))
            }
            _ => true,
        }
    }
    fn obeyed_in(&self, g: &Game, decl: &[(ObjectId, Entity)]) -> bool {
        match self {
            AttackRequirement::AttacksWithAny { player, targets } => decl.iter().any(|(a, t)| {
                g.obj(*a).controller == *player && targets.as_ref().is_none_or(|v| v.contains(t))
            }),
            other => other.obeyed(decl),
        }
    }
    fn obeyed(&self, decl: &[(ObjectId, Entity)]) -> bool {
        match self {
            // A conditional requirement: once in force.
            AttackRequirement::Attacks(c) | AttackRequirement::AttacksIfAnyAttacks(c, _) => {
                decl.iter().any(|(a, _)| a == c)
            }
            AttackRequirement::AttacksPlayerOtherThan(c, ps) => decl
                .iter()
                .any(|(a, t)| a == c && matches!(t, Entity::Player(p) if !ps.contains(p))),
            AttackRequirement::AttacksPlayer(c, p) => {
                decl.iter().any(|(a, t)| a == c && *t == Entity::Player(*p))
            }
            AttackRequirement::AttacksObject(c, o) => {
                decl.iter().any(|(a, t)| a == c && *t == Entity::Object(*o))
            }
            // Needs the game (`obeyed_in`).
            AttackRequirement::AttacksWithAny { .. } => false,
        }
    }
}

/// Creatures that could attack, and what each could attack (CR 508.1a–b).
pub fn attack_options(g: &Game) -> Vec<(ObjectId, Vec<Entity>)> {
    let players = attacking_players(g);
    let targets = attack_targets(g);
    g.permanents()
        .filter(|o| players.contains(&o.controller))
        .map(|o| o.id)
        .filter(|id| g.can_attack(*id))
        .map(|c| {
            let ctl = g.obj(c).controller;
            (
                c,
                targets
                    .iter()
                    .copied()
                    .filter(|t| {
                        g.can_attack_target(c, *t)
                            && crate::multiplayer::attack::may_attack_player(
                                g,
                                ctl,
                                entity_defender(g, *t),
                            )
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, t)| !t.is_empty())
        .collect()
}

/// All requirements on the attacking players' creatures (CR 508.1d).
pub fn attack_requirements(g: &Game) -> Vec<AttackRequirement> {
    let players = attacking_players(g);
    let mut out = Vec::new();
    let creatures: Vec<ObjectId> = g
        .permanents()
        .filter(|o| players.contains(&o.controller) && o.is_creature())
        .map(|o| o.id)
        .collect();
    for id in creatures {
        let n = g.count_restrictions(id, |r| match r {
            Restriction::MustAttack(f) => Some(f),
            _ => None,
        });
        for _ in 0..n {
            out.push(AttackRequirement::Attacks(id));
        }
        // "[It] attacks [that player] this turn if able".
        for (s, c, r, locked) in g.all_restrictions() {
            if let Restriction::MustAttackPlayer {
                attackers,
                defender,
            } = &r
            {
                let mut ctx = Ctx::new(s, c);
                // "... attacks the other chosen player": relative to the creature.
                ctx.set_var(vars::AFFECTED, vec![Entity::Object(id)]);
                if g.restriction_applies(id, attackers, &ctx, &locked) {
                    for p in g.players_in_game() {
                        if g.player_filter_matches(defender, p, &ctx) {
                            out.push(AttackRequirement::AttacksPlayer(id, p));
                        }
                    }
                }
            }
        }
        // "[It] attacks ~ this turn if able" (a planeswalker or battle).
        for (s, c, r, locked) in g.all_restrictions() {
            if let Restriction::MustAttackObject { attackers, target } = &r {
                let ctx = Ctx::new(s, c);
                if g.restriction_applies(id, attackers, &ctx, &locked) {
                    for o in g.battlefield.clone() {
                        if g.matches(o, target, &ctx) {
                            out.push(AttackRequirement::AttacksObject(id, o));
                        }
                    }
                }
            }
        }
        // CR 701.15b: a goaded creature attacks each combat if able and attacks a player
        // other than the goading player if able. Each player who goaded it adds these
        // requirements (CR 701.15c): goaded by several opponents, it attacks one who didn't
        // goad it if able, else still one of them rather than a planeswalker or battle.
        for goader in g.goaders(id) {
            out.push(AttackRequirement::Attacks(id));
            out.push(AttackRequirement::AttacksPlayerOtherThan(id, vec![goader]));
        }
    }
    // Requirements that rules of keywords and hand-written abilities define.
    out.extend(crate::kw::attack_requirements(g));
    // A creature that can't attack at all (tapped, summoning sick, "can't attack") isn't
    // bound by "attacks if able": its requirements ask nothing of the declaration, so a
    // conditional one ("if Viashino Bey attacks, ... attacks if able") can't make the
    // declarations that meet its condition obey fewer requirements (CR 508.1d; register
    // `requirements-of-creatures-unable-to-attack`).
    if out.iter().any(|r| r.creature().is_some()) {
        let able: BTreeSet<ObjectId> = attack_options(g).into_iter().map(|(c, _)| c).collect();
        out.retain(|r| r.creature().is_none_or(|c| able.contains(&c)));
    }
    out
}

/// A requirement a declaration is judged by, and what obeying it counts for.
type JudgedBy = (AttackRequirement, u32);

/// The requirements `decl` is judged by (CR 508.1d): the unconditional ones, and each
/// conditional one ("if a creature you control attacks, [it] also attacks if able") whose
/// condition `decl` meets. One whose condition it doesn't meet asks nothing of it, and
/// obeying a conditional one never makes up for disobeying an unconditional one, which
/// applies whatever attacks: each unconditional one counts for more than all the
/// conditional ones together. Register `conditional-attack-requirements-in-force`.
fn requirements_in_force(reqs: &[AttackRequirement], decl: &[(ObjectId, Entity)]) -> Vec<JudgedBy> {
    let in_force: Vec<&AttackRequirement> = reqs.iter().filter(|r| r.in_force(decl)).collect();
    let conditional = in_force.iter().filter(|r| r.conditional()).count() as u32;
    in_force
        .into_iter()
        .map(|r| (r.clone(), if r.conditional() { 1 } else { conditional + 1 }))
        .collect()
}

/// What the requirements of `judged_by` that `decl` obeys count for together.
fn obeyed_count(g: &Game, judged_by: &[JudgedBy], decl: &[(ObjectId, Entity)]) -> u32 {
    judged_by
        .iter()
        .filter(|(r, _)| r.obeyed_in(g, decl))
        .map(|(_, n)| n)
        .sum()
}

/// The creatures that had to attack in `decl` (CR 506.7): those a requirement applied to
/// as attackers were declared, a conditional one only if another creature's attack met its
/// condition.
fn creatures_that_had_to_attack(
    reqs: &[AttackRequirement],
    decl: &[(ObjectId, Entity)],
) -> Vec<ObjectId> {
    let mut v: Vec<ObjectId> = reqs
        .iter()
        .filter(|r| match r {
            AttackRequirement::AttacksIfAnyAttacks(c, triggers) => {
                decl.iter().any(|(a, _)| a != c && triggers.contains(a))
            }
            _ => true,
        })
        .filter_map(|r| r.creature())
        .collect();
    v.dedup();
    v
}

/// Restrictions that apply to the declaration as a whole (CR 508.1c).
struct AttackRules {
    cant_alone: BTreeSet<ObjectId>,
    /// "can't attack unless at least N other creatures attack": the greatest N for each.
    min_others: BTreeMap<ObjectId, u32>,
    max: Option<usize>,
    /// Everything some creature can attack.
    targets: BTreeSet<Entity>,
    /// "No more than N creatures can attack you each combat" (`kw::combat_limits`).
    limits: Vec<(Vec<Entity>, usize)>,
}

impl AttackRules {
    /// At most how many more creatures could attack beside those of `decl`; `None` if it
    /// already has more than some limit allows (more attackers can't make it legal again).
    fn room(&self, decl: &[(ObjectId, Entity)]) -> Option<usize> {
        let room = self
            .max
            .map_or(Some(usize::MAX), |m| m.checked_sub(decl.len()))?;
        let left = self
            .limits
            .iter()
            .map(|(ts, n)| n.checked_sub(decl.iter().filter(|(_, t)| ts.contains(t)).count()))
            .collect::<Option<Vec<usize>>>()?;
        let by_target = self.targets.iter().map(|t| {
            let limits = self.limits.iter().zip(&left);
            let on_it = limits
                .filter(|((ts, _), _)| ts.contains(t))
                .map(|(_, n)| *n);
            on_it.min().unwrap_or(usize::MAX)
        });
        Some(room.min(by_target.fold(0, usize::saturating_add)))
    }
}

/// The least N of the effects that say that no more than N creatures can attack (or block) each
/// combat, as `limit` reads them, for a declaration of some of `creatures` (one player's, or one
/// team's). Creatures out of range of the player whose effect it is aren't limited (CR 801.10).
fn most_together(
    g: &Game,
    creatures: impl Iterator<Item = ObjectId> + Clone,
    limit: impl Fn(&Restriction) -> Option<u32>,
) -> Option<usize> {
    use crate::multiplayer::range::sees_object;
    g.all_restrictions()
        .iter()
        .filter_map(|(src, by, r, _)| {
            let n = limit(r)?;
            let limited = creatures.clone().any(|c| sees_object(g, *by, *src, c));
            limited.then_some(n as usize)
        })
        .min()
}

fn attack_rules(g: &Game, options: &[(ObjectId, Vec<Entity>)]) -> AttackRules {
    let mut cant_alone = BTreeSet::new();
    for (c, _) in options {
        if g.restricted_obj(*c, |r| match r {
            Restriction::CantAttackAlone(f) => Some(f),
            _ => None,
        }) {
            cant_alone.insert(*c);
        }
    }
    let min_others = min_others(g, options.iter().map(|(c, _)| *c), true);
    let max = most_together(g, options.iter().map(|(c, _)| *c), |r| match r {
        Restriction::MaxAttackers(n) => Some(*n),
        _ => None,
    });
    let targets = options.iter().flat_map(|(_, ts)| ts).copied().collect();
    AttackRules {
        cant_alone,
        min_others,
        max,
        limits: crate::kw::combat_limits::limits_by_target(g, &targets),
        targets,
    }
}

fn attack_restrictions_ok(
    g: &Game,
    rules: &AttackRules,
    options: &[(ObjectId, Vec<Entity>)],
    decl: &[(ObjectId, Entity)],
) -> bool {
    let mut seen = BTreeSet::new();
    for (a, t) in decl {
        if !seen.insert(*a) {
            return false;
        }
        match options.iter().find(|(id, _)| id == a) {
            Some((_, ts)) if ts.contains(t) => {}
            _ => return false,
        }
    }
    if decl.len() == 1 && rules.cant_alone.contains(&decl[0].0) {
        return false;
    }
    // "can't attack unless at least N other creatures attack" (CR 508.1c).
    if decl.iter().any(|(a, _)| {
        rules
            .min_others
            .get(a)
            .is_some_and(|n| decl.len() < 1 + *n as usize)
    }) {
        return false;
    }
    if rules.max.is_some_and(|m| decl.len() > m) {
        return false;
    }
    crate::keyword_impls::attack_declaration_extra_checks(g, decl)
}

/// The declarations of attackers the active player could make without paying a cost (CR
/// 508.1a–d).
struct Declarations<'a> {
    g: &'a Game,
    options: &'a [(ObjectId, Vec<Entity>)],
    rules: AttackRules,
    reqs: &'a [AttackRequirement],
    /// [`best_attack`]: the most unconditional requirements a declaration obeys, and one
    /// that does.
    max: u32,
    best: &'a [(ObjectId, Entity)],
    /// The attack made, if any creature attacked: only declarations with these attackers
    /// and others count, and only the others' costs.
    made: &'a [(ObjectId, Entity)],
    /// For each set of requirements in force (which of `reqs`) a search was made for: the
    /// most of them a declaration obeys ([`most_obeyed`]).
    most: RefCell<BTreeMap<Vec<usize>, u32>>,
}

impl Declarations<'_> {
    fn obeys_restrictions(&self, decl: &[(ObjectId, Entity)]) -> bool {
        attack_restrictions_ok(self.g, &self.rules, self.options, decl)
    }

    /// A legal declaration that includes `creature` and requires no cost, if there is one: the
    /// one that obeys the most requirements with the creature added, or in place of one or
    /// all of its attackers ("No more than one creature can attack each combat": a creature
    /// that doesn't have to can't attack instead of one that attacks if able, CR 508.1d),
    /// with a few others: those a creature needs that can't attack alone, or unless others
    /// attack (Mogg Flunkies, Orcish Conscripts, Scarred Puma), or those that attack if
    /// able. If none of these is legal, any other is looked for: on a small board every one is
    /// tried, on a bigger one those that obey the most requirements. If an attack was made
    /// (`made`), it's one that adds the creature, and others, to that attack. `tries`: how many
    /// declarations with a few others are tried.
    fn including(&self, creature: ObjectId, tries: u32) -> Option<Vec<(ObjectId, Entity)>> {
        let joining = !self.made.is_empty();
        let start = if joining { self.made } else { self.best };
        if start.iter().any(|(c, _)| *c == creature) {
            return Some(start.to_vec());
        }
        let (_, targets) = self.options.iter().find(|(c, _)| *c == creature)?;
        let mut starts = vec![start.to_vec()];
        if !joining && start.len() > 1 {
            starts.extend((0..start.len()).map(|i| {
                let mut without = start.to_vec();
                without.remove(i);
                without
            }));
        }
        if !joining && !start.is_empty() {
            starts.push(vec![]);
        }
        let mut budget = tries;
        let mut with = |others: &[(ObjectId, Vec<Entity>)], n: usize| {
            starts.iter().find_map(|start| {
                targets.iter().find_map(|t| {
                    let mut decl = [&start[..], &[(creature, *t)]].concat();
                    self.extend(others, n, &mut decl, &mut budget)
                })
            })
        };
        if let Some(found) = with(&[], 0) {
            return Some(found);
        }
        let everything: Vec<ObjectId> = self.options.iter().map(|(c, _)| *c).collect();
        if self.only_alone(creature) || !self.condition_met(creature, &everything) {
            return None;
        }
        let alone = targets
            .iter()
            .any(|t| self.obeys_restrictions(&[self.made, &[(creature, *t)]].concat()));
        let mut others = self.companions(creature);
        if alone {
            others.retain(|(c, _)| self.required(*c));
        }
        // As many companions as any of these conditions asks for, and one for another
        // companion's own condition.
        let asked = self.rules.min_others.values().copied().max().unwrap_or(0);
        let most = (asked.max(1) as usize + 1).min(others.len());
        let found = (1..=most).find_map(|n| with(&others, n));
        if found.is_some() {
            return found;
        }
        let big = |v: &[(ObjectId, Vec<Entity>)]| {
            let sizes = v.iter().map(|(_, ts)| (ts.len() + 1) as f64);
            sizes.product::<f64>() > GROUPING_THRESHOLD
        };
        if !big(self.options) {
            // Those with the most attackers first: a requirement may make them all attack.
            let others = self.companions(creature);
            let mut budget = SMALL_BOARD_TRIES;
            return (1..=others.len()).rev().find_map(|n| {
                targets.iter().find_map(|t| {
                    let mut decl = [self.made, &[(creature, *t)]].concat();
                    self.extend(&others, n, &mut decl, &mut budget)
                })
            });
        }
        if self.reqs.is_empty() {
            return None;
        }
        if joining {
            // "If this creature attacks, all creatures you control attack if able" (Viashino
            // Bey): with every other one that could join, too.
            let mut decl = self.made.to_vec();
            let others = others.iter().filter(|(c, _)| self.required(*c));
            for (c, ts) in std::iter::once(&(creature, targets.clone())).chain(others) {
                let joined = ts
                    .iter()
                    .filter(|t| !attack_requires_cost(self.g, &[(*c, **t)]))
                    .map(|t| [&decl[..], &[(*c, *t)]].concat())
                    .find(|d| self.rules.room(d).is_some());
                decl = joined.unwrap_or(decl);
            }
            // But for those that need more or other creatures to attack than do.
            loop {
                let attackers: Vec<ObjectId> = decl.iter().map(|(c, _)| *c).collect();
                let stays = |c: ObjectId| {
                    c == creature
                        || self.made.iter().any(|(m, _)| *m == c)
                        || self.condition_met(c, &attackers)
                };
                decl.retain(|(c, _)| stays(*c));
                if decl.len() == attackers.len() {
                    break;
                }
            }
            let mut budget = 1;
            let joined = decl.iter().any(|(c, _)| *c == creature);
            return joined
                .then(|| self.extend(&[], 0, &mut decl, &mut budget))
                .flatten();
        }
        // Only the creatures that matter to it are searched, itself first, so that the search
        // ends early, and many of them only for "if a creature attacks, all creatures attack
        // if able" (War's Toll).
        let mut options = self.options.to_vec();
        options.retain(|(c, _)| *c == creature || self.required(*c));
        options.sort_by_key(|(c, _)| *c != creature);
        if big(&options) && !self.reqs.iter().any(|r| r.conditional()) {
            return None;
        }
        // The declaration obeying the most requirements if `creature` had to attack, too: one
        // more unconditional one than `max` only if none of the others is given up for it.
        let mut reqs = self.reqs.to_vec();
        reqs.push(AttackRequirement::Attacks(creature));
        let (obeyed, decl) = best_attack(self.g, &options, &reqs);
        let legal = attack_declaration_legal_with(self.g, self.options, &decl, self.reqs, self.max);
        (obeyed > self.max && legal).then_some(decl)
    }

    /// Whether `decl`, which breaks no restriction, obeys as many requirements as it has to
    /// (see [`obeys_enough`]).
    fn obeys_requirements(&self, decl: &[(ObjectId, Entity)], budget: &mut u32) -> bool {
        let always = requirements_in_force(self.reqs, &[]);
        if obeyed_count(self.g, &always, decl) < self.max {
            return false;
        }
        let judged_by = requirements_in_force(self.reqs, decl);
        if obeys_each_conditional(self.g, &judged_by, decl) {
            return true;
        }
        // Whether another declaration obeys more of them takes a search of its own, once for
        // all the declarations that bring the same ones into force.
        let all = 0..self.reqs.len();
        let key: Vec<usize> = all.filter(|i| self.reqs[*i].in_force(decl)).collect();
        let known = self.most.borrow().get(&key).copied();
        let most = known.unwrap_or_else(|| {
            *budget = budget.saturating_sub(100);
            let most = most_obeyed(self.g, self.options, &judged_by, decl);
            self.most.borrow_mut().insert(key, most);
            most
        });
        obeyed_count(self.g, &judged_by, decl) >= most
    }

    /// Whether a requirement is about `creature`.
    fn required(&self, creature: ObjectId) -> bool {
        self.reqs.iter().any(|r| r.creature() == Some(creature))
    }

    /// "[creature] can only attack alone" (Master of Cruelties).
    fn only_alone(&self, creature: ObjectId) -> bool {
        self.g.restricted_obj(creature, |r| match r {
            Restriction::AttackOnlyAlone(f) => Some(f),
            _ => None,
        })
    }

    /// Whether `attackers`, `creature` among them, are enough for it to attack with them, and
    /// the ones it needs.
    fn condition_met(&self, creature: ObjectId, attackers: &[ObjectId]) -> bool {
        let needed = self.rules.min_others.get(&creature).copied().unwrap_or(0);
        let needed = needed.max(self.rules.cant_alone.contains(&creature).into());
        attackers.len() > needed as usize
            && crate::kw::combat_requirements_2::has_attack_companion(self.g, creature, attackers)
    }

    /// The creatures that could attack with `creature` (and with those that do, if an attack
    /// was made): those without conditions of their own first.
    fn companions(&self, creature: ObjectId) -> Vec<(ObjectId, Vec<Entity>)> {
        let mut v = self.options.to_vec();
        v.retain(|(c, _)| {
            *c != creature && !self.made.iter().any(|(m, _)| m == c) && !self.only_alone(*c)
        });
        v.sort_by_key(|(c, _)| {
            self.rules.cant_alone.contains(c) || self.rules.min_others.contains_key(c)
        });
        v
    }

    /// `decl` with `n` of `others` added, if some make it a legal declaration that requires no
    /// cost.
    fn extend(
        &self,
        others: &[(ObjectId, Vec<Entity>)],
        n: usize,
        decl: &mut Vec<(ObjectId, Entity)>,
        budget: &mut u32,
    ) -> Option<Vec<(ObjectId, Entity)>> {
        if *budget == 0 || self.rules.room(decl).is_none_or(|room| room < n) {
            return None;
        }
        *budget -= 1;
        // (Every declaration tried starts with the attack made.)
        if attack_requires_cost(self.g, &decl[self.made.len()..]) {
            return None;
        }
        if n == 0 {
            let legal = self.obeys_restrictions(decl) && self.obeys_requirements(decl, budget);
            return legal.then(|| decl.clone());
        }
        others.iter().enumerate().find_map(|(i, (c, targets))| {
            if decl.iter().any(|(d, _)| d == c) {
                return None;
            }
            targets.iter().find_map(|t| {
                decl.push((*c, *t));
                let found = self.extend(&others[i + 1..], n - 1, decl, budget);
                decl.pop();
                found
            })
        })
    }
}

/// The creatures that could be declared as attackers now (`TurnHistory::could_attack`:
/// "except for creatures that couldn't attack", Season of the Witch's rulings): able to
/// attack something without paying a cost to attack it, as a player isn't required to pay
/// one (CR 508.1d; registers `could-attack-is-an-attack-option-as-attackers-are-declared`,
/// `could-attack-if-its-cost-to-attack-could-be-paid`). If an attack is `made`, those that
/// could join it, alone or with others that stay home (Silent Arbiter's one attacker leaves
/// no room for another). `max` and `best`: [`best_attack`].
fn who_could_attack(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    reqs: &[AttackRequirement],
    max: u32,
    best: &[(ObjectId, Entity)],
    made: &[(ObjectId, Entity)],
) -> Vec<ObjectId> {
    let unlisted: Vec<ObjectId> = options
        .iter()
        .map(|(c, _)| *c)
        .filter(|c| !g.history.could_attack.contains(c))
        .collect();
    if unlisted.is_empty() {
        return vec![];
    }
    let declarations = Declarations {
        g,
        options,
        rules: attack_rules(g, options),
        reqs,
        max,
        best,
        made,
        most: RefCell::default(),
    };
    let tries = (20_000 / unlisted.len() as u32).clamp(200, 2_000);
    let mut could: Vec<ObjectId> = Vec::new();
    for c in unlisted {
        if !could.contains(&c) {
            let decl = declarations.including(c, tries).unwrap_or_default();
            could.extend(decl.into_iter().map(|(a, _)| a));
        }
    }
    could.sort();
    could.dedup();
    could.retain(|c| !g.history.could_attack.contains(c));
    could
}

/// "[creature] can't attack (block) unless at least N other creatures attack (block)"
/// (CR 508.1c, 509.1b): for each of these creatures, the greatest such N that applies.
fn min_others(
    g: &Game,
    creatures: impl Iterator<Item = ObjectId>,
    attack: bool,
) -> BTreeMap<ObjectId, u32> {
    let rs = g.all_restrictions();
    let mut out = BTreeMap::new();
    for c in creatures {
        for (s, ctl, r, locked) in &rs {
            let (what, n) = match r {
                Restriction::CantAttackUnlessOthersAttack { what, n } if attack => (what, *n),
                Restriction::CantBlockUnlessOthersBlock { what, n } if !attack => (what, *n),
                _ => continue,
            };
            if g.restriction_applies(c, what, &Ctx::new(*s, *ctl), locked) {
                let e = out.entry(c).or_insert(0);
                *e = (*e).max(n);
            }
        }
    }
    out
}

/// The cost required to attack with `creature` attacking `target` (CR 508.1d, 508.1h),
/// if any. Every applicable tax is a cost, even one that comes to {0} (a written {0}, X = 0,
/// or a scaled amount whose multiplier is 0): such a cost isn't paid automatically
/// (CR 118.5), so requirements don't force the creature to attack (508.1d), and attacking
/// with it acknowledges paying {0} (508.1h).
pub fn required_attack_cost(g: &Game, creature: ObjectId, target: Entity) -> Option<Cost> {
    let costs = attack_costs(g, creature, target);
    if costs.is_empty() {
        return None;
    }
    let mut total = Cost::default();
    for (_, cost, _) in &costs {
        crate::casting::add_cost(&mut total, cost);
    }
    Some(total)
}

/// A total cost to attack or block (CR 508.1h, 509.1d), with the taxes whose cost contains
/// {X} (a tax of "{X}, where X is ...", or War Tax's {X}; see `defined_x_costs`) apart from
/// the others: each tax is a cost of its own (Norn's Annex rulings: "Multiple Norn's Annexes
/// controlled by the same player will each impose a cost to attack. Players choose how they
/// pay each cost individually."), so mana that may be spent only on costs that contain {X}
/// pays only the taxes with {X} (CR 106.6; register `each-attack-tax-is-its-own-cost`).
#[derive(Clone, Debug, Default)]
pub struct Taxes {
    /// The taxes without {X}.
    pub plain: Cost,
    /// The taxes with {X}.
    pub with_x: Cost,
}

impl Taxes {
    fn add(&mut self, cost: &Cost, has_x: bool) {
        let to = if has_x {
            &mut self.with_x
        } else {
            &mut self.plain
        };
        crate::casting::add_cost(to, cost);
    }

    /// The whole total cost.
    pub fn total(&self) -> Cost {
        let mut total = self.plain.clone();
        crate::casting::add_cost(&mut total, &self.with_x);
        total
    }

    /// Pays the taxes for `p` (CR 508.1i–j, 509.1e–f), each as a cost of its own: the taxes
    /// without {X} (which only mana without that restriction can pay) first, then those
    /// with {X} (which any mana can pay); if that fails, the other way around. Returns
    /// false (the game rolled back to before the payment) if they can't be paid.
    fn pay(&self, g: &mut Game, p: PlayerId, ctx: &Ctx) -> bool {
        let parts: Vec<(&Cost, bool)> = [(&self.plain, false), (&self.with_x, true)]
            .into_iter()
            .filter(|(c, _)| !c.is_free())
            .collect();
        let pay_all = |g: &mut Game, parts: &[(&Cost, bool)]| {
            parts.iter().all(|(c, x)| {
                let mut ctx = ctx.clone();
                ctx.cost_has_x = *x;
                g.pay_cost(p, c, None, &ctx)
            })
        };
        if parts.len() < 2 {
            return pay_all(g, &parts);
        }
        let snapshot = g.clone();
        if pay_all(g, &parts) {
            return true;
        }
        g.roll_back(snapshot.clone());
        let reversed: Vec<(&Cost, bool)> = parts.iter().rev().copied().collect();
        if pay_all(g, &reversed) {
            return true;
        }
        g.roll_back(snapshot);
        false
    }
}

/// The total cost to attack as `decl` declares, its taxes with {X} apart (see [`Taxes`]).
pub fn attack_taxes(g: &Game, decl: &[(ObjectId, Entity)]) -> Taxes {
    let mut taxes = Taxes::default();
    for (a, t) in decl {
        for (_, cost, x) in attack_costs(g, *a, *t) {
            taxes.add(&cost, x);
        }
    }
    taxes
}

/// The restrictions that make `creature` pay a cost to attack `target` (CR 508.1d,
/// 508.1h): each one's index in [`Game::all_restrictions`], with its cost, and whether
/// that cost contains {X}.
pub(crate) fn attack_costs(
    g: &Game,
    creature: ObjectId,
    target: Entity,
) -> Vec<(usize, Cost, bool)> {
    let mut out = Vec::new();
    for (i, (s, c, r, locked)) in g.all_restrictions().into_iter().enumerate() {
        if let Restriction::AttackCost {
            attackers,
            defender,
            planeswalkers,
            cost,
        } = &r
        {
            let mut ctx = Ctx::new(s, c);
            // "where X is the number of counters on that creature": the attacker.
            ctx.set_var(vars::AFFECTED, vec![Entity::Object(creature)]);
            // "... that's attacking a planeswalker you control": what it would attack.
            ctx.set_var(crate::kw::combat_history_4::ATTACK_TARGET, vec![target]);
            if !g.restriction_applies(creature, attackers, &ctx, &locked) {
                continue;
            }
            let hit = match target {
                Entity::Player(p) => g.player_filter_matches(defender, p, &ctx),
                Entity::Object(o) => {
                    *planeswalkers
                        && ((g.obj(o).is(CardType::Planeswalker)
                            && g.player_filter_matches(defender, g.obj(o).controller, &ctx))
                            // "can't attack unless ...": whatever it attacks, a battle too.
                            || (g.obj(o).is(CardType::Battle)
                                && matches!(defender, PlayerFilter::Any)))
                }
            };
            if hit {
                // "{1} for each +1/+1 counter on it", "{X}, where X is the number of
                // enchantments you control": counted from the restriction's point of view
                // as the cost is determined (CR 508.1h).
                let cost = crate::kw::cumulative_upkeep::expand_repeated(g, cost, &ctx);
                let (cost, x) = crate::defined_x_costs::fold(g, &cost, &ctx);
                out.push((i, cost, x));
            }
        }
    }
    out
}

/// The restrictions (indices in [`Game::all_restrictions`]) that make `creature` pay a
/// cost to attack `target`.
fn attack_cost_sources(g: &Game, creature: ObjectId, target: Entity) -> Vec<usize> {
    attack_costs(g, creature, target)
        .into_iter()
        .map(|(i, _, _)| i)
        .collect()
}

/// Whether attacking as `decl` declares requires paying a cost (CR 508.1h), even one of
/// {0}, which the active player acknowledges paying (CR 118.5).
pub fn attack_requires_cost(g: &Game, decl: &[(ObjectId, Entity)]) -> bool {
    decl.iter()
        .any(|(a, t)| required_attack_cost(g, *a, *t).is_some())
}

/// Total required cost to attack for a declaration (CR 508.1h).
pub fn total_attack_cost(g: &Game, decl: &[(ObjectId, Entity)]) -> Cost {
    let mut total = Cost::default();
    for (a, t) in decl {
        if let Some(c) = required_attack_cost(g, *a, *t) {
            crate::casting::add_cost(&mut total, &c);
        }
    }
    total
}

/// Searches for a legal declaration that needs no payment (CR 508.1c-d). Returns the most
/// unconditional requirements a declaration can obey without disobeying restrictions and
/// without paying any costs, and a declaration obeying that many, with as few attackers as
/// the search finds, that also obeys as many as it can of the conditional requirements its
/// own attackers bring into force.
pub fn best_attack(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    reqs: &[AttackRequirement],
) -> (u32, Vec<(ObjectId, Entity)>) {
    let unconditional = requirements_in_force(reqs, &[]);
    let (max, mut decl) = better_attack(g, options, &unconditional, &[], Vec::new());
    // Each round obeys more of the requirements the last declaration had in force. The
    // creatures it adds can bring others into force, so it is judged again by its own.
    for _ in 0..reqs.len() {
        let judged_by = requirements_in_force(reqs, &decl);
        if obeys_each_conditional(g, &judged_by, &decl) {
            break;
        }
        let count = obeyed_count(g, &judged_by, &decl);
        let (more, better) = better_attack(g, options, &judged_by, &[], decl.clone());
        if more <= count {
            break;
        }
        decl = better;
    }
    (max, decl)
}

/// Whether `decl` obeys every conditional requirement of `judged_by`, so that no other
/// declaration can obey more of them.
fn obeys_each_conditional(g: &Game, judged_by: &[JudgedBy], decl: &[(ObjectId, Entity)]) -> bool {
    judged_by
        .iter()
        .all(|(r, _)| !r.conditional() || r.obeyed_in(g, decl))
}

/// A creature declared attacking for a cost (CR 508.1h), as [`better_attack`] counts it:
/// what it attacks, and the restrictions it pays whatever it attacks (its costs to attack
/// at all), as indices in [`Game::all_restrictions`].
type PaidAttack = (ObjectId, Entity, Vec<usize>);

/// Searches for a declaration that disobeys no restriction and obeys more of `reqs` than
/// `start` does (itself one disobeying none), each creature attacking only what needs no
/// cost, but for those of `paid`, also free to make their paid attack, or to attack
/// whatever needs no cost beyond their costs to attack at all. Returns what the best found
/// (`start` if none obeys more) obeys, and that declaration.
fn better_attack(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    reqs: &[JudgedBy],
    paid: &[PaidAttack],
    start: Vec<(ObjectId, Entity)>,
) -> (u32, Vec<(ObjectId, Entity)>) {
    let rules = attack_rules(g, options);
    // Creatures that can't attack without paying a cost aren't required to (CR 508.1d).
    let free: Vec<(ObjectId, Vec<Entity>)> = options
        .iter()
        .map(|(c, ts)| {
            let paying = paid.iter().find(|(p, _, _)| p == c);
            (
                *c,
                ts.iter()
                    .copied()
                    .filter(|t| {
                        let costs = attack_cost_sources(g, *c, *t);
                        costs.is_empty()
                            || paying.is_some_and(|(_, paid_target, at_all)| {
                                paid_target == t || costs.iter().all(|i| at_all.contains(i))
                            })
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let mut best = (obeyed_count(g, reqs, &start), start);
    // On a large board, interchangeable creatures side by side: the search tries each way
    // of splitting them among what they can attack once (see `attacker_keys`).
    let (free, same) = if free
        .iter()
        .map(|(_, ts)| (ts.len() + 1) as f64)
        .product::<f64>()
        > GROUPING_THRESHOLD
    {
        let keys = attacker_keys(g, &rules, options, &free, reqs, paid);
        group_by_key(free, &keys)
    } else {
        let n = free.len();
        (free, vec![false; n])
    };
    let space = split_count(&same, free.iter().map(|(_, ts)| ts.len()));
    // Too many declarations to try them all: start from greedy declarations, then search
    // within a budget. A start is kept only if it breaks no restriction: when the first
    // one (every creature with requirements attacks what obeys most of them) breaks one
    // ("No more than one creature can attack each combat"), the maximum must still be
    // found, or a declaration obeying fewer requirements (even none) would be accepted
    // (CR 508.1d).
    let limited = space > 100_000.0;
    if limited {
        for decl in [
            greedy_attack(&free, reqs),
            greedy_legal_attack(g, &rules, options, &free, reqs),
        ] {
            let n = obeyed_count(g, reqs, &decl);
            if n > best.0 && attack_restrictions_ok(g, &rules, options, &decl) {
                best = (n, decl);
            }
        }
    }
    // Requirements still obeyable by creatures from index i on (for pruning): what each
    // creature's own requirements its best choice obeys. Requirements on a player's
    // declaration as a whole are counted as the search goes, while a creature left could
    // still obey them (`AttackSearch::open_whole`).
    let bounds: Vec<u32> = free
        .iter()
        .map(|(c, ts)| attack_bound(reqs, *c, ts))
        .collect();
    let mut suffix = vec![0; free.len() + 1];
    for i in (0..free.len()).rev() {
        suffix[i] = suffix[i + 1] + bounds[i];
    }
    let search = AttackSearch {
        g,
        rules: &rules,
        options,
        free: &free,
        same: &same,
        reqs,
        bounds: &bounds,
        suffix: &suffix,
    };
    let mut budget = if limited { SEARCH_BUDGET } else { u64::MAX };
    search.dfs(
        0,
        &mut Vec::new(),
        &mut vec![0; free.len()],
        &mut best,
        &mut budget,
    );
    best
}

/// The most nodes a search for the maximum number of requirements obeyed visits when
/// there are too many declarations to try them all (CR 508.1d, 509.1c).
const SEARCH_BUDGET: u64 = 200_000;

/// Above this many declarations (counting each creature separately), the search groups
/// interchangeable creatures.
const GROUPING_THRESHOLD: f64 = 4096.0;

/// How many declarations (whole ones and their beginnings, and a hundred for each search of
/// [`most_obeyed`]) are tried at most on a board with no more than that many, to find one that
/// includes a creature.
const SMALL_BOARD_TRIES: u32 = 10_000;

/// What the own requirements of `c` that attacking `t` obeys count for together.
fn obeyed_by_attacking(reqs: &[JudgedBy], c: ObjectId, t: Entity) -> u32 {
    reqs.iter()
        .filter(|(r, _)| r.creature() == Some(c) && r.obeyed(&[(c, t)]))
        .map(|(_, n)| n)
        .sum()
}

/// What the creature's own requirements its best choice of `targets` obeys count for (none
/// is obeyed by not attacking).
fn attack_bound(reqs: &[JudgedBy], c: ObjectId, targets: &[Entity]) -> u32 {
    targets
        .iter()
        .map(|t| obeyed_by_attacking(reqs, c, *t))
        .max()
        .unwrap_or(0)
}

/// A greedy declaration: every creature with requirements attacks what obeys the most of
/// them.
fn greedy_attack(free: &[(ObjectId, Vec<Entity>)], reqs: &[JudgedBy]) -> Vec<(ObjectId, Entity)> {
    let mut decl = Vec::new();
    for (c, ts) in free {
        if !reqs.iter().any(|(r, _)| r.creature() == Some(*c)) {
            continue;
        }
        let t = ts
            .iter()
            .copied()
            .max_by_key(|t| obeyed_by_attacking(reqs, *c, *t));
        if let Some(t) = t {
            decl.push((*c, t));
        }
    }
    decl
}

/// A greedy declaration that breaks no restriction: each creature with requirements in
/// turn, those whose requirements count for most first, attacks, of what it can attack,
/// what obeys the most of them while the declaration so far breaks no restriction ("No
/// more than two creatures can attack you each combat": the third attacks another player),
/// or doesn't attack; those left out are tried once more after the others ("can't attack
/// alone").
fn greedy_legal_attack(
    g: &Game,
    rules: &AttackRules,
    options: &[(ObjectId, Vec<Entity>)],
    free: &[(ObjectId, Vec<Entity>)],
    reqs: &[JudgedBy],
) -> Vec<(ObjectId, Entity)> {
    let mut decl = Vec::new();
    let mut left: Vec<usize> = (0..free.len())
        .filter(|i| reqs.iter().any(|(r, _)| r.creature() == Some(free[*i].0)))
        .collect();
    left.sort_by_key(|i| std::cmp::Reverse(attack_bound(reqs, free[*i].0, &free[*i].1)));
    for _ in 0..2 {
        let mut skipped = Vec::new();
        for i in left {
            let (c, ts) = &free[i];
            let mut ts = ts.clone();
            ts.sort_by_key(|t| std::cmp::Reverse(obeyed_by_attacking(reqs, *c, *t)));
            let placed = ts.into_iter().any(|t| {
                decl.push((*c, t));
                attack_restrictions_ok(g, rules, options, &decl) || {
                    decl.pop();
                    false
                }
            });
            if !placed {
                skipped.push(i);
            }
        }
        left = skipped;
    }
    decl
}

/// Reorders `items` so that those with equal keys are side by side (in the order their
/// keys first appear), and says for each whether it has the key of the one before it.
fn group_by_key<T: Clone>(items: Vec<T>, keys: &[String]) -> (Vec<T>, Vec<bool>) {
    let first = |k: &String| keys.iter().position(|x| x == k).unwrap_or(0);
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|i| first(&keys[*i]));
    let same = order
        .iter()
        .enumerate()
        .map(|(j, i)| j > 0 && keys[order[j - 1]] == keys[*i])
        .collect();
    (order.iter().map(|i| items[*i].clone()).collect(), same)
}

/// The number of declarations a search tries: each run of interchangeable items (`same`)
/// of k items with m choices besides none splits among them in C(k + m, m) ways.
fn split_count(same: &[bool], choices: impl Iterator<Item = usize>) -> f64 {
    let choices: Vec<usize> = choices.collect();
    let mut total = 1.0;
    let mut i = 0;
    while i < choices.len() {
        let mut k = 1;
        while i + k < choices.len() && same[i + k] {
            k += 1;
        }
        let m = choices[i];
        // C(k + m, m)
        total *= (1..=m).fold(1.0, |acc, j| acc * (k + j) as f64 / j as f64);
        i += k;
    }
    total
}

/// An object's characteristics as a string, to compare objects by (each ability's unique
/// id left out: two Grizzly Bears tokens created by different effects are alike).
fn chars_key(g: &Game, id: ObjectId) -> String {
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                m.remove("uid");
                m.values_mut().for_each(strip);
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
            _ => {}
        }
    }
    match serde_json::to_value(&g.obj(id).chars) {
        Ok(mut v) => {
            strip(&mut v);
            v.to_string()
        }
        Err(_) => format!("#{}", id.0),
    }
}

/// A key for each creature of `free`: creatures with equal keys are interchangeable in a
/// declaration of attackers (exchanging two of them changes neither the requirements
/// obeyed nor whether a restriction is disobeyed), so the search tries each way of
/// splitting them among what they can attack once (CR 508.1d). Equal keys need the same
/// controller, characteristics, counters, choices, requirements and restrictions. A
/// creature with something attached to it and one making a paid attack each get a key of
/// their own.
fn attacker_keys(
    g: &Game,
    rules: &AttackRules,
    options: &[(ObjectId, Vec<Entity>)],
    free: &[(ObjectId, Vec<Entity>)],
    reqs: &[JudgedBy],
    paid: &[PaidAttack],
) -> Vec<String> {
    // The restrictions on the declaration as a whole that apply to particular creatures.
    let rs: Vec<_> = g
        .all_restrictions()
        .into_iter()
        .filter(|(_, _, r, _)| {
            matches!(
                r,
                Restriction::AttackOnlyAlone(_) | Restriction::AttackOnlyWith { .. }
            )
        })
        .collect();
    free.iter()
        .map(|(c, ts)| {
            let unique = paid.iter().any(|(p, _, _)| p == c)
                || !g.attachments_of(Entity::Object(*c)).is_empty();
            if unique {
                return format!("#{}", c.0);
            }
            let mut mine: Vec<String> = reqs
                .iter()
                .filter(|(r, _)| r.creature() == Some(*c))
                .map(|(r, n)| match r {
                    // The conditional ones are in force: "[it] attacks", for less.
                    AttackRequirement::Attacks(_) | AttackRequirement::AttacksIfAnyAttacks(..) => {
                        format!("{n}: attacks")
                    }
                    AttackRequirement::AttacksPlayerOtherThan(_, ps) => {
                        format!("{n}: other than {ps:?}")
                    }
                    AttackRequirement::AttacksPlayer(_, p) => format!("{n}: player {p:?}"),
                    AttackRequirement::AttacksObject(_, o) => format!("{n}: object {o:?}"),
                    AttackRequirement::AttacksWithAny { .. } => format!("{n}: {r:?}"),
                })
                .collect();
            mine.sort();
            let applies: Vec<bool> = rs
                .iter()
                .flat_map(|(s, ctl, r, locked)| {
                    let ctx = Ctx::new(*s, *ctl);
                    match r {
                        Restriction::AttackOnlyAlone(f) => {
                            vec![g.restriction_applies(*c, f, &ctx, locked)]
                        }
                        Restriction::AttackOnlyWith {
                            attackers,
                            companion,
                        } => vec![
                            g.restriction_applies(*c, attackers, &ctx, locked),
                            g.matches(*c, companion, &ctx),
                        ],
                        _ => vec![],
                    }
                })
                .collect();
            let all = options
                .iter()
                .find(|(x, _)| x == c)
                .map(|(_, t)| t.clone())
                .unwrap_or_default();
            format!(
                "{:?}|{}|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{:?}",
                g.obj(*c).controller,
                chars_key(g, *c),
                g.obj(*c).counters,
                ts,
                all,
                mine,
                rules.cant_alone.contains(c),
                rules.min_others.get(c),
                applies
            )
        })
        .collect()
}

/// A search for the declaration of attackers obeying the most requirements (CR 508.1d).
struct AttackSearch<'a> {
    g: &'a Game,
    rules: &'a AttackRules,
    options: &'a [(ObjectId, Vec<Entity>)],
    /// Each creature with what it can attack without a cost, interchangeable creatures
    /// side by side.
    free: &'a [(ObjectId, Vec<Entity>)],
    /// Whether each creature is interchangeable with the one before it.
    same: &'a [bool],
    reqs: &'a [JudgedBy],
    /// What the own requirements each creature can obey count for.
    bounds: &'a [u32],
    /// What those of the creatures from index i on count for together.
    suffix: &'a [u32],
}

impl AttackSearch<'_> {
    /// What the own requirements of the creatures from index `i` on can count for with
    /// `room` of them attacking at most (`AttackRules::room`).
    fn open_own(&self, i: usize, room: usize) -> u32 {
        if room >= self.free.len() - i {
            return self.suffix[i];
        }
        let mut most = self.bounds[i..].to_vec();
        most.sort_unstable_by(|a, b| b.cmp(a));
        most[..room].iter().sum()
    }

    /// What the requirements on a player's declaration as a whole ("each opponent must
    /// attack you or a planeswalker you control with at least one creature if able") count
    /// for that `cur` doesn't obey and a creature from index `i` on could still obey. No
    /// greedy start places a creature for them, so the bound counts one only while a
    /// creature left could obey it; counted always, the budget went on the declarations
    /// in which a creature early in the search that alone could obey it doesn't attack.
    fn open_whole(&self, i: usize, cur: &[(ObjectId, Entity)]) -> u32 {
        self.reqs
            .iter()
            .filter(|(r, _)| match r {
                AttackRequirement::AttacksWithAny { player, targets } => {
                    !r.obeyed_in(self.g, cur)
                        && self.free[i..].iter().any(|(c, ts)| {
                            self.g.obj(*c).controller == *player
                                && ts
                                    .iter()
                                    .any(|t| targets.as_ref().is_none_or(|v| v.contains(t)))
                        })
                }
                _ => false,
            })
            .map(|(_, n)| n)
            .sum()
    }

    /// Tries the choices of the creatures from `i` on (`chosen[j]`: 0 for not attacking,
    /// k for its k-th target), keeping the best legal declaration found in `best`.
    fn dfs(
        &self,
        i: usize,
        cur: &mut Vec<(ObjectId, Entity)>,
        chosen: &mut Vec<usize>,
        best: &mut (u32, Vec<(ObjectId, Entity)>),
        budget: &mut u64,
    ) {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        let Some(room) = self.rules.room(cur) else {
            return;
        };
        let now = obeyed_count(self.g, self.reqs, cur);
        if i == self.free.len() {
            if now > best.0 && attack_restrictions_ok(self.g, self.rules, self.options, cur) {
                *best = (now, cur.clone());
            }
            return;
        }
        // Prune branches that can't beat the best found (which disobeys no restriction: the
        // search starts from a declaration that disobeys none).
        if now + self.open_own(i, room) + self.open_whole(i, cur) <= best.0 {
            return;
        }
        let (c, ts) = &self.free[i];
        // The interchangeable creature before it made choice `lo`: it makes that one or a
        // later one, so each split of the group is tried once.
        let lo = if self.same[i] { chosen[i - 1] } else { 0 };
        for k in lo..=ts.len() {
            chosen[i] = k;
            if k > 0 {
                cur.push((*c, ts[k - 1]));
            }
            self.dfs(i + 1, cur, chosen, best, budget);
            if k > 0 {
                cur.pop();
            }
        }
    }
}

/// Whether a proposed declaration of attackers is legal (CR 508.1a–d), not counting
/// whether its costs can be paid.
pub fn attack_declaration_legal(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    decl: &[(ObjectId, Entity)],
) -> bool {
    let reqs = attack_requirements(g);
    let (max, _) = best_attack(g, options, &reqs);
    attack_declaration_legal_with(g, options, decl, &reqs, max)
}

pub(crate) fn attack_declaration_legal_with(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    decl: &[(ObjectId, Entity)],
    reqs: &[AttackRequirement],
    max: u32,
) -> bool {
    attack_restrictions_ok(g, &attack_rules(g, options), options, decl)
        && obeys_enough(g, options, decl, reqs, max)
}

/// Whether `decl` obeys as many requirements as it has to (CR 508.1d): `max`, the most a
/// declaration without costs obeys, and as many as it could paying only its own costs.
fn obeys_enough(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    decl: &[(ObjectId, Entity)],
    reqs: &[AttackRequirement],
    max: u32,
) -> bool {
    if reqs.is_empty() {
        return true;
    }
    if obeyed_count(g, &requirements_in_force(reqs, &[]), decl) < max {
        return false;
    }
    // A player isn't required to pay a cost to obey a requirement (CR 508.1d), so `max`
    // counts only attacks needing no cost. A declaration that pays costs to attack must
    // also obey as many requirements as it could paying only those costs (Furygale
    // Flocking, Territorial Hellkite rulings): a requirement obeyed by paying doesn't
    // excuse another one that could be obeyed for free, and a creature attacking for a
    // cost to attack at all (one it pays whatever it attacks, as for Brainwash) attacks
    // as its requirements say, unless that needs another cost too. A cost only to attack
    // some players or planeswalkers (Ghostly Prison) binds nothing else: a creature
    // paying it may attack something else instead, paying that one's cost if any.
    //
    // The conditional requirements its attackers bring into force ("if a creature you
    // control attacks, [it] also attacks if able") bind it the same way: no declaration
    // paying no other cost may obey more of them (and as many unconditional ones).
    let judged_by = requirements_in_force(reqs, decl);
    let costs = |(a, t): &(ObjectId, Entity)| !attack_cost_sources(g, *a, *t).is_empty();
    if !decl.iter().any(costs) && obeys_each_conditional(g, &judged_by, decl) {
        return true;
    }
    obeyed_count(g, &judged_by, decl) >= most_obeyed(g, options, &judged_by, decl)
}

/// The most of `judged_by` a declaration obeys that disobeys no restriction and pays no cost
/// to attack that `decl` doesn't (see [`obeys_enough`]).
fn most_obeyed(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    judged_by: &[JudgedBy],
    decl: &[(ObjectId, Entity)],
) -> u32 {
    let mut paid: Vec<PaidAttack> = Vec::new();
    for (a, t) in decl {
        if attack_cost_sources(g, *a, *t).is_empty() {
            continue;
        }
        let mut at_all: Option<Vec<usize>> = None;
        for other in options
            .iter()
            .filter(|(c, _)| c == a)
            .flat_map(|(_, ts)| ts)
        {
            let costs = attack_cost_sources(g, *a, *other);
            at_all = Some(match at_all {
                None => costs,
                Some(u) => u.into_iter().filter(|i| costs.contains(i)).collect(),
            });
        }
        paid.push((*a, *t, at_all.unwrap_or_default()));
    }
    better_attack(g, options, judged_by, &paid, decl.to_vec()).0
}

/// Declare attackers step turn-based action (CR 508.1).
pub fn declare_attackers_step(g: &mut Game) {
    if g.combat.is_none() {
        begin_combat(g);
    }
    g.recompute();
    let ap = g.turn.active;
    let options = attack_options(g);
    let reqs = attack_requirements(g);
    let (max, best) = best_attack(g, &options, &reqs);
    crate::combat_export::attack_begins(g, &options, &reqs, max);
    // "You choose which creatures attack this turn" (Master Warcraft).
    let chooser = crate::attack_choice::attack_decider(g).filter(|p| *p != ap);
    let declared: Vec<(ObjectId, Entity)> = if options.is_empty() {
        vec![]
    } else if let Some(chooser) = chooser {
        crate::attack_choice::declaration_chosen_by(g, chooser, ap, &options, &reqs, max, &best)
    } else {
        match g.ask(
            ap,
            Decision::DeclareAttackers {
                options: options.clone(),
            },
        ) {
            Answer::Attackers(v)
                if attack_declaration_legal_with(g, &options, &v, &reqs, max)
                    && g.can_pay_cost(
                        ap,
                        &total_attack_cost(g, &v),
                        None,
                        &declaring_ctx(ap, v.iter().map(|(a, _)| *a)),
                    ) =>
            {
                v
            }
            // CR 508.1: an illegal declaration is undone; the engine declares a legal one.
            _ => best.clone(),
        }
    };
    let had_to = creatures_that_had_to_attack(&reqs, &declared);
    // Costs may fail to be paid; keep a snapshot to return to (CR 508.1).
    let may_cost = !total_attack_cost(g, &declared).is_free()
        || declared.iter().any(|(a, _)| {
            g.obj(*a).chars.abilities.iter().any(|ab| {
                matches!(&ab.kind, AbilityKind::Static(s)
                    if matches!(s.effect, StaticEffect::OptionalAttackCost { .. }))
            })
        });
    let snapshot = may_cost.then(|| g.clone());
    let could = who_could_attack(g, &options, &reqs, max, &best, &declared);
    g.history.could_attack.extend(could);
    if !perform_attack_declaration(g, ap, declared, &had_to, true) {
        if let Some(snapshot) = snapshot {
            // CR 508.1j / 734: the costs couldn't be paid; return to the moment before the
            // declaration and declare a legal attack that needs no payment.
            g.roll_back(snapshot);
            let could = who_could_attack(g, &options, &reqs, max, &best, &best);
            g.history.could_attack.extend(could);
            let had_to = creatures_that_had_to_attack(&reqs, &best);
            perform_attack_declaration(g, ap, best, &had_to, false);
        }
    }
    crate::combat_export::attack_done(g);
}

/// The context of a player's costs to attack or block: the creatures being declared as
/// attackers or blockers ("tap an untapped creature you control not declared as an
/// attacking or blocking creature this combat", see `kw::combat_history_4`).
fn declaring_ctx(p: PlayerId, declared: impl Iterator<Item = ObjectId>) -> Ctx {
    let mut ctx = Ctx::new(None, p);
    ctx.set_var(
        crate::kw::combat_history_4::BEING_DECLARED,
        declared.map(Entity::Object).collect(),
    );
    ctx
}

/// Performs a declaration of attackers: taps (CR 508.1f), costs (508.1g–j), attacking
/// creatures (508.1k), triggers (508.1m). Returns false if the costs couldn't be paid.
fn perform_attack_declaration(
    g: &mut Game,
    ap: PlayerId,
    declared: Vec<(ObjectId, Entity)>,
    had_to_attack: &[ObjectId],
    allow_optional: bool,
) -> bool {
    // CR 508.1e: bands.
    let bands = announce_bands(g, ap, &declared);
    // CR 508.1f: tap attackers (vigilance: 702.20b).
    for (a, _) in &declared {
        if !g.obj(*a).has_keyword(KeywordKind::Vigilance)
            && !crate::game_rules::attacks_without_tapping(g, *a)
        {
            g.tap_with(*a, false, Some(ap), true);
        }
    }
    // CR 508.1g: optional costs to attack ("as it attacks").
    let mut optional: Vec<(ObjectId, Cost, Option<Body>)> = Vec::new();
    if allow_optional {
        g.recompute();
        for (a, _) in &declared {
            let o = g.obj(*a).clone();
            for ab in &o.chars.abilities {
                let AbilityKind::Static(s) = &ab.kind else {
                    continue;
                };
                let StaticEffect::OptionalAttackCost { cost, then } = &s.effect else {
                    continue;
                };
                let ctx = Ctx::new(Some(*a), o.controller);
                if !g.can_pay_cost(o.controller, cost, Some(*a), &ctx) {
                    continue;
                }
                let prompt = format!(
                    "{} as {} attacks?",
                    crate::prompts::cost_to_pay(cost),
                    o.chars.name
                );
                if g.ask_yes_no(o.controller, Some(*a), &prompt, false) {
                    optional.push((*a, cost.clone(), then.as_deref().cloned()));
                }
            }
        }
    }
    // CR 508.1h–j: the total cost is locked in, then paid (mana abilities may be activated),
    // each tax as a cost of its own.
    let taxes = attack_taxes(g, &declared);
    let ctx = declaring_ctx(ap, declared.iter().map(|(a, _)| *a));
    if !taxes.pay(g, ap, &ctx) {
        return false;
    }
    for (a, cost, _) in &optional {
        let ctl = g.obj(*a).controller;
        if !g.pay_cost(ctl, cost, Some(*a), &Ctx::new(Some(*a), ctl)) {
            return false;
        }
    }
    // Keyword-specific costs (e.g. banding announcements) are handled by keyword modules.
    crate::keyword_impls::pay_attack_costs(g, ap, &declared);
    let players = attacking_players(g);
    // CR 508.1k: each chosen creature still controlled by an attacking player attacks.
    let final_decl: Vec<(ObjectId, Entity)> = declared
        .iter()
        .copied()
        .filter(|(a, _)| {
            g.is_live(*a)
                && g.obj(*a).zone == Zone::Battlefield
                && players.contains(&g.obj(*a).controller)
        })
        .collect();
    let defenders: Vec<PlayerId> = final_decl
        .iter()
        .map(|(_, t)| entity_defender(g, *t))
        .collect();
    // CR 508.6: record which players attacked which players.
    for (a, t) in &final_decl {
        if let Entity::Player(p) = t {
            let pair = (g.obj(*a).controller, *p);
            if !g.turn.attacked_players.contains(&pair) {
                g.turn.attacked_players.push(pair);
            }
        }
    }
    if g.dirty {
        g.recompute();
    }
    let declared_by: Vec<(PlayerId, i32)> = final_decl
        .iter()
        .map(|(a, _)| (g.obj(*a).controller, g.obj(*a).power()))
        .collect();
    let c = g.combat.get_or_insert_with(CombatState::default);
    c.attackers_declared = true;
    c.had_to_attack = had_to_attack.to_vec();
    c.declared_attackers = final_decl.clone();
    c.declared_by = declared_by;
    if !final_decl.is_empty() {
        c.any_attackers = true;
    }
    for ((a, t), dp) in final_decl.iter().zip(defenders) {
        c.attackers.push(AttackerInfo {
            id: *a,
            target: Some(*t),
            original_target: Some(*t),
            declared: true,
            blocked: false,
            blockers: vec![],
            band: bands.iter().find(|(x, _)| x == a).map(|(_, b)| *b),
            defending_player: Some(dp),
        });
    }
    // Reflexive triggers of optional attack costs ("When you do, ...", CR 603.12).
    for (a, _, then) in optional {
        if let Some(body) = then {
            let ctl = g.obj(a).controller;
            g.trigger_order += 1;
            let order = g.trigger_order;
            g.pending_triggers.push(PendingTrigger {
                source: a,
                controller: ctl,
                ability: AbilityDef::new(
                    AbilityKind::Triggered(TriggeredAbility::new(
                        TriggerCond::Custom("reflexive".into()),
                        body.clone(),
                    )),
                    "reflexive trigger",
                ),
                event: g.stamped_now(EventInfo {
                    object: Some(a),
                    ..Default::default()
                }),
                source_lki: None,
                saved: None,
                body: Some(body),
                order,
            });
        }
    }
    // CR 508.1m: abilities that trigger on attackers being declared.
    if !final_decl.is_empty() {
        g.log(|_g| format!("{ap} attacks with {} creature(s)", final_decl.len()));
        // What each attacker is as it's declared (attacking now, CR 508.1k).
        g.dirty = true;
        g.recompute();
        let as_declared = final_decl
            .iter()
            .map(|(a, _)| {
                let o = g.obj(*a);
                (std::sync::Arc::new(o.chars.clone()), o.controller)
            })
            .collect();
        g.emit(Event::AttackersDeclared {
            player: ap,
            attackers: final_decl,
            as_declared,
        });
    }
    g.dirty = true;
    true
}

/// CR 508.1e, 702.22c–d: the active player announces which attacking creatures are banded
/// together. Returns (creature, band id) pairs.
fn announce_bands(
    g: &mut Game,
    ap: PlayerId,
    declared: &[(ObjectId, Entity)],
) -> Vec<(ObjectId, u32)> {
    crate::kw::banding::announce_bands(g, ap, declared)
}

/// An effect states that a creature is attacking (CR 508.4): it becomes an attacking
/// creature attacking `target` without being declared as an attacker, unaffected by
/// requirements and restrictions on declaring attackers (CR 508.4c). Returns false if it
/// doesn't become attacking (CR 506.3b–c, 506.3g, 508.4b).
pub fn make_attacking(g: &mut Game, id: ObjectId, target: Entity) -> bool {
    if g.combat.is_none() || g.is_attacking(id) || !g.is_live(id) {
        return false;
    }
    let o = g.obj(id);
    if o.zone != Zone::Battlefield
        || !o.is_creature()
        || o.is(CardType::Battle)
        || !attacking_players(g).contains(&o.controller)
        || !g.valid_attack_target(target)
    {
        return false;
    }
    put_onto_battlefield_attacking(g, id, target);
    g.is_attacking(id)
}

/// "[player a] is attacking [player b]" (CR 508.6): a controls a creature attacking b.
pub fn player_is_attacking(g: &Game, a: PlayerId, b: PlayerId) -> bool {
    g.combat.as_ref().is_some_and(|c| {
        c.attackers
            .iter()
            .any(|x| x.target == Some(Entity::Player(b)) && g.obj(x.id).controller == a)
    })
}

/// "[player a] has attacked [player b]" this turn (CR 508.6): a declared one or more
/// creatures as attackers attacking b.
pub fn player_has_attacked(g: &Game, a: PlayerId, b: PlayerId) -> bool {
    g.turn.attacked_players.contains(&(a, b))
}

// ---------------------------------------------------------------------------
// Declare blockers (CR 509.1)
// ---------------------------------------------------------------------------

/// A requirement that applies to the declaration of blockers (CR 509.1c).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockRequirement {
    /// "[creature] blocks (each combat) if able".
    Blocks(ObjectId),
    /// "[attacker] must be blocked if able".
    AttackerBlocked(ObjectId),
    /// "All creatures able to block [attacker] do so": this creature blocks that attacker.
    BlocksAttacker(ObjectId, ObjectId),
    /// "[attacker] must be blocked by [a Dalek] if able": one of these creatures blocks it.
    AttackerBlockedByAny(ObjectId, Vec<ObjectId>),
    /// "[attacker] must be blocked by two or more creatures / exactly one creature if
    /// able": the number of creatures blocking it is within the bounds.
    AttackerBlockerCount(ObjectId, u32, Option<u32>),
}

impl BlockRequirement {
    fn obeyed(&self, decl: &[(ObjectId, ObjectId)]) -> bool {
        match self {
            BlockRequirement::Blocks(b) => decl.iter().any(|(x, _)| x == b),
            BlockRequirement::AttackerBlocked(a) => decl.iter().any(|(_, y)| y == a),
            BlockRequirement::BlocksAttacker(b, a) => decl.iter().any(|(x, y)| x == b && y == a),
            BlockRequirement::AttackerBlockedByAny(a, bs) => {
                decl.iter().any(|(x, y)| y == a && bs.contains(x))
            }
            BlockRequirement::AttackerBlockerCount(a, min, max) => {
                let n = decl.iter().filter(|(_, y)| y == a).count() as u32;
                n >= *min && max.is_none_or(|m| n <= m)
            }
        }
    }
}

fn obeyed_block_requirements(reqs: &[BlockRequirement], decl: &[(ObjectId, ObjectId)]) -> u32 {
    reqs.iter().filter(|r| r.obeyed(decl)).count() as u32
}

/// Creatures of the given defending players that could block, and which attackers each
/// could block (CR 509.1a–b).
pub fn block_options(g: &Game, defenders: &[PlayerId]) -> Vec<(ObjectId, Vec<ObjectId>)> {
    let attackers = g.attackers();
    g.permanents()
        .filter(|o| defenders.contains(&o.controller))
        .map(|o| o.id)
        .filter(|id| g.can_block_at_all(*id))
        .map(|b| {
            (
                b,
                attackers
                    .iter()
                    .copied()
                    .filter(|a| g.can_block(b, *a))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, a)| !a.is_empty())
        .collect()
}

/// Requirements on blocks (CR 509.1c) relevant to these options.
pub fn block_requirements(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
) -> Vec<BlockRequirement> {
    let mut out = Vec::new();
    for (b, _) in options {
        let n = g.count_restrictions(*b, |r| match r {
            Restriction::MustBlock(f) => Some(f),
            _ => None,
        });
        for _ in 0..n {
            out.push(BlockRequirement::Blocks(*b));
        }
    }
    let mut attackers: Vec<ObjectId> = options.iter().flat_map(|(_, a)| a.clone()).collect();
    attackers.sort();
    attackers.dedup();
    for a in attackers {
        let n = g.count_restrictions(a, |r| match r {
            Restriction::MustBeBlocked(f) => Some(f),
            _ => None,
        });
        for _ in 0..n {
            out.push(BlockRequirement::AttackerBlocked(a));
        }
        let all = g.count_restrictions(a, |r| match r {
            Restriction::MustBeBlockedByAll(f) => Some(f),
            _ => None,
        });
        for _ in 0..all {
            for (b, atts) in options {
                if atts.contains(&a) {
                    out.push(BlockRequirement::BlocksAttacker(*b, a));
                }
            }
        }
    }
    // "[attacker] must be blocked by [a Dalek] if able", "... by two or more creatures if
    // able" (CR 509.1c).
    for (s, c, r, locked) in g.all_restrictions() {
        let ctx = Ctx::new(s, c);
        match &r {
            Restriction::MustBeBlockedBy { attacker, blocker } => {
                for a in options.iter().flat_map(|(_, a)| a).collect::<BTreeSet<_>>() {
                    if !g.restriction_applies(*a, attacker, &ctx, &locked) {
                        continue;
                    }
                    let bs: Vec<ObjectId> = options
                        .iter()
                        .filter(|(b, atts)| atts.contains(a) && g.matches(*b, blocker, &ctx))
                        .map(|(b, _)| *b)
                        .collect();
                    if !bs.is_empty() {
                        out.push(BlockRequirement::AttackerBlockedByAny(*a, bs));
                    }
                }
            }
            Restriction::BlockerCountRequirement { attacker, min, max } => {
                for a in options.iter().flat_map(|(_, a)| a).collect::<BTreeSet<_>>() {
                    if g.restriction_applies(*a, attacker, &ctx, &locked) {
                        out.push(BlockRequirement::AttackerBlockerCount(*a, *min, *max));
                    }
                }
            }
            _ => {}
        }
    }
    // "[blocker] blocks [attacker] this combat if able" (CR 702.39a).
    for (s, c, r, locked) in g.all_restrictions() {
        if let Restriction::MustBlockAttacker { blocker, attacker } = &r {
            let ctx = Ctx::new(s, c);
            for (b, atts) in options {
                if !g.restriction_applies(*b, blocker, &ctx, &locked) {
                    continue;
                }
                for a in atts {
                    if g.matches(*a, attacker, &ctx) {
                        out.push(BlockRequirement::BlocksAttacker(*b, *a));
                    }
                }
            }
        }
    }
    out
}

struct BlockRules {
    cant_alone: BTreeSet<ObjectId>,
    /// "can't block unless at least N other creatures block": the greatest N for each.
    min_others: BTreeMap<ObjectId, u32>,
    max: Option<usize>,
    max_blocks: BTreeMap<ObjectId, Option<u32>>,
    min_blockers: BTreeMap<ObjectId, u32>,
    /// "can't be blocked by more than N creatures" limits per attacker.
    max_blocked_by: BTreeMap<ObjectId, Option<u32>>,
}

fn block_rules(g: &Game, options: &[(ObjectId, Vec<ObjectId>)]) -> BlockRules {
    let mut cant_alone = BTreeSet::new();
    let mut max_blocks = BTreeMap::new();
    let mut min_blockers = BTreeMap::new();
    let mut max_blocked_by = BTreeMap::new();
    for (b, atts) in options {
        if g.restricted_obj(*b, |r| match r {
            Restriction::CantBlockAlone(f) => Some(f),
            _ => None,
        }) {
            cant_alone.insert(*b);
        }
        max_blocks.insert(*b, g.max_blocks(*b));
        for a in atts {
            min_blockers.entry(*a).or_insert_with(|| g.min_blockers(*a));
            max_blocked_by
                .entry(*a)
                .or_insert_with(|| g.max_blocked_by(*a));
        }
    }
    let max = most_together(g, options.iter().map(|(b, _)| *b), |r| match r {
        Restriction::MaxBlockers(n) => Some(*n),
        _ => None,
    });
    BlockRules {
        cant_alone,
        min_others: min_others(g, options.iter().map(|(b, _)| *b), false),
        max,
        max_blocks,
        min_blockers,
        max_blocked_by,
    }
}

fn block_restrictions_ok(
    g: &Game,
    rules: &BlockRules,
    options: &[(ObjectId, Vec<ObjectId>)],
    decl: &[(ObjectId, ObjectId)],
) -> bool {
    let mut per_blocker: BTreeMap<ObjectId, u32> = BTreeMap::new();
    let mut per_attacker: BTreeMap<ObjectId, u32> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (b, a) in decl {
        if !seen.insert((*b, *a)) {
            return false;
        }
        match options.iter().find(|(id, _)| id == b) {
            Some((_, atts)) if atts.contains(a) => {}
            _ => return false,
        }
        *per_blocker.entry(*b).or_insert(0) += 1;
        *per_attacker.entry(*a).or_insert(0) += 1;
    }
    for (b, n) in &per_blocker {
        if let Some(Some(max)) = rules.max_blocks.get(b) {
            if n > max {
                return false;
            }
        }
    }
    // Menace / minimum blockers (CR 702.111b).
    for (a, n) in &per_attacker {
        if *n < rules.min_blockers.get(a).copied().unwrap_or(1) {
            return false;
        }
        // "can't be blocked by more than one creature" (CR 509.1b).
        if let Some(Some(max)) = rules.max_blocked_by.get(a) {
            if n > max {
                return false;
            }
        }
    }
    if per_blocker.len() == 1
        && rules
            .cant_alone
            .contains(per_blocker.keys().next().unwrap())
    {
        return false;
    }
    // "can't block unless at least N other creatures block" (CR 509.1b).
    if per_blocker.keys().any(|b| {
        rules
            .min_others
            .get(b)
            .is_some_and(|n| per_blocker.len() < 1 + *n as usize)
    }) {
        return false;
    }
    if rules.max.is_some_and(|m| per_blocker.len() > m) {
        return false;
    }
    crate::keyword_impls::block_declaration_extra_checks(g, options, decl)
}

/// The cost required for `blocker` to block (CR 509.1d), if any.
/// Like a cost to attack, every applicable tax is a cost, even one that comes to {0}
/// (CR 118.5, 509.1c).
pub fn required_block_cost(g: &Game, blocker: ObjectId) -> Option<Cost> {
    required_block_cost_x(g, blocker).map(|t| t.total())
}

/// [`required_block_cost`], its taxes with {X} apart (War Cadence's tax, CR 106.6; see
/// [`Taxes`]).
fn required_block_cost_x(g: &Game, blocker: ObjectId) -> Option<Taxes> {
    let mut total = Taxes::default();
    let mut any = false;
    for (s, c, r, locked) in g.all_restrictions() {
        if let Restriction::BlockCost { blockers, cost } = &r {
            let mut ctx = Ctx::new(s, c);
            ctx.set_var(vars::AFFECTED, vec![Entity::Object(blocker)]);
            if g.restriction_applies(blocker, blockers, &ctx, &locked) {
                // Scaled amounts are counted from the restriction's point of view (CR 509.1d).
                let cost = crate::kw::cumulative_upkeep::expand_repeated(g, cost, &ctx);
                let (cost, x) = crate::defined_x_costs::fold(g, &cost, &ctx);
                total.add(&cost, x);
                any = true;
            }
        }
    }
    any.then_some(total)
}

/// The cost required for `blocker` to block the attacking creatures `blocked` (CR 509.1d):
/// the costs to block at all, and those keyed to what it blocks ("can't block creatures
/// with power 2 or greater unless you pay {1}"), once each.
pub fn block_cost_for(g: &Game, blocker: ObjectId, blocked: &[ObjectId]) -> Option<Cost> {
    block_cost_for_x(g, blocker, blocked).map(|t| t.total())
}

/// [`block_cost_for`], its taxes with {X} apart (CR 106.6; see [`Taxes`]).
fn block_cost_for_x(g: &Game, blocker: ObjectId, blocked: &[ObjectId]) -> Option<Taxes> {
    let base = required_block_cost_x(g, blocker);
    let mut any = base.is_some();
    let mut total = base.unwrap_or_default();
    for (s, c, r, locked) in g.all_restrictions() {
        if let Restriction::BlockCostAgainst {
            blockers,
            attackers,
            cost,
        } = &r
        {
            let mut ctx = Ctx::new(s, c);
            ctx.set_var(vars::AFFECTED, vec![Entity::Object(blocker)]);
            if g.restriction_applies(blocker, blockers, &ctx, &locked)
                && blocked.iter().any(|a| g.matches(*a, attackers, &ctx))
            {
                let cost = crate::kw::cumulative_upkeep::expand_repeated(g, cost, &ctx);
                let (cost, x) = crate::defined_x_costs::fold(g, &cost, &ctx);
                total.add(&cost, x);
                any = true;
            }
        }
    }
    any.then_some(total)
}

/// Total cost to block for each player (CR 509.1d).
pub fn block_costs_by_player(g: &Game, decl: &[(ObjectId, ObjectId)]) -> Vec<(PlayerId, Cost)> {
    block_costs_by_player_x(g, decl)
        .into_iter()
        .map(|(p, t)| (p, t.total()))
        .collect()
}

/// [`block_costs_by_player`], each player's taxes with {X} apart: mana that may be spent
/// only on costs that contain {X} pays only those (CR 106.6, 509.1d; see [`Taxes`]).
fn block_costs_by_player_x(g: &Game, decl: &[(ObjectId, ObjectId)]) -> Vec<(PlayerId, Taxes)> {
    let mut blockers: Vec<ObjectId> = decl.iter().map(|(b, _)| *b).collect();
    blockers.sort();
    blockers.dedup();
    let mut out: Vec<(PlayerId, Taxes)> = Vec::new();
    for b in blockers {
        let blocked: Vec<ObjectId> = decl
            .iter()
            .filter(|(x, _)| *x == b)
            .map(|(_, a)| *a)
            .collect();
        if let Some(c) = block_cost_for_x(g, b, &blocked) {
            let p = g.obj(b).controller;
            match out.iter_mut().find(|(q, _)| *q == p) {
                Some((_, t)) => {
                    t.add(&c.plain, false);
                    t.add(&c.with_x, true);
                }
                None => out.push((p, c)),
            }
        }
    }
    out
}

/// Searches for a block obeying the maximum number of requirements without disobeying
/// restrictions and without paying costs (CR 509.1c).
pub fn best_blocks(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
    reqs: &[BlockRequirement],
) -> (u32, Vec<(ObjectId, ObjectId)>) {
    best_blocks_paying(g, options, reqs, &[])
}

/// A creature declared as a blocker for a cost (CR 509.1d), as [`best_blocks_paying`]
/// counts it: the attackers it blocks in the declaration.
type PaidBlock = (ObjectId, Vec<ObjectId>);

/// [`best_blocks`], with each creature of `paid` also free to block whatever needs no cost
/// beyond the costs it pays in the declaration (its costs to block at all, and those keyed
/// to the attackers it blocks): a player isn't required to pay a cost to block (CR 509.1c),
/// but a cost paid doesn't excuse the creature from its requirements (Lure ruling: "it
/// doesn't block if that cost isn't paid"), as for attacks
/// (`attack-requirements-once-a-cost-is-paid`).
fn best_blocks_paying(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
    reqs: &[BlockRequirement],
    paid: &[PaidBlock],
) -> (u32, Vec<(ObjectId, ObjectId)>) {
    let rules = block_rules(g, options);
    // Per blocker, the sets of attackers it could block (not counting creatures that can
    // block only by paying a cost, CR 509.1c, unless the declaration pays it).
    let choices: Vec<(ObjectId, Vec<Vec<ObjectId>>)> = options
        .iter()
        .map(|(b, atts)| {
            let mut sets: Vec<Vec<ObjectId>> = Vec::new();
            let paying = paid.iter().find(|(x, _)| x == b);
            let paid_cost = paying.map(|(_, blocked)| block_cost_for(g, *b, blocked));
            // Attackers it can block only by paying a cost aren't required blocks either.
            let atts: Vec<ObjectId> = atts
                .iter()
                .copied()
                .filter(|a| match (&paying, &paid_cost) {
                    (Some((_, blocked)), Some(cost)) => {
                        let mut with: Vec<ObjectId> = blocked.clone();
                        if !with.contains(a) {
                            with.push(*a);
                        }
                        // No cost beyond what it pays (`Cost` compared by its value).
                        format!("{:?}", block_cost_for(g, *b, &with)) == format!("{cost:?}")
                    }
                    _ => block_cost_for(g, *b, &[*a]).is_none(),
                })
                .collect();
            if required_block_cost(g, *b).is_none() || paying.is_some() {
                let max = rules
                    .max_blocks
                    .get(b)
                    .copied()
                    .flatten()
                    .map(|m| m as usize)
                    .unwrap_or(atts.len());
                let n = atts.len().min(16);
                for mask in 1u32..(1u32 << n) {
                    if (mask.count_ones() as usize) <= max {
                        sets.push(
                            (0..n)
                                .filter(|i| mask & (1 << i) != 0)
                                .map(|i| atts[i])
                                .collect(),
                        );
                    }
                }
                sets.sort_by_key(|s| s.len());
            }
            (*b, sets)
        })
        .collect();
    let mut best = (obeyed_block_requirements(reqs, &[]), Vec::new());
    if reqs.is_empty() {
        // Nothing to maximize: not blocking is always legal.
        return best;
    }
    // On a large board, interchangeable creatures side by side: the search tries each way
    // of splitting them among their blocks once (see `blocker_keys`).
    let (choices, same) = if choices
        .iter()
        .map(|(_, s)| (s.len() + 1) as f64)
        .product::<f64>()
        > GROUPING_THRESHOLD
    {
        let keys = blocker_keys(g, &rules, options, &choices, reqs);
        group_by_key(choices, &keys)
    } else {
        let n = choices.len();
        (choices, vec![false; n])
    };
    let space = split_count(&same, choices.iter().map(|(_, s)| s.len()));
    // Too many combinations to try them all: start from greedy declarations made of blocks
    // needing no cost (CR 509.1c), then search within a budget, so that a greedy
    // declaration breaking a restriction ("No more than one creature can block each
    // combat") doesn't leave the maximum unfound.
    let limited = space > 100_000.0;
    if limited {
        for decl in [
            greedy_block(&choices, reqs),
            greedy_legal_block(g, &rules, options, &choices, reqs),
        ] {
            let n = obeyed_block_requirements(reqs, &decl);
            if n > best.0 && block_restrictions_ok(g, &rules, options, &decl) {
                best = (n, decl);
            }
        }
    }
    // Requirements specific to blockers from index i on (for pruning): what each one's
    // best choice obeys.
    let mut suffix = vec![0u32; choices.len() + 1];
    for i in (0..choices.len()).rev() {
        suffix[i] = suffix[i + 1] + block_bound(reqs, choices[i].0, &choices[i].1);
    }
    // The attackers each blocker can block without a cost.
    let blockable: Vec<BTreeSet<ObjectId>> = choices
        .iter()
        .map(|(_, sets)| sets.iter().flatten().copied().collect())
        .collect();
    let search = BlockSearch {
        g,
        rules: &rules,
        options,
        choices: &choices,
        blockable: &blockable,
        same: &same,
        reqs,
        suffix: &suffix,
    };
    let mut budget = if limited { SEARCH_BUDGET } else { u64::MAX };
    search.dfs(
        0,
        &mut Vec::new(),
        &mut vec![0; choices.len()],
        &mut best,
        &mut budget,
    );
    best
}

/// A blocker's own requirements ("blocks each combat if able", "blocks [that creature] if
/// able").
fn own_block_requirements(reqs: &[BlockRequirement], b: ObjectId) -> Vec<&BlockRequirement> {
    reqs.iter()
        .filter(|r| {
            matches!(r, BlockRequirement::Blocks(x) | BlockRequirement::BlocksAttacker(x, _)
                if *x == b)
        })
        .collect()
}

/// The blocks of `b` (its creatures blocked, each set as the attackers it blocks) in the
/// order a greedy declaration tries them: those obeying the most of its own requirements
/// first, then the fewest attackers.
fn block_sets_by_value(
    reqs: &[BlockRequirement],
    b: ObjectId,
    sets: &[Vec<ObjectId>],
) -> Vec<(u32, Vec<ObjectId>)> {
    let mine = own_block_requirements(reqs, b);
    let mut out: Vec<(u32, Vec<ObjectId>)> = sets
        .iter()
        .map(|s| {
            let d: Vec<(ObjectId, ObjectId)> = s.iter().map(|a| (b, *a)).collect();
            (
                mine.iter().filter(|r| r.obeyed(&d)).count() as u32,
                s.clone(),
            )
        })
        .collect();
    out.sort_by_key(|(n, s)| (std::cmp::Reverse(*n), s.len()));
    out
}

/// What the blocker's own requirements its best choice obeys.
fn block_bound(reqs: &[BlockRequirement], b: ObjectId, sets: &[Vec<ObjectId>]) -> u32 {
    block_sets_by_value(reqs, b, sets)
        .first()
        .map_or(0, |(n, _)| *n)
}

/// A greedy declaration: each creature with requirements of its own makes the block (among
/// those needing no cost) that obeys the most of them.
fn greedy_block(
    choices: &[(ObjectId, Vec<Vec<ObjectId>>)],
    reqs: &[BlockRequirement],
) -> Vec<(ObjectId, ObjectId)> {
    let mut decl = Vec::new();
    for (b, sets) in choices {
        if own_block_requirements(reqs, *b).is_empty() {
            continue;
        }
        if let Some((_, s)) = block_sets_by_value(reqs, *b, sets).into_iter().next() {
            decl.extend(s.into_iter().map(|a| (*b, a)));
        }
    }
    decl
}

/// A greedy declaration that breaks no restriction: each creature with requirements of
/// its own in turn makes, of the blocks needing no cost, the one obeying the most of them
/// while the declaration so far breaks no restriction ("can't be blocked by more than one
/// creature": the second blocks another attacker), or doesn't block; those left out are
/// tried once more after the others ("can't block alone").
fn greedy_legal_block(
    g: &Game,
    rules: &BlockRules,
    options: &[(ObjectId, Vec<ObjectId>)],
    choices: &[(ObjectId, Vec<Vec<ObjectId>>)],
    reqs: &[BlockRequirement],
) -> Vec<(ObjectId, ObjectId)> {
    let mut decl: Vec<(ObjectId, ObjectId)> = Vec::new();
    let mut left: Vec<usize> = (0..choices.len())
        .filter(|i| !own_block_requirements(reqs, choices[*i].0).is_empty())
        .collect();
    for _ in 0..2 {
        let mut skipped = Vec::new();
        for i in left {
            let (b, sets) = &choices[i];
            let placed = block_sets_by_value(reqs, *b, sets)
                .into_iter()
                .any(|(_, s)| {
                    let len = decl.len();
                    decl.extend(s.iter().map(|a| (*b, *a)));
                    block_restrictions_ok(g, rules, options, &decl) || {
                        decl.truncate(len);
                        false
                    }
                });
            if !placed {
                skipped.push(i);
            }
        }
        left = skipped;
    }
    decl
}

/// A key for each blocker of `choices`: blockers with equal keys are interchangeable in a
/// declaration of blockers, so the search tries each way of splitting them among their
/// blocks once (CR 509.1c). Equal keys need the same controller, characteristics,
/// counters, choices, requirements and restrictions; a creature with something attached
/// to it gets a key of its own.
fn blocker_keys(
    g: &Game,
    rules: &BlockRules,
    options: &[(ObjectId, Vec<ObjectId>)],
    choices: &[(ObjectId, Vec<Vec<ObjectId>>)],
    reqs: &[BlockRequirement],
) -> Vec<String> {
    // The restrictions on the declaration as a whole that apply to particular creatures.
    let rs: Vec<_> = g
        .all_restrictions()
        .into_iter()
        .filter(|(_, _, r, _)| matches!(r, Restriction::BlockOnlyWith { .. }))
        .collect();
    choices
        .iter()
        .map(|(b, sets)| {
            if !g.attachments_of(Entity::Object(*b)).is_empty() {
                return format!("#{}", b.0);
            }
            let mut mine: Vec<String> = own_block_requirements(reqs, *b)
                .into_iter()
                .map(|r| match r {
                    BlockRequirement::BlocksAttacker(_, a) => format!("blocks {a:?}"),
                    _ => "blocks".to_string(),
                })
                .collect();
            mine.sort();
            // "[attacker] must be blocked by [a Dalek] if able": whether it's one of them.
            let named: Vec<bool> = reqs
                .iter()
                .filter_map(|r| match r {
                    BlockRequirement::AttackerBlockedByAny(_, bs) => Some(bs.contains(b)),
                    _ => None,
                })
                .collect();
            let applies: Vec<bool> = rs
                .iter()
                .flat_map(|(s, ctl, r, locked)| {
                    let ctx = Ctx::new(*s, *ctl);
                    match r {
                        Restriction::BlockOnlyWith {
                            blockers,
                            companion,
                        } => vec![
                            g.restriction_applies(*b, blockers, &ctx, locked),
                            g.matches(*b, companion, &ctx),
                        ],
                        _ => vec![],
                    }
                })
                .collect();
            let all = options
                .iter()
                .find(|(x, _)| x == b)
                .map(|(_, a)| a.clone())
                .unwrap_or_default();
            format!(
                "{:?}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{:?}|{:?}|{:?}",
                g.obj(*b).controller,
                chars_key(g, *b),
                g.obj(*b).counters,
                sets,
                all,
                mine,
                named,
                rules.cant_alone.contains(b),
                rules.min_others.get(b),
                rules.max_blocks.get(b),
                applies
            )
        })
        .collect()
}

/// A search for the declaration of blockers obeying the most requirements (CR 509.1c).
struct BlockSearch<'a> {
    g: &'a Game,
    rules: &'a BlockRules,
    options: &'a [(ObjectId, Vec<ObjectId>)],
    /// Each blocker with the sets of attackers it can block without a cost,
    /// interchangeable blockers side by side.
    choices: &'a [(ObjectId, Vec<Vec<ObjectId>>)],
    /// The attackers each blocker of `choices` can block without a cost.
    blockable: &'a [BTreeSet<ObjectId>],
    /// Whether each blocker is interchangeable with the one before it.
    same: &'a [bool],
    reqs: &'a [BlockRequirement],
    /// Requirements specific to blockers from index i on.
    suffix: &'a [u32],
}

impl BlockSearch<'_> {
    /// Whether the blockers from index `i` on could still make `cur` obey `r`, a
    /// requirement on an attacker ("must be blocked if able", "... by a Dalek if able",
    /// "... by two or more creatures if able"): enough of them can block it (of those `r`
    /// names, for "by a Dalek"), and it doesn't already have more blockers than `r` allows
    /// (blocks are only added). No greedy start places a blocker for these, so the bound
    /// counts one only while it could be obeyed; counted always, the budget went on the
    /// declarations in which a blocker early in the search that alone could block the
    /// attacker doesn't block it (CR 509.1c). A blocker's own requirements are `suffix`'s.
    fn obeyable_from(&self, r: &BlockRequirement, i: usize, cur: &[(ObjectId, ObjectId)]) -> bool {
        let able = |a: ObjectId, named: Option<&Vec<ObjectId>>| {
            self.choices[i..]
                .iter()
                .zip(&self.blockable[i..])
                .filter(|((b, _), can)| can.contains(&a) && named.is_none_or(|v| v.contains(b)))
                .count() as u32
        };
        match r {
            BlockRequirement::AttackerBlocked(a) => able(*a, None) > 0,
            BlockRequirement::AttackerBlockedByAny(a, bs) => able(*a, Some(bs)) > 0,
            BlockRequirement::AttackerBlockerCount(a, min, max) => {
                let n = cur.iter().filter(|(_, y)| y == a).count() as u32;
                max.is_none_or(|m| n <= m) && n + able(*a, None) >= *min
            }
            BlockRequirement::Blocks(_) | BlockRequirement::BlocksAttacker(..) => false,
        }
    }

    /// Tries the choices of the blockers from `i` on (`chosen[j]`: 0 for not blocking, k
    /// for its k-th set of attackers), keeping the best legal declaration found in `best`.
    fn dfs(
        &self,
        i: usize,
        cur: &mut Vec<(ObjectId, ObjectId)>,
        chosen: &mut Vec<usize>,
        best: &mut (u32, Vec<(ObjectId, ObjectId)>),
        budget: &mut u64,
    ) {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        // More blockers than a "no more than N creatures can block" restriction allows:
        // adding blockers can't make it legal again.
        if let Some(m) = self.rules.max {
            let mut bs: Vec<ObjectId> = cur.iter().map(|(b, _)| *b).collect();
            bs.dedup();
            if bs.len() > m {
                return;
            }
        }
        let now = obeyed_block_requirements(self.reqs, cur);
        if i == self.choices.len() {
            if now > best.0 && block_restrictions_ok(self.g, self.rules, self.options, cur) {
                *best = (now, cur.clone());
            }
            return;
        }
        // Upper bound: blocker-specific requirements of the remaining blockers, plus
        // requirements on attackers ("must be blocked") not yet obeyed that the remaining
        // blockers could still obey.
        let open_attacker_reqs = self
            .reqs
            .iter()
            .filter(|r| !r.obeyed(cur) && self.obeyable_from(r, i, cur))
            .count() as u32;
        if now + self.suffix[i] + open_attacker_reqs <= best.0 {
            return;
        }
        let (b, sets) = &self.choices[i];
        // The interchangeable blocker before it made choice `lo`: it makes that one or a
        // later one, so each split of the group is tried once.
        let lo = if self.same[i] { chosen[i - 1] } else { 0 };
        for k in lo..=sets.len() {
            chosen[i] = k;
            let len = cur.len();
            if k > 0 {
                cur.extend(sets[k - 1].iter().map(|a| (*b, *a)));
            }
            self.dfs(i + 1, cur, chosen, best, budget);
            cur.truncate(len);
        }
    }
}

/// Whether a proposed declaration of blockers is legal (CR 509.1a–c), not counting whether
/// its costs can be paid.
pub fn block_declaration_legal(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
    decl: &[(ObjectId, ObjectId)],
) -> bool {
    let reqs = block_requirements(g, options);
    let (max, _) = best_blocks(g, options, &reqs);
    block_declaration_legal_with(g, options, decl, &reqs, max)
}

/// [`block_declaration_legal`] with the requirements and their maximum already known.
pub(crate) fn block_declaration_legal_with(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
    decl: &[(ObjectId, ObjectId)],
    reqs: &[BlockRequirement],
    max: u32,
) -> bool {
    let rules = block_rules(g, options);
    if !block_restrictions_ok(g, &rules, options, decl) {
        return false;
    }
    let obeyed = obeyed_block_requirements(reqs, decl);
    if obeyed < max {
        return false;
    }
    // A player isn't required to pay a cost to obey a requirement (CR 509.1c), so `max`
    // counts only blocks needing no cost. A declaration that pays costs to block must also
    // obey as many requirements as it could paying only those costs: a creature blocking
    // for a cost blocks as its requirements say (Lure: "it doesn't block if that cost isn't
    // paid"), unless that needs another cost too.
    let mut paid: Vec<PaidBlock> = Vec::new();
    for (b, a) in decl {
        match paid.iter_mut().find(|(x, _)| x == b) {
            Some((_, v)) => v.push(*a),
            None => paid.push((*b, vec![*a])),
        }
    }
    paid.retain(|(b, blocked)| block_cost_for(g, *b, blocked).is_some());
    paid.is_empty() || reqs.is_empty() || obeyed >= best_blocks_paying(g, options, reqs, &paid).0
}

/// Declare blockers step turn-based action (CR 509.1).
pub fn declare_blockers_step(g: &mut Game) {
    g.recompute();
    let Some(combat) = g.combat.clone() else {
        return;
    };
    // Each defending player declares blockers in APNAP order (CR 802.4); with shared team
    // turns, the defending team declares one combined block (CR 805.10d).
    let groups: Vec<Vec<PlayerId>> = if shared_team_turns(g) {
        let dps: Vec<PlayerId> = g
            .apnap()
            .into_iter()
            .filter(|p| combat.defending_players.contains(p))
            .collect();
        if dps.is_empty() {
            vec![]
        } else {
            vec![dps]
        }
    } else {
        g.apnap()
            .into_iter()
            .filter(|p| combat.defending_players.contains(p))
            .map(|p| vec![p])
            .collect()
    };
    let mut all_blocks: Vec<(ObjectId, ObjectId)> = Vec::new();
    for group in groups {
        // With shared team turns the team's primary player makes the declaration if its
        // players can't agree (CR 805.2).
        let decider = if group.len() > 1 {
            g.primary_player(group[0])
        } else {
            group[0]
        };
        // "You choose which creatures block this combat and how those creatures block."
        let chosen_by = crate::block_choice::block_decider(g, &group);
        let decider = chosen_by.unwrap_or(decider);
        // "Instead of declaring blockers, ..." (`GameRule::BlockersByRandomPiles`).
        if let Some(src) = crate::game_rules::blockers_by_random_piles(g) {
            let blocks = blocks_by_random_piles(g, &group, Some(src));
            all_blocks.extend(blocks);
            continue;
        }
        let options = block_options(g, &group);
        if options.is_empty() {
            continue;
        }
        let reqs = block_requirements(g, &options);
        let (max, best) = best_blocks(g, &options, &reqs);
        let record = crate::combat_export::block_begins(g, &group, &options, &reqs, max);
        let mut proposals = 0;
        let blocks = loop {
            proposals += 1;
            let v = match g.ask(
                decider,
                Decision::DeclareBlockers {
                    options: options.clone(),
                },
            ) {
                Answer::Blockers(v)
                    if block_declaration_legal_with(g, &options, &v, &reqs, max)
                        && block_costs_by_player(g, &v).iter().all(|(p, c)| {
                            g.can_pay_cost(
                                *p,
                                c,
                                None,
                                &declaring_ctx(*p, v.iter().map(|(b, _)| *b)),
                            )
                        }) =>
                {
                    v
                }
                // CR 509.1: an illegal declaration is undone; the engine declares a legal one.
                _ => break best.clone(),
            };
            // Blocks chosen by another player (Odric): if a player declines to pay the
            // costs to block, a new set of blocks is proposed.
            if chosen_by.is_none() || crate::block_choice::costs_accepted(g, decider, &v) {
                break v;
            }
            if proposals >= 3 {
                break best.clone();
            }
        };
        // CR 509.1d–f: pay the locked-in costs to block.
        let costs = block_costs_by_player_x(g, &blocks);
        let blocks = if costs.is_empty() {
            blocks
        } else {
            let snapshot = g.clone();
            let ok = costs.iter().all(|(p, t)| {
                let ctx = declaring_ctx(*p, blocks.iter().map(|(b, _)| *b));
                t.pay(g, *p, &ctx)
            });
            if ok {
                blocks
            } else {
                g.roll_back(snapshot);
                best
            }
        };
        crate::combat_export::blocks_done(g, record, &blocks);
        all_blocks.extend(blocks);
    }
    perform_block_declaration(g, all_blocks);
}

fn perform_block_declaration(g: &mut Game, blocks: Vec<(ObjectId, ObjectId)>) {
    crate::keyword_impls::pay_block_costs(g, &blocks);
    let defenders = g
        .combat
        .as_ref()
        .map(|c| c.defending_players.clone())
        .unwrap_or_default();
    // CR 509.1g: each chosen creature still controlled by a defending player blocks.
    let blocks: Vec<(ObjectId, ObjectId)> = blocks
        .into_iter()
        .filter(|(b, a)| {
            g.is_live(*b)
                && g.obj(*b).zone == Zone::Battlefield
                && defenders.contains(&g.obj(*b).controller)
                && g.is_attacking(*a)
        })
        .collect();
    // Creatures that become blocked along with a blocked one (bands, CR 702.22h).
    let mut blocks = blocks;
    for (b, a) in blocks.clone() {
        for m in crate::kw::also_blocked(g, a) {
            if !blocks.contains(&(b, m)) {
                blocks.push((b, m));
            }
        }
    }
    let Some(c) = g.combat.as_mut() else { return };
    c.blockers_declared = true;
    for (b, a) in &blocks {
        if !c.declared_blockers.contains(b) {
            c.declared_blockers.push(*b);
        }
        match c.blockers.iter_mut().find(|x| x.id == *b) {
            Some(bi) => bi.blocking.push(*a),
            None => c.blockers.push(BlockerInfo {
                id: *b,
                blocking: vec![*a],
                declared: true,
            }),
        }
        // CR 509.1h: an attacker with blockers declared for it becomes blocked.
        if let Some(ai) = c.attackers.iter_mut().find(|x| x.id == *a) {
            ai.blocked = true;
            ai.blockers.push(*b);
        }
    }
    let attackers = c.attackers.clone();
    // CR 509.1i: abilities that trigger on blockers being declared.
    if !blocks.is_empty() {
        g.emit(Event::BlockersDeclared {
            blocks: blocks.clone(),
        });
    }
    for ai in attackers {
        if ai.blocked {
            g.emit(Event::BecameBlocked {
                attacker: ai.id,
                blockers: ai.blockers.clone(),
            });
        } else {
            g.emit(Event::AttackerUnblocked { attacker: ai.id });
        }
    }
    g.dirty = true;
}

// ---------------------------------------------------------------------------
// Combat damage (CR 510)
// ---------------------------------------------------------------------------

/// Whether any attacking or blocking creature has first strike or double strike (CR 510.4).
pub fn any_first_strike(g: &Game) -> bool {
    let Some(c) = &g.combat else { return false };
    c.attackers
        .iter()
        .map(|a| a.id)
        .chain(c.blockers.iter().map(|b| b.id))
        .any(|id| {
            let o = g.obj(id);
            o.has_keyword(KeywordKind::FirstStrike) || o.has_keyword(KeywordKind::DoubleStrike)
        })
}

/// Lethal damage for assignment purposes (CR 702.19b, 702.2c): toughness minus damage
/// already marked, or at most 1 if the source has deathtouch.
pub fn lethal_damage(g: &Game, source: ObjectId, creature: ObjectId) -> u32 {
    let o = g.obj(creature);
    let lethal =
        (crate::game_rules::lethal_damage_basis(g, creature) - o.damage as i32).max(0) as u32;
    if g.obj(source).has_keyword(KeywordKind::Deathtouch) {
        // Any nonzero amount is lethal (and none is needed if it already has lethal
        // damage marked, CR 702.19b).
        return lethal.min(1);
    }
    lethal
}

/// Combat damage step (CR 510).
pub fn combat_damage_step(g: &mut Game, first_strike_step: bool) {
    g.recompute();
    if let Some(c) = g.combat.as_mut() {
        c.damage_step_began = true;
    }
    let Some(combat) = g.combat.clone() else {
        return;
    };
    let has_fs = |g: &Game, id: ObjectId| {
        let o = g.obj(id);
        o.has_keyword(KeywordKind::FirstStrike) || o.has_keyword(KeywordKind::DoubleStrike)
    };
    let participants: Vec<ObjectId> = combat
        .attackers
        .iter()
        .map(|a| a.id)
        .chain(combat.blockers.iter().map(|b| b.id))
        .collect();
    let deals: Vec<ObjectId> = if first_strike_step {
        let v: Vec<ObjectId> = participants
            .iter()
            .copied()
            .filter(|id| has_fs(g, *id))
            .collect();
        // CR 510.4: what the second step looks at is which creatures had first strike or
        // double strike as this step began, whether or not they're in combat yet (one that
        // joins combat after this step doesn't assign damage in the second).
        let had: Vec<ObjectId> = g
            .battlefield
            .iter()
            .copied()
            .filter(|id| has_fs(g, *id))
            .chain(v.iter().copied())
            .collect();
        if let Some(c) = g.combat.as_mut() {
            c.first_strike_step = true;
            c.first_strikers = had;
        }
        v
    } else if combat.first_strike_step {
        // CR 510.4: creatures without first/double strike as the first step began, plus
        // those that currently have double strike.
        participants
            .iter()
            .copied()
            .filter(|id| {
                !combat.first_strikers.contains(id)
                    || g.obj(*id).has_keyword(KeywordKind::DoubleStrike)
            })
            .collect()
    } else {
        participants.clone()
    };
    // Replacement effects on creatures that would assign combat damage (CR 510.1).
    crate::kw::before_combat_damage_assignment(g, &deals);
    if g.dirty {
        g.recompute();
    }
    crate::combat_export::damage_begins(g, first_strike_step, &deals);
    let mut assignments: Vec<(ObjectId, Entity, u32)> = Vec::new();
    // Attacking player assigns first, then defending players (CR 510.1).
    let attackers: Vec<&AttackerInfo> = combat
        .attackers
        .iter()
        .filter(|ai| {
            deals.contains(&ai.id) && g.is_live(ai.id) && g.obj(ai.id).zone == Zone::Battlefield
        })
        .collect();
    // A creature whose damage a defending player assigns (banding, CR 702.22j) comes after
    // the attacking player's, whose tramplers so can't count on it (CR 101.4, 703.4k,
    // 802.5; register `banded-attackers-damage-comes-after-the-attacking-players`).
    let (order, theirs) = by_assigning_side(g, attackers);
    let order = trample_assignment_order(g, order);
    // CR 702.19b, 510.1e: a trampler's lethal damage counts the damage the other creatures
    // assign in the step, those assigned after it too; the total assignment is checked
    // once every attacker's damage is assigned. If it doesn't comply, the player assigns
    // again from the start (counting only the damage already assigned, which can't fail).
    let mut relied = Vec::new();
    for (i, ai) in order.iter().enumerate() {
        let later = later_capacity(g, &order[i + 1..]);
        crate::combat_export::assigning(
            &assignments,
            &order[i + 1..].iter().map(|x| x.id).collect::<Vec<_>>(),
            false,
        );
        let (a, r) = assign_attacker_damage(g, ai, &assignments, &later);
        if r {
            relied.push(ai.id);
        }
        assignments.extend(a);
    }
    if !relied.is_empty() && !lethal_assigned(g, &order, &relied, &assignments) {
        assignments.clear();
        for ai in &order {
            crate::combat_export::assigning(&assignments, &[], true);
            let (a, _) = assign_attacker_damage(g, ai, &assignments, &[]);
            assignments.extend(a);
        }
    }
    // Then the blockers' whose damage the attacking side assigns (banding, CR 702.22k);
    // then each defending player, in APNAP order, assigns the attackers' that are theirs to
    // assign and their blockers' (CR 703.4k, 802.5).
    let active = g.active_players();
    let (active_blockers, blockers): (Vec<&BlockerInfo>, Vec<&BlockerInfo>) = combat
        .blockers
        .iter()
        .filter(|bi| {
            deals.contains(&bi.id) && g.is_live(bi.id) && g.obj(bi.id).zone == Zone::Battlefield
        })
        .partition(|bi| {
            crate::kw::combat_damage_assigner(g, bi.id).is_some_and(|p| active.contains(&p))
        });
    for bi in active_blockers {
        crate::combat_export::assigning(&assignments, &[], false);
        assignments.extend(assign_blocker_damage(g, bi));
    }
    let turn_order = g.apnap();
    let place = |g: &Game, creature: ObjectId| {
        let p = crate::kw::combat_damage_assigner(g, creature)
            .unwrap_or_else(|| g.obj(creature).controller);
        turn_order.iter().position(|q| *q == p)
    };
    let mut defenders: Vec<(Option<usize>, Result<&AttackerInfo, &BlockerInfo>)> = theirs
        .into_iter()
        .map(|ai| (place(g, ai.id), Ok(ai)))
        .chain(blockers.into_iter().map(|bi| (place(g, bi.id), Err(bi))))
        .collect();
    // (A stable sort: a player's attackers first.)
    defenders.sort_by_key(|(place, _)| *place);
    for (_, creature) in defenders {
        crate::combat_export::assigning(&assignments, &[], false);
        assignments.extend(match creature {
            Ok(ai) => assign_attacker_damage(g, ai, &assignments, &[]).0,
            Err(bi) => assign_blocker_damage(g, bi),
        });
    }
    // CR 510.2: all combat damage is dealt simultaneously.
    let recording = crate::combat_export::recording();
    let assigned = recording.then(|| assignments.clone());
    crate::keyword_impls::before_combat_damage(g, &mut assignments);
    let modified = recording && assigned.as_ref() != Some(&assignments);
    let replaceable = crate::combat_export::results_replaceable(g, &assignments);
    let first_event = g.events.len();
    let dealt = recording.then(|| assignments.clone());
    g.deal_damage_batch(assignments, true);
    if let Some(a) = dealt {
        crate::combat_export::damage_done(g, &a, modified, replaceable, first_event);
    }
}

/// The attackers whose combat damage the attacking side assigns, and those whose damage a
/// defending player does (CR 702.22j).
fn by_assigning_side<'a>(
    g: &Game,
    attackers: Vec<&'a AttackerInfo>,
) -> (Vec<&'a AttackerInfo>, Vec<&'a AttackerInfo>) {
    let attacking = g.active_players();
    let assigner = |ai: &AttackerInfo| {
        crate::kw::combat_damage_assigner(g, ai.id).filter(|p| !attacking.contains(p))
    };
    let (theirs, ours): (Vec<&AttackerInfo>, Vec<&AttackerInfo>) =
        attackers.into_iter().partition(|ai| assigner(ai).is_some());
    (ours, theirs)
}

/// The order in which the attacking creatures' combat damage is assigned. Lethal damage
/// for trample counts damage other creatures are assigning in the same step (CR 702.19b,
/// 702.19c), and the player makes those assignments in whatever order they like: creatures
/// without trample (whose assignments never depend on others') first, then those with
/// trample — in an order the attacking player chooses when two of them are blocked by the
/// same creature or attack the same planeswalker.
fn trample_assignment_order<'a>(
    g: &mut Game,
    attackers: Vec<&'a AttackerInfo>,
) -> Vec<&'a AttackerInfo> {
    let (mut tramplers, mut out): (Vec<&AttackerInfo>, Vec<&AttackerInfo>) = attackers
        .into_iter()
        .partition(|ai| g.obj(ai.id).has_keyword(KeywordKind::Trample));
    let shares = |a: &AttackerInfo, b: &AttackerInfo| {
        a.blockers.iter().any(|x| b.blockers.contains(x))
            || matches!(a.target, Some(Entity::Object(pw))
                if b.target == Some(Entity::Object(pw)) && g.obj(pw).is(CardType::Planeswalker))
    };
    let shared = tramplers
        .iter()
        .enumerate()
        .any(|(i, a)| tramplers[i + 1..].iter().any(|b| shares(a, b)));
    if shared {
        let chooser = g
            .combat
            .as_ref()
            .and_then(|c| c.attacking_player)
            .unwrap_or(g.turn.active);
        let names: Vec<String> = tramplers
            .iter()
            .map(|ai| g.obj(ai.id).chars.name.to_string())
            .collect();
        let order = g.ask_order(
            chooser,
            "Order in which to assign the combat damage of attacking creatures with trample",
            names,
        );
        tramplers = order.into_iter().map(|i| tramplers[i]).collect();
    }
    out.append(&mut tramplers);
    out
}

/// The most damage the attackers assigning later in the step (`later`) could assign to
/// each creature blocking them and each planeswalker they attack: (creature or
/// planeswalker, damage, from a source with deathtouch).
fn later_capacity(g: &Game, later: &[&AttackerInfo]) -> Vec<(ObjectId, u32, bool)> {
    let mut out = Vec::new();
    for ai in later {
        let n = damage_amount(g, ai.id);
        if n == 0 {
            continue;
        }
        let dt = g.obj(ai.id).has_keyword(KeywordKind::Deathtouch);
        for b in &ai.blockers {
            if g.is_live(*b) && g.obj(*b).zone == Zone::Battlefield && g.is_blocking(*b) {
                out.push((*b, n, dt));
            }
        }
        if let Some(Entity::Object(pw)) = ai.target {
            if g.obj(pw).is(CardType::Planeswalker) {
                out.push((pw, n, false));
            }
        }
    }
    out
}

/// CR 702.19b, 510.1e: whether each of the `relied` attackers (tramplers whose
/// assignment beyond their blockers counted on damage assigned after them) has its
/// blockers assigned lethal damage by the whole assignment: damage already marked plus
/// the damage every attacker assigns to them, or any from a source with deathtouch.
fn lethal_assigned(
    g: &Game,
    order: &[&AttackerInfo],
    relied: &[ObjectId],
    assignments: &[(ObjectId, Entity, u32)],
) -> bool {
    order.iter().filter(|ai| relied.contains(&ai.id)).all(|ai| {
        ai.blockers
            .iter()
            .filter(|b| g.is_live(**b) && g.obj(**b).zone == Zone::Battlefield && g.is_blocking(**b))
            .all(|b| {
                let e = Entity::Object(*b);
                let to_it: Vec<&(ObjectId, Entity, u32)> =
                    assignments.iter().filter(|(_, r, n)| *r == e && *n > 0).collect();
                let deathtouch = to_it
                    .iter()
                    .any(|(s, _, _)| g.obj(*s).has_keyword(KeywordKind::Deathtouch));
                let total: i32 = to_it.iter().map(|(_, _, n)| *n as i32).sum();
                deathtouch
                    || g.obj(*b).damage as i32 + total >= crate::game_rules::lethal_damage_basis(g, *b)
            })
            // CR 702.19c: damage to the planeswalker's controller only once the planeswalker
            // is assigned damage at least equal to its loyalty.
            && match ai.target {
                Some(Entity::Object(pw)) if g.obj(pw).is(CardType::Planeswalker) => {
                    let controller = Entity::Player(g.obj(pw).controller);
                    !assignments
                        .iter()
                        .any(|(s, r, n)| *s == ai.id && *r == controller && *n > 0)
                        || crate::kw::trample::pending_to(assignments, Entity::Object(pw)) as i32
                            >= g.obj(pw).loyalty()
                }
                _ => true,
            }
    })
}

fn damage_amount(g: &Game, id: ObjectId) -> u32 {
    // "assigns no combat damage this turn" (CR 510.1a).
    if g.restricted_obj(id, |r| match r {
        Restriction::AssignsNoCombatDamage(f) => Some(f),
        _ => None,
    }) {
        return 0;
    }
    // "assigns combat damage equal to its toughness rather than its power".
    if g.restricted_obj(id, |r| match r {
        Restriction::DamageByToughness(f) => Some(f),
        _ => None,
    }) {
        return g.obj(id).toughness().max(0) as u32;
    }
    crate::keyword_impls::combat_damage_amount(g, id)
}

/// The combat damage the attacker `ai` assigns, and whether it's assigned beyond its
/// blockers counting on damage that attackers assigning after it (`later`, see
/// [`later_capacity`]) could assign to them (CR 702.19b).
fn assign_attacker_damage(
    g: &mut Game,
    ai: &AttackerInfo,
    pending: &[(ObjectId, Entity, u32)],
    later: &[(ObjectId, u32, bool)],
) -> (Vec<(ObjectId, Entity, u32)>, bool) {
    let id = ai.id;
    let power = damage_amount(g, id);
    if power == 0 {
        return (vec![], false);
    }
    // Other ways to assign its damage a rule allows (not once all its blockers are gone).
    let blockers_gone = ai.blocked
        && !ai
            .blockers
            .iter()
            .any(|b| g.is_live(*b) && g.obj(*b).zone == Zone::Battlefield && g.is_blocking(*b));
    if !blockers_gone {
        if let Some(v) = assign_among(g, ai, power) {
            return (v, false);
        }
    }
    let controller = g.obj(id).controller;
    let trample = g.obj(id).has_keyword(KeywordKind::Trample);
    let over_pw = crate::kw::trample::over_planeswalkers(g, id);
    let mut target = ai.target.filter(|t| g.valid_damage_recipient(*t));
    // CR 702.19e: with trample over planeswalkers, if the attacked planeswalker was removed
    // from combat, damage may be assigned to the defending player (who it isn't attacking).
    // Without it, none of its damage goes to that player (CR 702.19f, 506.4c).
    if target.is_none() && over_pw && attacked_planeswalker(g, ai) {
        target = ai
            .defending_player
            .map(Entity::Player)
            .filter(|t| g.valid_damage_recipient(*t));
    }
    // CR 702.19c: excess damage beyond the attacked planeswalker's loyalty may be assigned
    // to that planeswalker's controller.
    let spill = match target {
        Some(Entity::Object(pw)) if over_pw && g.obj(pw).is(CardType::Planeswalker) => Some((
            Entity::Player(g.obj(pw).controller),
            crate::kw::trample::planeswalker_damage_needed(g, pw, pending),
        )),
        _ => None,
    };
    // What the planeswalker must be assigned before its controller, if the attackers
    // assigning after this one assign what they can to it (CR 702.19c).
    let spill_at_least = match (target, spill) {
        (Some(Entity::Object(pw)), Some((_, need))) => {
            let later_to: u32 = later
                .iter()
                .filter(|(x, _, _)| *x == pw)
                .map(|(_, n, _)| *n)
                .sum();
            (later_to > 0 && need > 0).then(|| need.saturating_sub(later_to))
        }
        _ => None,
    };
    // "You may have it assign its combat damage as though it weren't blocked" (Thorn
    // Elemental): assigned all to what it's attacking as though unblocked (CR 510.1b), even
    // if no creatures are blocking it anymore (rather than none, CR 510.1c). If it isn't
    // attacking anything anymore (the planeswalker it attacked left), that's assigning no
    // combat damage (CR 510.1b): still a choice, asked even when no creature blocks it
    // anymore either and both answers assign nothing (`questions-only-for-a-choice`).
    let as_though_unblocked =
        ai.blocked && crate::keyword_impls::assigns_as_though_unblocked(g, id);
    if !ai.blocked || as_though_unblocked {
        // CR 510.1b
        return match (target, spill) {
            (Some(_), Some(_)) => assign_trample_damage(
                g,
                id,
                controller,
                power,
                &[],
                vec![],
                spill_at_least.map(|_| vec![]),
                spill_at_least,
                target,
                spill,
            ),
            (Some(t), None) => (vec![(id, t, power)], false),
            _ => (vec![], false),
        };
    }
    let blockers: Vec<ObjectId> = ai
        .blockers
        .iter()
        .copied()
        .filter(|b| g.is_live(*b) && g.obj(*b).zone == Zone::Battlefield && g.is_blocking(*b))
        .collect();
    if blockers.is_empty() {
        // CR 510.1c: blocked with no blockers assigns no damage, unless it has trample: then
        // it's assigned as though all blockers were assigned lethal damage (CR 702.19d).
        return match (trample, target) {
            (true, Some(_)) => assign_trample_damage(
                g,
                id,
                controller,
                power,
                &[],
                vec![],
                spill_at_least.map(|_| vec![]),
                spill_at_least,
                target,
                spill,
            ),
            _ => (vec![], false),
        };
    }
    let mut lethal: Vec<u32> = blockers
        .iter()
        .map(|b| crate::kw::trample::lethal_damage(g, id, *b, pending))
        .collect();
    // The planeswalker it's attacking is a creature blocking it: that's one recipient, and
    // the damage assigned to it counts both as lethal damage and toward its loyalty, so the
    // greater of the two goes to it before any goes to its controller (CR 702.19b–c).
    let merged = match target {
        Some(Entity::Object(pw)) => blockers.iter().position(|b| *b == pw),
        _ => None,
    };
    let (target, spill, spill_at_least) = match merged {
        Some(i) => {
            if let Some((_, need)) = spill {
                lethal[i] = lethal[i].max(need);
            }
            (spill.map(|(p, _)| p), None, None)
        }
        None => (target, spill, spill_at_least),
    };
    // What it must assign to each blocker before assigning beyond them, if the attackers
    // assigning after it assign what they can to them too (CR 702.19b).
    let at_least: Vec<u32> = blockers
        .iter()
        .zip(&lethal)
        .map(|(b, l)| {
            let to_it = later.iter().filter(|(x, n, _)| x == b && *n > 0);
            if to_it.clone().any(|(_, _, dt)| *dt) {
                0
            } else {
                l.saturating_sub(to_it.map(|(_, n, _)| *n).sum())
            }
        })
        .collect();
    let at_least = (at_least != lethal || spill_at_least.is_some()).then_some(at_least);
    // CR 702.22j: another player may divide its damage freely among its blockers. With
    // trample, that player also makes the trample choices (Defensive Formation ruling): any
    // damage beyond lethal to all blockers may go to the attacked player or permanent.
    if let Some(p) = crate::kw::combat_damage_assigner(g, id) {
        if trample {
            return assign_trample_damage(
                g,
                id,
                p,
                power,
                &blockers,
                lethal,
                at_least,
                spill_at_least,
                target,
                spill,
            );
        }
        return (divide_freely(g, id, p, power, &blockers, lethal), false);
    }
    if !trample {
        if blockers.len() == 1 {
            return (vec![(id, Entity::Object(blockers[0]), power)], false);
        }
        return (
            assign_trample_damage(
                g, id, controller, power, &blockers, lethal, None, None, None, None,
            )
            .0,
            false,
        );
    }
    assign_trample_damage(
        g,
        id,
        controller,
        power,
        &blockers,
        lethal,
        at_least,
        spill_at_least,
        target,
        spill,
    )
}

/// "If ~ is unblocked, you may have it assign its combat damage to a creature defending
/// player controls", "You may assign ~'s combat damage divided as you choose among
/// defending player and/or any number of creatures they control"
/// ([`GameRule::AssignsCombatDamageAmong`], an exception to CR 510.1b–c): the assignment,
/// if the choice is made. The player who assigns its combat damage makes it (Defensive
/// Formation's ruling); by default it isn't (`default-alternative-damage-assignment-declined`).
fn assign_among(
    g: &mut Game,
    ai: &AttackerInfo,
    power: u32,
) -> Option<Vec<(ObjectId, Entity, u32)>> {
    let id = ai.id;
    let (player, divided, unblocked_only) = crate::game_rules::assigns_combat_damage_among(g, id)?;
    if unblocked_only && ai.blocked {
        return None;
    }
    let dp = ai.defending_player?;
    let creatures: Vec<ObjectId> = g
        .permanents_controlled_by(dp)
        .into_iter()
        .filter(|o| g.obj(*o).is_creature())
        .collect();
    let mut recipients: Vec<Entity> = Vec::new();
    if player && g.valid_damage_recipient(Entity::Player(dp)) {
        recipients.push(Entity::Player(dp));
    }
    recipients.extend(creatures.iter().map(|c| Entity::Object(*c)));
    // (Undivided, the damage goes to one creature: there must be one.)
    if recipients.is_empty() || (!divided && creatures.is_empty()) {
        return None;
    }
    let chooser = crate::kw::combat_damage_assigner(g, id).unwrap_or(g.obj(id).controller);
    let prompt = if divided {
        "Divide its combat damage among defending player and their creatures?"
    } else {
        "Assign its combat damage to a creature defending player controls?"
    };
    if !g.ask_yes_no(chooser, Some(id), prompt, false) {
        return None;
    }
    if !divided {
        let c = g
            .ask_objects(
                chooser,
                Some(id),
                "Choose the creature",
                creatures.clone(),
                1,
                1,
            )
            .first()
            .copied()
            .filter(|c| creatures.contains(c))
            .unwrap_or(creatures[0]);
        return Some(vec![(id, Entity::Object(c), power)]);
    }
    let n = recipients.len();
    let ans = g.ask(
        chooser,
        Decision::AssignCombatDamage {
            creature: id,
            amount: power,
            recipients: recipients.clone(),
            lethal: vec![0; n],
            trample: false,
            lethal_counting_later: None,
        },
    );
    // By default, all of it to the first recipient (the player).
    let split: Vec<u32> = match ans {
        Answer::Numbers(v)
            if v.len() == n
                && v.iter().all(|x| *x >= 0)
                && crate::decision::checked_sum(&v) == Some(power as i64) =>
        {
            v.into_iter().map(|x| x as u32).collect()
        }
        _ => {
            let mut d = vec![0; n];
            d[0] = power;
            d
        }
    };
    Some(
        recipients
            .into_iter()
            .zip(split)
            .filter(|(_, k)| *k > 0)
            .map(|(r, k)| (id, r, k))
            .collect(),
    )
}

/// Whether the creature was attacking a planeswalker (CR 702.19e).
fn attacked_planeswalker(g: &Game, ai: &AttackerInfo) -> bool {
    match ai.target.or(ai.original_target) {
        Some(Entity::Object(o)) => g.obj(o).is(CardType::Planeswalker),
        _ => false,
    }
}

/// Asks the creature's controller to divide its combat damage among `blockers` (with the
/// given lethal amounts) and, if `target` is given (trample), the player, planeswalker, or
/// battle it's attacking, plus the planeswalker's controller if `spill` is given (trample
/// over planeswalkers: the player and the damage the planeswalker still needs). Damage can
/// go to the target only once all blockers are assigned lethal damage (CR 702.19b), and to
/// the planeswalker's controller only once the planeswalker is assigned damage at least
/// equal to its loyalty (CR 702.19c). `at_least` and `spill_at_least`, if given, are what
/// each blocker and the planeswalker must be assigned before damage goes beyond them when
/// the attackers assigning after this one assign what they can to them (CR 702.19b–c); the
/// second value returned is whether the answer relied on that, so the whole assignment
/// must be checked (CR 510.1e).
#[allow(clippy::too_many_arguments)]
fn assign_trample_damage(
    g: &mut Game,
    id: ObjectId,
    controller: PlayerId,
    power: u32,
    blockers: &[ObjectId],
    mut lethal: Vec<u32>,
    at_least: Option<Vec<u32>>,
    spill_at_least: Option<u32>,
    target: Option<Entity>,
    spill: Option<(Entity, u32)>,
) -> (Vec<(ObjectId, Entity, u32)>, bool) {
    let mut recipients: Vec<Entity> = blockers.iter().map(|b| Entity::Object(*b)).collect();
    let nb = recipients.len();
    let mut at_least = at_least.filter(|_| target.is_some());
    if let Some(t) = target {
        recipients.push(t);
        if let Some((player, need)) = spill {
            recipients.push(player);
            lethal.push(need);
            if let Some(a) = at_least.as_mut() {
                a.push(spill_at_least.unwrap_or(need));
            }
        }
    }
    if recipients.len() == 1 {
        return (vec![(id, recipients[0], power)], false);
    }
    let shape = TrampleShape {
        lethal: lethal.clone(),
        blockers: nb,
        target: target.is_some(),
        spill: target.is_some() && spill.is_some(),
    };
    let relaxed = at_least.map(|a| TrampleShape {
        lethal: a,
        blockers: nb,
        target: target.is_some(),
        spill: target.is_some() && spill.is_some(),
    });
    let mut default = shape.default_assignment(power);
    if controller != g.obj(id).controller && nb > 0 {
        // The defending player assigning it (CR 702.22j) keeps it all on the blockers
        // unless they choose otherwise.
        let blockers_only = TrampleShape {
            lethal: lethal[..nb].to_vec(),
            blockers: nb,
            target: false,
            spill: false,
        };
        default = blockers_only.default_assignment(power);
        default.resize(recipients.len(), 0);
    }
    crate::combat_export::offer(
        g,
        id,
        controller,
        power,
        &recipients,
        &|v| shape.valid(v, power) || relaxed.as_ref().is_some_and(|r| r.valid(v, power)),
        &|v| shape.valid(v, power),
    );
    let ans = g.ask(
        controller,
        Decision::AssignCombatDamage {
            creature: id,
            amount: power,
            recipients: recipients.clone(),
            lethal,
            trample: target.is_some(),
            lethal_counting_later: relaxed.as_ref().map(|r| r.lethal.clone()),
        },
    );
    let mut relied = false;
    let assignment: Vec<u32> = match ans {
        Answer::Numbers(v) if shape.valid(&v, power) => v.into_iter().map(|x| x as u32).collect(),
        Answer::Numbers(v) if relaxed.as_ref().is_some_and(|r| r.valid(&v, power)) => {
            relied = true;
            v.into_iter().map(|x| x as u32).collect()
        }
        _ => default,
    };
    let out = recipients
        .into_iter()
        .zip(assignment)
        .filter(|(_, n)| *n > 0)
        .map(|(r, n)| (id, r, n))
        .collect();
    (out, relied)
}

/// The recipients of a creature's combat damage: `blockers` creatures (with `lethal`
/// amounts), then the attacked player/permanent if `target`, then the planeswalker's
/// controller if `spill` (its `lethal` entry is the damage the planeswalker needs first).
struct TrampleShape {
    lethal: Vec<u32>,
    blockers: usize,
    target: bool,
    spill: bool,
}

impl TrampleShape {
    fn len(&self) -> usize {
        self.blockers + usize::from(self.target) + usize::from(self.spill)
    }

    /// Lethal damage to each blocker in order; the rest to the attacked player/permanent
    /// (up to what a planeswalker needs, then its controller) or else to the last blocker.
    fn default_assignment(&self, power: u32) -> Vec<u32> {
        let mut left = power;
        let mut out: Vec<u32> = Vec::new();
        for l in &self.lethal[..self.blockers] {
            let x = (*l).min(left);
            out.push(x);
            left -= x;
        }
        if self.target {
            if self.spill {
                let x = self.lethal[self.blockers].min(left);
                out.push(x);
                out.push(left - x);
            } else {
                out.push(left);
            }
        } else if left > 0 {
            if let Some(last) = out.last_mut() {
                *last += left;
            }
        }
        out
    }

    fn valid(&self, v: &[i64], power: u32) -> bool {
        if v.len() != self.len()
            || v.iter().any(|x| *x < 0)
            || crate::decision::checked_sum(v) != Some(power as i64)
        {
            return false;
        }
        let nb = self.blockers;
        let beyond: i64 = v[nb..].iter().sum();
        // CR 702.19b: damage can go past the blockers only once all are assigned lethal.
        if beyond > 0 && (0..nb).any(|i| (v[i] as u32) < self.lethal[i]) {
            return false;
        }
        // CR 702.19c: the planeswalker's controller only once it's assigned its loyalty.
        if self.spill && v[nb + 1] > 0 && (v[nb] as u32) < self.lethal[nb] {
            return false;
        }
        true
    }
}

/// A player other than the creature's controller divides its combat damage as they choose
/// among `recipients` (banding, CR 702.22j–k).
fn divide_freely(
    g: &mut Game,
    id: ObjectId,
    chooser: PlayerId,
    power: u32,
    recipients: &[ObjectId],
    lethal: Vec<u32>,
) -> Vec<(ObjectId, Entity, u32)> {
    if recipients.len() == 1 {
        return vec![(id, Entity::Object(recipients[0]), power)];
    }
    let recipients: Vec<Entity> = recipients.iter().map(|b| Entity::Object(*b)).collect();
    let shape = TrampleShape {
        lethal: lethal.clone(),
        blockers: recipients.len(),
        target: false,
        spill: false,
    };
    let default = shape.default_assignment(power);
    let any_division = |v: &[i64]| {
        v.len() == recipients.len()
            && v.iter().all(|x| *x >= 0)
            && v.iter().sum::<i64>() == power as i64
    };
    crate::combat_export::offer(
        g,
        id,
        chooser,
        power,
        &recipients,
        &any_division,
        &any_division,
    );
    let ans = g.ask(
        chooser,
        Decision::AssignCombatDamage {
            creature: id,
            amount: power,
            recipients: recipients.clone(),
            lethal,
            trample: false,
            lethal_counting_later: None,
        },
    );
    let assignment: Vec<u32> = match ans {
        Answer::Numbers(v)
            if v.len() == recipients.len()
                && v.iter().all(|x| *x >= 0)
                && crate::decision::checked_sum(&v) == Some(power as i64) =>
        {
            v.into_iter().map(|x| x as u32).collect()
        }
        _ => default,
    };
    recipients
        .into_iter()
        .zip(assignment)
        .filter(|(_, n)| *n > 0)
        .map(|(r, n)| (id, r, n))
        .collect()
}

fn assign_blocker_damage(g: &mut Game, bi: &BlockerInfo) -> Vec<(ObjectId, Entity, u32)> {
    let id = bi.id;
    let power = damage_amount(g, id);
    if power == 0 {
        return vec![];
    }
    let attackers: Vec<ObjectId> = bi
        .blocking
        .iter()
        .copied()
        .filter(|a| g.is_live(*a) && g.is_attacking(*a))
        .collect();
    if attackers.is_empty() {
        return vec![]; // CR 510.1d
    }
    let lethal: Vec<u32> = attackers.iter().map(|a| lethal_damage(g, id, *a)).collect();
    // CR 702.22k: the active player may divide its damage among the creatures it blocks.
    let chooser = crate::kw::combat_damage_assigner(g, id).unwrap_or_else(|| g.obj(id).controller);
    divide_freely(g, id, chooser, power, &attackers, lethal)
}

// ---------------------------------------------------------------------------
// End of combat, removal from combat, entering attacking/blocking
// ---------------------------------------------------------------------------

/// End of combat: remove everything from combat (CR 511.3).
pub fn end_combat(g: &mut Game) {
    g.combat = None;
    g.dirty = true;
}

/// Removes a permanent from combat (CR 506.4).
pub fn remove_from_combat(g: &mut Game, id: ObjectId) {
    let dp = g
        .combat
        .as_ref()
        .and_then(|c| c.attacker(id).map(|_| c.defending_player_of(g, id)))
        .flatten();
    let Some(c) = g.combat.as_mut() else { return };
    if let Some(p) = dp {
        c.removed_attackers.push((id, p));
    }
    if let Some(t) = c.attack_target(id) {
        c.removed_attack_targets.push((id, t));
    }
    c.attackers.retain(|a| a.id != id);
    for a in c.attackers.iter_mut() {
        // CR 509.1h: an attacker remains blocked even if its blockers are removed.
        a.blockers.retain(|b| *b != id);
        // An attacked planeswalker/battle removed from combat (CR 506.4c).
        if a.target == Some(Entity::Object(id)) {
            a.target = None;
        }
    }
    c.blockers.retain(|b| b.id != id);
    for b in c.blockers.iter_mut() {
        b.blocking.retain(|a| *a != id);
    }
    g.dirty = true;
}

/// Stops a permanent from being a blocking creature while it continues to be attacked
/// (CR 506.4d).
fn stop_blocking(g: &mut Game, id: ObjectId) {
    let Some(c) = g.combat.as_mut() else { return };
    c.blockers.retain(|b| b.id != id);
    for a in c.attackers.iter_mut() {
        a.blockers.retain(|b| *b != id);
    }
}

/// Stops a permanent from being attacked while it continues to be a blocking creature
/// (CR 506.4c–e).
fn stop_being_attacked(g: &mut Game, id: ObjectId) {
    let Some(c) = g.combat.as_mut() else { return };
    for a in c.attackers.iter_mut() {
        if a.target == Some(Entity::Object(id)) {
            a.target = None;
        }
    }
}

/// Removes permanents from combat whose types or protector changed (CR 506.4, 506.4d–e).
/// Called whenever characteristics are recomputed.
pub fn update_combat_membership(g: &mut Game) {
    let Some(c) = &g.combat else { return };
    let attackers: Vec<ObjectId> = c.attackers.iter().map(|a| a.id).collect();
    let blockers: Vec<ObjectId> = c.blockers.iter().map(|b| b.id).collect();
    let mut attacked: Vec<(ObjectId, Option<PlayerId>)> = c
        .attackers
        .iter()
        .filter_map(|a| match a.target {
            Some(Entity::Object(o)) => Some((o, a.defending_player)),
            _ => None,
        })
        .collect();
    attacked.sort();
    attacked.dedup_by_key(|x| x.0);
    let alive = |g: &Game, id: ObjectId| g.is_live(id) && g.obj(id).zone == Zone::Battlefield;
    // Attacking creatures that stop being creatures or become battles.
    for id in attackers {
        if alive(g, id) {
            let o = g.obj(id);
            if !o.is_creature() || o.is(CardType::Battle) {
                remove_from_combat(g, id);
            }
        }
    }
    for (id, dp) in attacked {
        if !alive(g, id) {
            continue;
        }
        let o = g.obj(id);
        let pw = o.is(CardType::Planeswalker);
        let battle = o.is(CardType::Battle);
        let blocking_creature = g.is_blocking(id) && o.is_creature() && !battle;
        let protector = crate::battle::protector(g, id);
        let still_attacked = if battle {
            // CR 506.4: removed if its protector changes.
            dp.is_none() || protector == dp
        } else if pw {
            // CR 506.4e: stopped being a battle but still a planeswalker: removed only if
            // it isn't controlled by its protector (the defending player).
            dp.is_none_or(|p| o.controller == p)
        } else {
            false
        };
        if !still_attacked {
            if blocking_creature {
                stop_being_attacked(g, id); // CR 506.4d
            } else {
                remove_from_combat(g, id);
            }
        }
    }
    // Blocking creatures that stop being creatures or become battles.
    for id in blockers {
        if !alive(g, id) {
            continue;
        }
        let o = g.obj(id);
        if !o.is_creature() || o.is(CardType::Battle) {
            let attacked_pw = o.is(CardType::Planeswalker)
                && g.combat.as_ref().is_some_and(|c| {
                    c.attackers
                        .iter()
                        .any(|a| a.target == Some(Entity::Object(id)))
                });
            if attacked_pw {
                stop_blocking(g, id); // CR 506.4d
            } else {
                remove_from_combat(g, id);
            }
        }
    }
}

/// Puts a creature onto the battlefield attacking (CR 508.4): called as it enters.
pub fn put_onto_battlefield_attacking(g: &mut Game, id: ObjectId, target: Entity) {
    if g.combat.is_none() {
        return;
    }
    // Whether it's a creature as it enters counts what it enters with: a permanent that's
    // a creature only while it has loyalty counters (Kaito, Bane of Nightmares) enters
    // with them (CR 306.5b) and so enters attacking.
    if g.dirty {
        g.recompute();
    }
    let o = g.obj(id);
    // CR 506.3b: only a creature controlled by an attacking player.
    if !attacking_players(g).contains(&o.controller) {
        return;
    }
    // CR 506.3a, 506.3f.
    if !o.is_creature() || o.is(CardType::Battle) {
        return;
    }
    // CR 506.3c, 508.4a.
    if !g.valid_attack_target(target) {
        return;
    }
    let dp = entity_defender(g, target);
    let Some(c) = g.combat.as_mut() else { return };
    c.any_attackers = true;
    // CR 508.4d: after blockers are declared it enters as an unblocked creature (blocked =
    // false); before, blockers haven't been declared yet.
    c.attackers.push(AttackerInfo {
        id,
        target: Some(target),
        original_target: Some(target),
        declared: false,
        blocked: false,
        blockers: vec![],
        band: None,
        defending_player: Some(dp),
    });
    g.dirty = true;
}

/// Chooses what a creature entering attacking attacks when the effect doesn't say (CR
/// 508.4): its controller chooses a defending player, a planeswalker a defending player
/// controls, or a battle a defending player protects.
pub fn choose_attack_target_for_new_attacker(g: &mut Game, controller: PlayerId) -> Option<Entity> {
    choose_attack_target_preferring(g, controller, None)
}

/// What a creature put onto the battlefield attacking may attack (CR 508.4): a defending
/// player, a planeswalker a defending player controls, or a battle a defending player
/// protects, with `preferred` (if it can be attacked) first. Restrictions on the
/// declaration of attackers don't apply (CR 508.4c), one on what can be attacked included.
pub fn attack_target_options(g: &Game, preferred: Option<Entity>) -> Vec<Entity> {
    let mut targets: Vec<Entity> = possible_attack_targets(g)
        .into_iter()
        .filter(|t| g.valid_attack_target(*t))
        .collect();
    if let Some(i) = preferred.and_then(|p| targets.iter().position(|t| *t == p)) {
        let p = targets.remove(i);
        targets.insert(0, p);
    }
    targets
}

/// [`choose_attack_target_for_new_attacker`] with `preferred` (if it can be attacked)
/// offered first, as the default answer.
pub fn choose_attack_target_preferring(
    g: &mut Game,
    controller: PlayerId,
    preferred: Option<Entity>,
) -> Option<Entity> {
    let targets = attack_target_options(g, preferred);
    if targets.len() <= 1 {
        return targets.first().copied();
    }
    g.ask_entities(
        controller,
        None,
        "Choose what the creature is attacking",
        targets,
        1,
        1,
    )
    .first()
    .copied()
}

/// Puts a creature onto the battlefield blocking `attacker` (CR 509.4): called as it enters.
pub fn put_onto_battlefield_blocking(g: &mut Game, id: ObjectId, attacker: ObjectId) {
    // CR 506.3a, 506.3f: only a creature that isn't a battle (counting what it entered
    // with).
    if g.dirty {
        g.recompute();
    }
    let o = g.obj(id);
    if !o.is_creature() || o.is(CardType::Battle) {
        return;
    }
    // CR 509.4a, 506.3e: the attacker must still be attacking the creature's controller
    // (or a planeswalker/battle of theirs).
    if !g.is_attacking(attacker) || !g.could_block_pair(id, attacker) {
        return;
    }
    add_block(g, id, attacker, true);
}

/// Chooses which attacking creature a creature entering the battlefield blocking will block
/// when the effect doesn't say (CR 509.4): its controller chooses among creatures attacking
/// them, a planeswalker they control, or a battle they protect.
pub fn choose_attacker_to_block(g: &mut Game, controller: PlayerId) -> Option<ObjectId> {
    let cands: Vec<ObjectId> = g
        .attackers()
        .into_iter()
        .filter(|a| {
            g.combat
                .as_ref()
                .and_then(|c| c.defending_player_of(g, *a))
                .is_some_and(|dp| {
                    dp == controller || (shared_team_turns(g) && !g.are_opponents(dp, controller))
                })
        })
        .collect();
    if cands.len() <= 1 {
        return cands.first().copied();
    }
    g.ask_objects(
        controller,
        None,
        "Choose the attacking creature it blocks",
        cands,
        1,
        1,
    )
    .first()
    .copied()
}

/// Makes an existing creature block `attacker` because an effect says so (CR 509.3a–b,
/// 509.3d). Returns false if it can't (CR 506.3g).
pub fn block_by_effect(g: &mut Game, blocker: ObjectId, attacker: ObjectId) -> bool {
    let o = g.obj(blocker);
    if !g.is_live(blocker)
        || o.zone != Zone::Battlefield
        || !o.is_creature()
        || o.is(CardType::Battle)
        || !g.is_attacking(attacker)
        || !g.could_block_pair(blocker, attacker)
        || g.combat
            .as_ref()
            .is_some_and(|c| c.blockers_of(attacker).contains(&blocker))
    {
        return false;
    }
    add_block(g, blocker, attacker, false);
    true
}

fn add_block(g: &mut Game, blocker: ObjectId, attacker: ObjectId, entered: bool) {
    let Some(c) = g.combat.as_mut() else { return };
    let was_blocking = c.blockers.iter().any(|b| b.id == blocker);
    let was_blocked = c.is_blocked(attacker);
    let blocking_before = c.blocking(blocker);
    let blockers_before = c.blockers_of(attacker);
    match c.blockers.iter_mut().find(|x| x.id == blocker) {
        Some(bi) => bi.blocking.push(attacker),
        None => c.blockers.push(BlockerInfo {
            id: blocker,
            blocking: vec![attacker],
            declared: false,
        }),
    }
    if let Some(ai) = c.attackers.iter_mut().find(|x| x.id == attacker) {
        ai.blocked = true;
        ai.blockers.push(blocker);
    }
    g.emit(Event::BlockAdded {
        blocker,
        attacker,
        entered,
        was_blocking,
        was_blocked,
        blocking_before,
        blockers_before,
    });
    if !was_blocked {
        g.emit(Event::BecameBlocked {
            attacker,
            blockers: vec![blocker],
        });
    }
    g.dirty = true;
    // Creatures that become blocked along with it (bands, CR 702.22h).
    for m in crate::kw::also_blocked(g, attacker) {
        let already = g
            .combat
            .as_ref()
            .is_some_and(|c| c.blockers_of(m).contains(&blocker));
        if !already && g.is_attacking(m) {
            add_block(g, blocker, m, entered);
        }
    }
}

/// "[it] blocks an attacking creature of your choice": `chooser` picks an attacking
/// creature `blocker` could block (CR 509.1a: attacking its controller, a planeswalker
/// they control or a battle they protect; not one it's already blocking) and it blocks it
/// (CR 509.3). Returns true if it did.
pub fn block_attacker_of_choice(g: &mut Game, blocker: ObjectId, chooser: PlayerId) -> bool {
    let o = g.obj(blocker);
    if !g.is_live(blocker) || o.zone != Zone::Battlefield || !o.is_creature() {
        return false;
    }
    let cands: Vec<ObjectId> = g
        .attackers()
        .into_iter()
        .filter(|a| {
            g.could_block_pair(blocker, *a)
                && !g
                    .combat
                    .as_ref()
                    .is_some_and(|c| c.blockers_of(*a).contains(&blocker))
        })
        .collect();
    let chosen = match cands.len() {
        0 => return false,
        1 => cands[0],
        _ => match g
            .ask_objects(
                chooser,
                Some(blocker),
                "Choose the attacking creature it blocks",
                cands.clone(),
                1,
                1,
            )
            .first()
        {
            Some(a) if cands.contains(a) => *a,
            _ => cands[0],
        },
    };
    block_by_effect(g, blocker, chosen)
}

/// "[attacking creature] becomes unblocked" (CR 509.1h): an effect makes a blocked
/// attacking creature an unblocked creature. Returns true if it became unblocked.
pub fn become_unblocked(g: &mut Game, attacker: ObjectId) -> bool {
    let Some(c) = g.combat.as_mut() else {
        return false;
    };
    let Some(ai) = c.attackers.iter_mut().find(|x| x.id == attacker) else {
        return false;
    };
    if !ai.blocked {
        return false;
    }
    ai.blocked = false;
    g.dirty = true;
    true
}

/// "[attacking creature] becomes blocked" (CR 509.1h): an effect makes an attacking
/// creature blocked without any creature blocking it. Returns true if it became blocked.
pub fn become_blocked(g: &mut Game, attacker: ObjectId) -> bool {
    let Some(c) = g.combat.as_mut() else {
        return false;
    };
    let Some(ai) = c.attackers.iter_mut().find(|x| x.id == attacker) else {
        return false;
    };
    if ai.blocked {
        return false;
    }
    ai.blocked = true;
    g.emit(Event::BecameBlocked {
        attacker,
        blockers: vec![],
    });
    g.dirty = true;
    // CR 702.22i: if one member of a band becomes blocked, the entire band does.
    for m in crate::kw::also_blocked(g, attacker) {
        become_blocked(g, m);
    }
    true
}

/// Reselects what an attacking creature is attacking (CR 508.7). The creature isn't
/// affected by requirements or restrictions on declaring attackers (CR 508.7b) and isn't
/// considered to have attacked again (CR 508.7a). Returns false if the choice is illegal.
pub fn reselect_attack_target(g: &mut Game, attacker: ObjectId, new: Entity) -> bool {
    if !g.is_attacking(attacker) {
        return false;
    }
    let ctl = g.obj(attacker).controller;
    let defender = match new {
        Entity::Player(p) => p,
        Entity::Object(o) => {
            let ob = g.obj(o);
            if !g.is_live(o) || ob.zone != Zone::Battlefield {
                return false;
            }
            if ob.is(CardType::Battle) {
                match crate::battle::protector(g, o) {
                    Some(p) => p,
                    None => return false,
                }
            } else if ob.is(CardType::Planeswalker) {
                ob.controller
            } else {
                return false;
            }
        }
    };
    // CR 508.7c: an opponent of the attacking creature's controller (or their permanent).
    if !g.player(defender).in_game() || !g.are_opponents(ctl, defender) {
        return false;
    }
    // CR 508.7d: without the attack multiple players option, the chosen defending player.
    let multiplayer = g.players.len() > 2;
    if multiplayer
        && !g.config.attack_multiple_players
        && !shared_team_turns(g)
        && !g
            .combat
            .as_ref()
            .is_some_and(|c| c.defending_players.contains(&defender))
    {
        return false;
    }
    // CR 508.7e: within the controller's range of influence (a planeswalker via its
    // controller; for a battle, its protector must be within range), and on the side the
    // attack left or right option allows (CR 803.1).
    if !crate::multiplayer::attack::may_attack_player(g, ctl, defender) {
        return false;
    }
    let Some(c) = g.combat.as_mut() else {
        return false;
    };
    if let Some(ai) = c.attackers.iter_mut().find(|a| a.id == attacker) {
        ai.target = Some(new);
        ai.defending_player = Some(defender);
    }
    g.dirty = true;
    true
}

// ---------------------------------------------------------------------------
// Combat timing windows (CR 506.8)
// ---------------------------------------------------------------------------

/// Position of a step in the turn, for combat timing comparisons.
fn step_ord(s: Step) -> u8 {
    match s {
        Step::Untap => 0,
        Step::Upkeep => 1,
        Step::Draw => 2,
        Step::PrecombatMain => 3,
        Step::BeginningOfCombat => 4,
        Step::DeclareAttackers => 5,
        Step::DeclareBlockers => 6,
        Step::FirstStrikeDamage | Step::CombatDamage => 7,
        Step::EndOfCombat => 8,
        Step::PostcombatMain => 9,
        Step::End => 10,
        Step::Cleanup => 11,
    }
}

fn point_ord(p: CombatPoint) -> u8 {
    match p {
        CombatPoint::Combat => 4,
        CombatPoint::AttackersDeclared => 5,
        CombatPoint::BlockersDeclared => 6,
        CombatPoint::CombatDamageStep => 7,
        CombatPoint::EndOfCombatStep => 8,
    }
}

/// Whether a spell or ability with a combat timing restriction may be cast/activated now
/// (CR 506.8, 506.8a–g).
pub fn combat_timing_ok(g: &Game, t: CombatTiming) -> bool {
    let now = step_ord(g.turn.step);
    let p = point_ord(t.point);
    if t.during_combat {
        // CR 506.8c: "during combat": any combat phase, relative to the current one.
        if !g.turn.step.is_combat() {
            return false;
        }
        if !t.after {
            // "during combat before [point]": skipped steps count as passed (CR 506.8e).
            return now < p;
        }
        // "during combat after [point]": the point must actually have happened in this
        // combat (CR 506.8f).
        let c = g.combat.as_ref();
        return match t.point {
            CombatPoint::Combat => true,
            CombatPoint::AttackersDeclared => now >= p,
            CombatPoint::BlockersDeclared => c.is_some_and(|c| c.blockers_declared),
            CombatPoint::CombatDamageStep => c.is_some_and(|c| c.damage_step_began),
            CombatPoint::EndOfCombatStep => g.turn.step == Step::EndOfCombat,
        };
    }
    // CR 506.8d: relative to the first combat phase of the turn. A point is passed once
    // the turn has reached it or any later position; if the combat's later steps or the
    // whole combat phase are skipped, they're passed when the turn moves on (CR 506.8e).
    let reached = |ord: u8| g.turn.step_log.iter().any(|s| step_ord(*s) >= ord) || now >= ord;
    if !t.after {
        return !reached(p);
    }
    match t.point {
        // "after combat": after the (first) combat phase has ended.
        CombatPoint::Combat => {
            g.turn
                .step_log
                .iter()
                .any(|s| step_ord(*s) >= 9 || *s == Step::EndOfCombat)
                && !(g.turn.step == Step::EndOfCombat && g.turn.combat_phases <= 1)
        }
        _ => reached(p),
    }
}

/// Whether the card's own "cast this spell only ..." restrictions allow casting it now
/// (CR 506.8, 601.3), as they must again once it's on the stack (CR 601.2e, 601.6), where it
/// doesn't count among the cards of the zone it was cast from.
pub fn spell_cast_restrictions_ok(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &crate::object::Characteristics,
) -> bool {
    chars.abilities.iter().all(|a| match &a.kind {
        AbilityKind::Static(s) => match &s.effect {
            StaticEffect::CastOnlyIf(c) => {
                let begun = Ctx::new(Some(card), p);
                let mut proposed = begun.clone();
                proposed.casting_card = (g.obj(card).zone != Zone::Stack).then_some(card);
                g.eval_cond(c, &begun) && g.eval_cond(c, &proposed)
            }
            _ => true,
        },
        _ => true,
    })
}

// ---------------------------------------------------------------------------
// Combat filters and triggers
// ---------------------------------------------------------------------------

/// Evaluates the combat object filters "attacking alone", "blocking alone", and "had to
/// attack" (CR 506.5, 506.7).
pub fn combat_filter(g: &Game, f: &Filter, id: ObjectId) -> bool {
    let Some(c) = &g.combat else { return false };
    match f {
        Filter::AttackingAlone => c.attackers.len() == 1 && c.attackers[0].id == id,
        Filter::BlockingAlone => c.blockers.len() == 1 && c.blockers[0].id == id,
        Filter::AttackingPlayerAlone => match c.attack_target(id) {
            Some(t @ Entity::Player(_)) => {
                c.attackers.iter().filter(|a| a.target == Some(t)).count() == 1
            }
            _ => false,
        },
        Filter::HadToAttack => c.had_to_attack.contains(&id),
        _ => false,
    }
}

/// Whether a creature is attacking alone, blocking alone, and attacking a player alone
/// (CR 506.5, 506.6), kept as last known information when it leaves the battlefield.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AloneStatus {
    pub attacking: bool,
    pub blocking: bool,
    pub attacking_player: bool,
}

impl AloneStatus {
    /// The value of an "alone" filter (`Filter::AttackingAlone`, `BlockingAlone`,
    /// `AttackingPlayerAlone`).
    pub fn matches(&self, f: &Filter) -> bool {
        match f {
            Filter::AttackingAlone => self.attacking,
            Filter::BlockingAlone => self.blocking,
            Filter::AttackingPlayerAlone => self.attacking_player,
            _ => false,
        }
    }
}

/// The creature's [`AloneStatus`] now.
pub fn alone_status(g: &Game, id: ObjectId) -> AloneStatus {
    AloneStatus {
        attacking: combat_filter(g, &Filter::AttackingAlone, id),
        blocking: combat_filter(g, &Filter::BlockingAlone, id),
        attacking_player: combat_filter(g, &Filter::AttackingPlayerAlone, id),
    }
}

fn recipient_matches(g: &Game, r: &DamageRecipient, t: Entity, ctx: &Ctx) -> bool {
    match (r, t) {
        (DamageRecipient::Any, _) => true,
        (DamageRecipient::Player(rel), Entity::Player(p)) => g.player_rel_matches(*rel, p, ctx),
        (DamageRecipient::PlayerOrPlaneswalker(rel), Entity::Player(p)) => {
            g.player_rel_matches(*rel, p, ctx)
        }
        (DamageRecipient::PlayerOrPlaneswalker(rel), Entity::Object(o)) => {
            g.obj(o).is(CardType::Planeswalker)
                && g.player_rel_matches(*rel, g.obj(o).controller, ctx)
        }
        (DamageRecipient::Object(f), Entity::Object(o)) => g.matches(o, f, ctx),
        _ => false,
    }
}

/// Trigger matching for combat trigger conditions (CR 506.5–6, 508.3, 509.3) and for
/// blocks added by effects or by creatures entering blocking. Returns `None` if the
/// condition/event pair isn't handled here.
pub fn combat_trigger_matches(
    g: &Game,
    cond: &TriggerCond,
    ctx: &Ctx,
    ev: &Event,
) -> Option<Vec<EventInfo>> {
    match (cond, ev) {
        (TriggerCond::AttacksAlone(f), Event::AttackersDeclared { attackers, .. }) => {
            let v = if attackers.len() == 1 && g.matches(attackers[0].0, f, ctx) {
                vec![EventInfo {
                    object: Some(attackers[0].0),
                    player: Some(entity_defender(g, attackers[0].1)),
                    other: attackers[0].1.object(),
                    ..Default::default()
                }]
            } else {
                vec![]
            };
            Some(v)
        }
        // "Whenever ~ and another creature attack different players": attacking a
        // planeswalker or battle isn't attacking a player (CR 506.2; Canal Courier's
        // ruling).
        (
            TriggerCond::AttackDifferentPlayers { what, other },
            Event::AttackersDeclared { attackers, .. },
        ) => Some(
            attackers
                .iter()
                .filter(|(a, t)| {
                    let Entity::Player(p) = t else {
                        return false;
                    };
                    g.matches(*a, what, ctx)
                        && attackers.iter().any(|(b, u)| {
                            b != a
                                && matches!(u, Entity::Player(q) if q != p)
                                && g.matches(*b, other, ctx)
                        })
                })
                .map(|(a, t)| EventInfo {
                    object: Some(*a),
                    player: t.player(),
                    ..Default::default()
                })
                .collect(),
        ),
        (TriggerCond::AttacksPlayerAlone(f), Event::AttackersDeclared { attackers, .. }) => Some(
            attackers
                .iter()
                .filter(|(a, t)| {
                    matches!(t, Entity::Player(_))
                        && attackers.iter().filter(|(_, u)| u == t).count() == 1
                        && g.matches(*a, f, ctx)
                })
                .map(|(a, t)| EventInfo {
                    object: Some(*a),
                    player: t.player(),
                    ..Default::default()
                })
                .collect(),
        ),
        (
            TriggerCond::AttacksRecipient {
                attacker,
                recipient,
            },
            Event::AttackersDeclared {
                attackers,
                as_declared,
                ..
            },
        ) => Some(
            attackers
                .iter()
                .enumerate()
                .filter(|(i, (a, t))| {
                    // The attacker as it was declared (CR 508.2a): for a look-back ("if
                    // they were attacked this turn by an Assassin you controlled"), what
                    // it has become since and who controls it now don't matter
                    // (CR 608.2i; Ramses, Assassin Lord rulings).
                    let matched = match as_declared.get(*i) {
                        Some((chars, controller)) => {
                            let view = crate::eval::AsDeclared {
                                id: *a,
                                chars,
                                controller: *controller,
                            };
                            g.matches_view(&view, *a, attacker, ctx)
                        }
                        None => g.matches(*a, attacker, ctx),
                    };
                    matched && recipient_matches(g, recipient, *t, ctx)
                })
                .map(|(_, x)| x)
                .map(|(a, t)| EventInfo {
                    object: Some(*a),
                    player: Some(entity_defender(g, *t)),
                    other: t.object(),
                    ..Default::default()
                })
                .collect(),
        ),
        (TriggerCond::IsAttacked(recipient), Event::AttackersDeclared { attackers, .. }) => {
            let mut targets: Vec<Entity> = Vec::new();
            for (_, t) in attackers {
                if !targets.contains(t) {
                    targets.push(*t);
                }
            }
            Some(
                targets
                    .into_iter()
                    .filter(|t| recipient_matches(g, recipient, *t, ctx))
                    .map(|t| {
                        let objs: Vec<ObjectId> = attackers
                            .iter()
                            .filter(|(_, u)| *u == t)
                            .map(|(a, _)| *a)
                            .collect();
                        EventInfo {
                            player: Some(entity_defender(g, t)),
                            other: t.object(),
                            amount: objs.len() as i32,
                            objects: objs,
                            ..Default::default()
                        }
                    })
                    .collect(),
            )
        }
        (
            TriggerCond::PlayerAttacksWith { who, filter, min },
            Event::AttackersDeclared { attackers, .. },
        ) => {
            let mut by: BTreeMap<PlayerId, Vec<ObjectId>> = BTreeMap::new();
            for (a, _) in attackers {
                if g.matches(*a, filter, ctx) {
                    by.entry(g.obj(*a).controller).or_default().push(*a);
                }
            }
            Some(
                by.into_iter()
                    .filter(|(p, v)| {
                        v.len() as u32 >= (*min).max(1) && g.player_rel_matches(*who, *p, ctx)
                    })
                    .map(|(p, v)| EventInfo {
                        player: Some(p),
                        amount: v.len() as i32,
                        objects: v,
                        ..Default::default()
                    })
                    .collect(),
            )
        }
        (
            TriggerCond::PlayerAttacksPlayer { attacker, defender },
            Event::AttackersDeclared { attackers, .. },
        ) => {
            let mut pairs: BTreeMap<(PlayerId, PlayerId), Vec<ObjectId>> = BTreeMap::new();
            for (a, t) in attackers {
                // CR 508.3e: attacks on planeswalkers and battles don't count.
                if let Entity::Player(p) = t {
                    pairs
                        .entry((g.obj(*a).controller, *p))
                        .or_default()
                        .push(*a);
                }
            }
            Some(
                pairs
                    .into_iter()
                    .filter(|((ap, dp), _)| {
                        g.player_rel_matches(*attacker, *ap, ctx)
                            && g.player_rel_matches(*defender, *dp, ctx)
                    })
                    .map(|((ap, dp), v)| EventInfo {
                        player: Some(dp),
                        amount: v.len() as i32,
                        objects: v,
                        attacking_player: Some(ap),
                        ..Default::default()
                    })
                    .collect(),
            )
        }
        (
            TriggerCond::PlayerAttacksRecipient {
                attacker,
                recipient,
            },
            Event::AttackersDeclared { attackers, .. },
        ) => {
            let mut by: Vec<((PlayerId, Entity), Vec<ObjectId>)> = Vec::new();
            for (a, t) in attackers {
                let ap = g.obj(*a).controller;
                if !g.player_rel_matches(*attacker, ap, ctx)
                    || !recipient_matches(g, recipient, *t, ctx)
                {
                    continue;
                }
                match by.iter_mut().find(|(k, _)| *k == (ap, *t)) {
                    Some((_, v)) => v.push(*a),
                    None => by.push(((ap, *t), vec![*a])),
                }
            }
            Some(
                by.into_iter()
                    .map(|((ap, t), v)| EventInfo {
                        player: Some(entity_defender(g, t)),
                        other: t.object(),
                        amount: v.len() as i32,
                        objects: v,
                        attacking_player: Some(ap),
                        ..Default::default()
                    })
                    .collect(),
            )
        }
        (TriggerCond::BlocksCreature { blocker, attacker }, Event::BlockersDeclared { blocks }) => {
            Some(
                blocks
                    .iter()
                    .filter(|(b, a)| g.matches(*b, blocker, ctx) && g.matches(*a, attacker, ctx))
                    .map(|(b, a)| EventInfo {
                        object: Some(*a),
                        other: Some(*b),
                        player: Some(g.obj(*a).controller),
                        ..Default::default()
                    })
                    .collect(),
            )
        }
        (
            TriggerCond::BlockedByCreature { attacker, blocker },
            Event::BlockersDeclared { blocks },
        ) => Some(
            blocks
                .iter()
                .filter(|(b, a)| g.matches(*a, attacker, ctx) && g.matches(*b, blocker, ctx))
                .map(|(b, a)| EventInfo {
                    object: Some(*b),
                    other: Some(*a),
                    player: Some(g.obj(*b).controller),
                    ..Default::default()
                })
                .collect(),
        ),
        (
            TriggerCond::BlockedByN {
                attacker,
                blocker,
                n,
            },
            Event::BlockersDeclared { blocks },
        ) => {
            let mut per: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
            for (b, a) in blocks {
                if g.matches(*b, blocker, ctx) {
                    per.entry(*a).or_default().push(*b);
                }
            }
            Some(
                per.into_iter()
                    .filter(|(a, bs)| bs.len() as u32 >= *n && g.matches(*a, attacker, ctx))
                    .map(|(a, bs)| EventInfo {
                        object: Some(a),
                        amount: bs.len() as i32,
                        objects: bs,
                        ..Default::default()
                    })
                    .collect(),
            )
        }
        (
            TriggerCond::BlocksN {
                blocker,
                attacker,
                n,
            },
            Event::BlockersDeclared { blocks },
        ) => {
            let mut per: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
            for (b, a) in blocks {
                if g.matches(*a, attacker, ctx) {
                    per.entry(*b).or_default().push(*a);
                }
            }
            Some(
                per.into_iter()
                    .filter(|(b, as_)| as_.len() as u32 >= *n && g.matches(*b, blocker, ctx))
                    .map(|(b, as_)| EventInfo {
                        object: Some(b),
                        amount: as_.len() as i32,
                        objects: as_,
                        ..Default::default()
                    })
                    .collect(),
            )
        }
        // Blocks added by effects or by creatures entering blocking (CR 509.3a–e, 509.4).
        (
            cond,
            Event::BlockAdded {
                blocker: b,
                attacker: a,
                entered,
                was_blocking,
                was_blocked,
                blocking_before,
                blockers_before,
            },
        ) => {
            let (b, a) = (*b, *a);
            let blocker_side = EventInfo {
                object: Some(b),
                other: Some(a),
                ..Default::default()
            };
            match cond {
                // CR 509.3a: only if it wasn't already blocking; never when entering.
                TriggerCond::Blocks(f) => {
                    Some(if !entered && !was_blocking && g.matches(b, f, ctx) {
                        vec![blocker_side]
                    } else {
                        vec![]
                    })
                }
                // CR 509.3b: once per attacker; never when entering.
                TriggerCond::BlocksCreature { blocker, attacker } => Some(
                    if !entered && g.matches(b, blocker, ctx) && g.matches(a, attacker, ctx) {
                        vec![EventInfo {
                            object: Some(a),
                            other: Some(b),
                            player: Some(g.obj(a).controller),
                            ..Default::default()
                        }]
                    } else {
                        vec![]
                    },
                ),
                // CR 509.3d: also when a creature is put onto the battlefield blocking.
                TriggerCond::BlockedByCreature { attacker, blocker } => Some(
                    if g.matches(a, attacker, ctx) && g.matches(b, blocker, ctx) {
                        vec![EventInfo {
                            object: Some(b),
                            other: Some(a),
                            player: Some(g.obj(b).controller),
                            ..Default::default()
                        }]
                    } else {
                        vec![]
                    },
                ),
                // CR 509.3e: effects that add blockers can make the count reach N: this
                // blocker brings the number of matching blockers from below N to N,
                // counted as of this block (one effect may add several; the abilities
                // trigger once, as the Nth is added).
                TriggerCond::BlockedByN {
                    attacker,
                    blocker,
                    n,
                } => {
                    let before = blockers_before
                        .iter()
                        .filter(|x| g.matches(**x, blocker, ctx))
                        .count() as u32;
                    Some(
                        if g.matches(b, blocker, ctx)
                            && before < *n
                            && before + 1 >= *n
                            && g.matches(a, attacker, ctx)
                        {
                            vec![EventInfo {
                                object: Some(a),
                                amount: (before + 1) as i32,
                                ..Default::default()
                            }]
                        } else {
                            vec![]
                        },
                    )
                }
                // CR 509.3e: an effect making it block one more matching attacker can
                // make their number reach N, counted as of this block as above; never
                // when it enters blocking (it never "blocked", CR 509.4).
                TriggerCond::BlocksN {
                    blocker,
                    attacker,
                    n,
                } => {
                    let mut blocked: Vec<ObjectId> = blocking_before
                        .iter()
                        .copied()
                        .filter(|x| g.matches(*x, attacker, ctx))
                        .collect();
                    let before = blocked.len() as u32;
                    blocked.push(a);
                    Some(
                        if !entered
                            && g.matches(a, attacker, ctx)
                            && before < *n
                            && before + 1 >= *n
                            && g.matches(b, blocker, ctx)
                        {
                            vec![EventInfo {
                                object: Some(b),
                                amount: (before + 1) as i32,
                                objects: blocked,
                                ..Default::default()
                            }]
                        } else {
                            vec![]
                        },
                    )
                }
                TriggerCond::BlocksOrBecomesBlocked(f) => {
                    let mut v = Vec::new();
                    if !entered && !was_blocking && g.matches(b, f, ctx) {
                        v.push(blocker_side);
                    }
                    if !was_blocked && g.matches(a, f, ctx) {
                        v.push(EventInfo {
                            object: Some(a),
                            other: Some(b),
                            ..Default::default()
                        });
                    }
                    Some(v)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Effects that change blocks or join an attack (`Effect::SwapBlocks`,
// `Effect::ChooseAttackedBy`, `Effect::BecomeAttacking`) and the declaration of blockers
// by random piles (`GameRule::BlockersByRandomPiles`).
// ---------------------------------------------------------------------------

/// The creatures still attacking that `blocker` is blocking.
fn still_blocked_by(g: &Game, blocker: ObjectId) -> Vec<ObjectId> {
    g.combat
        .as_ref()
        .map(|c| c.blocking(blocker))
        .unwrap_or_default()
        .into_iter()
        .filter(|a| g.is_attacking(*a))
        .collect()
}

/// Whether `blocker` could block all of `attackers` (CR 509.1b, 509.1a): evasion,
/// protection, restrictions, being tapped and how many creatures it can block count, not
/// costs to block (Sorrow's Path's rulings).
fn could_block_all(g: &Game, blocker: ObjectId, attackers: &[ObjectId]) -> bool {
    if attackers.is_empty() {
        return true;
    }
    g.max_blocks(blocker)
        .is_none_or(|n| n as usize >= attackers.len())
        && attackers.iter().all(|a| g.can_block(blocker, *a))
}

/// Whether an attacker could be blocked by exactly `blockers` creatures, each of which
/// could block it, as far as limits on how many creatures block it go (menace, CR 702.111b;
/// "can't be blocked by more than one creature"; register
/// `could-block-judged-as-the-exchange-happens`). With no blockers there's no block to
/// judge.
fn enough_to_block(g: &Game, attacker: ObjectId, blockers: usize) -> bool {
    blockers == 0
        || (blockers >= g.min_blockers(attacker) as usize
            && g.max_blocked_by(attacker)
                .is_none_or(|n| blockers <= n as usize))
}

/// [`Effect::SwapBlocks`] of the two creatures `two`: blocked attacking creatures
/// (`attackers`) switch their blockers, or blocking creatures switch what they block.
/// Whether it happened.
pub fn swap_blocks(g: &mut Game, two: &[ObjectId], attackers: bool) -> bool {
    if g.dirty {
        g.recompute();
    }
    let [a, b] = two[..] else {
        return false;
    };
    if g.combat.is_none() {
        return false;
    }
    if attackers {
        swap_blockers_of_attackers(g, a, b)
    } else {
        swap_blocked_attackers(g, a, b)
    }
}

/// "If each of those creatures could be blocked by all creatures that the other is
/// blocked by, each creature that's blocking exactly one of those attacking creatures
/// stops blocking it and is blocking the other attacking creature." (General Jarkeld):
/// whether each blocker could block the other attacker is judged as the effect happens,
/// as Sorrow's Path's rulings say for its exchange: evasion, protection, restrictions and
/// being tapped count, and so do limits on how many creatures block an attacker (menace):
/// the creatures the other is blocked by, which it ends up blocked by, are judged as a
/// block (`could-block-judged-as-the-exchange-happens`).
fn swap_blockers_of_attackers(g: &mut Game, a: ObjectId, b: ObjectId) -> bool {
    if !g.is_attacking(a) || !g.is_attacking(b) {
        return false;
    }
    let Some(cs) = g.combat.as_ref() else {
        return false;
    };
    let (ba, bb) = (cs.blockers_of(a), cs.blockers_of(b));
    let could = |attacker: ObjectId, blockers: &[ObjectId]| {
        blockers.iter().all(|x| g.can_block(*x, attacker))
            && enough_to_block(g, attacker, blockers.len())
    };
    if !could(a, &bb) || !could(b, &ba) {
        return false;
    }
    let only_a: Vec<ObjectId> = ba.iter().copied().filter(|x| !bb.contains(x)).collect();
    let only_b: Vec<ObjectId> = bb.iter().copied().filter(|x| !ba.contains(x)).collect();
    let Some(cs) = g.combat.as_mut() else {
        return false;
    };
    let swap = |v: &mut Vec<ObjectId>, from: ObjectId, to: ObjectId| {
        for x in v.iter_mut() {
            if *x == from {
                *x = to;
            }
        }
    };
    for bl in cs.blockers.iter_mut() {
        if only_a.contains(&bl.id) {
            swap(&mut bl.blocking, a, b);
        } else if only_b.contains(&bl.id) {
            swap(&mut bl.blocking, b, a);
        }
    }
    for at in cs.attackers.iter_mut() {
        if at.id == a {
            at.blockers.retain(|x| !only_a.contains(x));
            at.blockers.extend(only_b.iter().copied());
        } else if at.id == b {
            at.blockers.retain(|x| !only_b.contains(x));
            at.blockers.extend(only_a.iter().copied());
        }
    }
    g.dirty = true;
    true
}

/// "If each of those creatures could block all creatures that the other is blocking,
/// remove both of them from combat. Each one then blocks all creatures the other was
/// blocking." (Sorrow's Path; CR 506.4). Limits on how many creatures block an attacker
/// (menace) are judged by the blockers each of the attackers would end up with.
fn swap_blocked_attackers(g: &mut Game, x: ObjectId, y: ObjectId) -> bool {
    if !g.is_live(x) || !g.is_live(y) || !g.is_blocking(x) || !g.is_blocking(y) {
        return false;
    }
    let (xs, ys) = (still_blocked_by(g, x), still_blocked_by(g, y));
    if !could_block_all(g, x, &ys) || !could_block_all(g, y, &xs) {
        return false;
    }
    // The blockers of each attacker after the exchange: `x` and `y` trade places.
    let enough = xs.iter().chain(&ys).all(|a| {
        let others = g.combat.as_ref().map_or(0, |c| {
            let blockers = c.blockers_of(*a);
            blockers.iter().filter(|b| **b != x && **b != y).count()
        });
        let exchanged = usize::from(ys.contains(a)) + usize::from(xs.contains(a));
        enough_to_block(g, *a, others + exchanged)
    });
    if !enough {
        return false;
    }
    remove_from_combat(g, x);
    remove_from_combat(g, y);
    for a in ys {
        block_by_effect(g, x, a);
    }
    for a in xs {
        block_by_effect(g, y, a);
    }
    true
}

/// [`Effect::ChooseAttackedBy`]: `chooser` chooses a player or planeswalker that creatures
/// `attacker` controls are attacking (none if there's none).
pub fn choose_attacked_by(
    g: &mut Game,
    attacker: PlayerId,
    chooser: PlayerId,
    source: Option<ObjectId>,
) -> Vec<Entity> {
    if g.dirty {
        g.recompute();
    }
    let mut attacked: Vec<Entity> = Vec::new();
    if let Some(cs) = &g.combat {
        for a in &cs.attackers {
            let ours = g.is_live(a.id) && g.obj(a.id).controller == attacker;
            if let (true, Some(t)) = (ours, a.target) {
                let player_or_pw = match t {
                    Entity::Player(_) => true,
                    Entity::Object(o) => g.obj(o).is(CardType::Planeswalker),
                };
                if player_or_pw && !attacked.contains(&t) {
                    attacked.push(t);
                }
            }
        }
    }
    if attacked.is_empty() {
        return vec![];
    }
    g.ask_entities(chooser, source, "Choose what it attacks", attacked, 1, 1)
}

/// The blocks [`GameRule::BlockersByRandomPiles`] makes for the defending players `group`
/// instead of a declaration (CR 509.1, 614.1): each one puts creatures they control into
/// one pile per creature attacking them (a creature that can block more than one creature
/// into up to that many piles), the piles are assigned to those attackers at random, and
/// each creature in a pile that can block that pile's attacker blocks it, within the limits
/// on how many creatures can block that attacker ([`keep_pile_blockers`]).
pub(crate) fn blocks_by_random_piles(
    g: &mut Game,
    group: &[PlayerId],
    source: Option<ObjectId>,
) -> Vec<(ObjectId, ObjectId)> {
    let mut blocks = Vec::new();
    for &p in group {
        let attackers: Vec<ObjectId> = g
            .combat
            .as_ref()
            .map(|c| {
                c.attackers
                    .iter()
                    .filter(|a| a.defending_player == Some(p))
                    .map(|a| a.id)
                    .collect()
            })
            .unwrap_or_default();
        let k = attackers.len();
        if k == 0 {
            continue;
        }
        let creatures: Vec<ObjectId> = g
            .permanents_controlled_by(p)
            .into_iter()
            .filter(|o| g.can_block_at_all(*o))
            .collect();
        let mut piles: Vec<Vec<ObjectId>> = vec![vec![]; k];
        for c in creatures {
            let most = g.max_blocks(c).map_or(k, |m| (m as usize).min(k));
            for _ in 0..most {
                let mut labels = vec!["No (more) piles".to_string()];
                labels.extend((1..=k).map(|i| format!("Pile {i}")));
                let prompt = format!("Put {} into a pile?", g.describe(c));
                let i = g.ask_option(p, Some(c), &prompt, labels);
                if i == 0 || i > k || piles[i - 1].contains(&c) {
                    break;
                }
                piles[i - 1].push(c);
            }
        }
        if piles.iter().any(|x| !x.is_empty()) {
            g.emit(Event::Custom {
                name: crate::piles::GROUPED_INTO_PILES.into(),
                player: Some(p),
                obj: source,
                amount: 0,
            });
        }
        let mut order: Vec<usize> = (0..k).collect();
        for i in (1..k).rev() {
            let j = g.random_range(0, i as u32) as usize;
            order.swap(i, j);
        }
        for (pile, &ai) in piles.iter().zip(&order) {
            let a = attackers[ai];
            let able: Vec<ObjectId> = pile
                .iter()
                .copied()
                .filter(|&c| g.can_block(c, a))
                .collect();
            for c in keep_pile_blockers(g, p, a, able) {
                blocks.push((c, a));
            }
        }
    }
    blocks
}

/// Of `able`, the creatures of a pile each able to block its attacker `a`, the ones that do
/// (Camouflage). A pile doesn't make a block that a limit on how many creatures block the
/// attacker forbids: with fewer than the least that can block it (menace) none does, and
/// from more than the most that can ("can't be blocked by more than one creature") `p`, the
/// defending player, keeps that many.
fn keep_pile_blockers(
    g: &mut Game,
    p: PlayerId,
    a: ObjectId,
    able: Vec<ObjectId>,
) -> Vec<ObjectId> {
    let least = g.min_blockers(a) as usize;
    let most = g.max_blocked_by(a).map_or(usize::MAX, |m| m as usize);
    if able.len() < least || most < least {
        return vec![];
    }
    if able.len() <= most {
        return able;
    }
    let prompt = format!("Choose which creatures of the pile block {}", g.describe(a));
    g.ask_objects(p, Some(a), &prompt, able, most as u32, most as u32)
}

/// [`Effect::DealDamageDividedAmong`]: `source` deals `amount` damage divided as `chooser`
/// chooses among `recipients` still on the battlefield (by default as evenly as possible,
/// the remainder to the first ones: `default-division`). Whether any damage was dealt.
pub fn deal_damage_divided_among(
    g: &mut Game,
    source: ObjectId,
    amount: u32,
    recipients: &[ObjectId],
    chooser: PlayerId,
) -> bool {
    let on_bf = |g: &Game, o: ObjectId| g.is_live(o) && g.obj(o).zone == Zone::Battlefield;
    let recipients: Vec<ObjectId> = recipients
        .iter()
        .copied()
        .filter(|o| on_bf(g, *o))
        .collect();
    if amount == 0 || recipients.is_empty() || !on_bf(g, source) {
        return false;
    }
    let to: Vec<Entity> = recipients.iter().map(|w| Entity::Object(*w)).collect();
    let split = g.ask_division(chooser, source, amount, &to, 0);
    let hits: Vec<(ObjectId, Entity, u32)> = recipients
        .into_iter()
        .zip(split)
        .filter(|(_, k)| *k > 0)
        .map(|(w, k)| (source, Entity::Object(w), k))
        .collect();
    if hits.is_empty() {
        return false;
    }
    g.deal_damage_batch(hits, false);
    true
}

/// [`Effect::LeftRightPiles`] (Raging River): each defending player (in APNAP order)
/// divides the creatures without flying they control into a "left" and a "right" pile
/// (CR 700.3); then the effect's controller chooses a label for each attacking creature
/// they control, which can't be blocked this combat except by creatures with flying and
/// the creatures in the pile with its label.
pub fn left_right_piles(g: &mut Game, ctx: &mut Ctx) {
    if g.dirty {
        g.recompute();
    }
    let Some(cs) = g.combat.clone() else {
        return;
    };
    let src = ctx.stack_obj.or(ctx.source);
    let side = |g: &mut Game, p: PlayerId, o: ObjectId| -> usize {
        let prompt = format!("{}: left or right?", g.describe(o));
        g.ask_option(p, src, &prompt, vec!["Left".into(), "Right".into()])
            .min(1)
    };
    let mut piles: [Vec<ObjectId>; 2] = [vec![], vec![]];
    for p in g.apnap() {
        if !cs.defending_players.contains(&p) {
            continue;
        }
        let ground: Vec<ObjectId> = g
            .permanents_controlled_by(p)
            .into_iter()
            .filter(|o| g.obj(*o).is_creature() && !g.obj(*o).has_keyword(KeywordKind::Flying))
            .collect();
        if !ground.is_empty() {
            g.emit(Event::Custom {
                name: crate::piles::GROUPED_INTO_PILES.into(),
                player: Some(p),
                obj: src,
                amount: 0,
            });
        }
        for c in ground {
            let i = side(g, p, c);
            piles[i].push(c);
        }
    }
    let you = ctx.controller;
    let attackers: Vec<ObjectId> = cs
        .attackers
        .iter()
        .map(|a| a.id)
        .filter(|a| g.is_live(*a) && g.obj(*a).controller == you)
        .collect();
    for a in attackers {
        let i = side(g, you, a);
        let blocker = Filter::not(Filter::Or(vec![
            Filter::HasKeyword(KeywordKind::Flying),
            Filter::Objects(piles[i].clone()),
        ]));
        g.exec(
            &Effect::AddRestriction {
                restriction: Restriction::CantBeBlockedBy {
                    attacker: Filter::Objects(vec![a]),
                    blocker,
                },
                duration: Duration::EndOfCombat,
            },
            ctx,
        );
    }
}
