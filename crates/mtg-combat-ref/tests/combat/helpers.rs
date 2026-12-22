//! Builders for states, declarations and combats.

#![allow(dead_code)]

use mtg_combat_ref::*;

pub const P1: PlayerId = 1;
pub const P2: PlayerId = 2;
pub const P3: PlayerId = 3;
pub const P4: PlayerId = 4;

pub fn player(id: PlayerId) -> Player {
    Player {
        id,
        team: None,
        life: 20,
        poison: 0,
        range_of_influence: None,
        protection: vec![],
    }
}

/// A two-player game; player 1 is active.
pub fn game() -> State {
    State {
        active_player: P1,
        players: vec![player(P1), player(P2)],
        permanents: vec![],
        effects: vec![],
        options: GameOptions::default(),
    }
}

/// A free-for-all game of `n` players with the attack multiple players option.
pub fn multiplayer(n: u32) -> State {
    let mut s = game();
    s.players = (1..=n).map(player).collect();
    s.options.attack_multiple_players = true;
    s
}

pub fn perm(id: ObjectId, controller: PlayerId, types: &[CardType]) -> Permanent {
    Permanent {
        id,
        controller,
        owner: None,
        name: String::new(),
        types: types.to_vec(),
        subtypes: vec![],
        supertypes: vec![],
        colors: vec![],
        power: 0,
        toughness: 0,
        loyalty: 0,
        defense: 0,
        damage: 0,
        deathtouch_damage: false,
        tapped: false,
        controlled_since_turn_start: true,
        protector: None,
        abilities: vec![],
        goaded_by: vec![],
        attacked_players_this_turn: vec![],
        sector: None,
    }
}

/// A creature with the given power and toughness.
pub fn creature(id: ObjectId, controller: PlayerId, power: i64, toughness: i64) -> Permanent {
    let mut p = perm(id, controller, &[CardType::Creature]);
    p.power = power;
    p.toughness = toughness;
    p
}

pub fn planeswalker(id: ObjectId, controller: PlayerId, loyalty: i64) -> Permanent {
    let mut p = perm(id, controller, &[CardType::Planeswalker]);
    p.loyalty = loyalty;
    p
}

pub fn battle(id: ObjectId, controller: PlayerId, protector: PlayerId, defense: i64) -> Permanent {
    let mut p = perm(id, controller, &[CardType::Battle]);
    p.subtypes = vec!["Siege".into()];
    p.protector = Some(protector);
    p.defense = defense;
    p
}

pub fn land(id: ObjectId, controller: PlayerId, subtypes: &[&str]) -> Permanent {
    let mut p = perm(id, controller, &[CardType::Land]);
    p.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
    p
}

pub trait PermExt {
    fn with(self, a: Ability) -> Self;
    fn color(self, c: Color) -> Self;
    fn also(self, t: CardType) -> Self;
    fn sub(self, s: &str) -> Self;
    fn sup(self, s: &str) -> Self;
    fn named(self, n: &str) -> Self;
    fn tapped(self) -> Self;
    fn sick(self) -> Self;
    fn damaged(self, n: i64) -> Self;
}

impl PermExt for Permanent {
    fn with(mut self, a: Ability) -> Self {
        self.abilities.push(a);
        self
    }
    fn color(mut self, c: Color) -> Self {
        self.colors.push(c);
        self
    }
    fn also(mut self, t: CardType) -> Self {
        self.types.push(t);
        self
    }
    fn sub(mut self, s: &str) -> Self {
        self.subtypes.push(s.into());
        self
    }
    fn sup(mut self, s: &str) -> Self {
        self.supertypes.push(s.into());
        self
    }
    fn named(mut self, n: &str) -> Self {
        self.name = n.into();
        self
    }
    fn tapped(mut self) -> Self {
        self.tapped = true;
        self
    }
    fn sick(mut self) -> Self {
        self.controlled_since_turn_start = false;
        self
    }
    fn damaged(mut self, n: i64) -> Self {
        self.damage = n;
        self
    }
}

pub fn add(s: &mut State, ps: impl IntoIterator<Item = Permanent>) {
    s.permanents.extend(ps);
}

pub fn pl(p: PlayerId) -> Target {
    Target::Player(p)
}

pub fn pm(id: ObjectId) -> Target {
    Target::Permanent(id)
}

/// A declaration of attackers.
pub fn attack(pairs: &[(ObjectId, Target)]) -> AttackDeclaration {
    AttackDeclaration {
        attackers: pairs
            .iter()
            .map(|(c, t)| DeclaredAttacker {
                creature: *c,
                target: *t,
            })
            .collect(),
        bands: vec![],
        max_payable: None,
        resources: vec![],
    }
}

/// Every creature attacks player 2.
pub fn attack_p2(ids: &[ObjectId]) -> AttackDeclaration {
    let pairs: Vec<(ObjectId, Target)> = ids.iter().map(|i| (*i, pl(P2))).collect();
    attack(&pairs)
}

/// A declaration of blockers.
pub fn block(pairs: &[(ObjectId, &[ObjectId])]) -> BlockDeclaration {
    BlockDeclaration {
        player: None,
        blockers: pairs
            .iter()
            .map(|(b, a)| DeclaredBlocker {
                creature: *b,
                attackers: a.to_vec(),
            })
            .collect(),
        max_payable: None,
        resources: vec![],
    }
}

pub fn check_attack(s: &State, d: &AttackDeclaration) -> DeclarationCheck {
    check_attackers(s, d).expect("check_attackers")
}

pub fn legal_attack(s: &State, d: &AttackDeclaration) -> bool {
    check_attack(s, d).legal
}

/// The combat after the declared attacks (unchecked).
pub fn combat_after(s: &State, d: &AttackDeclaration) -> Combat {
    Combat::from_attack(s, d).expect("from_attack")
}

pub fn check_block(s: &State, c: &Combat, d: &BlockDeclaration) -> DeclarationCheck {
    check_blockers(s, c, d).expect("check_blockers")
}

pub fn legal_block(s: &State, c: &Combat, d: &BlockDeclaration) -> bool {
    check_block(s, c, d).legal
}

/// The combat after the declared attacks and blocks (each checked legal first).
pub fn combat(s: &State, a: &AttackDeclaration, b: &BlockDeclaration) -> Combat {
    let ca = check_attack(s, a);
    assert!(ca.legal, "attack must be legal: {:?}", ca.violations);
    let mut c = combat_after(s, a);
    let cb = check_block(s, &c, b);
    assert!(cb.legal, "block must be legal: {:?}", cb.violations);
    c.add_blocks(s, b).expect("add_blocks");
    c
}

/// The only decision of a single (non-first-strike) damage step under the first-legal
/// policy.
pub fn only_request(s: &State, c: &Combat) -> AssignmentRequest {
    let r = damage_step(s, c, DamageStep::Only, &mut FirstLegal).expect("damage step");
    r.decisions[0].0.clone()
}

/// The damage dealt by `source` to `to` in a step.
pub fn dealt(r: &StepResult, source: ObjectId, to: Target) -> u32 {
    r.events
        .iter()
        .filter(|e| e.source == source && e.to == to)
        .map(|e| e.amount)
        .sum()
}

/// The damage dealt to `to` in a step by anything.
pub fn dealt_to(r: &StepResult, to: Target) -> u32 {
    r.events
        .iter()
        .filter(|e| e.to == to)
        .map(|e| e.amount)
        .sum()
}

/// Runs a single damage step with a scripted answer list.
pub fn run_scripted(
    s: &State,
    c: &Combat,
    step: DamageStep,
    answers: Vec<Assignment>,
) -> Result<StepResult, CombatError> {
    damage_step(s, c, step, &mut Scripted::assignments(answers))
}

/// A minimal stand-in for the state-based actions a harness performs between combat
/// damage steps: creatures with lethal damage or deathtouch damage leave the battlefield.
/// (Not part of the reference; for tests only.)
pub fn destroy_lethal(s: &mut State, _c: &mut Combat) {
    s.permanents.retain(|p| {
        !(p.is_creature() && p.toughness > 0 && (p.damage >= p.toughness || p.deathtouch_damage))
    });
}

/// Whether the violations include one matching the predicate.
pub fn has_violation(c: &DeclarationCheck, f: impl Fn(&Violation) -> bool) -> bool {
    c.violations.iter().any(f)
}

/// "Creatures can't attack [player] (and planeswalkers they control) unless their controller
/// pays {amount} for each of those creatures." (Propaganda, Archangel of Tithes)
pub fn tax(player: PlayerId, planeswalkers: bool, amount: u32) -> Effect {
    Effect::AttackCost {
        player: Some(player),
        planeswalkers,
        targets: None,
        creatures: Filter::Any,
        amount: amount.into(),
    }
}

/// "Creatures can't block unless their controller pays {amount} for each of those
/// creatures." (attacking Archangel of Tithes)
pub fn block_tax(amount: u32) -> Effect {
    Effect::BlockCost {
        amount: amount.into(),
        blockers: Filter::Any,
        attackers: Filter::Any,
    }
}
