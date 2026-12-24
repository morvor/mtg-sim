//! Opposition Agent (compiled; was hand-written: `GameRule::SearchFoundExiled`).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn an_opponents_found_card_is_exiled_and_you_may_play_it() {
    cr!("701.23a");
    ruling!(
        "Opposition Agent",
        "The cards found in the search will be exiled rather than be put wherever"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Opposition Agent");
    t.g.search_finds_by_default = true;
    let forest = t.library_top(P1, "Forest");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Forest", 2);
    let rg = t.hand(P1, "Rampant Growth");
    t.cast(P1, rg).go();
    t.resolve();
    let exiled = t.g.current(forest);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert_eq!(t.g.permanents_controlled_by(P1).len(), 2);
    // P0 may play it.
    t.set_step(P0, Step::PrecombatMain);
    t.play_land(P0, exiled).unwrap();
    let on_bf = t.g.current(exiled);
    assert!(t.on_battlefield(on_bf));
    assert_eq!(t.obj_now(on_bf).controller, P0);
}

#[test]
fn your_own_searches_are_unaffected() {
    cr!("701.23a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Opposition Agent");
    t.g.search_finds_by_default = true;
    t.library_top(P0, "Forest");
    t.lands(P0, "Forest", 2);
    let rg = t.hand(P0, "Rampant Growth");
    t.cast(P0, rg).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Forest").len(), 3);
}

fn tutor_exiles(t: &mut TestGame, name: &str) -> ObjectId {
    t.battlefield(P0, "Opposition Agent");
    t.g.search_finds_by_default = true;
    let found = t.library_top(P1, name);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Swamp", 2);
    let tutor = t.hand(P1, "Demonic Tutor");
    t.cast(P1, tutor).go();
    t.resolve();
    let exiled = t.g.current(found);
    assert_eq!(t.zone(exiled), Zone::Exile);
    t.set_step(P0, Step::PrecombatMain);
    exiled
}

#[test]
fn mana_may_be_spent_as_though_it_were_any_color() {
    cr!("609.4b");
    ruling!(
        "Opposition Agent",
        "You'll still pay all costs for a spell cast this way"
    );
    let mut t = TestGame::new(2);
    let bears = tutor_exiles(&mut t, "Grizzly Bears");
    t.lands(P0, "Mountain", 2);
    t.cast(P0, bears).go();
    t.resolve();
    let on_bf = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(on_bf.len(), 1);
    assert_eq!(t.obj_now(on_bf[0]).controller, P0);
}

#[test]
fn colorless_mana_symbols_still_need_colorless_mana() {
    cr!("609.4b", "107.4c");
    let mut t = TestGame::new(2);
    // {3}{C}: colored mana can't pay the {C}.
    let seer = tutor_exiles(&mut t, "Thought-Knot Seer");
    let mountains = t.lands(P0, "Mountain", 4);
    assert!(t.cast(P0, seer).try_go().is_err());
    // Four lands to tap again, one of them for {C}.
    t.g.tap(mountains[0]);
    t.lands(P0, "Wastes", 1);
    t.cast(P0, seer).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Thought-Knot Seer").len(), 1);
}

#[test]
fn an_opponents_cards_found_in_an_each_player_search_are_exiled() {
    cr!("701.23i");
    ruling!(
        "Opposition Agent",
        "Any other effects the spell or ability has will still apply."
    );
    // Natural Balance: "Each player who controls four or fewer lands may search their
    // library for up to X basic land cards and put them onto the battlefield, ..." Both
    // players search at once; the opponent's lands are exiled instead, P0's own enter.
    let mut t = TestGame::new(2);
    t.g.search_finds_by_default = true;
    t.battlefield(P0, "Opposition Agent");
    t.lands(P0, "Forest", 4);
    let mine = t.library_top(P0, "Forest");
    t.lands(P1, "Plains", 3);
    let theirs = [t.library_top(P1, "Plains"), t.library_top(P1, "Plains")];
    t.answer_yes(P0, true);
    t.answer_yes(P1, true);
    let spell = t.hand(P0, "Natural Balance");
    t.cast(P0, spell).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(mine)));
    for c in theirs {
        assert_eq!(t.zone(t.g.current(c)), Zone::Exile);
    }
    let lands = |t: &TestGame, p| {
        t.g.permanents_controlled_by(p)
            .iter()
            .filter(|o| t.g.obj(**o).chars.is(mtg_engine::types::CardType::Land))
            .count()
    };
    assert_eq!(lands(&t, P1), 3);
}

/// casting.rs fresh mutation sample, `2330:13`: mana spent as though it were mana of any
/// color may also pay an X that only black mana may pay (CR 609.4b: "Spend only black mana
/// on X" is a restriction on the mana's color). Consume Spirit ({X}{1}{B}) found by an
/// opponent's Demonic Tutor, cast with three Mountains and X = 1.
#[test]
fn mana_spent_as_any_color_pays_an_x_only_black_mana_may_pay() {
    cr!("609.4b", "107.3");
    ruling!(
        "Opposition Agent",
        "You'll still pay all costs for a spell cast this way"
    );
    let mut t = TestGame::new(2);
    let spirit = tutor_exiles(&mut t, "Consume Spirit");
    t.lands(P0, "Mountain", 3);
    t.cast(P0, spirit).x(1).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 19);
    assert_eq!(t.life(P0), 21);
}
