//! cards7-combat: combat and effects on players (`oracle/patterns/combat_7.rs`), each card
//! played. Teferi's Reproach's rulings are in `tests/rulings/teferis_reproach.rs`, neutral
//! wordings of the grammar in `combat_7_wordings.rs`, further situations in
//! `combat_7_review.rs`.

use super::combat2_common::{attacks_now, controller, declare, legal_attack};
use super::libraries_7::{activate, asked, casts};
use super::structure_seed_common::supported;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;

pub fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

pub fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

pub fn phased_out(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).phased_out
}

/// `p` gains control of `id` for good.
pub fn give(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    use mtg_engine::ability::{Duration, Effect, PlayerRef, Sel};
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    ctx.targets = vec![vec![ob(t.g.current(id))]];
    t.g.exec(
        &Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &mut ctx,
    );
    t.g.recompute();
    t.settle();
}

pub fn phase_out(t: &mut TestGame, id: ObjectId) {
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![id]);
    t.g.recompute();
    t.settle();
}

pub fn destroy(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.destroy(id, None);
    t.settle();
}

fn exile_now(t: &mut TestGame, id: ObjectId) {
    use mtg_engine::ability::{Effect, Sel};
    let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
    ctx.targets = vec![vec![ob(t.g.current(id))]];
    t.g.exec(
        &Effect::Exile {
            what: Sel::Target(0),
            face_down: false,
            link: false,
        },
        &mut ctx,
    );
    t.settle();
}

/// Runs the game until a player has priority in a step that isn't part of combat.
fn after_combat(t: &mut TestGame) -> Step {
    let ok = t.g.run_until(1000, |g| {
        !g.turn.step.is_combat() && g.turn.stage == Stage::Priority
    });
    assert!(ok);
    t.g.turn.step
}

// --- Balefang the Unslayable ---------------------------------------------------------

/// P0's Balefang enters with P1 as the target: P1's Baneslayer Angel tokens.
pub fn balefang(t: &mut TestGame) -> (ObjectId, Vec<ObjectId>) {
    supported("Balefang the Unslayable");
    t.answer_targets(P0, &[pl(P1)]);
    let b = t.enter(P0, "Balefang the Unslayable");
    t.resolve_all();
    (b, t.named_on_battlefield("Baneslayer Angel"))
}

#[test]
fn balefang_gives_an_opponent_a_tapped_baneslayer_angel_goaded_for_good() {
    cr!("111.11", "701.15a", "701.15b", "611.2a", "508.1d");
    release_note!("Balefang the Unslayable", "be25518f");
    let mut t = TestGame::new(3);
    let (b, angels) = balefang(&mut t);
    let [angel] = angels[..] else {
        panic!("{angels:?}")
    };
    // The Oracle card's characteristics (CR 111.11), created tapped under P1's control.
    let o = t.obj_now(angel);
    assert!(o.is_token() && o.tapped);
    assert_eq!((o.controller, o.owner), (P1, P1));
    assert_eq!(t.pt(angel), (5, 5));
    assert_eq!(o.chars.mana_cost.as_ref().unwrap().mana_value(), 5);
    assert!(o.chars.has_subtype("Angel"));
    for k in [
        KeywordKind::Flying,
        KeywordKind::FirstStrike,
        KeywordKind::Lifelink,
        KeywordKind::Protection,
    ] {
        assert!(o.has_keyword(k), "{k:?}");
    }
    // P0 goaded it (not P1, who created it), and not Balefang.
    assert_eq!(t.g.goaders(angel), vec![P0]);
    assert!(t.g.goaders(b).is_empty());
    // It must attack P2, on this turn of P1's and later ones, with Balefang gone too.
    for _ in 0..2 {
        t.advance_to(P1, Step::BeginningOfCombat);
        assert_eq!(t.g.goaders(angel), vec![P0]);
        assert!(!legal_attack(&mut t, &[]));
        assert!(!legal_attack(&mut t, &[(angel, pl(P0))]));
        assert!(legal_attack(&mut t, &[(angel, pl(P2))]));
        if t.on_battlefield(b) {
            destroy(&mut t, b);
        }
        t.advance_to(P2, Step::Upkeep);
    }
}

#[test]
fn balefangs_angel_with_only_the_goading_player_to_attack() {
    cr!("701.15b", "508.1d");
    release_note!("Balefang the Unslayable", "a39a0193");
    let mut t = TestGame::new(2);
    let karn = t.battlefield(P0, "Karn Liberated");
    let (_, angels) = balefang(&mut t);
    t.advance_to(P1, Step::BeginningOfCombat);
    // It can't attack another player, so P0 or their planeswalker, but it must attack.
    assert!(!legal_attack(&mut t, &[]));
    assert!(legal_attack(&mut t, &[(angels[0], pl(P0))]));
    assert!(legal_attack(&mut t, &[(angels[0], ob(karn))]));
}

#[test]
fn balefang_leaving_first_and_several_tokens() {
    cr!("113.7a", "701.15a", "614.1a");
    // P1's Doubling Season makes two Angels, both goaded. Balefang is gone as its ability
    // resolves.
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Doubling Season");
    t.answer_targets(P0, &[pl(P1)]);
    let b = t.enter(P0, "Balefang the Unslayable");
    t.settle();
    destroy(&mut t, b);
    t.resolve_all();
    let angels = t.named_on_battlefield("Baneslayer Angel");
    assert_eq!(angels.len(), 2);
    for a in &angels {
        assert_eq!(t.g.goaders(*a), vec![P0]);
    }
    // P2 takes one: it's still goaded by P0, and P2 must attack P1 with it.
    give(&mut t, angels[0], P2);
    t.advance_to(P2, Step::BeginningOfCombat);
    assert!(!legal_attack(&mut t, &[]));
    assert!(!legal_attack(&mut t, &[(angels[0], pl(P0))]));
    assert!(legal_attack(&mut t, &[(angels[0], pl(P1))]));
}

#[test]
fn balefang_stops_everyones_life_gain() {
    cr!("119.7", "702.15b", "702.16e");
    let mut t = TestGame::new(3);
    let (b, angels) = balefang(&mut t);
    t.g.gain_life(P0, 3);
    t.g.gain_life(P2, 3);
    t.g.deal_damage(angels[0], pl(P2), 5, false);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 20, 15));
    // Protection from Angels, and the Angel's protection from Dragons.
    t.g.deal_damage(angels[0], ob(b), 5, false);
    t.g.deal_damage(b, ob(angels[0]), 5, false);
    assert_eq!((t.obj_now(b).damage, t.obj_now(angels[0]).damage), (0, 0));
}

// --- Kang, Suspicious Captain --------------------------------------------------------

/// P0's Kang enters with `target` as the target; its ability is on the stack.
pub fn kang(t: &mut TestGame, target: ObjectId) -> ObjectId {
    supported("Kang, Suspicious Captain");
    t.answer_targets(P0, &[ob(target)]);
    let k = t.enter(P0, "Kang, Suspicious Captain");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    k
}

#[test]
fn kang_goads_itself_and_a_creature_while_you_control_kang() {
    cr!("701.15a", "701.15b", "611.2b", "508.1d");
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let k = kang(&mut t, bears);
    t.resolve_all();
    assert_eq!(t.g.goaders(k), vec![P0]);
    assert_eq!(t.g.goaders(bears), vec![P0]);
    // P1 must attack P2 with the Bears. Then "whenever one or more goaded creatures attack"
    // puts one +1/+1 counter on a creature P0 controls.
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(!legal_attack(&mut t, &[]));
    assert!(!legal_attack(&mut t, &[(bears, pl(P0))]));
    t.answer_targets(P0, &[ob(k)]);
    declare(&mut t, P1, &[(bears, pl(P2))]);
    t.resolve_all();
    assert_eq!(t.counters(k, "+1/+1"), 1);
    // Still so on P0's next turn: Kang has to attack (anyone but P0).
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(t.g.goaders(k), vec![P0]);
    assert_eq!(t.g.goaders(bears), vec![P0]);
    assert!(!legal_attack(&mut t, &[]));
    assert!(legal_attack(&mut t, &[(k, pl(P1))]));
    assert!(legal_attack(&mut t, &[(k, pl(P2))]));
    // Another player controlling the Bears doesn't end it.
    give(&mut t, bears, P2);
    assert_eq!(t.g.goaders(bears), vec![P0]);
    // Kang leaving does.
    destroy(&mut t, k);
    assert!(t.g.goaders(bears).is_empty());
}

#[test]
fn kangs_goad_ends_for_good_once_you_dont_control_kang() {
    cr!("611.2b", "702.26f", "701.15a");
    // P1 takes Kang and P0 takes it back; and Kang phases out and in.
    for phase in [false, true] {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let k = kang(&mut t, bears);
        t.resolve_all();
        if phase {
            phase_out(&mut t, k);
        } else {
            give(&mut t, k, P1);
        }
        assert!(t.g.goaders(bears).is_empty());
        if phase {
            t.advance_to(P0, Step::Upkeep);
            assert!(!phased_out(&t, k));
        } else {
            give(&mut t, k, P0);
        }
        assert!(t.g.goaders(k).is_empty(), "phase: {phase}");
        assert!(t.g.goaders(bears).is_empty(), "phase: {phase}");
    }
}

#[test]
fn kang_goads_nothing_if_it_or_the_target_is_gone_first() {
    cr!("611.2b", "608.2b");
    // Kang destroyed, or taken by P1, in response: the duration never starts.
    for steal in [false, true] {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let k = kang(&mut t, bears);
        if steal {
            give(&mut t, k, P1);
        } else {
            destroy(&mut t, k);
        }
        t.resolve_all();
        assert!(t.g.goaders(bears).is_empty());
        if steal {
            assert!(t.g.goaders(k).is_empty());
            give(&mut t, k, P0);
            assert!(t.g.goaders(bears).is_empty() && t.g.goaders(k).is_empty());
        }
    }
    // The target gone: the ability doesn't resolve, and Kang isn't goaded either.
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let k = kang(&mut t, bears);
    destroy(&mut t, bears);
    t.resolve_all();
    assert!(t.g.goaders(k).is_empty());
}

// --- Tuvok, Chief Tactical Officer ---------------------------------------------------

/// P1 attacks with creatures; P0 casts Tuvok with flash, choosing `targets`. Its enters
/// ability (if it triggered) is on the stack.
pub fn tuvok(t: &mut TestGame, attack: &[(ObjectId, Entity)], targets: &[ObjectId]) {
    tuvok_at(t, P1, attack, targets);
}

/// The same with `p` attacking.
fn tuvok_at(t: &mut TestGame, p: PlayerId, attack: &[(ObjectId, Entity)], targets: &[ObjectId]) {
    supported("Tuvok, Chief Tactical Officer");
    declare(t, p, attack);
    casts(t, P0, "Tuvok, Chief Tactical Officer", None);
    t.answer_targets(P0, &targets.iter().map(|o| ob(*o)).collect::<Vec<_>>());
    t.resolve();
}

#[test]
fn tuvok_redirects_each_of_two_attackers() {
    cr!("508.7", "508.7a", "508.7b", "508.7c");
    ruling!(
        "Tuvok, Chief Tactical Officer",
        "Reselecting which player or permanent a creature is attacking doesn't cause \"whenever this creature attacks\" abilities to trigger."
    );
    ruling!(
        "Tuvok, Chief Tactical Officer",
        "Reselecting which player or permanent a creature is attacking ignores all requirements, restrictions, and costs associated with attacking."
    );
    ruling!(
        "Tuvok, Chief Tactical Officer",
        "If you reselect which player or permanent an attacking creature is attacking, that creature is still considered to have attacked the player or permanent as declared, but it is now attacking the new player or permanent."
    );
    // P1 attacks P0 with a Hill Giant, a Grizzly Bears and an Accorder Paladin (battle cry:
    // "whenever this creature attacks"). P2 has a planeswalker and a Ghostly Prison.
    let mut t = TestGame::new(4);
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let paladin = t.battlefield(P1, "Accorder Paladin");
    let karn = t.battlefield(P2, "Karn Liberated");
    t.battlefield(P2, "Ghostly Prison");
    declare(
        &mut t,
        P1,
        &[(giant, pl(P0)), (bears, pl(P0)), (paladin, pl(P0))],
    );
    t.resolve_all();
    assert_eq!(t.pt(giant), (4, 3), "battle cry");
    casts(&mut t, P0, "Tuvok, Chief Tactical Officer", None);
    t.answer_targets(P0, &[ob(giant), ob(bears)]);
    t.answer_choose(P0, &[ob(karn)]);
    t.answer_choose(P0, &[pl(P2)]);
    t.resolve_all();
    assert_eq!(
        attacks_now(&t),
        vec![(giant, ob(karn)), (bears, pl(P2)), (paladin, pl(P0))]
    );
    assert_eq!(t.pt(giant), (4, 3), "no second battle cry");
    // P1 still attacked only P0.
    use mtg_engine::combat::player_has_attacked;
    assert!(player_has_attacked(&t.g, P1, P0) && !player_has_attacked(&t.g, P1, P2));
    // P1 itself was never an option.
    for (p, d) in t.asked() {
        if let Decision::ChooseEntities { candidates, .. } = d {
            assert!(p != P0 || !candidates.contains(&pl(P1)));
        }
    }
    let loyalty = t.counters(karn, "loyalty");
    t.advance_to(P1, Step::EndOfCombat);
    assert_eq!(t.counters(karn, "loyalty"), loyalty - 4);
    assert_eq!((t.life(P0), t.life(P2)), (20 - 3, 20 - 3));
}

#[test]
fn tuvok_may_redirect_one_and_leave_the_other() {
    cr!("508.7", "608.2b", "115.1");
    // "You may" for each of them.
    let mut t = TestGame::new(3);
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let attack = [(giant, pl(P0)), (bears, pl(P0))];
    tuvok(&mut t, &attack, &[giant, bears]);
    t.answer_choose(P0, &[]);
    t.answer_choose(P0, &[pl(P2)]);
    t.resolve_all();
    assert_eq!(attacks_now(&t), vec![(giant, pl(P0)), (bears, pl(P2))]);
    // With one target gone, the other can still be redirected.
    let mut t = TestGame::new(3);
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let attack = [(giant, pl(P0)), (bears, pl(P0))];
    tuvok(&mut t, &attack, &[giant, bears]);
    destroy(&mut t, giant);
    t.answer_choose(P0, &[pl(P2)]);
    t.resolve_all();
    assert_eq!(attacks_now(&t), vec![(bears, pl(P2))]);
    // With no targets, nothing changes.
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    tuvok(&mut t, &[(bears, pl(P0))], &[]);
    t.resolve_all();
    assert_eq!(attacks_now(&t), vec![(bears, pl(P0))]);
}

#[test]
fn tuvok_after_a_trigger_that_targets_the_old_defending_players_creature() {
    cr!("508.5", "508.7", "608.2b");
    ruling!(
        "Tuvok, Chief Tactical Officer",
        "If an ability targets something controlled by the \"defending player\" of an attacking creature and the defending player for that creature changes before that ability resolves, the ability won't resolve because its target has become illegal."
    );
    // P1's Master of Diversion ("Whenever this creature attacks, tap target creature
    // defending player controls.") attacks P0, targeting P0's Grizzly Bears.
    supported("Master of Diversion");
    for redirect in [false, true] {
        let mut t = TestGame::new(3);
        let master = t.battlefield(P1, "Master of Diversion");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P1, &[ob(bears)]);
        declare(&mut t, P1, &[(master, pl(P0))]);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        casts(&mut t, P0, "Tuvok, Chief Tactical Officer", None);
        t.answer_targets(P0, &[ob(master)]);
        t.answer_choose(P0, &if redirect { vec![pl(P2)] } else { vec![] });
        t.resolve_all();
        let now = if redirect { P2 } else { P0 };
        assert_eq!(attacks_now(&t), vec![(master, pl(now))]);
        assert_eq!(t.obj_now(bears).tapped, !redirect);
    }
}

#[test]
fn tuvok_offers_only_the_attackers_opponents_and_what_is_theirs() {
    cr!("508.7c", "805.10a", "310.9b");
    // Two-Headed Giant: P0 and P1 against P2 and P3. P2's creature attacks P0, who flashes in
    // Tuvok. The attacking team's players and planeswalkers aren't options, nor a battle P3
    // protects; P1, P1's planeswalker and a battle P1 protects are.
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    let bears = t.battlefield(P2, "Grizzly Bears");
    let karn = t.battlefield(P1, "Karn Liberated");
    let theirs = t.battlefield(P3, "Karn Liberated");
    let ours = t.battlefield(P2, "Invasion of Zendikar");
    let enemy = t.battlefield(P0, "Invasion of Zendikar");
    t.g.objects[ours.0 as usize].choices.player = Some(P1);
    t.g.objects[enemy.0 as usize].choices.player = Some(P3);
    for x in [ours, enemy] {
        t.g.add_counters(ob(x), "defense", 3, None);
    }
    t.g.recompute();
    tuvok_at(&mut t, P2, &[(bears, pl(P0))], &[bears]);
    let from = t.asked().len();
    t.answer_choose(P0, &[ob(ours)]);
    t.resolve_all();
    let offered = t.asked()[from..]
        .iter()
        .find_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .expect("a choice");
    for x in [pl(P1), ob(karn), ob(ours)] {
        assert!(offered.contains(&x), "{x:?} in {offered:?}");
    }
    for x in [pl(P2), pl(P3), ob(theirs), ob(enemy)] {
        assert!(!offered.contains(&x), "{x:?} in {offered:?}");
    }
    assert_eq!(attacks_now(&t), vec![(bears, ob(ours))]);
}

#[test]
fn tuvok_outside_the_declare_attackers_step_doesnt_trigger() {
    cr!("603.2", "508.7");
    supported("Tuvok, Chief Tactical Officer");
    let mut t = TestGame::new(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    declare(&mut t, P1, &[(bears, pl(P0))]);
    t.advance_to(P1, Step::DeclareBlockers);
    casts(&mut t, P0, "Tuvok, Chief Tactical Officer", None);
    t.resolve();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(attacks_now(&t), vec![(bears, pl(P0))]);
}

// --- T'Pring, Never Parted -----------------------------------------------------------

/// P0's T'Pring enters choosing `mine` and `theirs`; the ability is on the stack.
pub fn tpring(t: &mut TestGame, mine: ObjectId, theirs: ObjectId) -> ObjectId {
    supported("T'Pring, Never Parted");
    t.answer_targets(P0, &[ob(mine)]);
    t.answer_targets(P0, &[ob(theirs)]);
    let x = t.enter(P0, "T'Pring, Never Parted");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    x
}

#[test]
fn tpring_draws_for_each_creature_that_fought_and_died() {
    cr!("701.14a", "603.7a", "603.7c", "603.10a");
    // Both die in the fight: two cards.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    tpring(&mut t, a, b);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
    assert_eq!(t.hand_size(P0), 2);
    // One survives, and dies later in the turn, under P1's control and with T'Pring gone.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    let other = t.battlefield(P1, "Grizzly Bears");
    let x = tpring(&mut t, a, b);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    destroy(&mut t, x);
    destroy(&mut t, other);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1, "neither of them fought");
    give(&mut t, a, P1);
    destroy(&mut t, a);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.hand_size(P1), 0);
}

#[test]
fn tprings_fight_is_optional_and_needs_both_creatures() {
    cr!("701.14b", "608.2b", "608.2d");
    // P0 declines: nothing fought, so later deaths draw nothing.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    tpring(&mut t, a, b);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert!(t.on_battlefield(b));
    assert_eq!(t.obj_now(a).damage, 0);
    destroy(&mut t, a);
    destroy(&mut t, b);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0);
    // One of them gone, or no longer a legal target: no fight.
    for steal in [false, true] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, "Hill Giant");
        let b = t.battlefield(P1, "Grizzly Bears");
        tpring(&mut t, a, b);
        if steal {
            give(&mut t, b, P0);
        } else {
            destroy(&mut t, b);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.obj_now(a).damage, 0);
        assert_eq!(t.on_battlefield(b), steal);
        destroy(&mut t, a);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 0);
    }
}

#[test]
fn tpring_draws_only_this_turn_and_only_for_the_same_object() {
    cr!("603.7b", "400.7", "514.2");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Wall of Stone");
    let b = t.battlefield(P1, "Wall of Stone");
    tpring(&mut t, a, b);
    t.answer_yes(P0, true);
    t.resolve_all();
    // The first is blinked: a new object, which didn't fight.
    casts(&mut t, P0, "Cloudshift", Some(ob(a)));
    t.resolve_all();
    destroy(&mut t, a);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0);
    // The other dies next turn.
    t.advance_to(P1, Step::Upkeep);
    destroy(&mut t, b);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 0);
}

#[test]
fn tpring_isnt_the_creature_you_choose() {
    cr!("115.1", "603.3d");
    // With no other creature of P0's, the ability is removed from the stack.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grizzly Bears");
    t.enter(P0, "T'Pring, Never Parted");
    t.settle();
    assert_eq!(t.stack_len(), 0);
}

// --- Merciful Mandate ----------------------------------------------------------------

/// P1 attacks P0 with two creatures, one of which P0 blocks: P0 casts Merciful Mandate in
/// the declare blockers step, in response to a spell of P1's.
#[test]
fn merciful_mandate_ends_the_combat_phase_in_order() {
    cr!("725.2", "725.2b", "725.2c", "725.2d", "725.2e", "500.5a");
    ruling!(
        "Merciful Mandate",
        "Ending the combat phase this way means the following things happen in order: (1) All spells and abilities on the stack are exiled. This includes spells and abilities that can't be countered. (2) State-based actions are performed. No player gets priority, and no triggered abilities are put onto the stack. (3) The current phase and step ends. The game skips straight to the second main phase. As this happens, all attacking and blocking creatures are removed from combat and effects that last \"until end of combat\" expire."
    );
    ruling!(
        "Merciful Mandate",
        "If you choose to end the combat phase and it's not already the end of combat step, any \"at end of combat\" triggered abilities won't get the chance to trigger that combat because the end of combat step is skipped."
    );
    ruling!(
        "Merciful Mandate",
        "Though other spells and abilities that are exiled won't get a chance to resolve, they don't count as being countered."
    );
    supported("Merciful Mandate");
    // P1's Kjeldoran Frostbeast ("At end of combat, destroy all creatures blocking or blocked
    // by this creature.") and Murk Dwellers ("Whenever this creature attacks and isn't
    // blocked, it gets +2/+0 until end of combat.") attack; P0's Bears blocks the Frostbeast.
    let mut t = TestGame::new(2);
    let frostbeast = t.battlefield(P1, "Kjeldoran Frostbeast");
    let dwellers = t.battlefield(P1, "Murk Dwellers");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let tapped = t.battlefield(P0, "Savannah Lions");
    let theirs = t.battlefield(P1, "Hill Giant");
    let card = t.hand(P0, "Merciful Mandate");
    declare(&mut t, P1, &[(frostbeast, pl(P0)), (dwellers, pl(P0))]);
    super::combat2_common::declare_blocks(&mut t, P0, &[(bears, frostbeast)]);
    t.resolve_all();
    assert_eq!(t.pt(dwellers).0, 4);
    for x in [tapped, theirs] {
        t.g.objects[x.0 as usize].tapped = true;
    }
    // P1's Combust ("This spell can't be countered. Combust deals 5 damage to target white
    // or blue creature.") is exiled all the same, and that isn't being countered.
    super::libraries_7::rich(&mut t, P1);
    let combust = t.hand(P1, "Combust");
    t.cast(P1, combust).target(ob(tapped)).go();
    t.lands(P0, "Plains", 2);
    t.cast(P0, card).go();
    t.answer_yes(P0, true);
    t.g.resolve_top();
    assert!(t.g.stack.is_empty());
    assert!(t.in_exile("Combust") && t.in_exile("Merciful Mandate"));
    assert!(!t
        .g
        .turn_events
        .iter()
        .any(|e| matches!(e, Event::Countered { .. })));
    assert!(t.g.combat.is_none());
    assert_eq!(t.pt(dwellers).0, 2, "until end of combat");
    // P0's creatures untapped, not P1's.
    assert!(!t.obj_now(tapped).tapped && t.obj_now(theirs).tapped);
    assert_eq!(after_combat(&mut t), Step::PostcombatMain);
    assert_eq!(t.g.turn.active, P1);
    t.resolve_all();
    assert!(t.on_battlefield(bears), "no end of combat step");
    assert_eq!(t.life(P0), 20);
}

#[test]
fn abilities_that_trigger_while_merciful_mandate_ends_combat_wait_for_the_main_phase() {
    cr!("725.2a", "725.2c", "725.2f");
    ruling!(
        "Merciful Mandate",
        "If any triggered abilities trigger during this process, they're put onto the stack after the game skips to the appropriate phase or step."
    );
    supported("Hollowsage");
    // P0's Hollowsage ("Whenever this creature becomes untapped, you may have target player
    // discard a card.") untaps before the process: its ability ceases to exist. P0's Doomed
    // Traveler dies to the state-based actions checked in the process: its ability waits.
    let mut t = TestGame::new(2);
    let sage = t.battlefield(P0, "Hollowsage");
    let traveler = t.battlefield(P0, "Doomed Traveler");
    let bears = t.battlefield(P1, "Grizzly Bears");
    declare(&mut t, P1, &[(bears, pl(P0))]);
    t.g.objects[sage.0 as usize].tapped = true;
    casts(&mut t, P0, "Merciful Mandate", None);
    t.g.objects[traveler.0 as usize].damage = 1;
    t.answer_yes(P0, true);
    t.g.resolve_top();
    assert!(!t.obj_now(sage).tapped);
    assert!(t.in_graveyard(P0, "Doomed Traveler"));
    assert!(t.g.stack.is_empty());
    assert!(t.named_on_battlefield("Spirit Token").is_empty());
    assert_eq!(after_combat(&mut t), Step::PostcombatMain);
    t.settle();
    assert_eq!(t.stack_len(), 1, "only the Traveler's");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Spirit Token").len(), 1);
}

#[test]
fn merciful_mandate_with_the_second_main_phase_skipped() {
    cr!("725.2d", "505.1a", "614.10");
    ruling!(
        "Merciful Mandate",
        "In the rare case that the second main phase is skipped, the game skips to the end step of the ending phase. If that step is also skipped, the game skips straight to the turn's cleanup step. The cleanup step can't be skipped."
    );
    // P0's Fatespinner: "At the beginning of each opponent's upkeep, that player chooses draw
    // step, main phase, or combat phase. The player skips each instance of the chosen step or
    // phase this turn." P1 chooses "main phase".
    supported("Fatespinner");
    for skip_end in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Fatespinner");
        t.answer(P1, DecisionKind::Option, Answer::Index(1));
        t.g.turn.number = 2;
        t.set_step(P1, Step::Untap);
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        t.advance_to(P1, Step::BeginningOfCombat);
        if skip_end {
            let c = skips_end_steps();
            t.custom(P0, c, Zone::Battlefield);
        }
        casts(&mut t, P0, "Merciful Mandate", None);
        t.answer_yes(P0, true);
        t.resolve_all();
        // The steps in which a player gets priority in the rest of this turn (none does in
        // the cleanup step).
        let turn = t.g.turn.number;
        let mut steps = Vec::new();
        for _ in 0..200 {
            t.g.advance();
            if t.g.turn.number != turn {
                break;
            }
            if t.g.turn.stage == Stage::Priority && steps.last() != Some(&t.g.turn.step) {
                steps.push(t.g.turn.step);
            }
        }
        assert_eq!(t.g.turn.number, turn + 1);
        assert_eq!(t.g.turn.active, P0);
        let expected = if skip_end { vec![] } else { vec![Step::End] };
        assert_eq!(steps, expected, "skip_end: {skip_end}");
    }
}

/// "Players skip their end steps."
fn skips_end_steps() -> CardDef {
    use mtg_engine::ability::*;
    CardDef::custom(Characteristics {
        name: "Endless Dusk".into(),
        card_types: CardTypeSet::single(CardType::Enchantment),
        abilities: vec![AbilityDef::new(
            AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(
                ReplacementDef {
                    event: ReplacementEvent::SkipStep {
                        step: StepKind::End,
                        whose: PlayerRel::Any,
                    },
                    action: ReplacementAction::Prevent,
                    self_replacement: false,
                    optional: false,
                },
            ))),
            "Players skip their end steps.",
        )],
        ..Default::default()
    })
}

#[test]
fn merciful_mandate_outside_combat_or_declined_only_untaps() {
    cr!("725.2g", "608.2c", "608.2n");
    supported("Merciful Mandate");
    // In a main phase there's no choice.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.objects[giant.0 as usize].tapped = true;
    casts(&mut t, P0, "Merciful Mandate", None);
    let from = t.offered().len();
    t.resolve_all();
    assert_eq!(t.offered().len(), from, "nothing to choose");
    assert!(!t.obj_now(giant).tapped);
    assert!(t.in_graveyard(P0, "Merciful Mandate"));
    assert_eq!(t.g.turn.step, Step::PrecombatMain);
    // Declined in combat: the attack goes on.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    declare(&mut t, P1, &[(bears, pl(P0))]);
    casts(&mut t, P0, "Merciful Mandate", None);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Merciful Mandate"));
    t.advance_to(P1, Step::EndOfCombat);
    assert_eq!(t.life(P0), 18);
}

// --- Peace in Our Time ---------------------------------------------------------------

pub fn peace(t: &mut TestGame) -> ObjectId {
    supported("Peace in Our Time");
    t.battlefield(P0, "Peace in Our Time")
}

#[test]
fn peace_in_our_time_a_player_who_draws_cant_attack() {
    cr!("603.2b", "508.1c", "611.2c", "608.2c");
    let mut t = TestGame::new(3);
    let e = peace(&mut t);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.advance_to(P1, Step::BeginningOfCombat);
    let hand = t.hand_size(P1);
    t.answer_yes(P1, true);
    t.resolve_all();
    // P1 chose and drew; P0 put the counter.
    assert_eq!(
        asked(&t, P1, |d| matches!(d, Decision::YesNo { .. })),
        1,
        "that player's choice"
    );
    assert_eq!(t.hand_size(P1), hand + 1);
    assert_eq!(t.counters(e, "peace"), 1);
    assert!(!legal_attack(&mut t, &[(bears, pl(P0))]));
    // The rule is about P1, so it holds for a creature P1 gets later this turn (CR 611.2c),
    // whatever becomes of the enchantment, and not for a creature another player gets.
    let late = t.battlefield(P1, "Raging Goblin");
    destroy(&mut t, e);
    assert!(!legal_attack(&mut t, &[(late, pl(P0))]));
    assert!(legal_attack(&mut t, &[]));
    // P2's turn next: P2 (and later P1 again) may attack.
    let theirs = t.battlefield(P2, "Grizzly Bears");
    t.advance_to(P2, Step::BeginningOfCombat);
    assert!(legal_attack(&mut t, &[(theirs, pl(P0))]));
    t.advance_to(P1, Step::BeginningOfCombat);
    assert!(legal_attack(&mut t, &[(bears, pl(P0)), (late, pl(P2))]));
}

#[test]
fn peace_in_our_time_a_player_who_doesnt_draw_can_attack() {
    cr!("608.2c", "121.3", "608.2d");
    let mut t = TestGame::new(2);
    let e = peace(&mut t);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.counters(e, "peace"), 0);
    assert_eq!(t.hand_size(P0), 0);
    assert!(legal_attack(&mut t, &[(bears, pl(P1))]));
    // P0's Narset ("Each opponent can't draw more than one card each turn."): P1, who drew
    // in the draw step, can't draw, so they can't have done so.
    let mut t = TestGame::new(2);
    let e = peace(&mut t);
    t.battlefield(P0, "Narset, Parter of Veils");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.advance_to(P1, Step::PrecombatMain);
    let hand = t.hand_size(P1);
    assert_eq!(hand, 1);
    // (P0 drew on their own turn.)
    let before = t.counters(e, "peace");
    t.answer_yes(P1, true);
    t.advance_to(P1, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand);
    assert_eq!(t.counters(e, "peace"), before);
    assert!(legal_attack(&mut t, &[(bears, pl(P0))]));
}

#[test]
fn peace_in_our_time_checks_twelve_counters_twice() {
    cr!("603.4", "104.2b");
    ruling!(
        "Peace in Our Time",
        "Peace in Our Time's last ability will check as your upkeep starts to see if Peace in Our Time has twelve or more peace counters on it. If it doesn't, the ability won't trigger at all. If it does trigger, the ability will check again as it tries to resolve. If Peace in Our Time doesn't have twelve or more peace counters on it at that time, the ability won't resolve and none of its effects will happen."
    );
    for (n, triggers) in [(11, false), (12, true), (13, true)] {
        let mut t = TestGame::new(2);
        let e = peace(&mut t);
        t.g.add_counters(ob(e), "peace", n, None);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(triggers), "{n}");
        t.resolve_all();
        assert_eq!(t.has_lost(P1), triggers, "{n}");
    }
    // One counter removed in response.
    let mut t = TestGame::new(2);
    let e = peace(&mut t);
    t.g.add_counters(ob(e), "peace", 12, None);
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.g.remove_counters(ob(e), "peace", 1);
    t.resolve_all();
    assert!(!t.has_lost(P1));
}

#[test]
fn peace_in_our_time_gone_uses_the_counters_it_had() {
    cr!("603.4", "608.2h", "113.7a");
    ruling!(
        "Peace in Our Time",
        "If Peace in Our Time's last ability triggers but Peace in Our Time leaves the battlefield before that ability resolves, use the number of counters it had on it when it was last on the battlefield to determine whether or not the ability resolves."
    );
    for n in [12, 11] {
        let mut t = TestGame::new(2);
        let e = peace(&mut t);
        t.g.add_counters(ob(e), "peace", 12, None);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        if n == 11 {
            t.g.remove_counters(ob(e), "peace", 1);
        }
        destroy(&mut t, e);
        t.resolve_all();
        assert_eq!(t.has_lost(P1), n == 12, "{n}");
    }
}

// --- Teferi's Reproach ---------------------------------------------------------------

#[test]
fn teferis_reproach_lasts_until_the_targeted_players_next_turn() {
    cr!("611.2a", "702.16b", "119.7", "119.8", "608.2c");
    supported("Teferi's Reproach");
    let protected = |t: &TestGame| {
        let mut g = t.g.clone();
        g.observer = None;
        g.gain_life(P1, 1);
        let gained = g.player(P1).life != t.life(P1);
        g.lose_life(P1, 1);
        assert_eq!(g.player(P1).life, t.life(P1));
        !gained
    };
    // In a three-player game, cast in P2's turn on P1 (P0's turn comes first).
    let mut t = TestGame::new(3);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let mine = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P2, Step::PrecombatMain);
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P1)));
    t.resolve_all();
    assert!(t.in_exile("Teferi's Reproach"));
    assert!(phased_out(&t, theirs) && !phased_out(&t, mine));
    assert!(protected(&t));
    // P0's own next turn doesn't end it.
    t.advance_to(P0, Step::End);
    assert!(protected(&t) && phased_out(&t, theirs));
    t.advance_to(P1, Step::Upkeep);
    assert!(!protected(&t) && !phased_out(&t, theirs));
    // Cast in P1's own turn: until P1's turn after that.
    let mut t = TestGame::new(3);
    t.set_step(P1, Step::PrecombatMain);
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P1)));
    t.resolve_all();
    t.advance_to(P1, Step::End);
    assert!(protected(&t));
    t.advance_to(P0, Step::End);
    assert!(protected(&t));
    t.advance_to(P1, Step::Upkeep);
    assert!(!protected(&t));
}

#[test]
fn teferis_reproach_outlives_its_caster_and_waits_through_a_skipped_turn() {
    cr!("611.2a", "800.4a", "614.10a", "500.11");
    let life_stuck = |t: &TestGame| {
        let mut g = t.g.clone();
        g.observer = None;
        g.gain_life(P1, 1);
        g.player(P1).life == t.life(P1)
    };
    // P0 leaves the game: the effect on P1 stays until P1's next turn.
    let mut t = TestGame::new(4);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P2, Step::PrecombatMain);
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P1)));
    t.resolve_all();
    t.g.lose_game(P0);
    t.settle();
    assert!(life_stuck(&t) && phased_out(&t, bears));
    t.advance_to(P3, Step::End);
    assert!(life_stuck(&t) && phased_out(&t, bears));
    t.advance_to(P1, Step::Upkeep);
    assert!(!life_stuck(&t) && !phased_out(&t, bears));
    // P1's next turn is skipped (Meditate: "Draw four cards. You skip your next turn."): the
    // effect waits for a turn that begins.
    supported("Meditate");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    casts(&mut t, P1, "Meditate", None);
    t.resolve_all();
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P1)));
    t.resolve_all();
    t.advance_to(P0, Step::End);
    let turn = t.g.turn.number;
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(t.g.turn.number, turn + 1, "P1's turn was skipped");
    assert!(life_stuck(&t) && phased_out(&t, bears));
    t.advance_to(P1, Step::Upkeep);
    assert!(!life_stuck(&t) && !phased_out(&t, bears));
}

// --- U.S.S. Defiant, Mirror Migrant ---------------------------------------------------

/// P0's U.S.S. Defiant enters choosing `target` (or nothing); the ability is on the stack.
fn defiant(t: &mut TestGame, target: Option<ObjectId>) -> ObjectId {
    supported("U.S.S. Defiant, Mirror Migrant");
    t.answer_targets(P0, &target.map(ob).into_iter().collect::<Vec<_>>());
    let d = t.enter(P0, "U.S.S. Defiant, Mirror Migrant");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    d
}

#[test]
fn uss_defiant_phases_out_with_a_creature_and_what_is_attached() {
    cr!("702.26a", "702.26b", "702.26d", "702.26g");
    ruling!(
        "U.S.S. Defiant, Mirror Migrant",
        "Phasing out doesn't cause permanents to leave or re-enter the battlefield, so no \"leaves the battlefield\" or \"enters\" abilities will trigger."
    );
    // Elvish Visionary: "When this creature enters, draw a card." P0's Soul Warden:
    // "Whenever another creature enters, you gain 1 life." Thragtusk: "When this creature
    // leaves the battlefield, create a 3/3 green Beast creature token."
    for name in ["Elvish Visionary", "Thragtusk"] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, name);
        let sword = t.battlefield(P0, "Bonesplitter");
        t.g.attach(sword, ob(c));
        let warden = t.battlefield(P0, "Soul Warden");
        let d = defiant(&mut t, Some(c));
        t.resolve_all();
        for x in [c, d, sword] {
            assert!(phased_out(&t, x) && t.on_battlefield(x), "{name}");
        }
        assert!(!phased_out(&t, warden));
        assert_eq!(t.stack_len(), 0);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 0);
        for x in [c, d, sword] {
            assert!(!phased_out(&t, x), "{name}");
        }
        assert_eq!(t.obj_now(sword).attached_to, Some(ob(c)));
        assert_eq!(t.life(P0), 20);
        assert_eq!(t.g.permanents().filter(|o| o.is_token()).count(), 0);
        assert_eq!(t.hand_size(P0), 0);
    }
}

#[test]
fn uss_defiant_with_no_target_and_with_an_illegal_one() {
    cr!("608.2b", "115.6", "702.26a");
    ruling!(
        "U.S.S. Defiant, Mirror Migrant",
        "You don't have to choose a target for U.S.S. Defiant's enters ability, but if you do, and that target is illegal as that ability tries to resolve, the ability won't resolve and none of its effects will happen. Nothing will phase out."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let d = defiant(&mut t, None);
    t.resolve_all();
    assert!(phased_out(&t, d) && !phased_out(&t, bears));
    for steal in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let d = defiant(&mut t, Some(bears));
        if steal {
            give(&mut t, bears, P1);
        } else {
            destroy(&mut t, bears);
        }
        t.resolve_all();
        assert!(!phased_out(&t, d) && !phased_out(&t, bears));
    }
    // The Defiant itself gone: the creature still phases out.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let d = defiant(&mut t, Some(bears));
    destroy(&mut t, d);
    t.resolve_all();
    assert!(phased_out(&t, bears));
    assert!(t.in_graveyard(P0, "U.S.S. Defiant, Mirror Migrant"));
}

// --- Selenia, the Cursed Heart -------------------------------------------------------

pub const CURSE: &str = "Selenia's Curse";

/// P0's Selenia dies with P1 as the target: the Curse token.
pub fn selenia_dies(t: &mut TestGame, s: ObjectId) -> Option<ObjectId> {
    supported("Selenia, the Cursed Heart");
    let before = t.named_on_battlefield(CURSE);
    t.answer_targets(P0, &[pl(P1)]);
    destroy(t, s);
    t.resolve_all();
    t.named_on_battlefield(CURSE)
        .into_iter()
        .find(|c| !before.contains(c))
}

#[test]
fn selenias_curse_doubles_the_life_the_enchanted_player_loses() {
    cr!("111.3", "303.4", "303.4b", "614.1a", "120.3a", "119.3");
    release_note!("Selenia, the Cursed Heart", "a79fae70");
    let mut t = TestGame::new(3);
    let s = t.battlefield(P0, "Selenia, the Cursed Heart");
    let lifelinker = t.battlefield(P0, "Vampire Cutthroat");
    let c = selenia_dies(&mut t, s).expect("a Curse");
    let o = t.obj_now(c);
    assert_eq!((o.controller, o.attached_to), (P0, Some(pl(P1))));
    assert!(o.is_token() && o.chars.supertypes.contains(Supertype::Legendary));
    assert_eq!(o.chars.colors, ColorSet::single(Color::Black));
    assert!(o.chars.has_subtype("Aura") && o.chars.has_subtype("Curse"));
    assert!(o.is(CardType::Enchantment) && !o.is(CardType::Creature));
    // Life loss, from an effect and from damage; only for P1.
    t.g.lose_life(P1, 2);
    t.g.lose_life(P2, 2);
    assert_eq!((t.life(P1), t.life(P2)), (16, 18));
    // 1 damage from a 1/1 with lifelink: P1 loses 2, P0 gains 1.
    assert_eq!(t.pt(lifelinker), (1, 1));
    t.g.deal_damage(lifelinker, pl(P1), 1, true);
    assert_eq!((t.life(P1), t.life(P0)), (14, 21));
    // Gone with the Curse.
    destroy(&mut t, c);
    t.g.lose_life(P1, 2);
    assert_eq!(t.life(P1), 12);
}

#[test]
fn selenia_doubles_life_gained_and_two_double_it_twice() {
    cr!("614.1a", "616.1", "119.5");
    release_note!("Selenia, the Cursed Heart", "99f275c3");
    release_note!("Selenia, the Cursed Heart", "f77b9ca0");
    supported("Selenia, the Cursed Heart");
    // Mirror Gallery: "The "legend rule" doesn't apply."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mirror Gallery");
    let mut life = 20;
    for k in [2, 4, 8] {
        t.battlefield(P0, "Selenia, the Cursed Heart");
        t.g.gain_life(P0, 1);
        life += k;
        assert_eq!(t.life(P0), life);
        t.g.gain_life(P1, 1);
    }
    assert_eq!(t.life(P1), 23);
    // 3 life, and "your life total becomes 10": gains 7, doubled to 14.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Selenia, the Cursed Heart");
    t.g.players[0].life = 3;
    use mtg_engine::ability::{Effect, PlayerRef, Value};
    t.g.exec(
        &Effect::SetLife {
            who: PlayerRef::You,
            n: Value::Const(10),
        },
        &mut mtg_engine::eval::Ctx::new(None, P0),
    );
    assert_eq!(t.life(P0), 17);
}

#[test]
fn selenias_curse_with_a_player_who_cant_be_enchanted() {
    cr!("303.4i", "702.16b", "702.16c", "608.2b");
    // P1 has protection from enchantments, so Selenia's ability can target them (its source
    // was a creature) but a Curse can't enchant them: the token isn't created.
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Selenia, the Cursed Heart");
    let ward = super::combat_7_wordings::custom_card(
        "Ward Drill",
        "Artifact",
        None,
        "You have protection from enchantments.",
    );
    t.custom(P1, ward, Zone::Battlefield);
    t.answer_targets(P0, &[pl(P1)]);
    destroy(&mut t, s);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.named_on_battlefield(CURSE).is_empty());
    assert!(!t
        .g
        .turn_events
        .iter()
        .any(|e| matches!(e, Event::TokenCreated { .. })));
    // P1 gains protection from everything in response (Teferi's Protection): the target is
    // illegal, so the ability doesn't resolve and there's no token.
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Selenia, the Cursed Heart");
    t.answer_targets(P0, &[pl(P1)]);
    destroy(&mut t, s);
    assert_eq!(t.stack_len(), 1);
    casts(&mut t, P1, "Teferi's Protection", None);
    t.resolve_all();
    assert!(t.named_on_battlefield(CURSE).is_empty());
}

#[test]
fn a_copy_of_selenia_makes_the_same_curse() {
    cr!("707.2", "111.3", "111.4", "704.5j");
    // P0's Clone copies P1's Selenia and dies first: its Curse is named "Selenia's Curse"
    // too (a name in the ability's text), so a second one of P0's meets the legend rule.
    let mut t = TestGame::new(2);
    let real = t.battlefield(P1, "Selenia, the Cursed Heart");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ob(real)]);
    let clone = t.enter(P0, "Clone");
    t.settle();
    let first = selenia_dies(&mut t, clone).expect("a Curse");
    assert_eq!(t.obj_now(first).chars.name, CURSE);
    // P1's own Selenia dying curses P0: each player's is a separate legend.
    t.answer_targets(P1, &[pl(P0)]);
    destroy(&mut t, real);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield(CURSE).len(), 2);
    let second = t.battlefield(P0, "Selenia, the Cursed Heart");
    let kept = selenia_dies(&mut t, second);
    assert_eq!(t.named_on_battlefield(CURSE).len(), 2, "{kept:?}");
}

#[test]
fn two_curses_on_one_player_double_twice() {
    cr!("616.1", "614.5");
    // P0's and P2's Curses on P1.
    let mut t = TestGame::new(3);
    let mine = t.battlefield(P0, "Selenia, the Cursed Heart");
    selenia_dies(&mut t, mine).expect("a Curse");
    let theirs = t.battlefield(P2, "Selenia, the Cursed Heart");
    t.answer_targets(P2, &[pl(P1)]);
    destroy(&mut t, theirs);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield(CURSE).len(), 2);
    t.g.lose_life(P1, 3);
    assert_eq!(t.life(P1), 20 - 12);
}

// --- Olinda the Oblivious -------------------------------------------------------------

pub const ODOR: &str = "odor";

/// P0's Olinda enters choosing one creature of each opponent's, and its ability resolves.
pub fn olinda(t: &mut TestGame, targets: &[ObjectId]) -> ObjectId {
    supported("Olinda the Oblivious");
    for x in targets {
        t.answer_targets(P0, &[ob(*x)]);
    }
    let o = t.enter(P0, "Olinda the Oblivious");
    t.resolve_all();
    for x in targets {
        assert_eq!(t.counters(*x, ODOR), 1);
    }
    o
}

/// How many abilities trigger at the beginning of `p`'s next upkeep; they resolve.
pub fn upkeep(t: &mut TestGame, p: PlayerId) -> usize {
    t.advance_to(t.g.turn.active, Step::End);
    t.advance_to(p, Step::Upkeep);
    t.settle();
    let n = t.stack_len();
    t.resolve_all();
    n
}

#[test]
fn olindas_smell_costs_each_creatures_controller_life() {
    cr!("611.2b", "603.2", "109.5", "115.1");
    release_note!("Olinda the Oblivious", "aa7f9435");
    release_note!("Olinda the Oblivious", "ee084c10");
    let mut t = TestGame::new(3);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P2, "Hill Giant");
    let o = olinda(&mut t, &[a, b]);
    // Olinda leaves; the creatures still smell.
    destroy(&mut t, o);
    assert_eq!(upkeep(&mut t, P1), 1);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 18, 20));
    assert_eq!(upkeep(&mut t, P2), 1);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (20, 18, 18));
    // P0 takes one: now it's P0's upkeep and P0's life.
    give(&mut t, a, P0);
    assert_eq!(upkeep(&mut t, P0), 1);
    assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (18, 18, 18));
    assert_eq!(upkeep(&mut t, P1), 0);
}

#[test]
fn olinda_chooses_only_creatures_without_an_odor_counter() {
    cr!("115.1", "115.6", "603.2");
    let mut t = TestGame::new(3);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    let o = olinda(&mut t, &[a]);
    // Attacking, it can choose only the Giant (and none of P2's: "up to one").
    let o = t.g.current(o);
    t.g.objects[o.0 as usize].summoning_sick = false;
    super::combat2_common::to_combat(&mut t, P0);
    t.answer_targets(P0, &[ob(b)]);
    let from = t.offered().len();
    declare(&mut t, P0, &[(o, pl(P2))]);
    t.resolve_all();
    let offered: Vec<Vec<Entity>> = t.offered()[from..]
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .collect();
    assert!(offered.iter().all(|c| !c.contains(&ob(a))), "{offered:?}");
    assert_eq!((t.counters(a, ODOR), t.counters(b, ODOR)), (1, 1));
    assert_eq!(upkeep(&mut t, P1), 2);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn olindas_ability_follows_the_effect_not_the_counter() {
    cr!("611.2b", "122.5", "603.2");
    release_note!("Olinda the Oblivious", "c8faa7a5");
    release_note!("Olinda the Oblivious", "b3ea3881");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    olinda(&mut t, &[a]);
    // The counter is moved from the Bears to the Giant: neither has the ability.
    t.g.remove_counters(ob(a), ODOR, 1);
    t.g.add_counters(ob(b), ODOR, 1, None);
    t.settle();
    assert_eq!(upkeep(&mut t, P1), 0);
    // Another odor counter on the Bears doesn't bring it back.
    t.g.add_counters(ob(a), ODOR, 1, None);
    t.settle();
    assert_eq!(upkeep(&mut t, P1), 0);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn olindas_ability_triggers_once_with_several_counters() {
    cr!("611.2b", "603.2");
    release_note!("Olinda the Oblivious", "3fde97f2");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    olinda(&mut t, &[a]);
    t.g.add_counters(ob(a), ODOR, 1, None);
    assert_eq!(upkeep(&mut t, P1), 1);
    assert_eq!(t.life(P1), 18);
    // One of the two removed: it still has one, so the ability goes on.
    t.g.remove_counters(ob(a), ODOR, 1);
    t.settle();
    assert_eq!(upkeep(&mut t, P1), 1);
    assert_eq!(t.life(P1), 16);
}

#[test]
fn olinda_when_no_counter_can_be_put_gives_nothing() {
    cr!("611.2b", "614.17");
    // Solemnity: "Counters can't be put on artifacts, creatures, enchantments, or lands."
    supported("Solemnity");
    let mut t = TestGame::new(2);
    let solemnity = t.battlefield(P0, "Solemnity");
    let a = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[ob(a)]);
    t.enter(P0, "Olinda the Oblivious");
    t.resolve_all();
    assert_eq!(t.counters(a, ODOR), 0);
    destroy(&mut t, solemnity);
    t.g.add_counters(ob(a), ODOR, 1, None);
    assert_eq!(upkeep(&mut t, P1), 0);
}

// --- The Unluckiest Planeswalker (the second half of its last ability) -----------------

/// A planeswalker with that sentence as its ability.
fn unlucky() -> CardDef {
    super::combat_7_wordings::custom_card(
        "Unlucky Drill",
        "Legendary Planeswalker",
        None,
        "0: For each Aura attached to you, attach it to an opponent of your choice.",
    )
}

/// P0 activates it, choosing the players `to` in turn, and it resolves.
pub fn unload(t: &mut TestGame, to: &[PlayerId]) {
    let w = t.custom(P0, unlucky(), Zone::Battlefield);
    t.g.add_counters(ob(w), "loyalty", 3, None);
    assert!(activate(t, P0, w, &[]));
    for p in to {
        t.answer_choose(P0, &[pl(*p)]);
    }
    t.resolve_all();
}

pub fn curse_on(t: &mut TestGame, p: PlayerId, name: &str, on: PlayerId) -> ObjectId {
    supported(name);
    let c = t.battlefield(p, name);
    assert!(t.g.attach(c, pl(on)));
    c
}

pub fn on(t: &TestGame, id: ObjectId) -> Option<Entity> {
    t.obj_now(id).attached_to
}

#[test]
fn unluckiest_moves_each_aura_attached_to_you_to_an_opponent_you_choose() {
    cr!("701.3a", "701.3c", "303.4", "608.2d");
    let mut t = TestGame::new(4);
    // Curses on P0 controlled by P1 and by P0; one on P2; an Aura on P0's creature.
    let a = curse_on(&mut t, P1, "Curse of Vitality", P0);
    let b = curse_on(&mut t, P0, "Curse of Leeches", P0);
    let other = curse_on(&mut t, P1, "Curse of Vitality", P2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let pacifism = t.battlefield(P1, "Pacifism");
    t.g.attach(pacifism, ob(bears));
    let stamp = t.obj_now(a).timestamp;
    unload(&mut t, &[P3, P1]);
    assert_eq!(on(&t, a), Some(pl(P3)));
    assert_eq!(on(&t, b), Some(pl(P1)));
    assert_eq!(on(&t, other), Some(pl(P2)));
    assert_eq!(on(&t, pacifism), Some(ob(bears)));
    // Nobody's control changed; a new timestamp for one that moved.
    assert_eq!((controller(&t, a), controller(&t, b)), (P1, P0));
    assert!(t.obj_now(a).timestamp > stamp);
}

#[test]
fn unluckiest_chooses_only_opponents_the_aura_can_enchant() {
    cr!("701.3b", "303.4c", "702.16c", "702.11c", "115.10a");
    release_note!("The Unluckiest Planeswalker", "7c24b00c");
    // P1 has hexproof (Leyline of Sanctity): it isn't targeted, so it can be chosen. P2 has
    // protection from everything: it can't.
    let mut t = TestGame::new(3);
    let a = curse_on(&mut t, P1, "Curse of Vitality", P0);
    t.battlefield(P1, "Leyline of Sanctity");
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P2)));
    t.resolve_all();
    let from = t.offered().len();
    unload(&mut t, &[]);
    assert_eq!(on(&t, a), Some(pl(P1)));
    assert!(t.offered()[from..]
        .iter()
        .all(|(_, d)| !matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.contains(&pl(P2)))));
    // With P2 as the only opponent left, the Aura stays where it is.
    let mut t = TestGame::new(2);
    let a = curse_on(&mut t, P0, "Curse of Vitality", P0);
    casts(&mut t, P0, "Teferi's Reproach", Some(pl(P1)));
    t.resolve_all();
    unload(&mut t, &[]);
    assert_eq!(on(&t, a), Some(pl(P0)));
}

#[test]
fn unluckiest_discards_and_draws_before_the_auras_move() {
    cr!("608.2c", "608.2h", "701.3a");
    // The whole last ability, on a card of its own.
    let def = super::combat_7_wordings::custom_card(
        "Unlucky Drill",
        "Legendary Planeswalker",
        None,
        "0: Discard your hand, then draw cards equal to twice the number of Auras you control. For each Aura attached to you, attach it to an opponent of your choice.",
    );
    assert!(mtg_engine::oracle::render::compare::check_card(&def).pass);
    let mut t = TestGame::new(2);
    let a = curse_on(&mut t, P0, "Curse of Leeches", P0);
    let b = curse_on(&mut t, P1, "Curse of Vitality", P0);
    for _ in 0..3 {
        t.hand(P0, "Grizzly Bears");
    }
    let w = t.custom(P0, def, Zone::Battlefield);
    t.g.add_counters(ob(w), "loyalty", 3, None);
    assert!(activate(&mut t, P0, w, &[]));
    t.resolve_all();
    // P0 controls one of the two Auras.
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.g.player(P0).graveyard.len(), 3);
    assert_eq!((on(&t, a), on(&t, b)), (Some(pl(P1)), Some(pl(P1))));
}

// --- The Guardian of Forever ----------------------------------------------------------

/// P0 activates The Guardian of Forever sacrificing `what`; its ability resolves.
pub fn guardian(t: &mut TestGame, what: ObjectId) {
    supported("The Guardian of Forever");
    let g = t
        .named_on_battlefield("The Guardian of Forever")
        .first()
        .copied()
        .unwrap_or_else(|| t.battlefield(P0, "The Guardian of Forever"));
    t.lands(P0, "Wastes", 4);
    t.answer_choose(P0, &[ob(what)]);
    t.activate(P0, g, 0, &[]).unwrap();
    assert!(!t.on_battlefield(what), "a cost");
    t.resolve_all();
}

#[test]
fn guardian_of_forever_returns_the_sacrificed_card_at_the_next_end_step() {
    cr!("400.7", "400.7j", "603.7a", "118.1", "110.2a");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    // One P0 took from P1: it goes to P1's graveyard and returns under P1's control.
    let giant = t.battlefield(P1, "Hill Giant");
    give(&mut t, giant, P0);
    guardian(&mut t, bears);
    guardian(&mut t, giant);
    assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P1, "Hill Giant"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let find = |t: &TestGame, n: &str| t.named_on_battlefield(n)[0];
    assert_eq!(controller(&t, find(&t, "Grizzly Bears")), P0);
    assert_eq!(controller(&t, find(&t, "Hill Giant")), P1);
    assert_ne!(find(&t, "Grizzly Bears"), bears, "a new object");
    // Once only.
    let back = find(&t, "Grizzly Bears");
    destroy(&mut t, back);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}

#[test]
fn guardian_of_forever_loses_a_card_that_moves_again() {
    cr!("400.7", "400.7j");
    // Exiled from the graveyard before the end step; or returned to hand and back.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    guardian(&mut t, bears);
    exile_now(&mut t, bears);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    // Sacrificed under Rest in Peace, it's exiled, which is where it's found.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rest in Peace");
    let bears = t.battlefield(P0, "Grizzly Bears");
    guardian(&mut t, bears);
    assert!(t.in_exile("Grizzly Bears"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn guardian_of_forever_and_a_commander_put_into_the_command_zone() {
    cr!("903.9a", "400.7");
    // The commander goes to the graveyard, and its owner may put it into the command zone
    // (a state-based action): then it isn't returned. Left there, it is.
    for command in [true, false] {
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        let c = t.battlefield(P0, "Isamaru, Hound of Konda");
        t.g.objects[c.0 as usize].is_commander = true;
        t.g.players[0]
            .commander_names
            .push("Isamaru, Hound of Konda".into());
        t.answer_yes(P0, command);
        guardian(&mut t, c);
        let zone = if command {
            Zone::Command
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.zone(c), zone);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Isamaru, Hound of Konda").len(),
            usize::from(!command)
        );
    }
}

#[test]
fn guardian_of_forever_returns_each_card_of_a_merged_permanent() {
    cr!("731.3", "731.3c", "400.7j", "702.140c");
    // Gemrazer ("Mutate {1}{G}{G}") on top of a Grizzly Bears: one permanent, two cards.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    super::libraries_7::rich(&mut t, P0);
    let gemrazer = t.hand(P0, "Gemrazer");
    t.cast(P0, gemrazer)
        .method(mtg_engine::object::CastMethod::Keyword(KeywordKind::Mutate))
        .target(bears)
        .go();
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.resolve_all();
    assert!(mtg_engine::merge::is_merged(&t.g, bears));
    guardian(&mut t, bears);
    assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P0, "Gemrazer"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.named_on_battlefield("Gemrazer").len(), 1);
}

#[test]
fn guardian_of_forever_needs_another_nontoken_creature() {
    cr!("118.3", "602.2b", "701.21a");
    supported("The Guardian of Forever");
    let mut t = TestGame::new(2);
    let g = t.battlefield(P0, "The Guardian of Forever");
    t.lands(P0, "Wastes", 4);
    casts(&mut t, P0, "Raise the Alarm", None);
    t.resolve_all();
    assert_eq!(t.g.permanents().filter(|o| o.is_token()).count(), 2);
    let can = |t: &mut TestGame| {
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        t.g.legal_actions(P0).iter().any(
            |a| matches!(a, mtg_engine::decision::Action::Activate { source, .. } if *source == g),
        )
    };
    assert!(!can(&mut t), "only tokens and itself");
    t.battlefield(P0, "Grizzly Bears");
    assert!(can(&mut t));
}

#[test]
fn guardian_of_forever_activated_in_the_end_step_waits_for_the_next() {
    cr!("603.7a", "513.2");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.advance_to(P0, Step::End);
    guardian(&mut t, bears);
    t.advance_to(P1, Step::Upkeep);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}
