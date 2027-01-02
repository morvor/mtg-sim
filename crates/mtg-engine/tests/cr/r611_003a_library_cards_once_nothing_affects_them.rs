//! An effect of a static ability on cards in libraries applies for as long as the permanent
//! with the ability is on the battlefield (CR 611.3a, 611.3b): then they have what's printed
//! on them again. Found with a test of another engine (docs/xmage-tests): the cards kept what
//! the effect made them, as characteristics in libraries are computed only while something
//! affects them.

use mtg_engine::keyword_impls::{phase_in, phase_out};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Painter's Servant, or a copy of it, enters under P0's control with that color chosen.
fn servant(t: &mut TestGame, name: &str, color: Color) -> ObjectId {
    let i = Color::ALL.iter().position(|c| *c == color).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    let id = t.enter(P0, name);
    t.settle();
    id
}

fn is(t: &TestGame, card: ObjectId, color: Color) -> bool {
    t.obj(card).chars.colors.contains(color)
}

#[test]
fn cards_in_libraries_lose_the_color_with_painters_servant() {
    cr!("611.3a", "611.3b", "105.3");
    ruling!(
        "Painter's Servant",
        "This ability affects every card in every game zone"
    );
    let mut t = TestGame::new(2);
    let forest = t.library_top(P1, "Forest");
    let bears = t.library_top(P0, "Grizzly Bears");
    let split = t.library_top(P0, "Fire // Ice");
    let before = t.obj(split).chars.colors;
    let servant = servant(&mut t, "Painter's Servant", Color::Blue);
    assert!(is(&t, forest, Color::Blue) && is(&t, bears, Color::Blue));
    t.g.destroy(servant, None);
    t.settle();
    assert!(t.obj(forest).chars.colors.is_colorless());
    assert!(!is(&t, bears, Color::Blue));
    assert!(is(&t, bears, Color::Green));
    assert_eq!(t.obj(split).chars.colors, before);
}

/// Humility takes the ability away in layer 6, when its effect has applied in layer 5: it
/// goes on affecting libraries, and what's put into one meanwhile, until the Servant leaves.
#[test]
fn cards_in_libraries_keep_the_color_though_humility_takes_the_ability_away() {
    cr!("613.6", "613.1e", "613.1f", "611.3a");
    let mut t = TestGame::new(2);
    let first = t.library_top(P1, "Forest");
    let servant = servant(&mut t, "Painter's Servant", Color::Blue);
    t.battlefield(P1, "Humility");
    t.settle();
    let second = t.library_top(P1, "Forest");
    t.settle();
    t.g.recompute();
    assert!(t.obj(servant).chars.abilities.is_empty());
    assert!(is(&t, first, Color::Blue) && is(&t, second, Color::Blue));
    t.g.destroy(servant, None);
    t.settle();
    assert!(!is(&t, first, Color::Blue) && !is(&t, second, Color::Blue));
}

/// A phased-out Servant is treated as though it doesn't exist; it chose the color all the same.
#[test]
fn cards_in_libraries_have_the_color_only_while_the_servant_is_phased_in() {
    cr!("702.26b", "702.26d", "611.3a");
    let mut t = TestGame::new(2);
    let forest = t.library_top(P1, "Forest");
    let servant = servant(&mut t, "Painter's Servant", Color::Blue);
    phase_out(&mut t.g, vec![servant]);
    t.settle();
    assert!(!is(&t, forest, Color::Blue));
    phase_in(&mut t.g, servant);
    t.settle();
    assert!(is(&t, forest, Color::Blue));
}

/// What a copy of the Servant does begins as soon as it's there, and ends with it.
#[test]
fn cards_in_libraries_have_the_colors_of_every_servant_there() {
    cr!("611.3a", "707.2");
    let mut t = TestGame::new(2);
    let forest = t.library_top(P1, "Forest");
    let red = servant(&mut t, "Painter's Servant", Color::Red);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(red)]);
    let blue = servant(&mut t, "Clone", Color::Blue);
    assert_eq!(&*t.obj(blue).chars.name, "Painter's Servant");
    let colors = |t: &TestGame| [Color::Red, Color::Blue].map(|c| is(t, forest, c));
    assert_eq!(colors(&t), [true, true]);
    t.g.destroy(red, None);
    t.settle();
    assert_eq!(colors(&t), [false, true]);
    t.g.destroy(blue, None);
    t.settle();
    assert_eq!(colors(&t), [false, false]);
}
