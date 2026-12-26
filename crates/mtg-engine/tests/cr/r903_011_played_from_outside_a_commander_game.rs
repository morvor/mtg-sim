//! CR 903.11: in a Commander game, cards from outside the game can't be brought in by an
//! effect that lets a player play or cast them from there, any more than by one that puts
//! them into a hand (`r903_commander.rs`).

use mtg_engine::card::card;
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn commander_game() -> TestGame {
    let mut t = TestGame::with_config(2, GameConfig::commander_game());
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The same play in a normal game and in a Commander game: whether the card comes in.
#[track_caller]
fn only_in_a_normal_game(play: impl Fn(&mut TestGame) -> bool) {
    cr!("903.11");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    assert!(play(&mut t), "in a normal game");
    let mut t = commander_game();
    assert!(!play(&mut t), "in a Commander game");
}

/// A card P0 owns outside the game.
fn outside(t: &mut TestGame, name: &str) -> ObjectId {
    t.g.add_to_sideboard(P0, vec![card(name)])[0]
}

/// Whether P0 can play the card now, by what they're offered and by trying.
fn can_play(t: &mut TestGame, c: ObjectId, land: bool) -> bool {
    t.g.turn.priority = Some(P0);
    let text = format!("card: {c:?}");
    let offered =
        t.g.legal_actions(P0)
            .iter()
            .any(|a| format!("{a:?}").contains(&text));
    let played = if land {
        t.play_land(P0, c).is_ok()
    } else {
        t.cast(P0, c).try_go().is_ok()
    };
    assert_eq!(offered, played);
    t.resolve_all();
    assert_eq!(t.on_battlefield(c), played);
    assert_eq!(matches!(t.zone(c), Zone::Outside(_)), !played);
    played
}

#[test]
fn wish_lets_you_play_nothing_from_outside_a_commander_game() {
    cr!("903.11", "601.3", "400.11b");
    // "You may play a card you own from outside the game this turn."
    for (name, land) in [("Savannah Lions", false), ("Wastes", true)] {
        only_in_a_normal_game(|t| {
            let c = outside(t, name);
            t.lands(P0, "Plains", 4);
            t.lands(P0, "Mountain", 1);
            let wish = t.hand(P0, "Wish");
            t.cast(P0, wish).go();
            t.resolve_all();
            can_play(t, c, land)
        });
    }
}

#[test]
fn the_holodeck_plays_only_graveyard_cards_in_a_commander_game() {
    cr!("903.11", "601.3", "400.11b");
    // "Once during each of your turns, you may play a permanent card you own from outside the
    // game or from your graveyard."
    for (name, land) in [("Savannah Lions", false), ("Wastes", true)] {
        only_in_a_normal_game(|t| {
            t.battlefield(P0, "The Holodeck");
            t.lands(P0, "Plains", 2);
            let c = outside(t, name);
            can_play(t, c, land)
        });
    }
    let mut t = commander_game();
    t.battlefield(P0, "The Holodeck");
    t.lands(P0, "Plains", 2);
    let c = t.graveyard(P0, "Savannah Lions");
    assert!(can_play(&mut t, c, false));
}

#[test]
fn spells_cast_as_an_effect_resolves_dont_come_from_outside_a_commander_game() {
    cr!("903.11", "608.2g");
    // "Cast any number of Eldrazi spells from among cards you own outside the game without
    // paying their mana costs."
    only_in_a_normal_game(|t| {
        let spawnsire = t.battlefield(P0, "Spawnsire of Ulamog");
        t.lands(P0, "Wastes", 20);
        let c = outside(t, "Artisan of Kozilek");
        t.answer_choose(P0, &[c.into()]);
        t.activate(P0, spawnsire, 1, &[]).unwrap();
        t.resolve_all();
        assert_eq!(matches!(t.zone(c), Zone::Outside(_)), !t.on_battlefield(c));
        t.on_battlefield(c)
    });
}

#[test]
fn a_search_outside_a_commander_game_finds_nothing_there() {
    cr!("903.11", "701.23a");
    // "... search your library, graveyard, and/or outside the game for an instant or sorcery
    // card you own, reveal it, and put it into your hand."
    only_in_a_normal_game(|t| {
        let c = outside(t, "Divination");
        t.answer_choose(P0, &[c.into()]);
        t.enter(P0, "Invasion of Arcavios // Invocation of the Founders");
        t.resolve_all();
        assert_eq!(
            matches!(t.zone(c), Zone::Outside(_)),
            !t.in_hand(P0, "Divination")
        );
        // It isn't offered either.
        let offered = t.offered().into_iter().any(|(_, d)| {
            matches!(d, decision::Decision::ChooseEntities { candidates, .. }
                if candidates.contains(&c.into()))
        });
        assert_eq!(offered, t.in_hand(P0, "Divination"));
        offered
    });
}
