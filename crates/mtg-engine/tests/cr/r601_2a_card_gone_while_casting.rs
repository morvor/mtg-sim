//! A spell's targets are chosen with the card on the stack, no longer in the hand or graveyard
//! it's cast from (CR 601.2a, 601.2c): what a permanent that counts cards there is like then
//! decides whether the spell can be cast. The cards that seem impossible to cast are looked at
//! again on one copy of the game, each taken out and put back in turn (`card_gone.rs`).

use mtg_engine::decision::Action;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn supported(name: &str) {
    assert!(card(name).is_fully_supported(), "{name}");
}

/// Whether the player may begin to cast each of `cards`, by the list of legal actions, which
/// uses one copy of the game for all of them; each asked about on its own, on a copy of its
/// own, must agree.
fn castable(t: &mut TestGame, cards: &[ObjectId]) -> Vec<bool> {
    let offered: Vec<ObjectId> = (t.g.legal_actions(P0).iter())
        .filter_map(|a| match a {
            Action::Cast { card, .. } => Some(*card),
            _ => None,
        })
        .collect();
    let listed: Vec<bool> = cards.iter().map(|c| offered.contains(c)).collect();
    for (c, listed) in cards.iter().zip(&listed) {
        let options = t.g.cast_options(P0, *c);
        let alone = options.iter().any(|o| t.g.can_begin_cast(P0, *c, o));
        assert_eq!(alone, *listed, "{}", t.obj_now(*c).chars.name);
    }
    listed
}

fn board(mine: &[&str], lands: &[(&str, usize)]) -> TestGame {
    let mut t = TestGame::new(2);
    for name in mine {
        supported(name);
        t.battlefield(P0, name);
    }
    for (land, n) in lands {
        t.lands(P0, land, *n);
    }
    t.advance_to(P0, Step::PrecombatMain);
    t
}

/// Multani counts the cards in all players' hands, and can't be a target. As Topple leaves the
/// hand it shrinks to the other creature's power, which Topple can then target.
#[test]
fn a_card_that_all_hands_are_counted_with_is_gone_as_its_targets_are_chosen() {
    cr!("601.2a", "601.2c");
    supported("Topple");
    let mut t = board(&["Multani, Maro-Sorcerer", "Hill Giant"], &[("Plains", 3)]);
    let topple = t.hand(P0, "Topple");
    for _ in 0..3 {
        t.hand(P1, "Island");
    }
    let multani = t.named_on_battlefield("Multani, Maro-Sorcerer")[0];
    t.g.recompute();
    assert_eq!(t.pt(multani), (4, 4));
    assert_eq!(castable(&mut t, &[topple]), [true]);
    let giant = t.named_on_battlefield("Hill Giant")[0];
    t.cast(P0, topple).target(giant).go();
    t.resolve();
    assert!(!t.on_battlefield(giant));
    // With one more card in a hand, Multani has the greatest power still.
    let mut t = board(&["Multani, Maro-Sorcerer", "Hill Giant"], &[("Plains", 3)]);
    let topple = t.hand(P0, "Topple");
    for _ in 0..4 {
        t.hand(P1, "Island");
    }
    assert_eq!(castable(&mut t, &[topple]), [false]);
}

/// Each card is taken out of a hand with all the others in it: two copies of Defeat ("Destroy
/// target creature with power 2 or less.") and a Reprisal ("... with power 4 or greater") among
/// three or four cards with Maro about, whose power is the number of cards in the hand.
#[test]
fn each_card_is_judged_with_only_itself_gone_from_the_hand() {
    cr!("601.2a", "601.2c");
    for name in ["Defeat", "Reprisal", "Colossal Dreadmaw"] {
        supported(name);
    }
    for (others, defeats) in [(0, true), (1, false)] {
        let mut t = board(&["Maro"], &[("Swamp", 2), ("Plains", 2)]);
        let mut hand = vec![t.hand(P0, "Defeat"), t.hand(P0, "Defeat")];
        hand.push(t.hand(P0, "Reprisal"));
        for _ in 0..others {
            t.hand(P0, "Colossal Dreadmaw");
        }
        let maro = t.named_on_battlefield("Maro")[0];
        t.g.recompute();
        assert_eq!(t.pt(maro).0, 3 + others);
        // (Reprisal may be begun with Maro 4/4, and is reversed once it can't be targeted.)
        let reprisal = others == 1;
        assert_eq!(castable(&mut t, &hand)[..3], [defeats, defeats, reprisal]);
    }
}

/// The same with cards of the hand and the graveyard: Mortivore counts the creature cards in
/// graveyards, Maro the cards in the hand. Looking changes neither zone.
#[test]
fn cards_of_different_zones_are_each_put_back() {
    cr!("601.2a", "601.2c", "404.2");
    for name in ["Defeat", "Dread Return", "Think Twice", "Swamp"] {
        supported(name);
    }
    let mut t = board(&["Mortivore", "Maro"], &[("Swamp", 2)]);
    let mut graveyard: Vec<ObjectId> = Vec::new();
    for name in ["Think Twice", "Grizzly Bears", "Dread Return", "Hill Giant"] {
        graveyard.push(t.graveyard(P0, name));
    }
    graveyard.push(t.graveyard(P1, "Hill Giant"));
    let hand: Vec<ObjectId> = ["Defeat", "Colossal Dreadmaw", "Defeat"]
        .into_iter()
        .map(|n| t.hand(P0, n))
        .collect();
    t.g.recompute();
    let before = (
        t.g.player(P0).graveyard.clone(),
        t.g.player(P0).hand.clone(),
    );
    // Maro is 3/3 with the three cards, 2/2 as a Defeat is cast; Mortivore is 3/3.
    assert_eq!(castable(&mut t, &hand), [true, false, true]);
    // Dread Return's flashback asks for three creatures.
    assert_eq!(castable(&mut t, &graveyard), [false; 5]);
    let after = (
        t.g.player(P0).graveyard.clone(),
        t.g.player(P0).hand.clone(),
    );
    assert_eq!(before, after);
    let maro = t.named_on_battlefield("Maro")[0];
    t.cast(P0, hand[2]).target(maro).go();
    t.resolve();
    assert!(!t.on_battlefield(maro));
}
