//! Mana Maze (compiled; was hand-written): `GameRule::CantCastSharingColorWithLastSpell`:
//! players can't cast spells that share a color with the spell most recently cast this
//! turn.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn same_color_as_the_last_spell_cant_be_cast() {
    cr!("601.3");
    ruling!(
        "Mana Maze",
        "Does not affect the first spell cast each turn."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Mana Maze");
    t.lands(P0, "Mountain", 3);
    t.lands(P0, "Forest", 2);
    let b1 = t.hand(P0, "Lightning Bolt");
    t.cast(P0, b1).target(P1).go();
    t.resolve();
    let b2 = t.hand(P0, "Lightning Bolt");
    assert!(t.cast(P0, b2).target(P1).try_go().is_err());
    // A green spell doesn't share a color with it.
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    // Now red is fine again.
    let b2 = t.g.current(b2);
    t.cast(P0, b2).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 14);
}

#[test]
fn the_restriction_ends_with_the_turn() {
    cr!("601.3");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Mana Maze");
    t.lands(P0, "Mountain", 1);
    t.lands(P1, "Mountain", 1);
    let b1 = t.hand(P0, "Lightning Bolt");
    t.cast(P0, b1).target(P1).go();
    t.resolve();
    t.advance_to(P1, Step::PrecombatMain);
    let b2 = t.hand(P1, "Lightning Bolt");
    t.cast(P1, b2).target(P0).go();
    t.resolve();
    assert_eq!(t.life(P0), 17);
}

#[test]
fn the_last_spells_colors_are_those_it_had_as_it_was_put_on_the_stack() {
    cr!("601.2a", "601.3");
    ruling!(
        "Mana Maze",
        "use the color at the time it was when you started announcement, not as it currently is on the stack"
    );
    use mtg_engine::decision::Answer;
    use mtg_engine::types::{Color, ColorSet};
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Mana Maze");
    // Painter's Servant, naming blue: "All cards that aren't on the battlefield, spells,
    // and permanents are the chosen color in addition to their other colors."
    let blue = Color::ALL.iter().position(|c| *c == Color::Blue).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(blue));
    let servant = t.enter(P0, "Painter's Servant");
    t.settle();
    t.lands(P0, "Mountain", 2);
    // Shrapnel Blast ("As an additional cost to cast this spell, sacrifice an artifact.")
    // is red and blue as it's put on the stack; the Servant, sacrificed to pay for it,
    // leaves it red by the time it becomes cast.
    let blast = t.hand(P0, "Shrapnel Blast");
    let spell = t.cast(P0, blast).target(P1).go();
    assert!(!t.on_battlefield(servant));
    t.g.recompute();
    assert_eq!(t.obj_now(spell).chars.colors, ColorSet::single(Color::Red));
    t.resolve();
    assert_eq!(t.life(P1), 15);
    // Opt is blue: it shares a color with the Blast as the Blast was announced.
    t.lands(P0, "Island", 2);
    let opt = t.hand(P0, "Opt");
    assert!(t.cast(P0, opt).try_go().is_err());
    // A green spell shares none.
    t.lands(P0, "Forest", 2);
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    // Now that the last spell cast is green, Opt is fine.
    let opt = t.g.current(opt);
    t.cast(P0, opt).go();
}
