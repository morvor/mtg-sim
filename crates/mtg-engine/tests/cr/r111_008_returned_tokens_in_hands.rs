//! CR 108.2b, 111.7, 111.8: a token returned to its owner's hand is there until state-based
//! actions are next checked, and isn't a card: while the spell or ability that returned it is
//! still resolving, it can't be discarded or exiled from the hand, and "cards in hand" don't
//! include it.

use super::r601_audit_common::{add_mana, supported};
use mtg_engine::card::card;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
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

/// `name` on the battlefield under `p`'s control: a token with its characteristics, or the card.
fn permanent(t: &mut TestGame, p: PlayerId, name: &str, is_token: bool) -> ObjectId {
    supported(name);
    let it = t.battlefield(p, name);
    if is_token {
        t.g.objects[it.0 as usize].kind = ObjKind::Token;
    }
    it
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
fn a_returned_token_isnt_cast() {
    cr!("111.8", "108.2b", "601.2a");
    ruling!(
        "Baral's Expertise",
        "The card that you cast may be an artifact or creature that was returned to your hand by this spell."
    );
    let (mut t, _) = with_token(P0);
    let bears = permanent(&mut t, P0, "Grizzly Bears", true);
    let returned = [bears, t.battlefield(P0, "Hill Giant")].map(Entity::Object);
    let from = t.asked().len();
    t.answer_targets(P0, &returned);
    cast(&mut t, "Baral's Expertise", "CCCUU", &[]);
    assert_eq!(offered(&t, P0, from), [["Hill Giant"]]);
    // Nor by an effect that names no card in a hand: "you may cast that card".
    let bears = permanent(&mut t, P0, "Grizzly Bears", true);
    let bears =
        t.g.move_object(bears, Zone::Hand(P0), MoveCause::Effect, None);
    let bears = bears.expect("a token in hand");
    let cast = mtg_engine::casting::cast_during_resolution(&mut t.g, P0, bears, CastMethod::Free);
    assert!(cast.is_err(), "{}", t.dump_log());
}

#[test]
fn a_returned_token_isnt_revealed_or_beheld() {
    cr!("108.2b", "701.4a", "702.38a");
    // Aetherplasm returns to a hand, and a creature card with amplify is put onto the
    // battlefield from it. (Maskwood Nexus: they share creature types.)
    supported("Canopy Crawler");
    for is_token in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Maskwood Nexus");
        let plasm = permanent(&mut t, P1, "Aetherplasm", is_token);
        let crawler = t.hand(P1, "Canopy Crawler");
        t.hand(P1, "Grizzly Bears");
        let wurm = t.battlefield(P0, "Craw Wurm");
        t.answer_yes(P1, true);
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[Entity::Object(crawler)]);
        let from = t.asked().len();
        t.attack(&[(wurm, Entity::Player(P1))], &[(plasm, wurm)]);
        t.resolve_all();
        let mut cards = vec!["Canopy Crawler", "Grizzly Bears", "Aetherplasm"];
        cards.truncate(if is_token { 2 } else { 3 });
        assert_eq!(offered(&t, P1, from), [&cards[..], &cards[1..]]);
    }
    // Baral's Expertise returns a Dragon, and a spell is cast for which its player may behold
    // one.
    for is_token in [true, false] {
        let (mut t, _) = with_token(P0);
        let dragon = permanent(&mut t, P0, "Shivan Dragon", is_token);
        let exhale = t.hand(P0, "Dispelling Exhale");
        t.answer_targets(P0, &[Entity::Object(dragon)]);
        t.answer_choose(P0, &[Entity::Object(exhale)]);
        let from = t.asked().len();
        cast(&mut t, "Baral's Expertise", "CCCUU", &[]);
        let asked = t.asked().split_off(from).into_iter();
        let optional = asked.filter(|(_, d)| matches!(d, Decision::OptionalCost { .. }));
        assert_eq!(optional.count(), usize::from(!is_token));
        assert_eq!(t.obj(t.current(exhale)).zone, Zone::Graveyard(P0));
    }
}

#[test]
fn a_returned_token_cant_be_cast_or_cycled() {
    cr!("111.8", "601.2a", "118.3", "702.29a");
    // (It's gone before a player has priority: the state a resolving spell leaves is asked.)
    for is_token in [true, false] {
        let mut t = TestGame::new(2);
        let it = permanent(&mut t, P0, "Winged Shepherd", is_token);
        let returned = t.g.move_object(it, Zone::Hand(P0), MoveCause::Effect, None);
        t.set_step(P0, Step::PrecombatMain);
        add_mana(&mut t, P0, ManaType::W, 6);
        let of_it = |a: &Action| match a {
            Action::Cast { card, .. } => Some(*card) == returned,
            Action::Activate { source, .. } => Some(*source) == returned,
            _ => false,
        };
        let ways = t.g.legal_actions(P0).into_iter().filter(of_it).count();
        assert_eq!(ways, if is_token { 0 } else { 2 });
    }
}

#[test]
fn a_token_in_a_graveyard_isnt_counted_among_its_cards() {
    cr!("111.7", "108.2b");
    // "The number of creature cards in your graveyard", "the number of black mana symbols in the
    // mana costs of cards in your graveyard", until state-based actions are checked.
    for is_token in [true, false] {
        let mut t = TestGame::new(2);
        let counting = ["Boneyard Wurm", "Umbra Stalker"].map(|name| {
            supported(name);
            t.battlefield(P0, name)
        });
        t.graveyard(P0, "Hypnotic Specter");
        let it = permanent(&mut t, P0, "Hypnotic Specter", is_token);
        t.g.move_object(it, Zone::Graveyard(P0), MoveCause::Effect, None);
        t.g.recompute();
        let cards = if is_token { 1 } else { 2 };
        let sizes = counting.map(|c| t.pt(c));
        assert_eq!(sizes, [cards, 2 * cards].map(|n| (n, n)));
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
fn a_permanent_card_put_onto_the_battlefield_from_a_hand_isnt_a_returned_token() {
    cr!("111.8", "108.2b", "614.12");
    ruling!(
        "Flood of Tears",
        "the permanent card you put onto the battlefield may be one of the cards returned to your hand this way"
    );
    ruling!(
        "Realm Seekers",
        "If Realm Seekers enters the battlefield directly from a player's hand without being cast, it counts itself when determining the value of X."
    );
    supported("Realm Seekers");
    let (mut t, token) = with_token(P0);
    for _ in 0..3 {
        t.battlefield(P0, "Memnite");
    }
    let seekers = t.hand(P0, "Realm Seekers");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(token)]);
    t.answer_choose(P0, &[Entity::Object(seekers)]);
    let from = t.asked().len();
    cast(&mut t, "Flood of Tears", "CCCCUU", &[]);
    let mut cards = offered(&t, P0, from);
    cards[0].sort();
    let returned = ["Craw Wurm", "Memnite", "Memnite", "Memnite"];
    let mut all = returned.to_vec();
    all.push("Realm Seekers");
    assert_eq!(cards, [all]);
    // Five cards in all hands as it enters.
    let entered = t.named_on_battlefield("Realm Seekers");
    let counters: Vec<u32> = entered.iter().map(|o| t.counters(*o, "+1/+1")).collect();
    assert_eq!(counters, [5], "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), returned.len());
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
