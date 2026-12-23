//! Grammar of the constructs compile-manual-triggers-memory-2 compiled, on neutral
//! wordings (the cards' own wordings are tested in `m_<card>.rs`): each checks what the
//! wording compiles to, plays it out on a custom card where that's cheap, and checks that
//! wordings the engine doesn't implement stay unsupported.

use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The abilities `text` compiles to on a card named "Neutral" with type line `tl`, or the
/// unsupported text.
fn compile(text: &str, tl: &str) -> Result<Vec<Ability>, Vec<String>> {
    let tl = mtg_engine::types::TypeLine::parse(tl);
    let ctx = mtg_engine::oracle::CompileContext {
        card_name: "Neutral",
        full_name: "Neutral",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: Some("2"),
        toughness: Some("2"),
    };
    let c = mtg_engine::oracle::compile(text, &ctx);
    if c.unsupported.is_empty() {
        Ok(c.abilities)
    } else {
        Err(c.unsupported)
    }
}

/// A custom card named `name` with type line `tl`, power and toughness `pt` and `text`,
/// every ability of which compiles.
fn custom(name: &str, tl: &str, pt: Option<(i32, i32)>, text: &str) -> CardDef {
    let abilities = compile(text, tl).expect("compiles");
    let tl = mtg_engine::types::TypeLine::parse(tl);
    CardDef::custom(mtg_engine::object::Characteristics {
        name: name.into(),
        supertypes: tl.supertypes,
        card_types: tl.card_types,
        subtypes: tl.subtypes.into_iter().collect(),
        power: pt.map(|p| p.0),
        toughness: pt.map(|p| p.1),
        abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

/// `def` enters the battlefield under `p`'s control (its enters triggers trigger).
fn enter(t: &mut TestGame, p: PlayerId, def: CardDef) -> ObjectId {
    let id =
        t.g.create_card_object(std::sync::Arc::new(def), p, Zone::Nowhere);
    t.g.move_object(id, Zone::Battlefield, MoveCause::Effect, Some(p))
        .expect("entered")
}

#[test]
fn attach_it_to_a_player_as_it_transforms() {
    let a = compile(
        "As this permanent transforms into Neutral, attach it to a player.",
        "Enchantment — Aura Curse",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(s.contains("Transforms") && s.contains("Attach"), "{s}");
    // Only "a player": the engine has no "attach it to an opponent" choice.
    assert!(compile(
        "As this permanent transforms into Neutral, attach it to an opponent.",
        "Enchantment — Aura Curse",
    )
    .is_err());
}

#[test]
fn power_and_toughness_of_the_last_creature_card_exiled_with_it() {
    cr!("607.2a", "613.4b");
    let text = "When ~ enters, you may exile target nontoken creature.\nAs long as a card exiled with ~ is a creature card, ~ has the power and toughness of the last creature card exiled with it.";
    let a = compile(text, "Artifact Creature — Golem").expect("compiles");
    let s = format!("{a:?}");
    assert!(
        s.contains("SetPT") && s.contains("Last") && !s.contains("CreatureTypesOf"),
        "{s}"
    );
    // Played out: it has the Wurm's power and toughness, not its creature types.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer_targets(P0, &[wurm.into()]);
    t.answer_yes(P0, true);
    let golem = enter(
        &mut t,
        P0,
        custom(
            "Copy Golem",
            "Artifact Creature — Golem",
            Some((1, 1)),
            text,
        ),
    );
    assert_eq!(t.pt(golem), (1, 1));
    t.resolve_all();
    assert!(t.in_exile("Craw Wurm"));
    assert_eq!(t.pt(golem), (6, 4));
    let o = t.obj_now(golem);
    assert!(o.chars.has_subtype("Golem") && !o.chars.has_subtype("Wurm"));
    // A quality the engine doesn't take ("colors") isn't accepted.
    assert!(compile(
        "As long as a card exiled with ~ is a creature card, ~ has the colors of the last creature card exiled with it.",
        "Artifact Creature — Golem",
    )
    .is_err());
    // Nor the characteristics of a card there may be none of: without the condition, or
    // with a condition about other cards, they'd be taken from no card (0/0).
    assert!(compile(
        "~ has the power and toughness of the last creature card exiled with it.",
        "Artifact Creature — Golem",
    )
    .is_err());
    assert!(compile(
        "As long as a card exiled with ~ is a land card, ~ has the power and toughness of the last creature card exiled with it.",
        "Artifact Creature — Golem",
    )
    .is_err());
}

#[test]
fn self_and_one_object_of_each_name_as_a_cost() {
    cr!("602.2b", "118.3");
    let text =
        "Sacrifice ~ and creatures you control named Grizzly Bears and Hill Giant: Draw a card.";
    let a = compile(text, "Artifact").expect("compiles");
    let s = format!("{a:?}");
    assert!(
        s.contains("SacrificeSelf") && s.matches("Named").count() == 2,
        "{s}"
    );
    // The names as printed.
    assert!(
        s.contains("Named(\"Grizzly Bears\")") && s.contains("Named(\"Hill Giant\")"),
        "{s}"
    );
    // Played out: with only the Bears, it can't be activated; with both, the source and
    // one creature of each name are sacrificed.
    let mut t = TestGame::new(2);
    let relic = t.custom(
        P0,
        custom("Relic", "Artifact", None, text),
        Zone::Battlefield,
    );
    t.battlefield(P0, "Grizzly Bears");
    assert!(t.activate(P0, relic, 0, &[]).is_err());
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P0, "Grizzly Bears");
    t.library_top(P0, "Island");
    t.activate(P0, relic, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Relic") && t.in_graveyard(P0, "Hill Giant"));
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn token_with_the_triggered_abilities_of_the_cards_the_cost_exiled() {
    cr!("111.3", "400.7j", "603.6a");
    interp!("cost-exiled-cards-include-the-source");
    let text = "At the beginning of your upkeep, you gain 1 life.\n{T}, Exile ~ and artifacts you control named Ichor Wellspring and Mind Stone: Create a 4/4 black Horror creature token with flying and all triggered abilities of the exiled cards.";
    let a = compile(text, "Artifact").expect("compiles");
    assert!(format!("{a:?}").contains("AddAbilitiesOf"));
    // Played out: the Horror has the source's own upkeep trigger and Ichor Wellspring's
    // enters-or-dies trigger (Mind Stone has none), as part of its definition, so its
    // enters trigger draws a card.
    let mut t = TestGame::new(2);
    let relic = t.custom(
        P0,
        custom("Relic", "Artifact", None, text),
        Zone::Battlefield,
    );
    t.battlefield(P0, "Ichor Wellspring");
    t.battlefield(P0, "Mind Stone");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    t.activate(P0, relic, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Relic") && t.in_exile("Ichor Wellspring") && t.in_exile("Mind Stone"));
    let mut horror = t.named_on_battlefield("Horror Token");
    horror.extend(t.named_on_battlefield("Horror"));
    assert_eq!(horror.len(), 1);
    let texts: Vec<String> = t
        .obj_now(horror[0])
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Triggered(_)))
        .map(|a| a.text.to_string())
        .collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts.iter().any(|x| x.contains("upkeep")), "{texts:?}");
    assert_eq!(t.hand_size(P0), 1);
    // Without a cost that exiled them, "the exiled cards" has no referent here.
    assert!(compile(
        "{T}: Create a 4/4 black Horror creature token with flying and all triggered abilities of the exiled cards.",
        "Artifact",
    )
    .is_err());
}

#[test]
fn a_static_effect_that_continues_after_its_source_leaves() {
    cr!("611.3a", "514.2");
    interp!("static-effect-continuing-after-its-source-leaves-keeps-its-objects");
    let a = compile(
        "Each noncreature artifact loses all abilities and becomes an artifact creature with power and toughness each equal to its mana value. If ~ leaves the battlefield, this effect continues until end of turn.",
        "Enchantment",
    )
    .expect("compiles");
    let AbilityKind::Static(s) = &a[0].kind else {
        panic!("{a:?}");
    };
    assert!(matches!(s.lingers, Some(Duration::EndOfTurn)), "{s:?}");
    // Played out with an anthem: every creature its controller controls is pumped until end
    // of turn, one entering later too.
    let text = "Creatures you control get +1/+1. If ~ leaves the battlefield, this effect continues until end of turn.";
    let mut t = TestGame::new(2);
    let anthem = t.custom(
        P0,
        custom("Anthem", "Enchantment", None, text),
        Zone::Battlefield,
    );
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert_eq!(t.pt(bears), (3, 3));
    t.g.destroy(anthem, None);
    t.settle();
    assert!(t.in_graveyard(P0, "Anthem"));
    assert_eq!(t.pt(bears), (3, 3));
    let giant = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    assert_eq!(t.pt(giant), (4, 4));
    assert_eq!(t.pt(theirs), (3, 3));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(giant), (3, 3));
    assert_eq!(t.pt(bears), (2, 2));
    // Another wording of the rider isn't taken, nor a conditional static ability with it
    // (the rule keeping the effect going has no condition to check).
    assert!(compile(
        "Each noncreature artifact is an artifact creature with power and toughness each equal to its mana value. If ~ leaves the battlefield, this effect continues until your next turn.",
        "Enchantment",
    )
    .is_err());
    assert!(compile(
        "As long as you control a Forest, creatures you control get +1/+1. If ~ leaves the battlefield, this effect continues until end of turn.",
        "Enchantment",
    )
    .is_err());
}

#[test]
fn counters_put_with_this_and_a_delayed_ability_for_the_rest_of_the_game() {
    cr!("603.7b", "603.7e", "122.1");
    let text = "{T}: Put an ice counter on target creature.\nWhen ~ is put into a graveyard from the battlefield, at the beginning of each of your upkeeps for the rest of the game, remove all ice counters from a creature that an ice counter was put onto with ~ but that an ice counter has not been removed from with ~.";
    let a = compile(text, "Artifact").expect("compiles");
    let s = format!("{a:?}");
    assert!(
        s.contains("ForRestOfGame") && s.contains("counter put onto it with ~"),
        "{s}"
    );
    // Played out: the relic put an ice counter on the Bears; after the relic dies, P0's
    // next upkeep (not P1's) removes all the Bears' ice counters, one put by another
    // effect too (counters of a kind are interchangeable); the Giant, whose counter came
    // from elsewhere, keeps it. And again at P0's following upkeep: nothing is left to do.
    let mut t = TestGame::new(2);
    let relic = t.custom(
        P0,
        custom("Relic", "Artifact", None, text),
        Zone::Battlefield,
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.activate(P0, relic, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(bears, "ice"), 1);
    t.g.add_counters(Entity::Object(bears), "ice", 1, None);
    t.g.add_counters(Entity::Object(giant), "ice", 1, None);
    t.g.destroy(relic, None);
    t.settle();
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(bears, "ice"), 2, "not at P1's upkeep");
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(bears, "ice"), 0);
    assert_eq!(t.counters(giant, "ice"), 1);
    t.g.add_counters(Entity::Object(bears), "ice", 1, None);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(bears, "ice"), 1, "it no longer qualifies");
    // Different kinds of counters aren't one quality.
    assert!(compile(
        "When ~ dies, at the beginning of each of your upkeeps for the rest of the game, remove all ice counters from a creature that an ice counter was put onto with ~ but that a mire counter has not been removed from with ~.",
        "Artifact",
    )
    .is_err());
}
