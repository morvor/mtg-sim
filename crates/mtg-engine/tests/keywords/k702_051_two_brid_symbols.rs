//! CR 702.51a, 702.126a with 107.4e: a {2/W} may be announced as {2}, generic mana that
//! convoke and the like can pay for.

use mtg_engine::testing::*;
use mtg_engine::*;

fn supported(name: &str) {
    assert!(card(name).is_fully_supported(), "{name}");
}

/// Spectral Procession ({2/W}{2/W}{2/W}) with convoke from Wand of the Worldsoul.
fn procession(creatures: &[(&str, usize)], plains: usize) -> (bool, TestGame) {
    supported("Spectral Procession");
    supported("Wand of the Worldsoul");
    let mut t = TestGame::new(2);
    let wand = t.battlefield(P0, "Wand of the Worldsoul");
    t.g.objects[wand.0 as usize].tapped = false;
    for (name, n) in creatures {
        for _ in 0..*n {
            t.battlefield(P0, name);
        }
    }
    t.lands(P0, "Plains", plains);
    t.activate(P0, wand, 1, &[]).unwrap();
    t.resolve_all();
    let spell = t.hand(P0, "Spectral Procession");
    let ok = t.cast(P0, spell).try_go().is_ok();
    t.resolve_all();
    (ok, t)
}

#[test]
fn creatures_of_any_color_convoke_a_monocolored_hybrid_symbol_as_two_generic() {
    cr!("702.51a", "107.4e", "601.2b");
    ruling!(
        "Spectral Procession",
        "If a cost includes more than one monocolored hybrid mana symbol, you can choose a different way to pay for each symbol."
    );
    // Six green creatures: {6}.
    let (ok, t) = procession(&[("Grizzly Bears", 6)], 0);
    assert!(ok);
    assert_eq!(t.named_on_battlefield("Spirit Token").len(), 3);
    // Two green ones for one symbol, two Plains for the others: {2}{W}{W}.
    let (ok, t) = procession(&[("Grizzly Bears", 2)], 2);
    assert!(ok, "{}", t.dump_log());
    // Two white creatures and two green ones.
    assert!(procession(&[("Savannah Lions", 2), ("Grizzly Bears", 2)], 0).0);
    // Five green ones pay for two symbols and half of the third.
    assert!(!procession(&[("Grizzly Bears", 5)], 0).0);
    assert!(!procession(&[("Grizzly Bears", 1)], 2).0);
}

/// Cryptolith Rite ("Creatures you control have '{T}: Add one mana of any color.'"): Savannah
/// Lions and a Plains pay for two of the symbols, whether the Lions convokes or makes mana, and
/// two Grizzly Bears that came under P0's control this turn, which can only convoke, for the
/// third as {2}.
#[test]
fn a_creature_that_makes_mana_pays_for_one_of_the_symbols() {
    cr!("107.4e", "118.3", "601.2g", "601.2h", "702.51a");
    ruling!(
        "Wand of the Worldsoul",
        "You won't be able to tap it again for convoke."
    );
    supported("Cryptolith Rite");
    for (bears, paid) in [(1, false), (2, true)] {
        let mut t = TestGame::new(2);
        let wand = t.battlefield(P0, "Wand of the Worldsoul");
        t.battlefield(P0, "Cryptolith Rite");
        let mut used = vec![t.battlefield(P0, "Savannah Lions")];
        used.extend(t.lands(P0, "Plains", 1));
        used.extend((0..bears).map(|_| t.battlefield_sick(P0, "Grizzly Bears")));
        t.g.objects[wand.0 as usize].tapped = false;
        t.activate(P0, wand, 1, &[]).unwrap();
        t.resolve_all();
        let spell = t.hand(P0, "Spectral Procession");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), paid, "{bears} Bears");
        assert!(used.iter().all(|o| t.obj_now(*o).tapped == paid), "{bears}");
    }
}

#[test]
fn artifacts_and_graveyards_pay_for_them_too() {
    cr!("702.126a", "702.66a", "107.4e");
    // "Nonartifact spells you cast have improvise.": two artifacts for one symbol, two Plains
    // for the others.
    supported("Inspiring Statuary");
    for (artifacts, paid) in [(1, true), (0, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Inspiring Statuary");
        for _ in 0..artifacts {
            t.battlefield(P0, "Ornithopter");
        }
        t.lands(P0, "Plains", 2);
        let spell = t.hand(P0, "Spectral Procession");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), paid, "{artifacts}");
    }
    // "Spells you cast have delve.": two cards for one {2/R}, two Mountains for the others.
    supported("Teval, Arbiter of Virtue");
    supported("Flame Javelin");
    for (cards, paid) in [(2, true), (1, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Teval, Arbiter of Virtue");
        for _ in 0..cards {
            t.graveyard(P0, "Forest");
        }
        t.lands(P0, "Mountain", 2);
        let spell = t.hand(P0, "Flame Javelin");
        let cast = t.cast(P0, spell).target(P1).try_go();
        assert_eq!(cast.is_ok(), paid, "{cards}");
    }
}
