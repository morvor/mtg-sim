//! "The [characteristic] of a [object]" (`Value::OfChosen`): each such value is a choice of
//! its own, made as the instruction that uses it is applied (CR 608.2d), whether a "where X
//! is" defines it or the instruction holds it. Custom cards: no printed card has two such
//! values or one held by an instruction (Stinging Study's is defined by "where X is").

use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// A sorcery compiled from oracle text with the real compiler.
fn sorcery(name: &str, text: &str) -> mtg_engine::card::CardDef {
    use mtg_engine::oracle::{self, CompileContext};
    let tl = TypeLine::parse("Sorcery");
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new(name),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

/// The candidates of the object choices P0 was asked to make since `from`.
fn object_choices(t: &TestGame, from: usize) -> Vec<Vec<Entity>> {
    t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

fn cast_and_resolve(t: &mut TestGame, def: mtg_engine::card::CardDef) {
    let card = t.custom(P0, def, Zone::Hand(P0));
    t.g.turn.priority = Some(P0);
    t.cast(P0, card).go();
    t.resolve_all();
}

#[test]
fn two_values_in_two_instructions_are_two_choices() {
    cr!("608.2d");
    interp!("of-chosen-values-chosen-separately");
    // Hill Giant (3/3) and Fog Bank (0/2): drawing for the Giant's power and gaining life for
    // the Bank's toughness is 3 cards and 2 life. One shared choice could give 3 and 3 or 0
    // and 2.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let bank = t.battlefield(P0, "Fog Bank");
    let def = sorcery(
        "Two Measures",
        "Draw X cards, where X is the power of a creature you control. Then you gain X life, where X is the toughness of a creature you control.",
    );
    let hand = t.hand_size(P0);
    let from = t.asked().len();
    t.answer_choose(P0, &[obj(giant)]);
    t.answer_choose(P0, &[obj(bank)]);
    cast_and_resolve(&mut t, def);
    assert_eq!(t.hand_size(P0), hand + 3);
    assert_eq!(t.life(P0), 22);
    assert_eq!(object_choices(&t, from).len(), 2);
}

#[test]
fn a_value_an_instruction_holds_is_asked_as_it_is_applied() {
    cr!("608.2d");
    interp!("of-chosen-values-chosen-separately");
    // "deals damage equal to the power of a creature you control": the damage is the
    // chosen creature's power, not the first candidate's.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let def = sorcery(
        "Measured Blast",
        "Measured Blast deals damage equal to the power of a creature you control to each opponent.",
    );
    let from = t.asked().len();
    t.answer_choose(P0, &[obj(giant)]);
    cast_and_resolve(&mut t, def);
    assert_eq!(t.life(P1), 17);
    let choices = object_choices(&t, from);
    assert_eq!(choices.len(), 1, "{choices:?}");
    assert!(choices[0].contains(&obj(bears)) && choices[0].contains(&obj(giant)));
    // The other answer: 2 damage.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    let def = sorcery(
        "Measured Blast",
        "Measured Blast deals damage equal to the power of a creature you control to each opponent.",
    );
    t.answer_choose(P0, &[obj(bears)]);
    cast_and_resolve(&mut t, def);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn two_values_in_one_sum_are_two_choices() {
    cr!("608.2d");
    interp!("of-chosen-values-chosen-separately");
    // "the power of a creature you control plus the toughness of a creature you control":
    // Hill Giant's power (3) plus Fog Bank's toughness (2) is 5.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let bank = t.battlefield(P0, "Fog Bank");
    let def = sorcery(
        "Summed Measures",
        "You gain X life, where X is the power of a creature you control plus the toughness of a creature you control.",
    );
    let from = t.asked().len();
    t.answer_choose(P0, &[obj(giant)]);
    t.answer_choose(P0, &[obj(bank)]);
    cast_and_resolve(&mut t, def);
    assert_eq!(t.life(P0), 25);
    assert_eq!(object_choices(&t, from).len(), 2);
}

#[test]
fn the_choices_put_before_instructions_arent_worded() {
    cr!("608.2d");
    interp!("of-chosen-values-chosen-separately");
    // The choice the compiler puts before an instruction holding such a value renders as
    // nothing: the text reads as written (or as its "where X is" equivalent).
    for (name, text, expected) in [
        (
            "Measured Blast",
            "Measured Blast deals damage equal to the power of a creature you control to each opponent.",
            "~ deals X damage to each opponent, where X is the power of a creature you control.",
        ),
        (
            "Summed Measures",
            "You gain X life, where X is the power of a creature you control plus the toughness of a creature you control.",
            "You gain X life, where X is the power of a creature you control plus the toughness of a creature you control.",
        ),
    ] {
        let def = sorcery(name, text);
        let face = &mtg_engine::oracle::render::render_card(&def)[0];
        assert!(face.gaps.is_empty(), "{:?}", face.gaps);
        assert_eq!(face.lines.join(" "), expected);
    }
}

#[test]
fn each_players_part_chooses_among_that_players_objects() {
    cr!("608.2d", "608.2e");
    interp!("of-chosen-values-chosen-separately");
    // "For each opponent, ~ deals damage to that player equal to the power of a creature that
    // player controls.": the choice is made in each opponent's part, among that player's
    // creatures (P1's Grizzly Bears or Hill Giant; P2's Llanowar Elves), not once before
    // the parts, when "that player" is no one (and P1's first creature taken unasked).
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.battlefield(P2, "Llanowar Elves");
    let def = sorcery(
        "Measured Volley",
        "For each opponent, Measured Volley deals damage to that player equal to the power of a creature that player controls.",
    );
    let from = t.asked().len();
    t.answer_choose(P0, &[obj(giant)]);
    cast_and_resolve(&mut t, def);
    assert_eq!((t.life(P1), t.life(P2)), (17, 19));
    let choices = object_choices(&t, from);
    assert!(
        choices
            .iter()
            .any(|c| c.len() == 2 && c.contains(&obj(bears)) && c.contains(&obj(giant))),
        "{choices:?}"
    );
}

#[test]
fn a_value_in_what_a_player_may_do_is_chosen_only_if_they_do_it() {
    cr!("608.2d");
    interp!("of-chosen-values-chosen-separately");
    // "You may have ~ deal damage equal to the power of a creature you control to each
    // opponent.": declined, no creature is chosen; accepted, the chosen one's power.
    let text = "You may have Measured Blast deal damage equal to the power of a creature you control to each opponent.";
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    let from = t.asked().len();
    t.answer_yes(P0, false);
    cast_and_resolve(&mut t, sorcery("Measured Blast", text));
    assert_eq!(t.life(P1), 20);
    assert!(object_choices(&t, from).is_empty());
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(giant)]);
    cast_and_resolve(&mut t, sorcery("Measured Blast", text));
    assert_eq!(t.life(P1), 17);
}
