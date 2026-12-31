//! A spell's targets are chosen with the card on the stack, no longer in the hand or graveyard
//! it's cast from (CR 601.2a, 601.2c): what a permanent that counts cards there is like then
//! decides whether the spell can be cast. The cards that seem impossible to cast are looked at
//! again on one copy of the game, each taken out and put back in turn (`card_gone.rs`).

use mtg_engine::decision::Action;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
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

/// A spell on the stack counts too: Multani's power is the number of cards in all hands there as
/// everywhere (CR 604.3), so of three cards in hands the two left as Stern Scolding ("Counter
/// target creature spell with power or toughness 2 or less.") is cast make it a legal target.
#[test]
fn a_creature_spell_that_counts_hands_is_judged_without_the_spell_that_counters_it() {
    cr!("601.2a", "601.2c", "604.3");
    for name in ["Stern Scolding", "Multani, Maro-Sorcerer"] {
        supported(name);
    }
    for (others, could) in [(2, true), (3, false)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 1);
        t.lands(P1, "Forest", 6);
        t.advance_to(P1, Step::PrecombatMain);
        t.g.players[P1.idx()].hand.clear();
        let multani = t.hand(P1, "Multani, Maro-Sorcerer");
        let multani = t.cast(P1, multani).go();
        for _ in 0..others {
            t.hand(P1, "Island");
        }
        let scolding = t.hand(P0, "Stern Scolding");
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        assert_eq!(t.pt(multani), (others + 1, others + 1));
        assert_eq!(castable(&mut t, &[scolding]), [could], "{others}");
        if could {
            t.cast(P0, scolding).target(multani).go();
            t.resolve();
            assert!(t.in_graveyard(P1, "Multani, Maro-Sorcerer"));
        }
    }
}

/// So does exile: Cosmogoyf ("... equal to the number of cards you own in exile") has power 2 as
/// Cruel Cut ("Destroy target creature with power 2 or less.") is cast from among three cards
/// there, exiled by Act on Impulse.
#[test]
fn a_card_cast_from_exile_isnt_counted_there_as_its_targets_are_chosen() {
    cr!("601.2a", "601.2c");
    for name in ["Cosmogoyf", "Act on Impulse", "Cruel Cut"] {
        supported(name);
    }
    for (already, could) in [(0, true), (1, false)] {
        let mut t = board(&["Cosmogoyf"], &[("Mountain", 3), ("Swamp", 2)]);
        for _ in 0..already {
            t.exile(P0, "Island");
        }
        for name in ["Island", "Island", "Cruel Cut"] {
            t.library_top(P0, name);
        }
        let impulse = t.hand(P0, "Act on Impulse");
        t.cast(P0, impulse).go();
        t.resolve();
        let goyf = t.named_on_battlefield("Cosmogoyf")[0];
        assert_eq!(t.pt(goyf), (3 + already, 4 + already));
        let cut = (t.g.exile.iter().copied())
            .find(|c| t.g.obj(*c).chars.name == "Cruel Cut")
            .expect("Cruel Cut exiled");
        assert_eq!(castable(&mut t, &[cut]), [could], "{already}");
        if could {
            t.cast(P0, cut).target(goyf).go();
            t.resolve();
            assert!(!t.on_battlefield(goyf));
        }
    }
}

/// A graveyard is read under the name of a custom value too: Umbra Stalker ("Chroma — Umbra
/// Stalker's power and toughness are each equal to the number of black mana symbols in the mana
/// costs of cards in your graveyard.") counts Strangling Soot's until the Soot is cast from
/// there, and can then be what it destroys ("target creature with toughness 3 or less").
#[test]
fn a_card_whose_mana_symbols_are_counted_in_a_graveyard_is_gone_from_it() {
    cr!("601.2a", "601.2c", "702.34a");
    supported("Strangling Soot");
    for (rituals, could) in [(3, true), (4, false)] {
        let mut t = board(&["Umbra Stalker"], &[("Mountain", 6)]);
        let soot = t.graveyard(P0, "Strangling Soot");
        for _ in 0..rituals {
            t.graveyard(P0, "Dark Ritual");
        }
        t.g.recompute();
        let stalker = t.named_on_battlefield("Umbra Stalker")[0];
        assert_eq!(t.pt(stalker), (rituals + 1, rituals + 1));
        assert_eq!(castable(&mut t, &[soot]), [could], "{rituals}");
        if could {
            let flashback = CastMethod::Keyword(KeywordKind::Flashback);
            t.cast(P0, soot).method(flashback).target(stalker).go();
            t.resolve();
            assert!(!t.on_battlefield(stalker));
        }
    }
}

/// And as its cost is determined: Ghalta, Primal Hunger ("This spell costs {X} less to cast,
/// where X is the total power of creatures you control.") is cast off a library of twenty-one
/// cards, so Isleback Spawn ("... gets +4/+8 as long as a library has twenty or fewer cards in
/// it.") has power 8 by then, and with Vizier of the Menagerie's 3 Ghalta costs {G}{G}.
#[test]
fn a_library_has_a_card_less_as_the_cost_of_its_top_card_is_determined() {
    cr!("601.2a", "601.2f");
    for name in [
        "Ghalta, Primal Hunger",
        "Isleback Spawn",
        "Vizier of the Menagerie",
    ] {
        supported(name);
    }
    for (cards, could) in [(21, true), (22, false)] {
        let mine = ["Isleback Spawn", "Vizier of the Menagerie"];
        let mut t = board(&mine, &[("Forest", 2)]);
        let ghalta = t.library_top(P0, "Ghalta, Primal Hunger");
        let library = &mut t.g.players[P0.idx()].library;
        library.drain(..library.len() - cards);
        assert_eq!(library.last(), Some(&ghalta));
        t.g.recompute();
        let spawn = t.named_on_battlefield("Isleback Spawn")[0];
        assert_eq!(t.pt(spawn), (4, 8), "{cards}");
        assert_eq!(castable(&mut t, &[ghalta]), [could], "{cards}");
        if could {
            t.cast(P0, ghalta).go();
            assert_eq!(t.pt(spawn), (8, 16));
            t.resolve();
            assert_eq!(t.named_on_battlefield("Ghalta, Primal Hunger").len(), 1);
        }
    }
}
