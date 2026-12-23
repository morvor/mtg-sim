//! CR 608.2d, 601.2c, 700.2d: "The player can't choose an option that's illegal or
//! impossible": a choice offers as many objects, targets or modes as can be chosen
//! together, no more. And a question asked for each of several objects or players says
//! which one it's about.

use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

/// The choices among objects or players P0 was offered whose prompt contains `what`: how
/// many there were to choose from, and the fewest and most P0 could choose.
fn choices(t: &TestGame, what: &str) -> Vec<(usize, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt,
                candidates,
                min,
                max,
                ..
            } if p == P0 && prompt.contains(what) => Some((candidates.len(), min, max)),
            _ => None,
        })
        .collect()
}

/// The yes/no questions `p` was asked.
fn questions(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::YesNo { prompt, .. } if q == p => Some(prompt),
            _ => None,
        })
        .collect()
}

#[test]
fn modes_for_different_players_are_as_many_as_there_are_players_for_them() {
    cr!("700.2d", "700.2b", "601.2c");
    ruling!(
        "Vindictive Lich",
        "You can’t choose more modes for Vindictive Lich’s triggered ability than you have opponents"
    );
    supported("Vindictive Lich");
    // "When this creature dies, choose one or more. Each mode must target a different
    // player.", each of three modes "target opponent".
    for opponents in 1..=4 {
        let mut t = TestGame::new(1 + opponents);
        let lich = t.battlefield(P0, "Vindictive Lich");
        t.g.destroy(lich, None);
        t.g.flush_events();
        t.settle();
        let asked: Vec<_> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseModes {
                    min,
                    max,
                    available,
                    ..
                } => Some((min, max, available)),
                _ => None,
            })
            .collect();
        let most = opponents.min(3) as u32;
        assert_eq!(asked, vec![(1, most, vec![0, 1, 2])], "{opponents}");
    }
}

#[test]
fn an_and_or_list_offers_one_card_for_each_kind_there_is() {
    cr!("608.2d", "608.2c");
    ruling!(
        "Relentless Pursuit",
        "you could put no cards, a creature card, a land card, or a creature card and a land card into your hand"
    );
    supported("Relentless Pursuit");
    // "Reveal the top four cards of your library. You may put a creature card and/or a land
    // card from among them into your hand." Dryad Arbor is both.
    let runs: [([&str; 4], usize, u32); 5] = [
        (["Forest", "Island", "Swamp", "Shock"], 3, 1),
        (["Forest", "Island", "Grizzly Bears", "Shock"], 3, 2),
        (["Grizzly Bears", "Hill Giant", "Opt", "Shock"], 2, 1),
        (["Dryad Arbor", "Sol Ring", "Opt", "Shock"], 1, 1),
        (["Dryad Arbor", "Forest", "Opt", "Shock"], 2, 2),
    ];
    for (cards, offered, most) in runs {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 3);
        for c in cards {
            t.library_top(P0, c);
        }
        let c = t.hand(P0, "Relentless Pursuit");
        t.cast(P0, c).go();
        t.resolve_all();
        let got: Vec<_> = choices(&t, "")
            .into_iter()
            .filter(|(n, _, _)| *n == offered)
            .collect();
        assert_eq!(got, vec![(offered, 0, most)], "{cards:?}");
    }
}

#[test]
fn cards_with_a_limited_total_are_offered_up_to_the_most_that_keep_it() {
    cr!("608.2d");
    interp!("together-choice-completed-by-the-player");
    supported("Moorland Rescuer");
    // "When this creature dies, return any number of other creature cards with total power X
    // or less from your graveyard to the battlefield, where X is this creature's power." It's
    // 4: powers 2, 1, 3 and 6 (which isn't offered: it's more than 4 alone). An answer of
    // more than can be chosen keeps those that go together, in the order chosen.
    for answer in [vec![0, 1], vec![0, 2, 1]] {
        let mut t = TestGame::new(2);
        let cards = ["Grizzly Bears", "Llanowar Elves", "Hill Giant", "Craw Wurm"]
            .map(|c| t.graveyard(P0, c));
        let rescuer = t.battlefield(P0, "Moorland Rescuer");
        t.g.destroy(rescuer, None);
        let chosen: Vec<Entity> = answer.iter().map(|i| Entity::Object(cards[*i])).collect();
        t.answer_choose(P0, &chosen);
        t.settle();
        t.resolve_all();
        // Two at most: 1 and 2, or 1 and 3.
        let of_cards = |c: &(usize, u32, u32)| c.2 > 0 && c.0 >= 3;
        let got: Vec<_> = choices(&t, "").into_iter().filter(of_cards).collect();
        assert_eq!(got.len(), 1, "{got:?}");
        assert_eq!(got[0], (3, 0, 2));
        let returned = cards.map(|c| t.on_battlefield(c));
        assert_eq!(returned, [true, true, false, false], "{answer:?}");
        assert_eq!(t.zone(cards[3]), Zone::Graveyard(P0));
    }
}

#[test]
fn a_question_asked_for_each_object_names_it() {
    cr!("608.2c", "608.2d", "118.12a");
    supported("Stench of Evil");
    supported("Sword-Point Diplomacy");
    // "Destroy all Plains. For each land destroyed this way, ~ deals 1 damage to that land's
    // controller unless they pay {2}." P1 pays for one of two.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 4);
    let plains = [0, 1].map(|_| t.battlefield(P1, "Plains"));
    t.lands(P1, "Wastes", 4);
    let c = t.hand(P0, "Stench of Evil");
    t.answer_yes(P1, true).answer_yes(P1, false);
    t.cast(P0, c).go();
    t.resolve_all();
    let asked = questions(&t, P1);
    assert_eq!(asked.len(), 2, "{asked:?}");
    for p in plains {
        // The land it was on the battlefield (its card in the graveyard is a new object).
        let names = |q: &&String| q.starts_with(&format!("Pay {{2}} for Plains {p}?"));
        assert_eq!(asked.iter().filter(names).count(), 1, "{p} in {asked:?}");
    }
    assert_eq!((t.life(P0), t.life(P1)), (20, 19));
    // "Reveal the top three cards of your library. For each of those cards, put that card
    // into your hand unless any opponent pays 3 life. Then exile the rest." P1 pays for the
    // one card they're told of second.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 3);
    let cards = ["Shock", "Opt", "Fog"].map(|c| (c, t.library_top(P0, c)));
    let c = t.hand(P0, "Sword-Point Diplomacy");
    for yes in [false, true, false] {
        t.answer_yes(P1, yes);
    }
    t.cast(P0, c).go();
    t.resolve_all();
    let asked = questions(&t, P1);
    assert_eq!(asked.len(), 3, "{asked:?}");
    assert_eq!(t.life(P1), 17);
    for (name, id) in cards {
        let about = asked
            .iter()
            .position(|q| q.contains(&format!(" for {name} #")));
        let to = match about.expect(name) {
            1 => Zone::Exile,
            _ => Zone::Hand(P0),
        };
        assert_eq!(t.zone(id), to, "{name}: {asked:?}");
    }
}
