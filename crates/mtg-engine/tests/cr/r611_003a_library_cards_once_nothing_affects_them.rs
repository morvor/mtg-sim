//! An effect of a static ability on cards in libraries applies for as long as the permanent
//! with the ability is on the battlefield (CR 611.3a, 611.3b): then they have what's printed
//! on them again. Found with a test of another engine (docs/xmage-tests): the cards kept what
//! the effect made them, as characteristics in libraries are computed only while something
//! affects them.

use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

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
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(blue));
    let servant = t.enter(P0, "Painter's Servant");
    t.settle();
    let is_blue = |t: &TestGame, c: ObjectId| t.obj(c).chars.colors.contains(Color::Blue);
    assert!(is_blue(&t, forest) && is_blue(&t, bears));
    t.g.destroy(servant, None);
    t.settle();
    assert!(t.obj(forest).chars.colors.is_colorless());
    assert!(!is_blue(&t, bears));
    assert!(t.obj(bears).chars.colors.contains(Color::Green));
    assert_eq!(t.obj(split).chars.colors, before);
}
