//! CR 707.9b, 707.9d: a copy exception that adds a color ("it's a 1/1 red Balloon creature in
//! addition to its other colors and types") and the copied object's characteristic-defining
//! ability that defines its color (devoid, CR 702.114a). Register
//! `copy-exception-adding-a-color-copies-color-defining-abilities` (provisional), found by
//! the nversion-layers-3 review: the layer harness applies such an exception to the copied
//! values as the engine does, so it can't compare the two readings.

use mtg_engine::card::card;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

#[test]
fn a_color_added_by_a_copy_exception_leaves_devoid_copied() {
    cr!("707.9b", "707.9d", "702.114a", "613.3");
    interp!("copy-exception-adding-a-color-copies-color-defining-abilities");
    ruling!(
        "Forerunner of Slaughter",
        "A card with devoid is just colorless. It’s not colorless and the colors of mana in its mana cost."
    );
    supported("The Jolly Balloon Man");
    supported("Forerunner of Slaughter");
    // The Jolly Balloon Man: "{1}, {T}: Create a token that's a copy of another target
    // creature you control, except it's a 1/1 red Balloon creature in addition to its other
    // colors and types and it has flying and haste." Forerunner of Slaughter: {B}{R}, devoid.
    let mut t = TestGame::new(2);
    let man = t.battlefield(P0, "The Jolly Balloon Man");
    let forerunner = t.battlefield(P0, "Forerunner of Slaughter");
    t.lands(P0, "Mountain", 1);
    let before = t.g.battlefield.clone();
    t.activate(P0, man, 0, &[Entity::Object(forerunner)])
        .expect("The Jolly Balloon Man's ability");
    t.resolve_all();
    let tokens: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|id| !before.contains(id))
            .collect();
    assert_eq!(tokens.len(), 1);
    let c = t.obj_now(tokens[0]).chars.clone();
    assert_eq!(c.name, "Forerunner of Slaughter");
    assert!(c.has_subtype("Balloon"));
    assert!(c.has_keyword(KeywordKind::Flying) && c.has_keyword(KeywordKind::Haste));
    assert_eq!(t.pt(tokens[0]), (1, 1));
    // The exception adds red to the copied colors (707.9b) but, adding rather than setting
    // the colors, doesn't stop devoid from being copied (the reading registered): devoid, a
    // characteristic-defining ability, then makes the token colorless in layer 5 (613.3).
    // The other reading (707.9d's exemption names only types "in addition to its other
    // types") would leave devoid out and make the token black and red.
    assert!(c.has_keyword(KeywordKind::Devoid));
    assert!(c.colors.is_colorless(), "{:?}", c.colors);
}
