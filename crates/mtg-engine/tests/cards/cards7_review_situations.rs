//! The cards of `cards7_review.rs` in situations that say more about the fixes: costs that
//! replacement effects change, permanents that changed hands or left, abilities that were
//! countered or created twice.

use mtg_engine::ability::{vars, Duration, Effect, PlayerRef, Sel};
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// `p` gains control of the permanent for good.
fn steal(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    ctx.set_var(vars::USER + 1, vec![Entity::Object(id)]);
    t.g.exec(
        &Effect::GainControl {
            what: Sel::Var(vars::USER + 1),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &mut ctx,
    );
    t.g.recompute();
    assert_eq!(t.g.obj(id).controller, p);
}

fn to_hand(t: &mut TestGame, id: ObjectId) {
    let owner = t.g.obj(id).owner;
    t.g.move_object(id, Zone::Hand(owner), MoveCause::Effect, Some(owner));
}

// --- Tresserhorn's Lord, Returned -----------------------------------------------------

const LORD: &str = "Tresserhorn's Lord, Returned";

fn bears(t: &TestGame) -> Vec<Entity> {
    t.named_on_battlefield("Grizzly Bears")
        .into_iter()
        .map(Entity::Object)
        .collect()
}

/// The Lord enters under P0's control, among `n` Grizzly Bears; P1 is the target, and P0
/// chooses to pay, with the Bears first.
fn lord(t: &mut TestGame, n: usize) -> ObjectId {
    for _ in 0..n {
        t.battlefield(P0, "Grizzly Bears");
    }
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.answer_yes(P0, true);
    let b = bears(t);
    t.answer_choose(P0, &b);
    let lord = t.enter(P0, LORD);
    t.settle();
    lord
}

#[test]
fn a_cost_is_paid_though_its_draws_were_replaced() {
    // "If an opponent would draw a card except the first one they draw in each of their draw
    // steps, instead that player skips that draw and you draw a card."
    cr!("118.11", "118.12a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Notion Thief");
    let lord = lord(&mut t, 3);
    t.resolve_all();
    assert!(t.on_battlefield(lord), "{}", t.dump_log());
    // Three for the creatures sacrificed and three in place of P1's.
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P1)),
        (6, 0),
        "{}",
        t.dump_log()
    );
}

#[test]
fn a_player_with_too_few_cards_can_be_made_to_draw_three() {
    cr!("121.3", "121.3a", "121.4");
    for cards in [0, 2] {
        let mut t = TestGame::new(3);
        while t.library_size(P1) > cards {
            let top = *t.g.player(P1).library.last().unwrap();
            t.g.move_object(top, Zone::Exile, MoveCause::Effect, None);
        }
        let lord = lord(&mut t, 3);
        t.resolve_all();
        assert!(t.on_battlefield(lord), "{cards}: {}", t.dump_log());
        assert_eq!(t.life(P0), 17);
        assert!(t.has_lost(P1), "{cards}: {}", t.dump_log());
    }
}

#[test]
fn the_lord_cant_be_kept_without_three_creatures_and_three_life() {
    cr!("118.3");
    for (creatures, life) in [(1, 20), (3, 2)] {
        let mut t = TestGame::new(2);
        t.g.player_mut(P0).life = life;
        let lord = lord(&mut t, creatures);
        t.resolve_all();
        assert!(!t.on_battlefield(lord), "{}", t.dump_log());
        assert_eq!(bears(&t).len(), creatures);
        assert_eq!((t.life(P0), t.hand_size(P1)), (life, 0));
    }
}

#[test]
fn the_lord_can_be_one_of_the_three() {
    // He's sacrificed either way, but then the rest of the cost is paid too.
    cr!("118.12a", "701.21a");
    let mut t = TestGame::new(2);
    let lord = lord(&mut t, 2);
    t.clear_answers();
    t.answer_yes(P0, true);
    let mut three = bears(&t);
    three.push(Entity::Object(lord));
    t.answer_choose(P0, &three);
    t.resolve_all();
    assert!(!t.on_battlefield(lord));
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P1), t.life(P0)),
        (3, 3, 17),
        "{}",
        t.dump_log()
    );
}

#[test]
fn the_lord_stays_if_his_ability_doesnt_resolve() {
    cr!("608.2b");
    let mut t = TestGame::new(2);
    let lord = lord(&mut t, 3);
    assert_eq!(t.stack_len(), 1);
    // "You have hexproof."
    t.battlefield(P1, "Leyline of Sanctity");
    t.resolve_all();
    assert!(t.on_battlefield(lord), "{}", t.dump_log());
    assert_eq!((t.hand_size(P1), t.life(P0), bears(&t).len()), (0, 20, 3));
}

// --- Rules of Acquisition -------------------------------------------------------------

#[test]
fn the_opponent_draws_though_control_couldnt_change() {
    // "As long as Guardian Beast is untapped, noncreature artifacts you control ... other
    // players can't gain control of them."
    cr!("101.2", "608.2c");
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 5);
    t.battlefield(P1, "Guardian Beast");
    let ring = t.battlefield(P1, "Sol Ring");
    let spell = t.hand(P0, "Rules of Acquisition");
    t.cast(P0, spell).modes(&[0]).target(ring).go();
    t.resolve_all();
    assert_eq!(t.g.obj(ring).controller, P1);
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P1)),
        (0, 3),
        "{}",
        t.dump_log()
    );
}

// --- Goramou the Coral-Taken ----------------------------------------------------------

#[test]
fn each_of_goramous_delayed_abilities_returns_its_own_card() {
    cr!("400.7", "603.7c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Goramou the Coral-Taken");
    let mut exiled = vec![];
    for name in ["Forest", "Island"] {
        let card = t.hand(P0, name);
        t.answer_yes(P0, true);
        t.g.discard(P0, card, None);
        let now = t.g.current(card);
        t.answer_choose(P0, &[Entity::Object(now)]);
        t.settle();
        t.resolve_all();
        let now = t.g.current(card);
        assert_eq!(t.zone(now), Zone::Exile, "{}", t.dump_log());
        exiled.push(now);
    }
    // The Forest leaves exile before the end step.
    to_hand(&mut t, exiled[0]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_hand(P0, "Forest"), "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Island").len(), 1);
}

// --- U.S.S. Farragut, Bold Explorer ---------------------------------------------------

/// A land enters and P0 puts the creature card onto the battlefield with the Farragut.
fn landfall(t: &mut TestGame, creature: &str) -> ObjectId {
    let c = t.hand(P0, creature);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(c)]);
    t.enter(P0, "Forest");
    t.settle();
    t.resolve_all();
    let now = t.g.current(c);
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    now
}

#[test]
fn farragut_draws_for_each_creature_even_one_someone_else_controls() {
    // The effect puts the creature into the library whoever controls it.
    cr!("603.7c", "603.12");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "U.S.S. Farragut, Bold Explorer");
    let first = landfall(&mut t, "Grizzly Bears");
    let second = landfall(&mut t, "Hill Giant");
    steal(&mut t, first, P1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    for c in [first, second] {
        let now = t.g.current(c);
        // At the bottom, unless it's the card just drawn.
        assert!(!t.on_battlefield(now), "{}", t.dump_log());
        assert_eq!(t.zone(now), Zone::Library(P0), "{}", t.dump_log());
    }
    assert_eq!(
        (t.hand_size(P0), t.hand_size(P1)),
        (2, 0),
        "{}",
        t.dump_log()
    );
}

#[test]
fn farragut_draws_nothing_if_the_delayed_ability_is_countered() {
    cr!("603.12", "701.6a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "U.S.S. Farragut, Bold Explorer");
    let c = landfall(&mut t, "Grizzly Bears");
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let ability = *t.g.stack.last().unwrap();
    t.lands(P1, "Island", 1);
    let stifle = t.hand(P1, "Stifle");
    t.cast(P1, stifle).target(ability).go();
    t.resolve_all();
    assert!(t.on_battlefield(c), "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 0);
}

// --- The Wrath of Khan ----------------------------------------------------------------

#[test]
fn the_wrath_of_khan_gains_control_only_in_a_combat_of_that_turn() {
    cr!("603.7b", "603.7c");
    // It enters in the second main phase: no combat follows this turn.
    let mut t = TestGame::new(2);
    let mastodon = t.battlefield(P1, "Siege Mastodon");
    t.advance_to(P0, Step::PostcombatMain);
    t.answer_targets(P0, &[Entity::Object(mastodon)]);
    t.enter(P0, "The Wrath of Khan");
    t.settle();
    t.resolve_all();
    assert_eq!(t.g.obj(mastodon).damage, 4);
    for p in [P1, P0] {
        t.advance_to(p, Step::BeginningOfCombat);
        t.resolve_all();
        assert_eq!(t.g.obj(mastodon).controller, P1, "{}", t.dump_log());
    }
    // The creature the damage destroys isn't followed to the graveyard.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.enter(P0, "The Wrath of Khan");
    t.settle();
    t.resolve_all();
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"), "{}", t.dump_log());
}

// --- Massimo, the Magician ------------------------------------------------------------

/// The creature enters under P0's control and Massimo's ability exiles the card.
fn massimo(t: &mut TestGame, creature: &str, card: ObjectId) -> ObjectId {
    t.answer_targets(P0, &[Entity::Object(card)]);
    let c = t.enter(P0, creature);
    t.settle();
    t.resolve_all();
    let now = t.g.current(card);
    assert_eq!(t.zone(now), Zone::Exile, "{}", t.dump_log());
    c
}

/// The creature attacks the other player on its controller's next turn; its controller
/// casts the copy, with the other player as the target.
fn hit_and_cast(t: &mut TestGame, c: ObjectId) {
    let p = t.g.obj(c).controller;
    let other = if p == P0 { P1 } else { P0 };
    t.advance_to(other, Step::PrecombatMain);
    t.advance_to(p, Step::PrecombatMain);
    t.answer_yes(p, true);
    t.answer_targets(p, &[Entity::Player(other)]);
    t.attack(&[(c, Entity::Player(other))], &[]);
    t.resolve_all();
}

#[test]
fn massimo_himself_gains_the_ability() {
    // "Whenever Massimo or another creature you control enters".
    cr!("608.2c", "707.12");
    let mut t = TestGame::new(2);
    let shock = t.graveyard(P0, "Shock");
    let m = massimo(&mut t, "Massimo, the Magician", shock);
    let power = t.pt(m).0;
    hit_and_cast(&mut t, m);
    assert_eq!(t.life(P1), 20 - power - 2, "{}", t.dump_log());
}

#[test]
fn massimos_ability_stays_with_the_creature() {
    // Massimo is gone and the creature is someone else's: "you" is its controller.
    cr!("113.8", "611.2a");
    let mut t = TestGame::new(2);
    let shock = t.graveyard(P0, "Shock");
    let m = t.battlefield(P0, "Massimo, the Magician");
    let c = massimo(&mut t, "Grizzly Bears", shock);
    t.g.destroy(m, None);
    t.settle();
    steal(&mut t, c, P1);
    hit_and_cast(&mut t, c);
    assert_eq!(t.life(P0), 20 - 2 - 2, "{}", t.dump_log());
}

#[test]
fn massimos_exiled_card_that_left_exile_isnt_copied() {
    cr!("400.7", "608.2c");
    let mut t = TestGame::new(2);
    let shock = t.graveyard(P0, "Shock");
    t.battlefield(P0, "Massimo, the Magician");
    let c = massimo(&mut t, "Grizzly Bears", shock);
    let now = t.g.current(shock);
    to_hand(&mut t, now);
    hit_and_cast(&mut t, c);
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
}

#[test]
fn massimo_exiles_the_card_though_the_creature_left() {
    cr!("608.2c", "608.2h");
    let mut t = TestGame::new(2);
    let shock = t.graveyard(P0, "Shock");
    t.battlefield(P0, "Massimo, the Magician");
    t.answer_targets(P0, &[Entity::Object(shock)]);
    let c = t.enter(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.destroy(c, None);
    t.settle();
    t.resolve_all();
    let now = t.g.current(shock);
    assert_eq!(t.zone(now), Zone::Exile, "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}

// --- B'Elanna Torres, Scrapper --------------------------------------------------------

#[test]
fn belanna_torres_with_a_card_that_is_revealed_already_or_drawn_differently() {
    cr!("608.2c", "614.11");
    ruling!(
        "B'Elanna Torres, Scrapper",
        "but you're playing with the top card of your library revealed due to an effect"
    );
    // (other permanent, its controller, reveal?, cards P0 and P1 draw, counters)
    for (name, whose, reveal, drawn, plus) in [
        // The top card is revealed all the time; revealing it "this way" is still a choice.
        ("Benjamin Sisko, Besieged", P0, true, (1, 0), 0),
        ("Benjamin Sisko, Besieged", P0, false, (0, 0), 2),
        // "If you would draw a card, draw two cards instead."
        ("Thought Reflection", P0, true, (2, 0), 0),
        // P1 draws it.
        ("Notion Thief", P1, true, (0, 1), 2),
    ] {
        let mut t = TestGame::new(2);
        let b = t.battlefield(P0, "B'Elanna Torres, Scrapper");
        t.battlefield(whose, name);
        t.lands(P0, "Island", 2);
        t.library_top(P0, "Sol Ring");
        t.answer_yes(P0, reveal);
        t.activate(P0, b, 0, &[]).expect("activation");
        t.resolve_all();
        assert_eq!(
            (
                (t.hand_size(P0), t.hand_size(P1)),
                t.counters(b, counters::PLUS1)
            ),
            (drawn, plus),
            "{name}, {reveal}: {}",
            t.dump_log()
        );
    }
}

// --- Storied Veteran and Hundred-Battle Veteran ---------------------------------------

#[test]
fn a_veteran_cast_from_the_graveyard_follows_the_usual_rules() {
    cr!("601.3", "117.1a", "701.6a", "122.1h");
    ruling!(
        "Storied Veteran",
        "You still pay all costs and follow all timing restrictions"
    );
    ruling!(
        "Hundred-Battle Veteran",
        "You still pay all costs and obey timing restrictions"
    );
    ruling!("Storied Veteran", "It may be cast this way again");
    ruling!("Hundred-Battle Veteran", "It may be cast this way again");
    for (name, cost) in [("Storied Veteran", 1), ("Hundred-Battle Veteran", 4)] {
        let mut t = TestGame::new(2);
        let v = t.graveyard(P0, name);
        assert!(t.cast(P0, v).try_go().is_err(), "{name}: it isn't free");
        t.lands(P0, "Swamp", 2 * cost);
        t.advance_to(P1, Step::PrecombatMain);
        assert!(
            t.cast(P0, v).try_go().is_err(),
            "{name}: not on another player's turn"
        );
        t.advance_to(P0, Step::PrecombatMain);
        t.lands(P1, "Island", 2);
        let spell = t.cast(P0, v).go();
        // Countered, it's in the graveyard again, and can be cast from there again.
        let counter = t.hand(P1, "Counterspell");
        t.cast(P1, counter).target(spell).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, name), "{}", t.dump_log());
        let v = t.g.current(v);
        t.cast(P0, v).go();
        t.resolve_all();
        let v = t.g.current(v);
        assert!(t.on_battlefield(v));
        assert_eq!(t.counters(v, "finality"), 1, "{}", t.dump_log());
        assert!(
            t.named_on_battlefield("Swamp")
                .iter()
                .all(|&l| t.g.obj(l).tapped),
            "{name}: each casting was paid for"
        );
        t.g.destroy(v, None);
        t.settle();
        assert!(t.in_exile(name), "{}", t.dump_log());
        // Cast from hand, it enters without one.
        t.advance_to(P1, Step::PrecombatMain);
        t.advance_to(P0, Step::PrecombatMain);
        let h = t.hand(P0, name);
        t.cast(P0, h).go();
        t.resolve_all();
        let h = t.g.current(h);
        assert_eq!(t.counters(h, "finality"), 0, "{}", t.dump_log());
    }
}
