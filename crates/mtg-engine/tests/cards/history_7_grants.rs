//! cards7-history: what effects give players and spells for a while, X on the stack, and
//! things done at random (`oracle/patterns/history_7_grants.rs`, `kw/history_7.rs`,
//! `random_acts.rs`), each card played.

use super::basic_effects_common::oracle_card;
use super::history_7::{play, put, P1P1};
use super::libraries_7::{asked, casts, rich};
use super::structure_seed_common::{declare, supported};
use mtg_engine::card::CardDef;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

// --- Glava, Five-Advents Mage -----------------------------------------------------------

pub fn glava() -> TestGame {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glava, Five-Advents Mage");
    t
}

fn x_of(t: &TestGame, s: ObjectId) -> Option<i32> {
    t.g.obj(s).stack.as_ref().and_then(|si| si.x)
}

pub fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(types::CardType::Land) && !o.tapped)
        .count()
}

#[test]
fn glava_a_permanent_spell_enters_with_five() {
    cr!("107.3a", "107.3i", "107.3m", "202.3e", "603.2h");
    release_note!("Glava, Five-Advents Mage", "30a8353c");
    release_note!("Glava, Five-Advents Mage", "17ff57f6");
    release_note!("Glava, Five-Advents Mage", "aa02a6f6");
    supported("Glava, Five-Advents Mage");
    let mut t = glava();
    rich(&mut t, P0);
    let lands = untapped_lands(&t, P0);
    let c = t.hand(P0, "Endless One");
    let s = t.cast(P0, c).x(0).go();
    let mv = |t: &TestGame, o| t.g.mana_value_of(o);
    assert_eq!(mv(&t, s), 0);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!((x_of(&t, s), mv(&t, s)), (Some(5), 5));
    t.resolve_all();
    assert_eq!((t.counters(s, P1P1), t.pt(s)), (5, (5, 5)));
    assert_eq!(mv(&t, t.g.current(s)), 0);
    assert_eq!(untapped_lands(&t, P0), lands, "nothing more to pay");
    // Done once this turn: the next one isn't offered.
    let c = t.hand(P0, "Endless One");
    let before = t.asked().len();
    let s = t.cast(P0, c).x(2).go();
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 2);
    let yes_no = |t: &TestGame, from| {
        let all = t.asked();
        let after = &all[from..];
        after
            .iter()
            .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
            .count()
    };
    assert_eq!(yes_no(&t, before), 0);
    // It is on the next turn; declined, it's offered again.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let c = t.hand(P0, "Hangarback Walker");
    t.answer_yes(P0, false);
    let s = t.cast(P0, c).x(1).go();
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 1);
    let c = t.hand(P0, "Hangarback Walker");
    t.answer_yes(P0, true);
    let s = t.cast(P0, c).x(1).go();
    t.resolve();
    assert_eq!(mv(&t, s), 10, "{{X}}{{X}}");
    t.resolve_all();
    assert_eq!(t.counters(s, P1P1), 5);
}

/// Activates the first ability of `name` with `x`, then has Glava's ability apply.
fn activate_x(t: &mut TestGame, id: ObjectId, x: i64, targets: &[Entity]) -> ObjectId {
    rich(t, P0);
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    if !targets.is_empty() {
        t.answer_targets(P0, targets);
    }
    let a = t.activate(P0, id, 0, &[]).unwrap().unwrap();
    t.answer_yes(P0, true);
    a
}

#[test]
fn glava_an_activated_ability_with_x() {
    cr!("107.3a", "602.2b", "601.2c", "601.2d");
    release_note!("Glava, Five-Advents Mage", "b0789b88");
    release_note!("Glava, Five-Advents Mage", "314b0eae");
    release_note!("Glava, Five-Advents Mage", "f8ddc293");
    let mut t = glava();
    let e = t.battlefield(P0, "Cinder Elemental");
    activate_x(&mut t, e, 1, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    // The targets were chosen: one.
    let mut t = glava();
    let m = t.battlefield(P0, "Magus of the Candelabra");
    let a = t.battlefield(P0, "Wastes");
    let b = t.battlefield(P0, "Wastes");
    for l in [a, b] {
        t.g.objects[l.0 as usize].tapped = true;
    }
    let s = activate_x(&mut t, m, 1, &[a.into()]);
    t.resolve();
    assert_eq!(x_of(&t, s), Some(5));
    t.resolve_all();
    assert!(!t.obj_now(a).tapped && t.obj_now(b).tapped);
    // So was the division.
    let mut t = glava();
    let d = custom_artifact(
        "{X}, {T}: ~ deals X damage divided as you choose among one or two targets.",
    );
    let d = t.custom(P0, d, Zone::Battlefield);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![2, 1]));
    activate_x(&mut t, d, 3, &[P0.into(), P1.into()]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (18, 19));
    // The counters removed as a cost were counted; the damage is counted now.
    let mut t = glava();
    let talon = t.battlefield(P0, "Talon of Pain");
    put(&mut t, talon, "charge", 3);
    activate_x(&mut t, talon, 1, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 15);
    assert_eq!(t.counters(talon, "charge"), 2, "1 removed");
}

/// An artifact with this ability.
pub fn custom_artifact(text: &str) -> CardDef {
    oracle_card("Test Artifact", "Artifact", text)
}

#[test]
fn glava_not_other_spells_costs_and_abilities() {
    cr!("107.3a", "605.1a", "202.1");
    release_note!("Glava, Five-Advents Mage", "d664b461");
    release_note!("Glava, Five-Advents Mage", "93ee72b8");
    // An instant or sorcery.
    let mut t = glava();
    rich(&mut t, P0);
    let c = t.hand(P0, "Ghitu Fire");
    t.answer_yes(P0, true);
    t.cast(P0, c).x(1).target(P1).go();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // {X} in an additional cost.
    let mut t = glava();
    rich(&mut t, P0);
    let c = t.hand(P0, "Verdeloth the Ancient");
    t.cast(P0, c).kicked(true).x(1).go();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // X without {X}.
    let mut t = glava();
    let jar = t.battlefield(P0, "Brain in a Jar");
    put(&mut t, jar, "charge", 3);
    rich(&mut t, P0);
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    t.activate(P0, jar, 1, &[]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // A mana ability: "{X}, {T}, Sacrifice this artifact: Add X mana ...".
    let mut t = glava();
    let rockets = t.battlefield(P0, "Wizard's Rockets");
    t.lands(P0, "Wastes", 1);
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    t.activate(P0, rockets, 0, &[]).unwrap();
    t.settle();
    let only_the_card = |t: &TestGame| {
        let Some(top) = t.g.stack.last() else {
            return false;
        };
        let source = match &t.g.obj(*top).stack.as_ref().unwrap().kind {
            object::StackKind::Triggered { source, .. } => *source,
            _ => return false,
        };
        t.stack_len() == 1 && t.g.obj(source).chars.name == "Wizard's Rockets"
    };
    assert!(only_the_card(&t), "\"When ~ is put into a graveyard ...\"");
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    // An opponent's spell.
    let mut t = glava();
    t.advance_to(P1, Step::PrecombatMain);
    rich(&mut t, P1);
    let c = t.hand(P1, "Endless One");
    t.cast(P1, c).x(1).go();
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

#[test]
fn glava_before_or_after_the_spells_own_cast_trigger() {
    cr!("603.3b", "107.3i");
    release_note!("Glava, Five-Advents Mage", "84fa5351");
    let revealed = |own_first: bool| {
        let mut t = glava();
        rich(&mut t, P0);
        let bears = t.library_top(P0, "Grizzly Bears");
        t.library_top(P0, "Opt");
        let c = t.hand(P0, "Genesis Hydra");
        t.cast(P0, c).x(1).go();
        t.answer(
            P0,
            DecisionKind::Order,
            Answer::Indices(if own_first { vec![0, 1] } else { vec![1, 0] }),
        );
        t.settle();
        assert_eq!(t.stack_len(), 3);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[bears.into()]);
        t.resolve_all();
        t.on_battlefield(bears)
    };
    // X is 1: only Opt is revealed; X is 5: the Bears too.
    let mut both = [revealed(true), revealed(false)];
    both.sort_unstable();
    assert_eq!(both, [false, true]);
}

// --- Chira, All In ----------------------------------------------------------------------

pub fn chira() -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let c = t.battlefield(P0, "Chira, All In");
    (t, c)
}

/// How many times Chira's ability has resolved: the counters on Chira, each with a tapped
/// Treasure.
pub fn times(t: &TestGame, c: ObjectId) -> u32 {
    let treasures: Vec<_> = t
        .named_on_battlefield("Treasure Token")
        .into_iter()
        .map(|o| t.g.obj(o))
        .collect();
    let n = t.counters(c, P1P1);
    assert_eq!(treasures.len(), n as usize);
    assert!(treasures.iter().all(|o| o.tapped && o.controller == P0));
    n
}

#[test]
fn chira_discarding_at_random() {
    cr!("701.9b", "603.2c", "601.2h");
    release_note!("Chira, All In", "a36cd974");
    supported("Chira, All In");
    let (mut t, c) = chira();
    // Three cards by one instruction.
    play(&mut t, P0, "Goblin Lore", None);
    assert_eq!(times(&t, c), 1);
    // Not at random.
    play(&mut t, P0, "Faithless Looting", None);
    assert_eq!(times(&t, c), 1);
    // An opponent does.
    t.hand(P1, "Opt");
    play(&mut t, P0, "Hymn to Tourach", Some(P1.into()));
    assert_eq!(times(&t, c), 1);
    // Each player does, at the same time.
    t.enter(P1, "Noggle Ransacker");
    t.resolve_all();
    assert_eq!(times(&t, c), 2);
    // A cost.
    interp!("random-acts-of-costs-count");
    t.hand(P0, "Opt");
    let s = casts(&mut t, P0, "Sonic Burst", Some(P1.into()));
    t.settle();
    assert_eq!(t.stack_len(), 2);
    assert_eq!(t.zone(s), Zone::Stack);
    t.resolve_all();
    assert_eq!(times(&t, c), 3);
    // An opponent's spell has you do it.
    t.advance_to(P1, Step::PrecombatMain);
    t.hand(P0, "Opt");
    play(&mut t, P1, "Hymn to Tourach", Some(P0.into()));
    assert_eq!(times(&t, c), 4);
    // No card to discard.
    for h in t.g.player(P0).hand.clone() {
        t.g.move_object(h, Zone::Exile, MoveCause::Effect, None);
    }
    play(&mut t, P1, "Hymn to Tourach", Some(P0.into()));
    assert_eq!(times(&t, c), 4);
}

#[test]
fn chira_targets_and_modes_at_random() {
    cr!("601.2c", "603.3c", "700.2b", "115.7");
    interp!("random-acts-of-costs-count");
    let (mut t, c) = chira();
    let pilot = t.battlefield(P0, "Goblin Test Pilot");
    t.activate(P0, pilot, 0, &[]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 2, "as the target is chosen");
    t.g.resolve_top();
    t.g.settle();
    assert_eq!(times(&t, c), 1);
    // Chosen, not at random.
    let (mut t, c) = chira();
    play(&mut t, P0, "Shock", Some(P1.into()));
    assert_eq!(times(&t, c), 0);
    // Your ability reselects the target of anyone's spell at random.
    t.battlefield(P0, "Grip of Chaos");
    casts(&mut t, P1, "Shock", Some(P1.into()));
    t.resolve();
    assert_eq!(t.stack_len(), 2, "Chira's, above the Shock");
    t.g.resolve_top();
    assert_eq!(times(&t, c), 1);
    // An opponent's Grip isn't yours.
    let (mut t, c) = chira();
    t.battlefield(P1, "Grip of Chaos");
    play(&mut t, P0, "Healing Salve", Some(P0.into()));
    assert_eq!(times(&t, c), 0);
    // A mode at random.
    let (mut t, c) = chira();
    let cult = t.battlefield(P0, "Cult of Skaro");
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(cult, P1.into())]);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(times(&t, c), 1);
}

#[test]
fn chira_coins_and_dice() {
    cr!("705.1", "706.1", "603.2c");
    let (mut t, c) = chira();
    let flip = custom_artifact("{T}: Flip a coin. If you win the flip, you gain 1 life.");
    let roll = custom_artifact("{T}: Roll two d6. You gain 1 life.");
    let mut n = 0;
    for d in [flip.clone(), roll] {
        let id = t.custom(P0, d, Zone::Battlefield);
        t.activate(P0, id, 0, &[]).unwrap();
        t.resolve_all();
        n += 1;
        assert_eq!(times(&t, c), n);
    }
    // Three coins at once.
    let trap = t.battlefield(P0, "Goblin Traprunner");
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(trap, P1.into())]);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
    assert_eq!(times(&t, c), 3);
    // Two coins, one ignored: one flip instruction.
    t.battlefield(P0, "Krark's Thumb");
    let id = t.custom(P0, flip.clone(), Zone::Battlefield);
    t.activate(P0, id, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(times(&t, c), 4);
    // An opponent's coin.
    let id = t.custom(P1, flip, Zone::Battlefield);
    t.activate(P1, id, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(times(&t, c), 4);
}

// --- Miss Highwater ---------------------------------------------------------------------

/// P0's Miss Highwater deals combat damage to P1, who discards their hand if `yes`.
pub fn highwater(players: usize, yes: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(players);
    let m = t.battlefield(P0, "Miss Highwater");
    t.hand(P1, "Opt");
    t.hand(P1, "Opt");
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(m, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.answer_yes(P1, yes);
    t.resolve_all();
    (t, m)
}

pub fn contract(t: &TestGame, p: PlayerId) -> u32 {
    let has = t.g.player(p).counters.get("contract");
    has.copied().unwrap_or(0)
}

pub fn lose(t: &mut TestGame, p: PlayerId) {
    t.g.players[p.idx()].life = 0;
    t.settle();
    assert!(t.has_lost(p));
    t.resolve_all();
}

pub fn p0_tokens(t: &TestGame) -> Vec<String> {
    let mut v: Vec<String> =
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.is_token())
            .map(|o| o.chars.name.to_string())
            .collect();
    v.sort();
    v
}

#[test]
fn miss_highwater_a_contract_and_what_it_leaves() {
    cr!("603.7d", "603.10f", "611.2b", "800.4a", "104.3b", "707.2");
    release_note!("Miss Highwater", "0f18f5ba");
    release_note!("Miss Highwater", "c2351e91");
    release_note!("Miss Highwater", "8770b79f");
    release_note!("Miss Highwater", "042c436a");
    release_note!("Miss Highwater", "002b647d");
    supported("Miss Highwater");
    let (mut t, m) = highwater(3, true);
    assert_eq!((t.life(P1), contract(&t, P1)), (15, 1));
    assert_eq!((t.hand_size(P1), t.graveyard_size(P1)), (7, 2));
    // A second time, they have one: nothing.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    let hand = t.hand_size(P1);
    declare(&mut t, &[(m, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.answer_yes(P1, true);
    t.settle();
    assert_eq!((t.stack_len(), t.hand_size(P1)), (0, hand));
    t.clear_answers();
    // What P1 controls as they lose, with Miss Highwater gone.
    t.g.move_object(m, Zone::Exile, MoveCause::Effect, None);
    let bears = t.battlefield(P1, "Grizzly Bears");
    put(&mut t, bears, P1P1, 3);
    t.battlefield(P1, "Ornithopter");
    t.battlefield(P1, "Sol Ring");
    t.battlefield(P1, "Pacifism");
    t.battlefield(P1, "Forest");
    // One that enters with a counter, and one with an ability that triggers.
    t.enter(P1, "Servant of the Scale");
    t.battlefield(P1, "Elvish Visionary");
    // Tokens, and a copy.
    play(&mut t, P1, "Raise the Alarm", None);
    let giant = t.battlefield(P2, "Hill Giant");
    t.answer_choose(P1, &[giant.into()]);
    t.enter(P1, "Clone");
    t.clear_answers();
    // Another player's creature P1 controls, and one of P1's that P0 controls.
    let angel = t.battlefield(P2, "Serra Angel");
    let air = t.battlefield(P1, "Air Elemental");
    for (o, p) in [(angel, P1), (air, P0)] {
        play(&mut t, p, "Ray of Command", Some(o.into()));
        assert_eq!(t.obj_now(o).controller, p);
    }
    let hand = t.hand_size(P0);
    lose(&mut t, P1);
    assert_eq!(
        p0_tokens(&t),
        [
            "Elvish Visionary",
            "Grizzly Bears",
            "Hill Giant",
            "Ornithopter",
            "Serra Angel",
            "Servant of the Scale",
            "Sol Ring",
            "Soldier Token",
            "Soldier Token",
        ]
    );
    assert_eq!(t.hand_size(P0), hand + 1, "Elvish Visionary entered");
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    assert_eq!((t.pt(bears), t.obj_now(bears).tapped), ((2, 2), false));
}

#[test]
fn miss_highwater_declining_and_an_empty_hand() {
    cr!("608.2c", "118.12", "611.2b");
    let (mut t, _) = highwater(3, false);
    assert_eq!((t.hand_size(P1), contract(&t, P1)), (2, 0));
    t.battlefield(P1, "Grizzly Bears");
    lose(&mut t, P1);
    assert!(p0_tokens(&t).is_empty());
    // Declining doesn't leave an ability waiting for a counter from elsewhere.
    let (mut t, _) = highwater(3, false);
    t.g.add_counters(P1.into(), "contract", 1, None);
    t.battlefield(P1, "Grizzly Bears");
    t.settle();
    lose(&mut t, P1);
    assert!(p0_tokens(&t).is_empty());
    // An empty hand can be discarded (as the rulings on Snort and Amber Gristle O'Maul say).
    let mut t = TestGame::new(2);
    let m = t.battlefield(P0, "Miss Highwater");
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(m, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.answer_yes(P1, true);
    t.resolve_all();
    assert_eq!((t.hand_size(P1), contract(&t, P1)), (7, 1));
}

#[test]
fn miss_highwater_only_while_they_keep_the_counter_and_you_are_in_the_game() {
    cr!("611.2b", "603.7d", "800.4a", "800.4d");
    // The counter removed, and another put there later.
    let (mut t, _) = highwater(3, true);
    t.battlefield(P1, "Grizzly Bears");
    t.g.remove_counters(P1.into(), "contract", 1);
    t.settle();
    t.g.add_counters(P1.into(), "contract", 1, None);
    t.settle();
    lose(&mut t, P1);
    assert!(p0_tokens(&t).is_empty());
    // Its controller left first.
    let (mut t, _) = highwater(4, true);
    t.battlefield(P1, "Grizzly Bears");
    lose(&mut t, P0);
    lose(&mut t, P1);
    assert_eq!(t.g.permanents().filter(|o| o.is_token()).count(), 0);
    // Another player losing isn't the one with the contract.
    let (mut t, _) = highwater(4, true);
    t.battlefield(P2, "Grizzly Bears");
    lose(&mut t, P2);
    assert!(p0_tokens(&t).is_empty());
}

// --- Yume, Chronicler of Valor ------------------------------------------------------------

fn helper_chooses(t: &mut TestGame, helper: PlayerId, n: i64) {
    t.answer_choose(P0, &[helper.into()]);
    t.answer(helper, DecisionKind::Number, Answer::Number(n));
}

fn yume(players: usize) -> TestGame {
    let mut t = TestGame::new(players);
    t.battlefield(P0, "Yume, Chronicler of Valor");
    for p in t.g.player_ids() {
        t.lands(p, "Mountain", 6);
    }
    t
}

#[test]
fn yume_both_draw_if_another_player_paid() {
    cr!("702.132a", "603.4", "601.2g", "121.2c");
    supported("Yume, Chronicler of Valor");
    let mut t = yume(3);
    let c = t.hand(P0, "Hill Giant");
    helper_chooses(&mut t, P2, 2);
    let s = t.cast(P0, c).go();
    assert_eq!((untapped_lands(&t, P0), untapped_lands(&t, P2)), (4, 4));
    t.resolve();
    assert_eq!(t.zone(s), Zone::Stack);
    let hands = |t: &TestGame| [P0, P1, P2].map(|p| t.hand_size(p));
    assert_eq!(hands(&t), [1, 0, 1]);
    let drew = |e: &Event| match e {
        Event::Drew { player, .. } => Some(*player),
        _ => None,
    };
    let drew: Vec<_> = t.g.turn_events.iter().filter_map(drew).collect();
    assert_eq!(drew, [P0, P2], "the active player first");
    t.resolve_all();
    t.clear_answers();
    // The second spell of the turn has no assist.
    let c = t.hand(P0, "Hill Giant");
    helper_chooses(&mut t, P2, 1);
    let help = |t: &TestGame| {
        asked(
            t,
            P0,
            |d| matches!(d, Decision::ChooseEntities { prompt, .. } if prompt.contains("assist")),
        )
    };
    let before = help(&t);
    t.cast(P0, c).go();
    t.resolve_all();
    t.clear_answers();
    assert_eq!((help(&t), hands(&t)), (before, [1, 0, 1]));
    // On another player's turn the first spell has none ({1}{R}, which has generic mana).
    t.advance_to(P1, Step::PrecombatMain);
    let had = hands(&t);
    helper_chooses(&mut t, P2, 1);
    play(&mut t, P0, "Searing Spear", Some(P1.into()));
    assert_eq!((help(&t), hands(&t)), (before, had));
}

#[test]
fn yume_nobody_draws_without_another_players_mana() {
    cr!("702.132a", "603.4");
    // Chosen, but paying nothing; nobody chosen.
    for n in [Some(0), None] {
        let mut t = yume(2);
        let c = t.hand(P0, "Hill Giant");
        match n {
            Some(n) => helper_chooses(&mut t, P1, n),
            None => {
                t.answer_choose(P0, &[]);
            }
        }
        t.cast(P0, c).go();
        t.settle();
        assert_eq!(t.stack_len(), 1);
    }
    // The first spell of the turn was cast before Yume was there.
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 9);
    t.lands(P1, "Mountain", 6);
    play(&mut t, P0, "Shock", Some(P1.into()));
    t.battlefield(P0, "Yume, Chronicler of Valor");
    let c = t.hand(P0, "Hill Giant");
    helper_chooses(&mut t, P1, 2);
    t.cast(P0, c).go();
    t.settle();
    assert_eq!((t.stack_len(), untapped_lands(&t, P1)), (1, 6));
}

#[test]
fn yume_the_spell_can_be_gone_and_only_generic_mana_is_paid() {
    cr!("608.2h", "702.132a", "601.2c", "601.2f");
    release_note!("Yume, Chronicler of Valor", "f31d8c41");
    release_note!("Yume, Chronicler of Valor", "728cd86a");
    let mut t = yume(2);
    t.lands(P1, "Island", 2);
    let c = t.hand(P0, "Fissure");
    let giant = t.battlefield(P1, "Hill Giant");
    helper_chooses(&mut t, P1, 1);
    let s = t.cast(P0, c).target(giant).go();
    // The target, then the helper.
    let order: Vec<bool> = t
        .offered()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets { .. } if *p == P0 => Some(true),
            Decision::ChooseEntities { prompt, .. } if prompt.contains("assist") => Some(false),
            _ => None,
        })
        .collect();
    assert_eq!(order.first(), Some(&true));
    t.settle();
    // The spell is countered with the ability waiting: both still draw.
    let hands = (t.hand_size(P0), t.hand_size(P1));
    let k = t.hand(P1, "Counterspell");
    t.cast(P1, k).target(s).go();
    t.resolve_all();
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P1)),
        (hands.0 + 1, hands.1 + 1)
    );
    // {1}{G} played with mana of any type: only {1} is generic.
    let mut t = yume(2);
    t.battlefield(P0, "The Madcap Jester");
    let bears = t.library_top(P1, "Grizzly Bears");
    t.battlefield(P0, "Leyline of the Void");
    play(&mut t, P0, "Tome Scour", Some(P1.into()));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    helper_chooses(&mut t, P1, 1);
    let bears = t.g.current(bears);
    t.cast(P0, bears).go();
    let of_one = asked(
        &t,
        P1,
        |d| matches!(d, Decision::ChooseNumber { prompt, max: 1, .. } if prompt.contains("the 1 generic")),
    );
    assert_eq!(of_one, 1);
}

// --- Võx, Child of the Collective ---------------------------------------------------------

/// The mana P0 pays for a card from their hand.
fn pays(t: &mut TestGame, c: ObjectId) -> usize {
    let had = untapped_lands(t, P0);
    t.cast(P0, c).go();
    let paid = had - untapped_lands(t, P0);
    t.resolve_all();
    paid
}

fn vox() -> TestGame {
    let mut t = TestGame::new(3);
    t.lands(P0, "Wastes", 40);
    t.enter(P0, "Võx, Child of the Collective");
    t.resolve_all();
    t
}

#[test]
fn vox_the_next_of_each_costs_less_for_each_opponent() {
    cr!("702.125a", "611.2f", "601.2f", "505.1a");
    ruling!(
        "Võx, Child of the Collective",
        "mana value of the spell is determined only by its mana cost"
    );
    supported("Võx, Child of the Collective");
    let mut t = vox();
    let in_hand = |t: &mut TestGame, n: &str| t.hand(P0, n);
    // A spell that's neither changes nothing.
    let mind = in_hand(&mut t, "Mind Stone");
    assert_eq!(pays(&mut t, mind), 2);
    let j = in_hand(&mut t, "Juggernaut");
    let had = untapped_lands(&t, P0);
    let s = t.cast(P0, j).go();
    assert_eq!(had - untapped_lands(&t, P0), 2, "4 less 2");
    assert_eq!(t.g.mana_value_of(s), 4);
    t.resolve_all();
    // The next Spacecraft spell still does; then neither.
    let sweeper = in_hand(&mut t, "Wurmwall Sweeper");
    assert_eq!(pays(&mut t, sweeper), 0);
    let j = in_hand(&mut t, "Juggernaut");
    assert_eq!(pays(&mut t, j), 4);
    let bay = in_hand(&mut t, "S.S. Botany Bay");
    assert_eq!(pays(&mut t, bay), 3);
    // Again at the beginning of your first main phase; it lasts the turn.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    let snapshot = t.g.clone();
    let bay = in_hand(&mut t, "S.S. Botany Bay");
    assert_eq!(pays(&mut t, bay), 1);
    t.g = snapshot;
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::Upkeep);
    let v = t.named_on_battlefield("Võx, Child of the Collective")[0];
    t.g.move_object(v, Zone::Exile, MoveCause::Effect, None);
    t.advance_to(P0, Step::PrecombatMain);
    let bay = in_hand(&mut t, "S.S. Botany Bay");
    assert_eq!(pays(&mut t, bay), 3);
}

#[test]
fn vox_twice_in_a_turn_and_a_spell_that_is_both() {
    cr!("702.125c", "611.2f");
    // Entered in your upkeep, and your first main phase begins: two instances.
    let mut t = TestGame::new(3);
    t.lands(P0, "Wastes", 40);
    t.advance_to(P0, Step::Upkeep);
    t.enter(P0, "Võx, Child of the Collective");
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    let j = t.hand(P0, "Juggernaut");
    assert_eq!(pays(&mut t, j), 0, "4 less 2 less 2");
    // One artifact creature spell that's a Spacecraft: both effects wait for it, and it has
    // undaunted once.
    interp!("next-a-and-next-b-spell-have-it-once");
    let mut t = vox();
    let both = t.custom(P0, ship(), Zone::Hand(P0));
    assert_eq!(pays(&mut t, both), 7, "9 less 2");
    let j = t.hand(P0, "Juggernaut");
    assert_eq!(pays(&mut t, j), 4);
    let bay = t.hand(P0, "S.S. Botany Bay");
    assert_eq!(pays(&mut t, bay), 3);
}

/// An artifact creature that's a Spacecraft, which costs {9}.
fn ship() -> CardDef {
    let mut d = oracle_card("Test Ship", "Artifact Creature — Spacecraft", "Flying");
    let f = &mut d.faces[0].chars;
    f.mana_cost = card("Deep Space 9").faces[0].chars.mana_cost.clone();
    (f.power, f.toughness) = (Some(4), Some(4));
    d
}

#[test]
fn vox_a_spell_you_could_only_cast_with_undaunted() {
    cr!("601.2f", "611.2f");
    // One that's both has it once: {7} is needed, not {5}.
    for (lands, castable) in [(7, true), (6, false), (5, false)] {
        let mut t = TestGame::new(3);
        t.enter(P0, "Võx, Child of the Collective");
        t.resolve_all();
        t.lands(P0, "Wastes", lands);
        let both = t.custom(P0, ship(), Zone::Hand(P0));
        t.g.turn.priority = Some(P0);
        let cast = |a: &decision::Action| matches!(a, decision::Action::Cast { card, .. } if *card == both);
        assert_eq!(t.g.legal_actions(P0).iter().any(cast), castable, "{lands}");
    }
    let mut t = TestGame::new(3);
    t.enter(P0, "Võx, Child of the Collective");
    t.resolve_all();
    t.lands(P0, "Wastes", 2);
    let j = t.hand(P0, "Juggernaut");
    let can = |t: &mut TestGame| {
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        actions
            .iter()
            .any(|a| matches!(a, decision::Action::Cast { card, .. } if *card == j))
    };
    assert!(can(&mut t));
    let l = t.named_on_battlefield("Wastes")[0];
    t.g.objects[l.0 as usize].tapped = true;
    assert!(!can(&mut t));
}

// --- The Unluckiest Planeswalker ----------------------------------------------------------

/// P0's planeswalker used its first ability; the game and how many Gremlins P0 has after
/// casting `name`, `later` turns later.
fn unluckiest(name: &str, later: bool) -> usize {
    let mut t = TestGame::new(2);
    let u = t.battlefield(P0, "The Unluckiest Planeswalker");
    let had = t.counters(u, "loyalty");
    t.battlefield(P0, "Upwelling");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.activate(P0, u, 0, &[]).unwrap();
    assert_eq!(t.stack_len(), 1, "a loyalty ability isn't a mana ability");
    t.resolve_all();
    assert_eq!(t.counters(u, "loyalty"), had + 1);
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    if later {
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    }
    let c = t.hand(P0, name);
    t.cast(P0, c).target(bears).go();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    let g = find_tokens(&t, "Gremlin");
    assert!(g.iter().all(|o| t.pt(*o) == (1, 1)));
    g.len()
}

fn find_tokens(t: &TestGame, name: &str) -> Vec<ObjectId> {
    t.g.permanents()
        .filter(|o| o.is_token() && o.chars.name.starts_with(name))
        .map(|o| o.id)
        .collect()
}

#[test]
fn the_unluckiest_planeswalkers_mana_spent_on_an_aura_this_turn() {
    cr!("106.6", "605.1a", "606.2", "603.7a");
    assert_eq!(unluckiest("Holy Strength", false), 1);
    assert_eq!(unluckiest("Swords to Plowshares", false), 0);
    assert_eq!(unluckiest("Holy Strength", true), 0, "not this turn");
}
