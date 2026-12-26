//! CR 716.3: a player who may play an adventurer card chooses whether to play it normally or
//! as an Adventure, also when an effect lets them play it as the effect resolves. A land card
//! with an Adventure (Lindblum // Mage Siege) is played as the land or cast as the Adventure.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";

/// What became of `card`, on top of P0's library as Djinn of Wishes' ability resolves in
/// `turn`'s main phase ("Reveal the top card of your library. You may play that card without
/// paying its mana cost. If you don't, exile it."): whether P0 was asked how to play it, the
/// zone it's in and the number of Wizard tokens Mage Siege created. `way`: P0's choice, casting
/// it (0) or playing it as a land (1).
fn wish(
    card: &str,
    turn: PlayerId,
    land_played: bool,
    way: usize,
    other: Option<&str>,
) -> (bool, Zone, usize) {
    let mut t = TestGame::new(2);
    t.set_step(turn, Step::PrecombatMain);
    t.lands(P0, "Island", 4);
    let djinn = t.enter(P0, "Djinn of Wishes");
    if land_played {
        let island = t.hand(P0, "Island");
        t.play_land(P0, island).unwrap();
    }
    if let Some(other) = other {
        t.battlefield(P1, other);
    }
    let top = t.library_top(P0, card);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(way));
    t.activate(P0, djinn, 0, &[]).unwrap();
    t.resolve_all();
    let asked = t.asked().iter().any(|(_, d)| {
        matches!(d, Decision::ChooseOption { prompt, options, .. }
            if prompt == "Choose how to play it"
                && *options == ["Cast Mage Siege", "Play Lindblum, Industrial Regency"])
    });
    let wizards = t.named_on_battlefield("Wizard Token").len();
    (asked, t.zone(t.g.current(top)), wizards)
}

#[test]
fn an_effect_that_plays_a_land_card_with_an_adventure_plays_either() {
    cr!("716.3", "716.3a", "716.3d", "305.2", "305.3", "608.2g");
    let (me, them) = (P0, P1);
    // Cast as Mage Siege, it's on an adventure in exile afterward.
    let cast = |asked| (asked, Zone::Exile, 1);
    assert_eq!(wish(LINDBLUM, me, false, 0, None), cast(true));
    assert_eq!(
        wish(LINDBLUM, me, false, 1, None),
        (true, Zone::Battlefield, 0)
    );
    // The land can't be played with no land play left, or during another player's turn.
    assert_eq!(wish(LINDBLUM, me, true, 1, None), cast(false));
    assert_eq!(wish(LINDBLUM, them, false, 1, None), cast(false));
    // Nor can the Adventure be cast against Drannith Magistrate ("Your opponents can't cast
    // spells from anywhere other than their hands."): it's the land, or nothing.
    let magistrate = Some("Drannith Magistrate");
    let land = wish(LINDBLUM, me, false, 0, magistrate);
    assert_eq!(land, (false, Zone::Battlefield, 0));
    assert_eq!(
        wish(LINDBLUM, me, true, 0, magistrate),
        (false, Zone::Exile, 0)
    );
    // A land card without one is played as the land, and can't be cast instead (CR 305.9).
    let forest = |land_played| wish("Forest", me, land_played, 0, None);
    assert_eq!(forest(false), (false, Zone::Battlefield, 0));
    assert_eq!(forest(true), (false, Zone::Exile, 0));
}
