//! Rollback identity: an action the engine reversed leaves the game as it was (see
//! `mtg_engine::properties::rollback_identity`).

use super::common::*;
use mtg_engine::mana::ManaCost;
use mtg_engine::object::Characteristics;
use mtg_engine::properties::*;
use mtg_engine::types::TypeLine;
use mtg_engine::*;
use std::sync::Arc;

#[test]
fn reversed_actions_leave_the_game_as_it_was() {
    cr!("734.1", "734.2");
    let mut checked = 0;
    for s in fixed_set() {
        let r = rollback_identity(&s).unwrap_or_else(|e| panic!("seed {}: {e}", s.seed));
        checked += r.rollbacks;
    }
    // The agents attempt actions that can't be completed often enough to test this.
    assert!(checked > 50, "only {checked} reversed actions");
}

/// Malformed answers (`choices::malformed`) may be actions given to decisions other than
/// priority (the target of an ability being activated), which the engine replaces with its
/// default; what a reversal undoes is the action the player began at priority, so the
/// check compares the game with the one at that priority decision, not with the game in
/// the middle of the action. Found by fuzzing (`crates/mtg-fuzz/seeds/game/
/// crash-rollback-malformed-action-answer`): Stitcher's Graft's equip ability, its target
/// answered with a land play, then the activation reversed as its cost couldn't be paid
/// (with a starting board of Pillar of Origins, whose mana only casts creature spells of
/// its type). These seeds give such a reversal on the first turn.
#[test]
fn reversals_are_checked_from_the_priority_decision_despite_malformed_answers() {
    cr!("734.1");
    let mut checked = 0;
    for (seed, rate) in [(25, 0.3), (27, 0.3), (27, 0.5)] {
        let mut s = setup(
            vec![
                deck("16 Forest, 4 Grizzly Bears"),
                deck("16 Plains, 4 Savannah Lions"),
            ],
            seed,
        );
        s.boards = vec![
            deck("Pillar of Origins, Grizzly Bears, Stitcher's Graft"),
            vec![],
        ];
        s.max_turns = 4;
        s.invalid_rate = rate;
        let r = rollback_identity(&s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        checked += r.rollbacks;
    }
    assert!(checked > 30, "only {checked} reversed actions");
}

/// A card with this mana cost, type line and rules text (an artifact's, a creature's or an
/// instant's), compiled with the real oracle compiler.
fn custom(name: &str, cost: &str, types: &str, pt: Option<(i32, i32)>, text: &str) -> CardDef {
    let tl = TypeLine::parse(types);
    let ctx = oracle::CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(compiled.unsupported.is_empty(), "{name}: {text}");
    let cost = ManaCost::parse(cost).unwrap();
    CardDef::custom(Characteristics {
        name: smol_str::SmolStr::new(name),
        colors: cost.colors(),
        mana_cost: Some(cost),
        card_types: tl.card_types,
        subtypes: tl.subtypes.into_iter().collect(),
        abilities: compiled.abilities,
        power: pt.map(|x| x.0),
        toughness: pt.map(|x| x.1),
        rules_text: Arc::from(text),
        ..Default::default()
    })
}

/// Two decks whose mana abilities do things to libraries while a spell is paid for, one with
/// a triggered mana ability that draws a card and one with real cards that make the damage a
/// land deals a mill, or the creature sacrificed a shuffle, and with spells and abilities
/// that can't be completed (no player has a Dragon to sacrifice), so that their mana is paid
/// and then the casting or activation reversed.
fn mana_abilities_that_stay(seed: u64) -> GameSetup {
    let many = |n: usize, c: CardDef| vec![Arc::new(c); n];
    let toll = |cost: &str| {
        let text =
            "As an additional cost to cast this spell, sacrifice a Dragon.\nYou gain 1 life.";
        custom("Dragon Toll", cost, "Instant", None, text)
    };
    let altar = |costs: &[&str]| {
        let effect = "You gain 1 life. Any player may activate this ability.";
        let ability = |c: &&str| format!("{c}, Sacrifice a Dragon: {effect}");
        let text: Vec<String> = costs.iter().map(ability).collect();
        custom("Dragon Altar", "{3}", "Artifact", None, &text.join("\n"))
    };
    let insight = custom(
        "Fertile Insight",
        "{G}",
        "Enchantment",
        None,
        "Whenever you tap a creature for mana, add an additional {G} and draw a card.",
    );
    let prism = custom(
        "Living Prism",
        "{1}{G}",
        "Creature — Construct",
        Some((1, 1)),
        "{1}, {T}: Add {R}{R}.",
    );
    let mut first = deck("3 Forest, 5 Llanowar Elves, 5 Birds of Paradise");
    first.extend(many(4, prism.clone()));
    let mut second = deck("8 Shivan Reef, 3 Darksteel Colossus, 6 Ornithopter");
    for cost in ["{G}", "{R}", "{R}{R}", "{1}{R}{G}", "{2}{R}{G/U}"] {
        first.extend(many(5, toll(cost)));
    }
    for cost in ["{U}", "{R}", "{U}{R}", "{2}{R}{U}", "{4}{R/G}"] {
        second.extend(many(5, toll(cost)));
    }
    let mut boards = vec![
        deck("3 Llanowar Elves, 3 Birds of Paradise"),
        deck("4 Shivan Reef, Angel of Suffering, Ashnod's Altar, Darksteel Colossus, Ornithopter"),
    ];
    boards[0].extend(many(1, insight));
    boards[0].extend(many(2, prism));
    boards[0].extend(many(1, altar(&["{G}", "{R}{R}", "{1}{G}", "{2}{G/U}"])));
    boards[1].extend(many(1, altar(&["{U}", "{R}", "{1}{R}", "{3}{R/G}"])));
    let mut s = setup(vec![first, second], seed);
    s.boards = boards;
    s.illegal_rate = 0.5;
    // The reversal of each of the first 30 actions is checked, later only one in five.
    s.max_turns = 4;
    s
}

/// A mana ability that did something to a library stays, whole, when the action it was
/// activated for is reversed (register `reversal-undoes-mana-abilities`), and everything else
/// is undone, whatever the players chose: which abilities paid for which, colors, what was
/// sacrificed.
#[test]
fn reversals_that_keep_mana_abilities_undo_everything_else() {
    cr!("734.1");
    interp!("reversal-undoes-mana-abilities");
    // Games until enough of the reversals kept one.
    let mut kept = 0;
    for seed in 1..=40 {
        let s = mana_abilities_that_stay(seed);
        let r = rollback_identity(&s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        kept += r.rollbacks_keeping_library_actions;
        if kept >= 20 {
            return;
        }
    }
    panic!("only {kept} reversals kept a mana ability");
}
