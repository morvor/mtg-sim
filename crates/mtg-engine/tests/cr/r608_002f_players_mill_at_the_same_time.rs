//! CR 608.2e, 608.2f: players instructed to mill at the same time put their cards into their
//! graveyards at once, as one event.

use crate::r614_audit_common::{cast_resolve, option_index, supported};
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::replace_log::{capture, EvSnap};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeMap;

/// How many cards were milled in each simultaneous zone change, in order.
fn milled_at_once(run: impl FnOnce()) -> Vec<usize> {
    let (_, records) = capture("mill", run);
    let mut batches: BTreeMap<u64, usize> = BTreeMap::new();
    for r in &records {
        if matches!(&r.event, EvSnap::Move { cause, .. } if cause == "Mill") {
            *batches.entry(r.batch.expect("a batch")).or_default() += 1;
        }
    }
    batches.into_values().collect()
}

/// A game of three players, each with ten more cards in their library and one in hand. (With Rest
/// in Peace, which exiles the cards milled: only what an effect could apply to is logged.)
fn game() -> TestGame {
    let mut t = TestGame::new(3);
    for p in [P0, P1, P2] {
        for _ in 0..10 {
            t.library_top(p, "Forest");
        }
        t.hand(p, "Forest");
    }
    t.battlefield(P0, "Rest in Peace");
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn each_opponent_mills_at_the_same_time() {
    cr!("608.2f", "701.17a");
    // Vicious Rumors: "Vicious Rumors deals 1 damage to each opponent. Each opponent discards a
    // card, then mills a card. You gain 1 life." Fractured Sanity: "Each opponent mills fourteen
    // cards."
    for (name, each) in [("Vicious Rumors", 1), ("Fractured Sanity", 14)] {
        supported(name);
        let at_once = milled_at_once(|| {
            let mut t = game();
            cast_resolve(&mut t, P0, name, &[]);
        });
        assert_eq!(at_once, [2 * each], "{name}");
    }
}

#[test]
fn effects_on_how_many_each_mills_are_applied_before_any_does() {
    cr!("608.2f", "614.1a", "614.6", "701.17a");
    // The Water Crystal: "If an opponent would mill one or more cards, they mill that many
    // cards plus four instead."
    supported("The Water Crystal");
    let at_once = milled_at_once(|| {
        let mut t = game();
        t.battlefield(P0, "The Water Crystal");
        cast_resolve(&mut t, P0, "Vicious Rumors", &[]);
        assert_eq!([t.life(P1), t.life(P2)], [19, 19]);
    });
    assert_eq!(at_once, [10]);
}

#[test]
fn millings_of_two_triggers_are_events_of_their_own() {
    cr!("608.2f", "701.17a");
    // Mindcrank: "Whenever an opponent loses life, that player mills that many cards." Each
    // trigger is a milling of its own.
    supported("Mindcrank");
    let at_once = milled_at_once(|| {
        let mut t = game();
        t.battlefield(P0, "Mindcrank");
        cast_resolve(&mut t, P0, "Vicious Rumors", &[]);
        t.resolve_all();
    });
    assert_eq!(at_once, [2, 1, 1]);
}

/// Puts `cards` on top of `p`'s library, the first one on top.
fn on_top(t: &mut TestGame, p: PlayerId, cards: &[&str]) {
    for c in cards.iter().rev() {
        t.library_top(p, c);
    }
}

/// A game of three players, `active`'s turn. P0 controls Folio of Fancies ("{2}{U}, {T}: Each
/// opponent mills cards equal to the number of cards in their hand.") and can pay for it; P1 has
/// two cards in hand and P2 three.
fn folio_game(active: PlayerId) -> (TestGame, ObjectId) {
    supported("Folio of Fancies");
    let mut t = TestGame::new(3);
    let folio = t.battlefield(P0, "Folio of Fancies");
    t.lands(P0, "Island", 3);
    for (p, n) in [(P1, 2), (P2, 3)] {
        for _ in 0..n {
            t.hand(p, "Forest");
        }
    }
    t.set_step(active, Step::PrecombatMain);
    t.g.turn.priority = Some(P0);
    (t, folio)
}

/// Activates the ability of Folio of Fancies that has each opponent mill, and resolves it with
/// what it triggers.
fn opponents_mill(t: &mut TestGame, folio: ObjectId) {
    t.activate(P0, folio, 1, &[]).unwrap();
    t.resolve_all();
}

#[test]
fn each_player_chooses_among_effects_on_their_milling_before_any_card_is_milled() {
    cr!("608.2e", "608.2f", "616.1", "101.4");
    // Bruvac the Grandiloquent: "If an opponent would mill one or more cards, they mill twice
    // that many cards instead." The Water Crystal: "... they mill that many cards plus four
    // instead."
    supported("Bruvac the Grandiloquent");
    supported("The Water Crystal");
    /// Applies the effect of `first` first, noting how many cards are in the graveyards then.
    struct Chooser {
        inner: Box<dyn Agent>,
        first: &'static str,
        asked: std::sync::Arc<std::sync::Mutex<Vec<(PlayerId, usize)>>>,
    }
    impl Agent for Chooser {
        fn decide(&mut self, g: &game::Game, p: PlayerId, d: &Decision) -> Answer {
            let Decision::ChooseReplacement { options } = d else {
                return self.inner.decide(g, p, d);
            };
            let cards = g.players.iter().map(|p| p.graveyard.len()).sum();
            self.asked.lock().unwrap().push((p, cards));
            Answer::Index(option_index(options, self.first))
        }
    }
    for active in [P0, P2] {
        let (mut t, folio) = folio_game(active);
        t.battlefield(P0, "Bruvac the Grandiloquent");
        t.battlefield(P0, "The Water Crystal");
        let asked = std::sync::Arc::default();
        for (p, first) in [(P1, "Bruvac"), (P2, "Crystal")] {
            let mut agents = t.g.agents.0.lock().unwrap();
            let random = Box::new(agents::RandomAgent::new(0));
            let inner = std::mem::replace(&mut agents[p.idx()], random);
            let asked = std::sync::Arc::clone(&asked);
            agents[p.idx()] = Box::new(Chooser {
                inner,
                first,
                asked,
            });
        }
        opponents_mill(&mut t, folio);
        let asked: Vec<_> = asked.lock().unwrap().clone();
        let order = if active == P0 { [P1, P2] } else { [P2, P1] };
        assert_eq!(asked, order.map(|p| (p, 0)), "in APNAP order, none milled");
        assert_eq!(t.graveyard_size(P1), 2 * 2 + 4);
        assert_eq!(t.graveyard_size(P2), (3 + 4) * 2);
    }
}

#[test]
fn an_ability_that_triggers_on_cards_milled_sees_all_the_players_cards() {
    cr!("608.2f", "603.2c", "701.17a");
    ruling!(
        "The Wise Mothman",
        "If more than one player is instructed to mill at the same time (by the activated ability of Raul, Trouble Shooter, for example), as long as at least one nonland card is milled, The Wise Mothman’s last ability will trigger just once."
    );
    // "Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X
    // target creatures, where X is the number of nonland cards milled this way."
    supported("The Wise Mothman");
    let (mut t, folio) = folio_game(P0);
    t.battlefield(P0, "The Wise Mothman");
    let bears: Vec<ObjectId> = (0..5).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
    on_top(&mut t, P1, &["Hill Giant", "Island"]);
    on_top(&mut t, P2, &["Island", "Shock", "Hill Giant"]);
    let targets: Vec<Entity> = bears.iter().map(|b| Entity::Object(*b)).collect();
    t.answer_targets(P0, &targets[..3]);
    opponents_mill(&mut t, folio);
    let counters: Vec<u32> = bears.iter().map(|b| t.counters(*b, "+1/+1")).collect();
    assert_eq!(
        counters,
        [1, 1, 1, 0, 0],
        "one trigger, three nonland cards"
    );
    let triggers = t
        .asked()
        .into_iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::ChooseTargets { .. }));
    assert_eq!(triggers.count(), 1);
}

#[test]
fn a_card_milled_with_an_opponents_sees_it_milled_whoever_mills_first() {
    cr!("608.2f", "603.10", "701.17a");
    ruling!(
        "Infesting Radroach",
        "If Infesting Radroach is milled at the same time an opponent mills a nonland card (for example, because of the activated ability of Raul, Trouble Shooter), Infesting Radroach's ability will trigger."
    );
    // "Whenever an opponent mills a nonland card, if this creature is in your graveyard, you may
    // return it to your hand." P1's card would be milled first if the players milled in turn.
    supported("Infesting Radroach");
    supported("Ghoulcaller's Bell");
    for active in [P0, P1] {
        let mut t = TestGame::new(2);
        let bell = t.battlefield(active, "Ghoulcaller's Bell");
        t.library_top(P0, "Infesting Radroach");
        t.library_top(P1, "Grizzly Bears");
        t.set_step(active, Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.activate(active, bell, 0, &[]).unwrap();
        t.resolve_all();
        assert!(t.in_hand(P0, "Infesting Radroach"), "{active:?} active");
    }
}

#[test]
fn a_player_with_fewer_cards_mills_them_all_with_the_others() {
    cr!("608.2f", "701.17b");
    let (mut t, folio) = folio_game(P0);
    t.battlefield(P0, "Rest in Peace");
    t.g.players[P2.idx()].library.clear();
    on_top(&mut t, P2, &["Shock"]);
    let library = t.library_size(P1);
    let at_once = milled_at_once(|| opponents_mill(&mut t, folio));
    assert_eq!(at_once, [2 + 1]);
    assert_eq!([t.library_size(P1), t.library_size(P2)], [library - 2, 0]);
}

#[test]
fn an_effect_on_one_players_cards_leaves_the_others_theirs() {
    cr!("608.2f", "614.6", "701.17c");
    // P1's cards are revealed and put on the bottom of their library instead (Wheel of Sun and
    // Moon); P2's go to the graveyard. Shadow Kin's "a creature card from among the cards milled
    // this way" is one that can be found.
    supported("Wheel of Sun and Moon");
    supported("Shadow Kin");
    let mut t = TestGame::new(3);
    let wheel = t.battlefield(P1, "Wheel of Sun and Moon");
    assert!(t.g.attach(wheel, Entity::Player(P1)));
    let kin = t.battlefield(P0, "Shadow Kin");
    on_top(&mut t, P0, &["Island"; 3]);
    on_top(&mut t, P1, &["Hill Giant", "Island", "Island"]);
    let bears = t.library_top(P2, "Grizzly Bears");
    on_top(&mut t, P2, &["Island", "Island"]);
    t.set_step(P2, Step::End);
    let library = t.library_size(P1);
    let from = t.asked().len();
    t.answer_choose_moved(P0, &[Entity::Object(bears)]);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.library_size(P1), library, "on the bottom of the library");
    assert_eq!([t.graveyard_size(P1), t.graveyard_size(P2)], [0, 2]);
    for (_, d) in t.offered_since(from) {
        if let Decision::ChooseEntities { candidates, .. } = d {
            let mut cards = candidates.iter().filter_map(|e| e.object());
            assert!(cards.all(|c| t.obj(c).chars.name != "Hill Giant"));
        }
    }
    assert_eq!(t.obj_now(kin).chars.name, "Grizzly Bears");
}
