//! CR 611.2e with a condition about the permanent itself: "Whenever a creature an opponent
//! controls dies, you may pay {1}{B}. If you do, return that card to the battlefield under your
//! control. If it's a creature, it's a Zombie in addition to its other creature types." (Lim-Dûl
//! the Necromancer). The creature enters as a Zombie; a permanent that isn't a creature as it
//! enters is never made one.

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

const LIM_DUL: &str = "Lim-Dûl the Necromancer";

/// P0 controls Lim-Dûl, and two Swamps to pay for its ability with.
fn lim_dul() -> TestGame {
    supported(LIM_DUL);
    let mut t = TestGame::new(2);
    t.battlefield(P0, LIM_DUL);
    t.lands(P0, "Swamp", 2);
    t.answer_yes(P0, true);
    t
}

/// `id` dies, with Lim-Dûl's ability waiting on the stack.
fn dies(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
}

/// "Whenever this creature or another Zombie enters, all non-Zombie creatures get -1/-1 until
/// end of turn." (Noxious Ghoul) sees a Zombie enter.
#[test]
fn the_creature_lim_dul_returns_enters_as_a_zombie() {
    cr!("611.2e", "603.6a");
    let mut t = lim_dul();
    t.battlefield(P0, "Noxious Ghoul");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    dies(&mut t, bears);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(t.obj_now(bears).controller, P0);
    assert!(t.obj_now(bears).chars.has_subtype("Zombie"));
    assert!(t.obj_now(bears).chars.has_subtype("Bear"));
    // The Ghoul's -1/-1, on the creatures that aren't Zombies only.
    assert_eq!(t.pt(giant), (2, 2));
    assert_eq!(t.pt(bears), (2, 2));
}

/// P0 controls Metallic Mimic naming `ty`: "Each other creature you control of the chosen type
/// enters with an additional +1/+1 counter on it."
fn mimic_naming(t: &mut TestGame, ty: &str) {
    let named = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == ty)
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(named));
    t.enter(P0, "Metallic Mimic");
    t.settle();
}

/// Metallic Mimic's effect applies to the creature as it would exist on the battlefield
/// (CR 614.12).
#[test]
fn the_creature_lim_dul_returns_enters_with_the_counter_zombies_enter_with() {
    cr!("611.2e", "614.12");
    let mut t = lim_dul();
    mimic_naming(&mut t, "Zombie");
    let bears = t.battlefield(P1, "Grizzly Bears");
    dies(&mut t, bears);
    t.resolve_all();
    let bears = t.g.current(bears);
    assert_eq!(plus_counters(&t, bears), 1);
}

/// Obsidian Battle-Axe (Kindred Artifact — Warrior Equipment), a creature under March of the
/// Machines, dies. Kindred cards have creature types (CR 308.2), but if March of the Machines
/// is gone as the ability resolves, the Axe isn't a creature as it enters: it isn't a Zombie,
/// and doesn't become one when another March of the Machines makes it a creature.
#[test]
fn a_kindred_card_that_enters_as_no_creature_is_never_a_zombie() {
    cr!("611.2e", "308.2", "205.3d");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    for march_stays in [true, false] {
        let mut t = lim_dul();
        let march = t.battlefield(P1, "March of the Machines");
        let axe = t.battlefield(P1, "Obsidian Battle-Axe");
        t.settle();
        assert!(t.obj_now(axe).is_creature());
        dies(&mut t, axe);
        if !march_stays {
            t.g.destroy(march, None);
            t.settle();
        }
        t.resolve_all();
        let axe = t.g.current(axe);
        assert_eq!(t.obj_now(axe).controller, P0);
        assert_eq!(t.obj_now(axe).is_creature(), march_stays);
        assert_eq!(t.obj_now(axe).chars.has_subtype("Zombie"), march_stays);
        t.battlefield(P1, "March of the Machines");
        t.settle();
        assert!(t.obj_now(axe).is_creature());
        assert_eq!(t.obj_now(axe).chars.has_subtype("Zombie"), march_stays);
        assert!(t.obj_now(axe).chars.has_subtype("Warrior"));
    }
}

/// A sorcery with this text, compiled from it with the real compiler; `None` if it isn't
/// understood.
fn sorcery(text: &str) -> Option<mtg_engine::card::CardDef> {
    use mtg_engine::oracle::{self, CompileContext};
    let tl = mtg_engine::types::TypeLine::parse("Sorcery");
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    let chars = mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new("Probe"),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    };
    let understood = compiled.unsupported.is_empty();
    understood.then(|| mtg_engine::card::CardDef::custom(chars))
}

/// P0 returns the card `name` with the sorcery, with Metallic Mimic naming Robot.
fn returned_with(def: &mtg_engine::card::CardDef, name: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    mimic_naming(&mut t, "Robot");
    let card = t.graveyard(P0, name);
    let spell = t.custom(P0, def.clone(), Zone::Hand(P0));
    t.cast(P0, spell).target(card).go();
    t.resolve_all();
    let card = t.g.current(card);
    assert!(t.on_battlefield(card), "{name}");
    (t, card)
}

/// "If it's a noncreature artifact, it's a ... creature": what the permanent is said to be
/// doesn't count for whether it's said (a wording no card has yet), as it enters (Metallic
/// Mimic's counter) and afterwards.
#[test]
fn the_condition_is_about_the_permanent_without_what_it_says() {
    cr!("611.2e", "614.12");
    let def = sorcery(
        "Return target artifact card from your graveyard to the battlefield. If it's a \
         noncreature artifact, it's a 3/3 Robot artifact creature in addition to its other types.",
    )
    .expect("understood");
    let (t, stone) = returned_with(&def, "Mind Stone");
    assert!(t.obj_now(stone).chars.has_subtype("Robot"));
    assert_eq!(t.pt(stone), (4, 4));
    let (t, thopter) = returned_with(&def, "Ornithopter");
    assert!(!t.obj_now(thopter).chars.has_subtype("Robot"));
    assert_eq!(t.pt(thopter), (0, 2));
}

/// The sentence after the one with the condition has none: read so, or not at all (wordings no
/// card has yet).
#[test]
fn a_sentence_after_the_condition_holds_whatever_the_permanent_is() {
    cr!("608.2c");
    let text = |then: &str| {
        format!(
            "Return target artifact card from your graveyard to the battlefield. If it's a \
             creature, it's a Zombie with vigilance in addition to its other types. {then}"
        )
    };
    if let Some(def) = sorcery(&text("It gains haste.")) {
        for (name, zombie) in [("Ornithopter", true), ("Mind Stone", false)] {
            let (t, card) = returned_with(&def, name);
            let chars = &t.obj_now(card).chars;
            assert_eq!(chars.has_subtype("Zombie"), zombie, "{name}");
            assert!(chars.has_keyword(KeywordKind::Haste), "{name}");
        }
    }
    if let Some(def) = sorcery(&text("It loses all other abilities.")) {
        let (t, stone) = returned_with(&def, "Mind Stone");
        assert!(t.obj_now(stone).chars.abilities.is_empty());
    }
}
