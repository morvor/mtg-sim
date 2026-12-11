//! Export of combat states to the input format of the clean-room reference implementation
//! of combat (`crates/mtg-combat-ref`, its README documents the JSON), with what this engine
//! decided at each point, for the differential harness `mtg-tools combat-diff` (work item
//! nversion-combat-2).
//!
//! The engine doesn't depend on the reference: this module writes plain JSON, which the
//! harness parses into the reference's model. A state with a construct the reference's
//! vocabulary can't express is recorded with the reason it's skipped (the first construct
//! that stops it), never compared.
//!
//! # Records
//!
//! While recording is on ([`start`] in a thread, or `MTG_COMBAT_SNAPSHOT=<dir>` for the
//! engine's tests, see [`snapshot_test_game`]), the combat code calls hooks that append one
//! record per decision point to a thread-local list:
//!
//! - `attack`: the state as attackers are declared, the declaration the engine made (with
//!   its bands), and random declarations with the engine's verdict on each (legal or not,
//!   not counting whether its costs can be paid: CR 508.1a–d);
//! - `block`: the same for each declaration of blockers (CR 509.1a–c), with the combat;
//! - `damage`: the state and combat at the start of a combat damage step (after the
//!   state-based actions of the step before), the step, the creatures the engine has
//!   assign damage, every damage assignment decision it offered (with the answers it
//!   accepts, enumerated on small cases), the damage it assigned, the damage it dealt
//!   and the results (life, poison, marked damage, counters) right after.
//!
//! Translation, in short: players in seat order with their team, life and poison;
//! permanents with their computed characteristics, status and combat abilities: keywords
//! by name, and every rule-modifying effect (CR 613.11) that applies to a permanent now as
//! an ability of that permanent (or an `effect` for declaration-wide restrictions and
//! taxes). Filters inside abilities (protection's quality, "can't be blocked by [filter]",
//! landwalk's lands, ...) are evaluated by this engine and written as the fixed list of
//! permanents matching them (`{"ids": [...]}`): the comparison is about combat, not about
//! filters. Costs to attack and block are decomposed into the reference's per-creature
//! costs and per-player taxes.

use crate::ability::*;
use crate::combat::{AttackRequirement, BlockRequirement};
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::{GameObject, Zone};
use crate::types::*;
use serde_json::{json, Map, Value as J};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// The environment variable naming the snapshot directory.
pub const SNAPSHOT_ENV: &str = "MTG_COMBAT_SNAPSHOT";

/// The most compositions of one creature's damage enumerated to record the answers the
/// engine accepts.
const OFFER_CAP: usize = 400;

#[derive(Default)]
struct Recorder {
    records: Vec<J>,
    /// The attack record waiting for the declaration as performed.
    pending_attack: Option<J>,
    /// The damage step record waiting for the damage.
    pending_damage: Option<J>,
    /// Damage assignment decisions offered in the current step.
    offers: Vec<J>,
    /// The context of the next offers ([`assigning`]): the damage assigned so far in the
    /// step, the attackers assigning after (whose damage the engine counts on), whether
    /// it's the engine's second pass.
    context: Option<J>,
    /// For each creature that entered combat this combat: its controller as it did, and
    /// for an attacker the controller of the planeswalker or battle it attacked.
    entered: BTreeMap<u32, (u32, Option<u32>)>,
    /// How many random declarations to try at each declaration point.
    random: usize,
    rng: u64,
    /// Started by the snapshot variable (the test's records are written when its
    /// `TestGame` is dropped), not by [`start`] (whose caller takes them with [`finish`]).
    from_env: bool,
}

impl Recorder {
    fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn chance(&mut self, p: f64) -> bool {
        (self.next() % 10_000) as f64 / 10_000.0 < p
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

thread_local! {
    static REC: RefCell<Option<Recorder>> = const { RefCell::new(None) };
    /// The objects whose abilities stopped the state being exported (the cards behind a
    /// skip reason), for the harness's per-reason card lists.
    static BLAME: RefCell<Vec<(ObjectId, &'static str)>> = const { RefCell::new(Vec::new()) };
}

/// Records `ids` as the objects behind the skip reason about to be returned.
fn blame(ids: impl IntoIterator<Item = ObjectId>) {
    blame_as(ids, "");
}

/// [`blame`], with a note on the objects' part (" (goaded)": the creature, not the
/// effect's source, which the engine doesn't keep).
fn blame_as(ids: impl IntoIterator<Item = ObjectId>, note: &'static str) {
    BLAME.with(|b| b.borrow_mut().extend(ids.into_iter().map(|o| (o, note))));
}

/// The names of the objects blamed for the last skipped export (deduplicated).
fn blamed_names(g: &Game) -> Vec<String> {
    let ids = BLAME.with(|b| std::mem::take(&mut *b.borrow_mut()));
    let mut names: Vec<String> = ids
        .into_iter()
        .filter(|(o, _)| (o.0 as usize) < g.objects.len())
        .map(|(o, note)| format!("{}{note}", g.obj(o).chars.name))
        .filter(|n| !n.is_empty())
        .collect();
    names.sort();
    names.dedup();
    names
}

/// A record of `kind` skipped for `reason`, with the cards behind it.
fn skip_record(g: &Game, kind: &str, reason: String) -> J {
    json!({ "kind": kind, "skip": reason, "skip_cards": blamed_names(g) })
}

fn snapshot_dir() -> Option<&'static std::path::Path> {
    use std::sync::OnceLock;
    static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var_os(SNAPSHOT_ENV)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

/// Runs `f` on this thread's recorder, starting one if the snapshot variable is set.
fn with_rec<R>(f: impl FnOnce(&mut Recorder) -> R) -> Option<R> {
    REC.with(|r| {
        let mut b = r.borrow_mut();
        if b.is_none() {
            snapshot_dir()?;
            let name = std::thread::current().name().unwrap_or("").to_string();
            let seed = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, c| {
                (h ^ c as u64).wrapping_mul(0x100_0000_01b3)
            });
            *b = Some(Recorder {
                random: 6,
                rng: seed | 1,
                from_env: true,
                ..Default::default()
            });
        }
        b.as_mut().map(f)
    })
}

/// Whether this thread records combat (cheap; the hooks return at once otherwise).
pub fn recording() -> bool {
    REC.with(|r| r.borrow().is_some()) || snapshot_dir().is_some()
}

/// Starts recording in this thread: `random` random declarations at each declaration
/// point, from `seed`.
pub fn start(random: usize, seed: u64) {
    REC.with(|r| {
        *r.borrow_mut() = Some(Recorder {
            random,
            rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            ..Default::default()
        })
    });
}

/// Stops recording in this thread and returns the records.
pub fn finish() -> Vec<J> {
    REC.with(|r| r.borrow_mut().take().map(|x| x.records).unwrap_or_default())
}

/// The records so far (recording goes on).
pub fn take() -> Vec<J> {
    REC.with(|r| {
        r.borrow_mut()
            .as_mut()
            .map(|x| std::mem::take(&mut x.records))
            .unwrap_or_default()
    })
}

// ---------------------------------------------------------------------------
// Ids
// ---------------------------------------------------------------------------

fn pid(p: PlayerId) -> u32 {
    p.0 as u32
}

fn oid(o: ObjectId) -> u32 {
    o.0
}

fn target(e: Entity) -> J {
    match e {
        Entity::Player(p) => json!({ "player": pid(p) }),
        Entity::Object(o) => json!({ "permanent": oid(o) }),
    }
}

fn ids(v: impl IntoIterator<Item = ObjectId>) -> J {
    let mut out: Vec<u32> = v.into_iter().map(oid).collect();
    out.sort_unstable();
    out.dedup();
    json!({ "ids": out })
}

// ---------------------------------------------------------------------------
// State export
// ---------------------------------------------------------------------------

/// The reference's `State` for the game now: players, permanents with their combat
/// abilities, effects and options. `Err` is the reason the state can't be expressed.
pub fn export_state(g: &Game) -> Result<J, String> {
    // A panic here is a bug of the export (the harness fails on it), not a skip, and it
    // mustn't break the game being recorded.
    BLAME.with(|b| b.borrow_mut().clear());
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| export_state_inner(g))) {
        Ok(r) => r,
        Err(_) => Err(EXPORT_PANICKED.into()),
    }
}

/// The skip reason of a state whose export panicked (an error of the harness run).
pub const EXPORT_PANICKED: &str = "export panicked";

fn export_state_inner(g: &Game) -> Result<J, String> {
    global_skips(g)?;
    let ap = g
        .combat
        .as_ref()
        .and_then(|c| c.attacking_player)
        .unwrap_or(g.turn.active);
    // (`global_skips` skipped the state otherwise.)
    let ranges = ranges(g).unwrap_or_default();
    let players: Vec<J> = g
        .players
        .iter()
        .filter(|p| p.in_game())
        .map(|p| {
            let mut j = json!({
                "id": pid(p.id),
                "team": p.team,
                "life": p.life,
                "poison": p.counters.get(counters::POISON).copied().unwrap_or(0),
            });
            if let Some(n) = ranges.get(&p.id) {
                j["range_of_influence"] = json!(n);
            }
            j
        })
        .collect();
    let mut perms: BTreeMap<u32, Map<String, J>> = BTreeMap::new();
    let mut order: Vec<ObjectId> = Vec::new();
    for o in g.permanents() {
        perms.insert(oid(o.id), export_permanent(g, o)?);
        order.push(o.id);
    }
    let mut effects: Vec<J> = Vec::new();
    restrictions(g, &order, &mut perms, &mut effects)?;
    costs(g, ap, &order, &mut perms, &mut effects)?;
    let opponents: Vec<PlayerId> = g
        .players_in_game()
        .into_iter()
        .filter(|p| g.are_opponents(ap, *p))
        .collect();
    let mut options = Map::new();
    let shared = crate::combat::shared_team_turns(g);
    if shared {
        options.insert("shared_team_turns".into(), json!(true));
    } else if opponents.len() > 1 {
        let defending = g
            .combat
            .as_ref()
            .map(|c| c.defending_players.clone())
            .unwrap_or_default();
        if g.config.attack_multiple_players {
            options.insert("attack_multiple_players".into(), json!(true));
        } else if defending.len() == 1 {
            options.insert("defending_player".into(), json!(pid(defending[0])));
        } else {
            return Err("several opponents and no defending player chosen".into());
        }
    }
    Ok(json!({
        "active_player": pid(ap),
        "players": players,
        "permanents": order.iter().map(|o| J::Object(perms[&oid(*o)].clone())).collect::<Vec<_>>(),
        "effects": effects,
        "options": options,
    }))
}

fn global_skips(g: &Game) -> Result<(), String> {
    // A test that jumps steps (`TestGame::set_step`) can leave an earlier combat's
    // creatures in combat and declare them again; no game reaches that.
    if let Some(c) = &g.combat {
        let mut seen = BTreeSet::new();
        if c.attackers.iter().any(|a| !seen.insert(a.id))
            || c.blockers.iter().any(|b| !seen.insert(b.id))
        {
            return Err("a creature listed twice in combat (a test jumped steps)".into());
        }
    }
    if g.config.attack_side.is_some()
        || matches!(
            g.config.variant,
            Variant::Emperor | Variant::AlternatingTeams | Variant::GrandMelee
        )
    {
        return Err("attack left/right or a seating variant".into());
    }
    if ranges(g).is_err() {
        return Err("range of influence as measured when the turn began".into());
    }
    for r in crate::game_rules::active(g) {
        let why = match &r.rule {
            GameRule::CantBeAttacked(_) => "game rule: permanents can't be attacked",
            GameRule::PlayersCantBeAttacked { .. } => "game rule: players can't be attacked",
            GameRule::LethalDamageByPower(_) | GameRule::LethalDamageOnlyFromOneSource(_) => {
                "game rule: lethal damage changed"
            }
            GameRule::NegativePowerAssignsAsPositive(_) => {
                "game rule: negative power assigns as positive"
            }
            GameRule::AssignsCombatDamageOf(_) => "game rule: another player assigns damage",
            GameRule::AssignsCombatDamageAmong { .. } => {
                "game rule: assigns combat damage among defending player's creatures"
            }
            GameRule::BlockersByRandomPiles => "game rule: blockers by random piles",
            _ => continue,
        };
        blame([r.source]);
        return Err(why.into());
    }
    for p in g.players.iter() {
        if p.has_mod(|m| {
            matches!(m, PlayerModification::Custom(n)
                if n == crate::kw::assign_as_though_unblocked::ALL_ASSIGN_UNBLOCKED)
        }) {
            blame(g.player_effects.iter().filter_map(|e| match &e.effect {
                PlayerModification::Custom(n)
                    if n == crate::kw::assign_as_though_unblocked::ALL_ASSIGN_UNBLOCKED =>
                {
                    e.source
                }
                _ => None,
            }));
            return Err("creatures assign combat damage as though unblocked (player)".into());
        }
    }
    if g.permanents().any(|o| o.sector.is_some()) {
        blame_as(
            g.permanents().filter(|o| o.sector.is_some()).map(|o| o.id),
            " (a creature in a sector)",
        );
        return Err("sectors (Space Sculptor)".into());
    }
    Ok(())
}

/// Each player's limited range of influence (CR 801.2), in seats, as the reference reads
/// it: measured now over the players in the game. `Err` if the players the engine counts
/// within a range (measured as the turn began, CR 801.2c) aren't those.
fn ranges(g: &Game) -> Result<BTreeMap<PlayerId, u32>, ()> {
    use crate::multiplayer::range;
    let mut out = BTreeMap::new();
    if !range::option_used(g) {
        return Ok(out);
    }
    let seated = g.players_in_game();
    for p in &seated {
        let r = range::range_of(g, *p);
        for q in &seated {
            let reference = p == q
                || r.is_none_or(|n| range::seat_distance(&seated, *p, *q).is_some_and(|d| d <= n));
            if range::player_in_range(g, *p, *q) != reference {
                return Err(());
            }
        }
        if let Some(n) = r {
            out.insert(*p, n);
        }
    }
    Ok(out)
}

fn card_type(t: CardType) -> Option<&'static str> {
    Some(match t {
        CardType::Artifact => "artifact",
        CardType::Battle => "battle",
        CardType::Creature => "creature",
        CardType::Enchantment => "enchantment",
        CardType::Kindred => "kindred",
        CardType::Land => "land",
        CardType::Planeswalker => "planeswalker",
        _ => return None,
    })
}

/// Static abilities with a custom effect whose name says they're about combat but that
/// the translation doesn't map: the state is skipped.
fn custom_combat_static(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    // Optional costs as a creature attacks (exert, CR 508.1g) don't change which
    // declarations are legal, nor does who makes the declaration: "you choose which
    // creatures attack" (Master Warcraft) and "you choose how creatures block" (Odric,
    // Master Tactician; Invasion Plans) follow the rules for attacking and blocking
    // (`attack_choice`, `block_choice`; their requirements are exported apart).
    if n.contains("exert")
        || [
            crate::attack_choice::CHOOSES_ATTACKERS,
            crate::block_choice::CHOOSES_BLOCKS,
            crate::block_choice::CHOOSES_OPPONENTS_BLOCKS,
            crate::block_choice::ATTACKING_PLAYER_CHOOSES_BLOCKS,
        ]
        .contains(&name)
    {
        return false;
    }
    (n.contains("attack") || n.contains("block") || n.contains("combat damage"))
        && n != crate::kw::assign_as_though_unblocked::MAY_ASSIGN_UNBLOCKED
}

fn export_permanent(g: &Game, o: &GameObject) -> Result<Map<String, J>, String> {
    let c = &o.chars;
    let mut m = Map::new();
    m.insert("id".into(), json!(oid(o.id)));
    m.insert("controller".into(), json!(pid(o.controller)));
    m.insert("owner".into(), json!(pid(o.owner)));
    m.insert("name".into(), json!(c.name.as_str()));
    let types: Vec<&str> = c.card_types.iter().filter_map(card_type).collect();
    m.insert("types".into(), json!(types));
    let subtypes: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
    if !subtypes.is_empty() {
        m.insert("subtypes".into(), json!(subtypes));
    }
    let sup: Vec<String> = c.supertypes.iter().map(|s| format!("{s:?}")).collect();
    if !sup.is_empty() {
        m.insert("supertypes".into(), json!(sup));
    }
    let colors: Vec<&str> = c.colors.iter().map(|x| x.word()).collect();
    if !colors.is_empty() {
        m.insert("colors".into(), json!(colors));
    }
    m.insert("power".into(), json!(o.power()));
    m.insert("toughness".into(), json!(o.toughness()));
    if o.is(CardType::Planeswalker) {
        m.insert("loyalty".into(), json!(o.loyalty()));
    }
    if o.is(CardType::Battle) {
        m.insert("defense".into(), json!(o.defense()));
        if let Some(p) = crate::battle::protector(g, o.id) {
            m.insert("protector".into(), json!(pid(p)));
        }
    }
    if o.damage > 0 {
        m.insert("damage".into(), json!(o.damage));
    }
    if o.deathtouch_damage {
        m.insert("deathtouch_damage".into(), json!(true));
    }
    m.insert("tapped".into(), json!(o.tapped));
    m.insert(
        "controlled_since_turn_start".into(),
        json!(!o.summoning_sick),
    );
    let mut abilities: Vec<J> = Vec::new();
    if o.is_creature() {
        for a in &c.abilities {
            if let AbilityKind::Static(s) = &a.kind {
                if let StaticEffect::Custom(n) = &s.effect {
                    if n.as_str() == crate::kw::assign_as_though_unblocked::MAY_ASSIGN_UNBLOCKED
                        && g.ability_functions(o, s.zone, s.is_cda)
                    {
                        abilities.push(json!("may_assign_as_though_unblocked"));
                    } else if custom_combat_static(n) && g.ability_functions(o, s.zone, s.is_cda) {
                        blame([o.id]);
                        return Err(format!("custom static: {n}"));
                    }
                }
            }
        }
        keywords(g, o, &mut abilities)?;
        // "can attack as though it had haste".
        if o.summoning_sick && !o.has_keyword(KeywordKind::Haste) {
            use crate::as_though::{as_though_haste, HasteUse};
            if as_though_haste(g, o.id, HasteUse::Attack(None)) {
                abilities.push(json!("haste"));
            } else if crate::combat::attack_targets(g)
                .into_iter()
                .any(|t| as_though_haste(g, o.id, HasteUse::Attack(Some(t))))
            {
                blame([o.id]);
                return Err("attacks some players as though it had haste".into());
            }
        }
    }
    m.insert("abilities".into(), json!(abilities));
    Ok(m)
}

fn keywords(g: &Game, o: &GameObject, out: &mut Vec<J>) -> Result<(), String> {
    let ctx = Ctx::new(Some(o.id), o.controller);
    let mut protection: Option<BTreeSet<ObjectId>> = None;
    let mut protection_any = false;
    for k in o.chars.keywords() {
        let name = match k.kind {
            KeywordKind::Deathtouch => "deathtouch",
            KeywordKind::Defender => "defender",
            KeywordKind::DoubleStrike => "double_strike",
            KeywordKind::FirstStrike => "first_strike",
            KeywordKind::Flying => "flying",
            KeywordKind::Haste => "haste",
            KeywordKind::Intimidate => "intimidate",
            KeywordKind::Lifelink => "lifelink",
            KeywordKind::Reach => "reach",
            KeywordKind::Vigilance => "vigilance",
            KeywordKind::Shadow => "shadow",
            KeywordKind::Horsemanship => "horsemanship",
            KeywordKind::Fear => "fear",
            KeywordKind::Menace => "menace",
            KeywordKind::Skulk => "skulk",
            KeywordKind::Wither => "wither",
            KeywordKind::Infect => "infect",
            KeywordKind::Trample => {
                if crate::kw::trample::is_over_planeswalkers(k) {
                    out.push(json!("trample_over_planeswalkers"));
                }
                "trample"
            }
            KeywordKind::Toxic => {
                out.push(json!({ "toxic": k.n.unwrap_or(0).max(0) }));
                continue;
            }
            KeywordKind::Landwalk => {
                if crate::kw::landwalk::landwalk_ignored(g, k) {
                    continue;
                }
                let Some(f) = &k.filter else {
                    blame([o.id]);
                    return Err("landwalk without a land filter".into());
                };
                let lands = g
                    .permanents()
                    .filter(|x| x.chars.is_land() && g.matches(x.id, f, &ctx))
                    .map(|x| x.id);
                out.push(json!({ "landwalk": ids(lands) }));
                continue;
            }
            KeywordKind::Protection => {
                match &k.filter {
                    None => protection_any = true,
                    Some(f) => {
                        let set = protection.get_or_insert_with(BTreeSet::new);
                        for x in g.permanents() {
                            if g.matches(x.id, f, &ctx) {
                                set.insert(x.id);
                            }
                        }
                    }
                }
                continue;
            }
            KeywordKind::Banding => {
                match &k.filter {
                    None => out.push(json!("banding")),
                    Some(q) => {
                        let members = g.permanents().filter(|x| {
                            x.is_creature()
                                && g.matches(x.id, q, &Ctx::new(Some(x.id), x.controller))
                        });
                        out.push(json!({ "bands_with_other": ids(members.map(|x| x.id)) }));
                    }
                }
                continue;
            }
            _ => continue,
        };
        out.push(json!(name));
    }
    if protection_any {
        out.push(json!({ "protection": "any" }));
    } else if let Some(set) = protection {
        out.push(json!({ "protection": ids(set) }));
    }
    Ok(())
}

/// Rule-modifying effects (CR 613.11) about attacking and blocking, as abilities of the
/// permanents they apply to now, or declaration-wide effects.
fn restrictions(
    g: &Game,
    order: &[ObjectId],
    perms: &mut BTreeMap<u32, Map<String, J>>,
    effects: &mut Vec<J>,
) -> Result<(), String> {
    let creatures: Vec<ObjectId> = order
        .iter()
        .copied()
        .filter(|o| g.obj(*o).is_creature())
        .collect();
    let attacking: Vec<ObjectId> = g.attackers();
    // Requirements to attack one of these targets (empty: anything), see below.
    // (With the requirement's source, for the skip's card list.)
    let mut specific: Vec<(ObjectId, Option<Vec<Entity>>, Option<ObjectId>)> = Vec::new();
    // The sources of restrictions on what creatures can attack (for the skip's card list).
    let mut target_sources: Vec<ObjectId> = Vec::new();
    // The sources of static "is goaded" effects on each creature (same).
    let mut goad_sources: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
    let mut add = |id: ObjectId, a: J| {
        if let Some(m) = perms.get_mut(&oid(id)) {
            if let Some(J::Array(v)) = m.get_mut("abilities") {
                v.push(a);
            }
        }
    };
    // Abilities read from the engine's own per-creature answers.
    for c in &creatures {
        // The Ring's "Your Ring-bearer ... can't be blocked by creatures with greater power."
        if crate::kwa::ring::has_ring_evasion(g, *c) {
            let p = g.obj(*c).power();
            let by = creatures.iter().copied().filter(|b| g.obj(*b).power() > p);
            add(*c, json!({ "cant_be_blocked_by": ids(by) }));
        }
        match g.max_blocks(*c) {
            None => add(*c, json!("can_block_any_number")),
            Some(n) if n > 1 => add(*c, json!({ "can_block_additional": n - 1 })),
            _ => {}
        }
        if let Some(n) = g.max_blocked_by(*c) {
            add(*c, json!({ "max_blockers": n }));
        }
    }
    for (s, ctl, r, locked) in g.all_restrictions() {
        let ctx = Ctx::new(s, ctl);
        let applies = |id: ObjectId, f: &Filter| g.restriction_applies(id, f, &ctx, &locked);
        let to = |f: &Filter| -> Vec<ObjectId> {
            creatures
                .iter()
                .copied()
                .filter(|c| applies(*c, f))
                .collect()
        };
        let unmodeled = |what: &str, f: &Filter| -> Result<(), String> {
            if creatures.iter().any(|c| applies(*c, f)) {
                blame(s);
                Err(format!("restriction: {what}"))
            } else {
                Ok(())
            }
        };
        match &r {
            Restriction::CantAttack(f) => {
                to(f).into_iter().for_each(|c| add(c, json!("cant_attack")))
            }
            Restriction::CantBlock(f) => {
                to(f).into_iter().for_each(|c| add(c, json!("cant_block")))
            }
            Restriction::CantAttackOrBlock(f) => to(f).into_iter().for_each(|c| {
                add(c, json!("cant_attack"));
                add(c, json!("cant_block"));
            }),
            // What each creature can attack: the pass over the engine's attack options below.
            Restriction::CantAttackPlayer { .. }
            | Restriction::CantAttackPermanentsOf { .. }
            | Restriction::AttackPlayersDespiteDefender { .. }
            | Restriction::CantAttackPlayerAgain(_)
            | Restriction::AttackOnlyNearestOpponent { .. } => target_sources.extend(s),
            Restriction::Goaded(f) => {
                target_sources.extend(s);
                for c in to(f) {
                    goad_sources.entry(c).or_default().extend(s);
                }
            }
            Restriction::DamageByToughness(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("assigns_damage_equal_to_toughness"))),
            Restriction::AssignsNoCombatDamage(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("assigns_no_combat_damage"))),
            Restriction::MustAttack(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("attacks_each_combat_if_able"))),
            Restriction::MustAttackPlayer {
                attackers,
                defender,
            } => {
                for c in &creatures {
                    let mut cx = ctx.clone();
                    cx.set_var(vars::AFFECTED, vec![Entity::Object(*c)]);
                    if g.restriction_applies(*c, attackers, &cx, &locked) {
                        for p in g.players_in_game() {
                            if g.player_filter_matches(defender, p, &cx) {
                                specific.push((*c, Some(vec![Entity::Player(p)]), s));
                            }
                        }
                    }
                }
            }
            Restriction::MustAttackObject {
                attackers,
                target: tf,
            } => {
                for c in to(attackers) {
                    for o in order {
                        if g.matches(*o, tf, &ctx) {
                            specific.push((c, Some(vec![Entity::Object(*o)]), s));
                        }
                    }
                }
            }
            Restriction::MustBlock(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("blocks_each_combat_if_able"))),
            Restriction::MustBeBlocked(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("must_be_blocked_if_able"))),
            Restriction::CantBeBlocked(f) => {
                for c in &creatures {
                    let mut cx = ctx.clone();
                    cx.set_var(vars::AFFECTED, vec![Entity::Object(*c)]);
                    if g.restriction_applies(*c, f, &cx, &locked) {
                        add(*c, json!("cant_be_blocked"));
                    }
                }
            }
            Restriction::CantBeBlockedBy { attacker, blocker } => {
                for c in &creatures {
                    let mut cx = ctx.clone();
                    cx.set_var(vars::AFFECTED, vec![Entity::Object(*c)]);
                    if g.restriction_applies(*c, attacker, &cx, &locked) {
                        let by = creatures
                            .iter()
                            .copied()
                            .filter(|b| g.matches(*b, blocker, &cx));
                        add(*c, json!({ "cant_be_blocked_by": ids(by) }));
                    }
                }
            }
            Restriction::MinBlockers { attacker, n } => to(attacker)
                .into_iter()
                .for_each(|c| add(c, json!({ "min_blockers": n }))),
            Restriction::MinBlockersCounted { attacker, n } => {
                for c in to(attacker) {
                    let v = g.eval_value(n, &ctx).max(0);
                    add(c, json!({ "min_blockers": v }));
                }
            }
            // Read from `max_blocks`/`max_blocked_by` above.
            Restriction::MaxBlockedBy { .. }
            | Restriction::ExtraBlocks { .. }
            | Restriction::ExtraBlocksCounted { .. } => {}
            Restriction::CanBlockOnly {
                blocker,
                attackers: af,
            } => {
                for b in to(blocker) {
                    let only = creatures
                        .iter()
                        .copied()
                        .filter(|a| g.matches(*a, af, &ctx));
                    add(b, json!({ "can_block_only": ids(only) }));
                }
            }
            Restriction::AttackDespiteDefender(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("can_attack_as_though_no_defender"))),
            // Read from `as_though_haste` with the permanent.
            Restriction::AttackAsThoughHaste { .. } => {}
            Restriction::BlockAsThoughUntapped(f) => {
                if to(f).iter().any(|c| g.obj(*c).tapped) {
                    blame(s);
                    return Err("restriction: blocks as though untapped".into());
                }
            }
            Restriction::CantAttackAlone(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("cant_attack_alone"))),
            Restriction::CantBlockAlone(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("cant_block_alone"))),
            Restriction::CantAttackUnlessOthersAttack { what, n } => {
                if *n == 1 {
                    to(what)
                        .into_iter()
                        .for_each(|c| add(c, json!("cant_attack_alone")));
                } else {
                    unmodeled("can't attack unless N others attack", what)?
                }
            }
            Restriction::CantBlockUnlessOthersBlock { what, n } => {
                if *n == 1 {
                    to(what)
                        .into_iter()
                        .for_each(|c| add(c, json!("cant_block_alone")));
                } else {
                    unmodeled("can't block unless N others block", what)?
                }
            }
            Restriction::MaxAttackers(n) => effects.push(json!({ "max_attackers": n })),
            Restriction::MaxBlockers(n) => effects.push(json!({ "max_blockers": n })),
            Restriction::MustBeBlockedByAll(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("all_able_must_block"))),
            Restriction::MustBlockAttacker { blocker, attacker } => {
                for b in to(blocker) {
                    for a in &attacking {
                        if g.matches(*a, attacker, &ctx) {
                            add(b, json!({ "must_block_if_able": oid(*a) }));
                        }
                    }
                }
            }
            // Costs: decomposed from the engine's costs in `costs`.
            Restriction::AttackCost { .. } | Restriction::BlockCost { .. } => {}
            Restriction::BlockCostAgainst { blockers, .. } => {
                unmodeled("a cost to block some attackers", blockers)?
            }
            Restriction::AttackOnlyAlone(f) => to(f)
                .into_iter()
                .for_each(|c| add(c, json!("can_only_attack_alone"))),
            Restriction::MaxAttackersAgainst { player, object, n } => {
                if object.is_some() {
                    blame(s);
                    return Err("restriction: no more than N can attack a permanent".into());
                }
                if let Some(pf) = player {
                    for p in g.players_in_game() {
                        if g.player_filter_matches(pf, p, &ctx) {
                            effects.push(
                                json!({ "max_attackers_against": { "player": pid(p), "max": n } }),
                            );
                        }
                    }
                }
            }
            Restriction::MustBeBlockedBy { attacker, .. } => {
                unmodeled("must be blocked by [filter] if able", attacker)?
            }
            Restriction::BlockerCountRequirement { attacker, .. } => {
                unmodeled("must be blocked by N creatures if able", attacker)?
            }
            Restriction::AttackTogether { attackers, .. } => {
                unmodeled("attacks if another attacks", attackers)?
            }
            Restriction::MustAttackOtherThan { attackers, .. } => {
                unmodeled("attacks a player other than [players] if able", attackers)?
            }
            Restriction::MaxBlockersOf { who, n } => {
                let defending: Vec<PlayerId> = g
                    .combat
                    .as_ref()
                    .map(|c| c.defending_players.clone())
                    .unwrap_or_default();
                let covered: Vec<PlayerId> = defending
                    .iter()
                    .copied()
                    .filter(|p| g.player_filter_matches(who, *p, &ctx))
                    .collect();
                if covered.is_empty() {
                } else if covered.len() == defending.len() {
                    effects.push(json!({ "max_blockers": n }));
                } else {
                    blame(s);
                    return Err("restriction: some players can't block with more than N".into());
                }
            }
            Restriction::AssignAsThoughUnblocked { what, may } => {
                if *may {
                    to(what)
                        .into_iter()
                        .for_each(|c| add(c, json!("may_assign_as_though_unblocked")));
                } else {
                    unmodeled(
                        "assigns combat damage as though unblocked (no choice)",
                        what,
                    )?
                }
            }
            Restriction::AttackOnlyWith { attackers, .. } => {
                unmodeled("can't attack unless [a creature] also attacks", attackers)?
            }
            Restriction::BlockOnlyWith { blockers, .. } => {
                unmodeled("can't block unless [a creature] also blocks", blockers)?
            }
            Restriction::PlayerMustAttack { .. } => {
                blame(s);
                return Err("restriction: a player must attack with a creature".into());
            }
            Restriction::BlockIgnoringEvasion { blocker, .. } => {
                unmodeled("blocks as though the attacker lacked evasion", blocker)?
            }
            Restriction::Custom(n) if custom_combat_static(n) => {
                blame(s);
                return Err(format!("restriction: custom {n}"));
            }
            _ => {}
        }
    }
    // What each creature of an attacking player can attack (CR 508.1b-c): the reference
    // reads restrictions on what a creature attacks only from the targets themselves, so a
    // creature the engine lets attack some but not all of them isn't expressible; one that
    // can attack none of them can't attack.
    if g.combat.is_some() {
        let targets = crate::combat::attack_targets(g);
        let options: BTreeMap<ObjectId, Vec<Entity>> =
            crate::combat::attack_options(g).into_iter().collect();
        let players = crate::combat::attacking_players(g);
        for c in &creatures {
            let o = g.obj(*c);
            if !players.contains(&o.controller) || !g.can_attack(*c) {
                continue;
            }
            match options.get(c) {
                None => add(*c, json!("cant_attack")),
                // A creature with defender the engine lets attack everything ("can attack
                // players who attacked you ... as though it didn't have defender", the
                // condition holding for each).
                Some(ts) if ts.len() == targets.len() => {
                    if o.has_keyword(KeywordKind::Defender) {
                        add(*c, json!("can_attack_as_though_no_defender"));
                    }
                }
                Some(_) => {
                    if target_sources.is_empty() {
                        blame_as([*c], " (the creature; no restriction source found)");
                    }
                    blame(target_sources.iter().copied());
                    return Err("can attack only some players or permanents".into());
                }
            }
        }
        // Requirements to attack a specific player or permanent: one the creature can only
        // obey by attacking (it can attack nothing else) is "attacks each combat if able";
        // one it can't obey asks nothing; any other isn't expressible.
        for c in &creatures {
            let goaders = g.goaders(*c);
            // CR 701.15b-c: for each player who goaded it, it attacks each combat if able,
            // and attacks a player other than that player if able.
            let src = goad_sources.get(c).and_then(|v| v.first().copied());
            for goader in goaders {
                specific.push((*c, None, src));
                let others: Vec<Entity> = targets
                    .iter()
                    .copied()
                    .filter(|t| matches!(t, Entity::Player(p) if *p != goader))
                    .collect();
                // (The goaded creature stands for the goading effect.)
                specific.push((*c, Some(others), src));
            }
        }
        for (c, wanted, src) in std::mem::take(&mut specific) {
            if !players.contains(&g.obj(c).controller) {
                continue;
            }
            let Some(ts) = options.get(&c) else { continue };
            let Some(wanted) = wanted else {
                // Attacks if able, whatever it attacks.
                add(c, json!("attacks_each_combat_if_able"));
                continue;
            };
            if ts.iter().all(|t| wanted.contains(t)) {
                add(c, json!("attacks_each_combat_if_able"));
            } else if ts.iter().any(|t| wanted.contains(t)) {
                match src {
                    Some(s) => blame([s]),
                    None => blame_as([c], " (goaded)"),
                }
                return Err("requirement to attack a specific player or permanent".into());
            }
        }
    }
    // Static abilities with no choice to assign as though unblocked.
    for c in &creatures {
        let o = g.obj(*c);
        if o.chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if matches!(&s.effect, StaticEffect::Custom(n)
                    if n == crate::kw::assign_as_though_unblocked::ASSIGNS_UNBLOCKED))
        }) {
            blame([*c]);
            return Err("assigns combat damage as though unblocked (no choice)".into());
        }
    }
    Ok(())
}

/// A cost in the reference's vocabulary: an amount of generic mana. `Err` for any other.
fn generic(c: &Cost) -> Result<u32, String> {
    if !c.parts.is_empty() {
        return Err("a non-mana cost to attack or block".into());
    }
    let Some(m) = &c.mana else { return Ok(0) };
    let mut n = 0;
    for s in &m.symbols {
        match s {
            crate::mana::ManaSymbol::Generic(k) => n += *k,
            _ => return Err("a cost to attack or block with colored or X mana".into()),
        }
    }
    Ok(n)
}

/// Blames the sources of the costs to attack (or block) for a skip: those the reference
/// can't express, or all of them.
fn blame_costs(g: &Game, attack: bool, only_unexpressible: bool) {
    for (s, _, r, _) in g.all_restrictions() {
        let cost = match &r {
            Restriction::AttackCost { cost, .. } if attack => cost,
            Restriction::BlockCost { cost, .. } if !attack => cost,
            _ => continue,
        };
        if !only_unexpressible || generic(cost).is_err() {
            blame(s);
        }
    }
}

/// Costs to attack and block: the engine's cost for each creature (and target), decomposed
/// into the reference's own costs (each creature's, whatever it attacks) and taxes (per
/// defending player, covering their planeswalkers or not).
fn costs(
    g: &Game,
    ap: PlayerId,
    order: &[ObjectId],
    perms: &mut BTreeMap<u32, Map<String, J>>,
    effects: &mut Vec<J>,
) -> Result<(), String> {
    let mut add = |id: ObjectId, a: J| {
        if let Some(m) = perms.get_mut(&oid(id)) {
            if let Some(J::Array(v)) = m.get_mut("abilities") {
                v.push(a);
            }
        }
    };
    // Blocks.
    for c in order.iter().filter(|c| g.obj(**c).is_creature()) {
        if let Some(cost) = crate::combat::required_block_cost(g, *c) {
            let n = generic(&cost).inspect_err(|_| blame_costs(g, false, true))?;
            add(*c, json!({ "block_cost": n }));
        }
    }
    // Attacks: only during a combat with targets known.
    if g.combat.is_none() {
        return Ok(());
    }
    let attackers: Vec<ObjectId> = order
        .iter()
        .copied()
        .filter(|c| {
            let o = g.obj(*c);
            o.is_creature() && crate::combat::attacking_players(g).contains(&o.controller)
        })
        .collect();
    let targets = crate::combat::attack_targets(g);
    // cost[c][t]
    let mut matrix: Vec<(ObjectId, Vec<(Entity, Option<u32>)>)> = Vec::new();
    let mut any = false;
    for c in &attackers {
        let mut row = Vec::new();
        for t in &targets {
            let x = match crate::combat::required_attack_cost(g, *c, *t) {
                Some(cost) => {
                    any = true;
                    Some(generic(&cost).inspect_err(|_| blame_costs(g, true, true))?)
                }
                None => None,
            };
            row.push((*t, x));
        }
        matrix.push((*c, row));
    }
    if !any {
        return Ok(());
    }
    let _ = ap;
    let kind = |t: Entity| -> (Option<PlayerId>, bool, bool) {
        match t {
            Entity::Player(p) => (Some(p), false, false),
            Entity::Object(o) => {
                let ob = g.obj(o);
                if ob.is(CardType::Battle) {
                    (crate::battle::protector(g, o), false, true)
                } else {
                    (Some(ob.controller), true, false)
                }
            }
        }
    };
    // Each creature's own cost: the least it pays to attack anything.
    let mut own: BTreeMap<ObjectId, u32> = BTreeMap::new();
    let mut tax_player: BTreeMap<PlayerId, Option<u32>> = BTreeMap::new();
    let mut tax_pw: BTreeMap<PlayerId, Option<u32>> = BTreeMap::new();
    for (c, row) in &matrix {
        let all_costed = row.iter().all(|(_, x)| x.is_some());
        let base = if all_costed {
            row.iter().filter_map(|(_, x)| *x).min().unwrap_or(0)
        } else {
            0
        };
        if all_costed {
            own.insert(*c, base);
        }
        for (t, x) in row {
            let residual = match x {
                None => None,
                Some(v) if all_costed => (*v > base).then_some(*v - base),
                Some(v) => Some(*v),
            };
            let (p, pw, battle) = kind(*t);
            let Some(p) = p else { continue };
            if battle {
                if residual.is_some() {
                    blame_costs(g, true, false);
                    return Err("a tax to attack a battle".into());
                }
                continue;
            }
            let slot = if pw {
                tax_pw.entry(p).or_insert(residual)
            } else {
                tax_player.entry(p).or_insert(residual)
            };
            if *slot != residual {
                blame_costs(g, true, false);
                return Err("costs to attack that differ by creature and target".into());
            }
        }
    }
    for (c, n) in own {
        add(c, json!({ "attack_cost": n }));
    }
    let players: BTreeSet<PlayerId> = tax_player.keys().chain(tax_pw.keys()).copied().collect();
    for p in players {
        let a = tax_player.get(&p).copied().flatten();
        let b = tax_pw.get(&p).copied().flatten();
        match (a, b) {
            (None, None) => {}
            (Some(x), None) if !tax_pw.contains_key(&p) => {
                effects.push(json!({ "attack_cost": { "player": pid(p), "amount": x } }))
            }
            (Some(x), None) => {
                effects.push(json!({ "attack_cost": { "player": pid(p), "amount": x } }))
            }
            (Some(x), Some(y)) if x == y => effects.push(
                json!({ "attack_cost": { "player": pid(p), "planeswalkers": true, "amount": x } }),
            ),
            _ => {
                blame_costs(g, true, false);
                return Err("a tax to attack planeswalkers that differs from the player's".into());
            }
        }
    }
    Ok(())
}

/// The reference's `Combat` for the game's combat.
pub fn export_combat(g: &Game) -> J {
    let Some(c) = &g.combat else {
        return json!({});
    };
    let entered = with_rec(|r| r.entered.clone()).unwrap_or_default();
    let mut attackers = Vec::new();
    let mut bands: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for ai in &c.attackers {
        let mut m = Map::new();
        m.insert("id".into(), json!(oid(ai.id)));
        m.insert("target".into(), ai.target.map(target).unwrap_or(J::Null));
        if ai.target.is_none() {
            if let Some(t) = ai.original_target {
                m.insert("original_target".into(), target(t));
            }
        }
        if let Some(Entity::Object(t)) = ai.target.or(ai.original_target) {
            m.insert(
                "attacked_planeswalker".into(),
                json!(g.obj(t).is(CardType::Planeswalker)),
            );
        } else {
            m.insert("attacked_planeswalker".into(), json!(false));
        }
        if let Some(d) = ai.defending_player {
            m.insert("defending_player".into(), json!(pid(d)));
        }
        let rec = entered.get(&oid(ai.id));
        let tc = rec.and_then(|(_, t)| *t).or_else(|| match ai.target {
            Some(Entity::Object(t)) if g.is_live(t) => Some(pid(g.obj(t).controller)),
            _ => None,
        });
        if let Some(tc) = tc {
            m.insert("target_controller".into(), json!(tc));
        }
        if c.blockers_declared {
            m.insert("blocked".into(), json!(ai.blocked));
        }
        let ctl = rec
            .map(|(p, _)| *p)
            .unwrap_or_else(|| pid(g.obj(ai.id).controller));
        m.insert("controller".into(), json!(ctl));
        if let Some(b) = ai.band {
            bands.entry(b).or_default().push(oid(ai.id));
        }
        attackers.push(J::Object(m));
    }
    let blockers: Vec<J> = c
        .blockers
        .iter()
        .map(|bi| {
            let ctl = entered
                .get(&oid(bi.id))
                .map(|(p, _)| *p)
                .unwrap_or_else(|| pid(g.obj(bi.id).controller));
            json!({
                "id": oid(bi.id),
                "blocking": bi.blocking.iter().map(|a| oid(*a)).collect::<Vec<_>>(),
                "controller": ctl,
            })
        })
        .collect();
    json!({
        "attackers": attackers,
        "blockers": blockers,
        "bands": bands.into_values().filter(|b| b.len() > 1).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------------------
// Hooks (called by `combat.rs`)
// ---------------------------------------------------------------------------

fn attack_decl(decl: &[(ObjectId, Entity)], bands: &[Vec<u32>]) -> J {
    json!({
        "attackers": decl.iter().map(|(a, t)| json!({ "creature": oid(*a), "target": target(*t) })).collect::<Vec<_>>(),
        "bands": bands,
    })
}

/// As attackers are about to be declared (CR 508.1): the state, and random declarations
/// with the engine's verdict on each.
pub(crate) fn attack_begins(
    g: &Game,
    options: &[(ObjectId, Vec<Entity>)],
    reqs: &[AttackRequirement],
    max: u32,
) {
    if !recording() {
        return;
    }
    // Nothing to compare without a creature of an attacking player.
    let players = crate::combat::attacking_players(g);
    if !g
        .permanents()
        .any(|o| o.is_creature() && players.contains(&o.controller))
    {
        with_rec(|r| r.pending_attack = None);
        return;
    }
    let state = export_state(g);
    let n = with_rec(|r| r.random).unwrap_or(0);
    let mut random = Vec::new();
    if state.is_ok() {
        let ap = g.turn.active;
        let mine: Vec<ObjectId> = g
            .permanents()
            .filter(|o| {
                o.is_creature() && crate::combat::attacking_players(g).contains(&o.controller)
            })
            .map(|o| o.id)
            .collect();
        let mut targets = crate::combat::attack_targets(g);
        for p in g.players_in_game() {
            if p != ap && !targets.contains(&Entity::Player(p)) {
                targets.push(Entity::Player(p));
            }
        }
        let mut tries: Vec<Vec<(ObjectId, Entity)>> = vec![vec![]];
        with_rec(|r| {
            for i in 0..n {
                let mut d = Vec::new();
                // Half from the engine's options (mostly legal), half from anything.
                if i % 2 == 0 {
                    for (c, ts) in options {
                        if r.chance(0.5) && !ts.is_empty() {
                            d.push((*c, ts[r.pick(ts.len())]));
                        }
                    }
                } else {
                    for c in &mine {
                        if r.chance(0.4) && !targets.is_empty() {
                            d.push((*c, targets[r.pick(targets.len())]));
                        }
                    }
                }
                tries.push(d);
            }
        });
        for d in tries {
            let legal = crate::combat::attack_declaration_legal_with(g, options, &d, reqs, max);
            random.push(json!({ "decl": attack_decl(&d, &[]), "engine_legal": legal }));
        }
    }
    let rec = match state {
        Ok(s) => json!({
            "kind": "attack",
            "state": s,
            "engine_max": max,
            "engine_requirements": reqs.len(),
            "random": random,
        }),
        Err(r) => skip_record(g, "attack", r),
    };
    with_rec(|r| {
        r.entered.clear();
        r.pending_attack = Some(rec);
    });
}

/// Once attackers are declared: the declaration the engine made, with its bands.
pub(crate) fn attack_done(g: &Game) {
    if !recording() {
        return;
    }
    let Some(c) = &g.combat else { return };
    let decl = c.declared_attackers.clone();
    let mut bands: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for ai in &c.attackers {
        if let Some(b) = ai.band {
            bands.entry(b).or_default().push(oid(ai.id));
        }
    }
    let bands: Vec<Vec<u32>> = bands.into_values().collect();
    let entered: Vec<(u32, (u32, Option<u32>))> = c
        .attackers
        .iter()
        .map(|ai| {
            let tc = match ai.target {
                Some(Entity::Object(t)) => Some(pid(g.obj(t).controller)),
                _ => None,
            };
            (oid(ai.id), (pid(g.obj(ai.id).controller), tc))
        })
        .collect();
    with_rec(|r| {
        r.entered.extend(entered);
        if let Some(mut rec) = r.pending_attack.take() {
            if rec.get("skip").is_none() {
                rec["declared"] = attack_decl(&decl, &bands);
            }
            r.records.push(rec);
        }
    });
}

fn block_decl(player: Option<PlayerId>, decl: &[(ObjectId, ObjectId)]) -> J {
    let mut by: Vec<(ObjectId, Vec<u32>)> = Vec::new();
    for (b, a) in decl {
        match by.iter_mut().find(|(x, _)| x == b) {
            Some((_, v)) => v.push(oid(*a)),
            None => by.push((*b, vec![oid(*a)])),
        }
    }
    let mut m = Map::new();
    if let Some(p) = player {
        m.insert("player".into(), json!(pid(p)));
    }
    m.insert(
        "blockers".into(),
        json!(by
            .into_iter()
            .map(|(b, v)| json!({ "creature": oid(b), "attackers": v }))
            .collect::<Vec<_>>()),
    );
    J::Object(m)
}

/// As a player (or team) is about to declare blockers (CR 509.1): the state and combat,
/// and random declarations with the engine's verdict on each. Returns the record, to be
/// completed by [`blocks_done`].
pub(crate) fn block_begins(
    g: &Game,
    group: &[PlayerId],
    options: &[(ObjectId, Vec<ObjectId>)],
    reqs: &[BlockRequirement],
    max: u32,
) -> Option<J> {
    if !recording() {
        return None;
    }
    let player = (group.len() == 1).then(|| group[0]);
    let state = export_state(g);
    let state = match state {
        Ok(s) => s,
        Err(r) => return Some(skip_record(g, "block", r)),
    };
    let n = with_rec(|r| r.random).unwrap_or(0);
    let mine: Vec<ObjectId> = g
        .permanents()
        .filter(|o| o.is_creature() && group.contains(&o.controller))
        .map(|o| o.id)
        .collect();
    let attackers = g.attackers();
    let mut tries: Vec<Vec<(ObjectId, ObjectId)>> = vec![vec![]];
    with_rec(|r| {
        for i in 0..n {
            let mut d = Vec::new();
            if i % 2 == 0 {
                for (b, atts) in options {
                    if r.chance(0.5) && !atts.is_empty() {
                        d.push((*b, atts[r.pick(atts.len())]));
                        if atts.len() > 1 && r.chance(0.2) {
                            let a = atts[r.pick(atts.len())];
                            if !d.contains(&(*b, a)) {
                                d.push((*b, a));
                            }
                        }
                    }
                }
            } else {
                for b in &mine {
                    if r.chance(0.4) && !attackers.is_empty() {
                        d.push((*b, attackers[r.pick(attackers.len())]));
                    }
                }
            }
            tries.push(d);
        }
    });
    let random: Vec<J> = tries
        .iter()
        .map(|d| {
            let legal = crate::combat::block_declaration_legal_with(g, options, d, reqs, max);
            json!({ "decl": block_decl(player, d), "engine_legal": legal })
        })
        .collect();
    Some(json!({
        "kind": "block",
        "state": state,
        "combat": export_combat(g),
        "player": player.map(pid),
        "engine_max": max,
        "engine_requirements": reqs.len(),
        "random": random,
    }))
}

/// Once the blockers of [`block_begins`] are chosen (and their costs paid).
pub(crate) fn blocks_done(g: &Game, rec: Option<J>, blocks: &[(ObjectId, ObjectId)]) {
    let Some(mut rec) = rec else { return };
    let player = rec["player"].as_u64().map(|p| PlayerId(p as u8));
    if rec.get("skip").is_none() {
        rec["declared"] = block_decl(player, blocks);
    }
    let entered: Vec<(u32, u32)> = blocks
        .iter()
        .map(|(b, _)| (oid(*b), pid(g.obj(*b).controller)))
        .collect();
    with_rec(|r| {
        for (b, p) in entered {
            r.entered.insert(b, (p, None));
        }
        r.records.push(rec);
    });
}

/// As a combat damage step begins, once the creatures that assign damage are known
/// (CR 510.1).
pub(crate) fn damage_begins(g: &Game, first_strike_step: bool, deals: &[ObjectId]) {
    if !recording() {
        return;
    }
    let Some(c) = &g.combat else { return };
    let step = if first_strike_step {
        json!("first_strike")
    } else if c.first_strike_step {
        json!({ "second": { "had_first_strike": c.first_strikers.iter().map(|x| oid(*x)).collect::<Vec<_>>() } })
    } else {
        json!("only")
    };
    let rec = match export_state(g) {
        Ok(s) => json!({
            "kind": "damage",
            "state": s,
            "combat": export_combat(g),
            "step": step,
            "shared_life": crate::life_totals::shares_team_life(g),
            "before": results(g),
            "engine_deals": deals
                .iter()
                .filter(|d| g.is_live(**d) && g.obj(**d).zone == Zone::Battlefield)
                .map(|d| oid(*d))
                .collect::<Vec<_>>(),
        }),
        Err(r) => {
            let mut j = skip_record(g, "damage", r);
            j["step"] = step;
            j
        }
    };
    with_rec(|r| {
        r.offers.clear();
        r.context = None;
        r.pending_damage = Some(rec);
    });
}

/// As the engine is about to assign the combat damage of a creature (CR 510.1): the damage
/// `assigned` so far in the step (counted for trample's lethal damage and the attacked
/// planeswalker's loyalty, CR 702.19b–c), the attackers that assign after it (`later`,
/// whose damage to shared blockers an answer may count on, checked once all is assigned,
/// CR 510.1e), and whether it's the second pass after such an answer failed that check
/// (`retry`, which counts only the damage already assigned).
pub(crate) fn assigning(assigned: &[(ObjectId, Entity, u32)], later: &[ObjectId], retry: bool) {
    if !recording() {
        return;
    }
    let prior: Vec<J> = assigned
        .iter()
        .filter(|(_, _, n)| *n > 0)
        .map(|(s, t, n)| json!([oid(*s), target(*t), n]))
        .collect();
    let c = json!({
        "prior": prior,
        "later": later.iter().map(|x| oid(*x)).collect::<Vec<_>>(),
        "retry": retry,
    });
    with_rec(|r| r.context = Some(c));
}

/// A damage assignment decision the engine offers (CR 510.1): one creature's damage among
/// `recipients`; `accepts` says which answers the engine takes, `strict` those it takes
/// without counting on damage from the creatures assigning after it.
pub(crate) fn offer(
    g: &Game,
    creature: ObjectId,
    chooser: PlayerId,
    amount: u32,
    recipients: &[Entity],
    accepts: &dyn Fn(&[i64]) -> bool,
    strict: &dyn Fn(&[i64]) -> bool,
) {
    if !recording() {
        return;
    }
    let _ = g;
    let n = recipients.len();
    // Every composition of `amount` into `n` parts, if there aren't too many.
    let mut count: f64 = 1.0;
    for i in 1..n {
        count = count * (amount as f64 + i as f64) / i as f64;
    }
    let enumerate = |accepts: &dyn Fn(&[i64]) -> bool| -> J {
        if n == 0 || count > OFFER_CAP as f64 {
            return J::Null;
        }
        let mut out = Vec::new();
        let mut v = vec![0i64; n];
        fn rec(
            i: usize,
            left: i64,
            v: &mut Vec<i64>,
            out: &mut Vec<J>,
            f: &dyn Fn(&[i64]) -> bool,
        ) {
            if i + 1 == v.len() {
                v[i] = left;
                if f(v) {
                    out.push(json!(v.clone()));
                }
                return;
            }
            for x in 0..=left {
                v[i] = x;
                rec(i + 1, left - x, v, out, f);
            }
        }
        rec(0, amount as i64, &mut v, &mut out, accepts);
        J::Array(out)
    };
    let accepted = enumerate(accepts);
    let accepted_strict = enumerate(strict);
    with_rec(|r| {
        let mut o = json!({
            "creature": oid(creature),
            "chooser": pid(chooser),
            "amount": amount,
            "recipients": recipients.iter().map(|e| target(*e)).collect::<Vec<_>>(),
            "accepted": accepted,
        });
        if accepted_strict != o["accepted"] {
            o["accepted_strict"] = accepted_strict;
        }
        if let Some(c) = &r.context {
            o["context"] = c.clone();
        }
        r.offers.push(o)
    });
}

/// What the results of damage change (CR 120.3): life, poison, marked damage, loyalty,
/// defense and -1/-1 counters.
fn results(g: &Game) -> J {
    json!({
        "players": g.players.iter().map(|p| json!({
            "id": pid(p.id),
            "life": p.life,
            "poison": p.counters.get(counters::POISON).copied().unwrap_or(0),
        })).collect::<Vec<_>>(),
        "permanents": g.permanents().map(|o| json!({
            "id": oid(o.id),
            "damage": o.damage,
            "deathtouch_damage": o.deathtouch_damage,
            "loyalty": o.loyalty(),
            "defense": o.defense(),
            "minus_counters": o.counter(counters::MINUS1),
        })).collect::<Vec<_>>(),
    })
}

/// Whether a replacement or prevention effect could change the damage of `assigned` or
/// its results (CR 120.3, 614, 615): a damage event, and the results that damage can have
/// here: the life loss of a player dealt damage, poison counters from a source with infect
/// or toxic, -1/-1 counters from one with infect or wither, and the life a source with
/// lifelink gains. The harness then doesn't compare results. Effects on results that can't
/// arise from this damage (a life gain replacement with no lifelink source, "you can't get
/// poison counters" with no infect or toxic source) don't count.
pub(crate) fn results_replaceable(g: &Game, assigned: &[(ObjectId, Entity, u32)]) -> bool {
    use crate::replacement::ReplEvent;
    if !recording() {
        return false;
    }
    let assigned: Vec<&(ObjectId, Entity, u32)> =
        assigned.iter().filter(|(_, _, n)| *n > 0).collect();
    // Rules that change results without being replacement effects: Deification's loyalty
    // floor, "damage is dealt as though its source had infect", counters that can't be
    // removed.
    let rules = crate::game_rules::active(g).any(|r| {
        matches!(
            r.rule,
            GameRule::DamageAsThoughInfect(_)
                | GameRule::CountersCantBeRemoved { .. }
                | GameRule::DamageLeavesOneLoyalty(_)
        )
    });
    if rules {
        return true;
    }
    let lifelink = |s: ObjectId| g.obj(s).has_keyword(KeywordKind::Lifelink);
    let poisons = |s: ObjectId| {
        let o = g.obj(s);
        o.has_keyword(KeywordKind::Infect) || o.has_keyword(KeywordKind::Toxic)
    };
    let counters_on_creatures = |s: ObjectId| {
        let o = g.obj(s);
        o.has_keyword(KeywordKind::Infect) || crate::kw::wither::deals_damage_with_wither(g, o)
    };
    // Player effects on those results: "your life total can't change" (or "can't lose
    // life") for a player dealt damage, "can't gain life" for a lifelink source's
    // controller, "you can't get poison counters" for a player an infect or toxic source
    // damages.
    let cant_get_poison = |p: PlayerId| {
        g.player(p).has_mod(|m| {
            matches!(m, PlayerModification::Custom(n)
                if n == crate::multiplayer::two_headed::CANT_GET_POISON)
        })
    };
    let players = assigned.iter().any(|(s, t, _)| {
        let damaged = match t {
            Entity::Player(p) => g.cant_lose_life(*p) || (poisons(*s) && cant_get_poison(*p)),
            Entity::Object(_) => false,
        };
        damaged || (lifelink(*s) && g.cant_gain_life(g.obj(*s).controller))
    });
    if players {
        return true;
    }
    let add_counters =
        |target: Entity, kind: &str, n: u32, source: ObjectId| ReplEvent::AddCounters {
            target,
            kind: kind.into(),
            n,
            source: Some(source),
            by: Some(g.obj(source).controller),
            origin: crate::events::CounterOrigin::Damage,
        };
    assigned.iter().any(|(s, t, n)| {
        let mut evs = vec![ReplEvent::Damage {
            source: *s,
            target: *t,
            amount: *n,
            combat: true,
        }];
        match t {
            Entity::Player(p) => {
                evs.push(ReplEvent::LoseLife {
                    player: *p,
                    amount: *n,
                    from_damage: true,
                });
                if poisons(*s) {
                    evs.push(add_counters(*t, counters::POISON, *n, *s));
                }
            }
            Entity::Object(_) => {
                if counters_on_creatures(*s) {
                    evs.push(add_counters(*t, counters::MINUS1, *n, *s));
                }
            }
        }
        if lifelink(*s) {
            evs.push(ReplEvent::GainLife {
                player: g.obj(*s).controller,
                amount: *n,
            });
        }
        evs.iter().any(|e| g.has_replacement_for(e))
    })
}

/// The damage of a combat damage step is assigned (`assigned`, CR 510.1) and dealt:
/// `first_event` is where this step's events start in `g.events`.
pub(crate) fn damage_done(
    g: &Game,
    assigned: &[(ObjectId, Entity, u32)],
    modified: bool,
    replaceable: bool,
    first_event: usize,
) {
    if !recording() {
        return;
    }
    let assigned: Vec<J> = assigned
        .iter()
        .filter(|(_, _, n)| *n > 0)
        .map(|(s, t, n)| json!([oid(*s), target(*t), n]))
        .collect();
    let mut dealt = Vec::new();
    let mut prevented = false;
    let mut gained = Vec::new();
    let events_known = g.events.len() >= first_event;
    if events_known {
        for e in &g.events[first_event..] {
            match e {
                crate::events::Event::Damage {
                    source,
                    target: t,
                    amount,
                    combat: true,
                } => dealt.push(json!([oid(*source), target(*t), amount])),
                crate::events::Event::DamagePrevented { .. } => prevented = true,
                crate::events::Event::LifeGained { player, amount } => {
                    gained.push(json!([pid(*player), amount]))
                }
                _ => {}
            }
        }
    }
    let after = results(g);
    with_rec(|r| {
        let Some(mut rec) = r.pending_damage.take() else {
            return;
        };
        if rec.get("skip").is_none() {
            rec["assigned"] = J::Array(assigned);
            rec["assignment_modified"] = json!(modified);
            rec["offers"] = J::Array(std::mem::take(&mut r.offers));
            if events_known {
                rec["dealt"] = J::Array(dealt);
                rec["life_gained"] = J::Array(gained);
            }
            rec["prevented"] = json!(prevented);
            rec["replaceable"] = json!(replaceable);
            rec["after"] = after;
        }
        r.records.push(rec);
    });
}

// ---------------------------------------------------------------------------
// Test snapshots
// ---------------------------------------------------------------------------

/// With `MTG_COMBAT_SNAPSHOT=<dir>` set, writes the combat records of a finished
/// [`crate::testing::TestGame`] (one JSON line each, with the test's name) to a file of
/// its own per process in that directory. Does nothing otherwise.
pub fn snapshot_test_game(_g: &mut Game) {
    let Some(dir) = snapshot_dir() else {
        return;
    };
    let from_env = REC.with(|r| r.borrow().as_ref().is_some_and(|x| x.from_env));
    if !from_env {
        return;
    }
    let records = take();
    if records.is_empty() || std::thread::panicking() {
        return;
    }
    let test = std::thread::current()
        .name()
        .unwrap_or("unnamed")
        .to_string();
    for (i, mut r) in records.into_iter().enumerate() {
        r["test"] = json!(test);
        r["index"] = json!(i);
        write_line(dir, &r);
    }
}

fn write_line(dir: &std::path::Path, line: &J) {
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let f = FILE.get_or_init(|| {
        std::fs::create_dir_all(dir).ok()?;
        let path = dir.join(format!("combat-{}.jsonl", std::process::id()));
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
    if let Some(f) = f {
        if let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{line}");
        }
    }
}
