//! CR 108.2b, 111.7, 111.8: a token returned to its owner's hand is there until state-based
//! actions are next checked, and isn't a card: while the spell or ability that returned it is
//! still resolving, it can't be discarded or exiled from the hand, and "cards in hand" don't
//! include it.

use super::r601_audit_common::{add_mana, supported};
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's main phase, with a token copy of Craw Wurm, controlled and owned by `p`.
fn with_token(p: PlayerId) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(p, "Craw Wurm");
    supported("Fated Infatuation");
    let spell = t.hand(p, "Fated Infatuation");
    add_mana(&mut t, p, ManaType::U, 3);
    let copied = t.cast_with(p, spell, &[Entity::Object(wurm)]);
    copied.expect("copying the Wurm");
    t.resolve_all();
    let wurms = t.named_on_battlefield("Craw Wurm").into_iter();
    let token = wurms.filter(|o| t.obj(*o).is_token()).last();
    t.set_step(P0, Step::PrecombatMain);
    let token = token.expect("a token");
    (t, token)
}

/// P0 casts `name` from their hand with mana `symbols`, and it resolves.
fn cast(t: &mut TestGame, name: &str, symbols: &str, targets: &[Entity]) {
    supported(name);
    for s in symbols.chars() {
        let ty = match s {
            'W' => ManaType::W,
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            _ => ManaType::C,
        };
        add_mana(t, P0, ty, 1);
    }
    let spell = t.hand(P0, name);
    let cast = t.cast_with(P0, spell, targets);
    cast.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    t.resolve_all();
}

/// The names of the objects `p` was asked to choose among since the log of decisions was `from`
/// long, with the engine's own answers to questions with one.
fn offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<String>> {
    let name = |e: &Entity| match e {
        Entity::Object(o) if t.obj(*o).is_token() => format!("token {}", t.obj(*o).chars.name),
        Entity::Object(o) => t.obj(*o).chars.name.to_string(),
        Entity::Player(p) => format!("{p}"),
    };
    let offered = t.offered_since(from).into_iter();
    let choices = offered.filter_map(|(who, d)| match d {
        Decision::ChooseEntities { candidates, .. } if who == p => {
            Some(candidates.iter().map(name).collect())
        }
        _ => None,
    });
    choices.collect()
}

#[test]
fn a_returned_token_pays_for_nothing() {
    cr!("111.8", "108.2b", "118.3");
    // The second creature is returned unless its controller pays {1}, with mana from a card
    // discarded or exiled from their hand.
    for source in ["Skirge Familiar", "Cadaverous Bloom"] {
        supported(source);
        for another in [false, true] {
            let (mut t, token) = with_token(P1);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, source);
            if another {
                t.hand(P1, "Island");
            }
            t.answer_yes(P1, true);
            let targets = [token, bears].map(Entity::Object);
            cast(&mut t, "Withdraw", "UU", &targets);
            assert!(!t.on_battlefield(token));
            let kept = t.on_battlefield(bears);
            assert_eq!(kept, another, "{source}: {}", t.dump_log());
            assert!(!t.in_hand(P1, "Island"));
        }
    }
}

#[test]
fn a_returned_token_isnt_discarded_or_exiled() {
    cr!("111.8", "108.2b", "701.9a");
    ruling!(
        "Ashiok, Nightmare Muse",
        "If Ashiok's second ability returns a token to its owner's hand, that player can't exile that token from their hand."
    );
    // "Then that player discards a card" and "then that player exiles a card from their hand".
    for (name, exiled) in [("Recoil", false), ("Ashiok, Nightmare Muse", true)] {
        let (mut t, token) = with_token(P1);
        let [island, shock] = ["Island", "Shock"].map(|c| t.hand(P1, c));
        t.answer_choose(P1, &[Entity::Object(token)]);
        let from = t.asked().len();
        if exiled {
            supported(name);
            let ashiok = t.battlefield(P0, name);
            t.activate(P0, ashiok, 1, &[Entity::Object(token)])
                .expect("activating Ashiok");
            t.resolve_all();
        } else {
            cast(&mut t, name, "CUB", &[Entity::Object(token)]);
        }
        assert_eq!(offered(&t, P1, from), [["Island", "Shock"]], "{name}");
        let to = if exiled {
            Zone::Exile
        } else {
            Zone::Graveyard(P1)
        };
        let moved = [island, shock].map(|c| t.zone(c) == to);
        assert_eq!(moved.iter().filter(|m| **m).count(), 1, "{name}");
        assert_eq!(t.hand_size(P1), 1);
    }
}

#[test]
fn learn_doesnt_offer_to_discard_a_returned_token() {
    cr!("701.48a", "111.8", "108.2b");
    // P0's own token returned by Divide by Zero is the only thing in their hand.
    for (card_in_hand, lesson) in [(false, false), (false, true), (true, false)] {
        let (mut t, token) = with_token(P0);
        if card_in_hand {
            t.hand(P0, "Island");
        }
        if lesson {
            let lesson = (*card("Environmental Sciences")).clone();
            t.custom(P0, lesson, Zone::Outside(P0));
        }
        let from = t.asked().len();
        cast(&mut t, "Divide by Zero", "CCU", &[Entity::Object(token)]);
        let asked = t.asked().into_iter().skip(from);
        let options: Vec<Vec<String>> = asked
            .filter_map(|(_, d)| match d {
                Decision::ChooseOption { options, .. } => Some(options),
                _ => None,
            })
            .collect();
        let discard = options.iter().flatten().any(|o| o.starts_with("Discard"));
        assert_eq!(discard, card_in_hand, "{lesson}: {options:?}");
        assert_eq!(!options.is_empty(), card_in_hand || lesson, "{options:?}");
    }
}

#[test]
fn returned_tokens_arent_among_the_cards_chosen_in_a_hand() {
    cr!("111.8", "108.2b");
    // Worldpurge: "Each player chooses up to seven cards in their hand, then shuffles the rest
    // into their library."
    let (mut t, token) = with_token(P0);
    let wurms = t.named_on_battlefield("Craw Wurm").into_iter();
    let wurm = wurms.filter(|o| *o != token).last().expect("the card");
    t.answer_choose_moved(P0, &[Entity::Object(wurm)]);
    let from = t.asked().len();
    cast(&mut t, "Worldpurge", "CCCCUUUU", &[]);
    assert_eq!(offered(&t, P0, from), [["Craw Wurm"]], "{}", t.dump_log());
    assert_eq!(t.zone(wurm), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn cards_in_a_hand_are_counted_without_a_returned_token() {
    cr!("111.8", "108.2b");
    ruling!(
        "Consuming Tide",
        "Then all nonland permanents that weren't chosen by any player are returned to their owners' hands at the same time."
    );
    // P1 keeps Craw Wurm and has the token returned: that's no card more than P0 has. With the
    // Wurm returned and the token kept, P1 has one card, and P0 none.
    for keeps_token in [false, true] {
        let (mut t, token) = with_token(P1);
        let wurms = t.named_on_battlefield("Craw Wurm").into_iter();
        let wurm = wurms.filter(|o| *o != token).last().expect("the card");
        let kept = if keeps_token { token } else { wurm };
        t.answer_choose(P1, &[Entity::Object(kept)]);
        cast(&mut t, "Consuming Tide", "CCUU", &[]);
        assert!(t.on_battlefield(kept));
        let cards = usize::from(keeps_token);
        assert_eq!(t.hand_size(P1), cards);
        assert_eq!(t.hand_size(P0), cards, "{}", t.dump_log());
    }
}
