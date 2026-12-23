//! CR 605.3a, 601.2g: a mana ability that costs mana (a filter, such as a Signet's
//! "{1}, {T}: Add {B}{G}") may be activated while paying a cost, its own cost paid first
//! with other mana. The automatic payment plans one such ability when a cost can't be
//! paid without it.

use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_signet_filters_a_forests_mana_to_cast_a_spell() {
    cr!("605.3a", "601.2g");
    let mut t = TestGame::new(2);
    let signet = t.battlefield(P0, "Golgari Signet");
    t.lands(P0, "Forest", 1);
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    assert!(t.obj_now(signet).tapped);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    // A Signet alone can't pay its own cost.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(t.cast(P0, bears).try_go().is_err());
    // Nor is {1}{G} paid with one Forest and a Signet when {2}{G} is needed.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Golgari Signet");
    t.lands(P0, "Forest", 1);
    let giant = t.hand(P0, "Centaur Courser");
    assert!(t.cast(P0, giant).try_go().is_err());
}

#[test]
fn a_filters_cost_is_paid_with_other_sources_keeping_pool_mana_for_the_spell() {
    cr!("605.3a", "601.2g");
    // {R} already in the pool, a Forest and a Golgari Signet pay {B}{R}{G}: the Forest's
    // {G} pays the Signet's {1}, and the {R} in the pool stays for the spell.
    let mut t = TestGame::new(2);
    let signet = t.battlefield(P0, "Golgari Signet");
    let forest = t.lands(P0, "Forest", 1)[0];
    t.g.players[P0.idx()].mana_pool.add_type(ManaType::R, 1);
    let thrinax = t.hand(P0, "Sprouting Thrinax");
    t.cast(P0, thrinax).go();
    assert!(t.obj_now(signet).tapped && t.obj_now(forest).tapped);
    assert!(t.g.player(P0).mana_pool.is_empty());
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Sprouting Thrinax").len(), 1);
}

/// What the rest of the cost needs isn't spent on the filter's own: with an Izzet Signet
/// ("{1}, {T}: Add {U}{R}."), Llanowar Elves and a land that makes {W} or {U}, the {1} comes
/// from the Elves for Mantis Rider ({U}{R}{W}), and from the land for Animar ({U}{R}{G}).
#[test]
fn a_filters_cost_is_paid_with_what_the_spell_doesnt_need() {
    cr!("605.3a", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    for spell in ["Mantis Rider", "Animar, Soul of Elements"] {
        for land in ["Azorius Guildgate", "Tundra"] {
            let mut t = TestGame::new(2);
            let permanents = [land, "Izzet Signet", "Llanowar Elves"].map(|n| t.battlefield(P0, n));
            let card = t.hand(P0, spell);
            t.cast(P0, card).go();
            assert!(permanents.iter().all(|p| t.obj_now(*p).tapped));
            t.resolve_all();
            assert_eq!(t.named_on_battlefield(spell).len(), 1);
        }
    }
    // The mana in the pool alike: {R}{G} there and the Signet pay for Goblin Flectomancer
    // ({U}{R}{R}), the {G} paying the {1}.
    for order in [["R", "G"], ["G", "R"]] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Izzet Signet");
        for ty in order {
            let ty = if ty == "R" { ManaType::R } else { ManaType::G };
            t.g.player_mut(P0).mana_pool.add_type(ty, 1);
        }
        let goblin = t.hand(P0, "Goblin Flectomancer");
        t.cast(P0, goblin).go();
        assert!(t.g.player(P0).mana_pool.is_empty());
    }
    // Celestial Prism ("{2}, {T}: Add one mana of any color.") for Goblin Electromancer
    // ({U}{R}): the {2} from the other two, not from the Island.
    let mut t = TestGame::new(2);
    let permanents =
        ["Island", "Celestial Prism", "Forest", "Llanowar Elves"].map(|n| t.battlefield(P0, n));
    let goblin = t.hand(P0, "Goblin Electromancer");
    t.cast(P0, goblin).go();
    assert!(permanents.iter().all(|p| t.obj_now(*p).tapped));
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Goblin Electromancer").len(), 1);
}
