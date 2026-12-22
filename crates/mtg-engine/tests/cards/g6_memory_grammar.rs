//! Grammar of the constructs compile-manual-triggers-memory-3 compiled, on neutral
//! wordings (the cards' own wordings are tested in `m_<card>.rs`): each checks what the
//! wording compiles to, plays it out on a custom card where that's cheap, and checks that
//! wordings the engine doesn't implement stay unsupported.

use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::decision::Answer;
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

/// "Note the number and kind of counters that were on that creature" and a return "with
/// the noted number and kind of counters on it", then "the other cards exiled this way"
/// attached to it (Tawnos's Coffin's construct, `kw/noted_counters.rs`), with another
/// delayed trigger and the other wordings of the last sentence.
#[test]
fn noted_counters_and_the_other_exiled_cards_returned_attached() {
    cr!("607.2e", "122.6", "303.4f", "603.7a");
    let text = "{1}: Exile target creature and all Auras attached to it. Note the number and kind of counters that were on that creature. At the beginning of the next end step, return that exiled card to the battlefield under its owner's control with the noted number and kind of counters on it. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature.";
    let a = compile(text, "Artifact").expect("compiles");
    let s = format!("{a:?}");
    assert!(
        s.contains("noted counters") && s.contains("noted_counters: true"),
        "{s}"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.add_counters(Entity::Object(bears), "+1/+1", 1, None);
    t.g.add_counters(Entity::Object(bears), "charge", 2, None);
    let aura = t.battlefield(P1, "Holy Strength");
    t.g.attach(aura, Entity::Object(bears));
    let gadget = enter(&mut t, P0, custom("Noting Gadget", "Artifact", None, text));
    t.lands(P0, "Swamp", 1);
    t.activate(P0, gadget, 0, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears") && t.in_exile("Holy Strength"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let back = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(back.len(), 1);
    let b = back[0];
    assert_eq!(t.counters(b, "+1/+1"), 1);
    assert_eq!(t.counters(b, "charge"), 2);
    // Not tapped: this wording doesn't say so.
    assert!(!t.obj_now(b).tapped);
    let auras = t.named_on_battlefield("Holy Strength");
    assert_eq!(auras.len(), 1);
    assert_eq!(t.obj_now(auras[0]).attached_to, Some(Entity::Object(b)));
    // A note without the return "with the noted ... counters", or the reverse, isn't
    // accepted (nothing would read the note, or there'd be no note to read).
    assert!(compile(
        "{1}: Exile target creature and all Auras attached to it. Note the number and kind of counters that were on that creature. At the beginning of the next end step, return that exiled card to the battlefield under its owner's control. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature.",
        "Artifact",
    )
    .is_err());
    assert!(compile(
        "{1}: Exile target creature and all Auras attached to it. At the beginning of the next end step, return that exiled card to the battlefield under its owner's control with the noted number and kind of counters on it. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature.",
        "Artifact",
    )
    .is_err());
}

/// "that creature's controller chooses a creature that ~ could enchant. If they do, return
/// ~ ... attached to that creature. If the player doesn't, return ~ ... as a non-Aura
/// enchantment. It loses "enchant creature" and gains "..."" (Takklemaggot's construct),
/// with another quoted ability about "that player" (fixed as the Aura returns,
/// `granted_captures::CAPTURED_PLAYER`).
#[test]
fn an_aura_returns_attached_to_a_chosen_creature_or_as_a_non_aura_enchantment() {
    cr!("303.4f", "611.2e", "608.2h");
    let text = "Enchant creature\nWhen enchanted creature is put into a graveyard, that creature's controller chooses a creature that ~ could enchant. If they do, return ~ to the battlefield under your control attached to that creature. If the player doesn't, return ~ to the battlefield under your control as a non-Aura enchantment. It loses \"enchant creature\" and gains \"At the beginning of that player's upkeep, that player loses 1 life.\"";
    compile(text, "Enchantment — Aura").expect("compiles");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = enter(
        &mut t,
        P0,
        custom("Neutral Leech", "Enchantment — Aura", None, text),
    );
    t.g.attach(aura, Entity::Object(bears));
    t.g.destroy(bears, None);
    t.settle();
    t.resolve_all();
    let back = t.named_on_battlefield("Neutral Leech");
    assert_eq!(back.len(), 1);
    let o = t.obj_now(back[0]);
    assert_eq!(o.controller, P0);
    assert!(o.attached_to.is_none() && !o.chars.has_subtype("Aura"));
    // P1 (the dead creature's controller) loses life at the beginning of their upkeep;
    // the Aura's controller doesn't at theirs.
    t.advance_to(P1, Step::Draw);
    assert_eq!(t.life(P1), 19);
    t.advance_to(P0, Step::Draw);
    assert_eq!((t.life(P0), t.life(P1)), (20, 19));
    // With a creature it could enchant (P0's Hill Giant), the creature's controller (P1)
    // must choose it: the Aura returns attached to it, still an Aura with its enchant
    // ability.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let aura = enter(
        &mut t,
        P0,
        custom("Neutral Leech", "Enchantment — Aura", None, text),
    );
    t.g.attach(aura, Entity::Object(bears));
    t.g.destroy(bears, None);
    t.settle();
    t.resolve_all();
    let back = t.named_on_battlefield("Neutral Leech");
    assert_eq!(back.len(), 1);
    let o = t.obj_now(back[0]);
    assert_eq!(o.controller, P0);
    assert_eq!(o.attached_to, Some(Entity::Object(giant)));
    assert!(o.chars.has_subtype("Aura"));
    t.advance_to(P1, Step::Draw);
    assert_eq!(t.life(P1), 20);
    // The quoted ability may refer only to "that player": its "you" would be read as them.
    assert!(compile(
        "Enchant creature\nWhen enchanted creature dies, that creature's controller chooses a creature that ~ could enchant. If they do, return ~ to the battlefield under your control attached to that creature. If the player doesn't, return ~ to the battlefield under your control as a non-Aura enchantment. It loses \"enchant creature\" and gains \"At the beginning of that player's upkeep, you draw a card and that player loses 1 life.\"",
        "Enchantment — Aura",
    )
    .is_err());
}

/// "Target spell's controller exiles it with [N] [kind] counters on it." and "At the
/// beginning of each of that player's upkeeps, if that card is exiled, remove a [kind]
/// counter from it. If the card has no [kind] counters on it, the player puts it onto the
/// stack as a copy of the original spell." (Ertai's Meddling's constructs) with another
/// number and kind of counter; the two paragraphs must name the same kind.
#[test]
fn a_spell_exiled_with_counters_put_back_as_a_copy() {
    cr!("603.7b", "707.10");
    let text = "Target spell's controller exiles it with two time counters on it.\nAt the beginning of each of that player's upkeeps, if that card is exiled, remove a time counter from it. If the card has no time counters on it, the player puts it onto the stack as a copy of the original spell.";
    let a = compile(text, "Instant").expect("compiles");
    let s = format!("{a:?}");
    assert!(
        s.contains("AsPlayer") && s.contains("\"time\"") && s.contains("ForRestOfGame"),
        "{s}"
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    let mut def = custom("Neutral Delay", "Instant", None, text);
    def.faces[0].chars.mana_cost = mtg_engine::mana::ManaCost::parse("{0}");
    let delay = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, delay).target(spell).go();
    t.resolve();
    let card = t.g.current(bolt);
    assert_eq!(t.zone(card), Zone::Exile);
    assert_eq!(t.counters(card, "time"), 2);
    // Each of P1's upkeeps (not P0's) takes one off; the last puts it onto the stack, a
    // copy of the original spell (its target), not cast.
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "time"), 2);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "time"), 1);
    assert_eq!(t.life(P0), 20);
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    let from = t.g.turn_events.len();
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    assert!(!t.g.turn_events[from..]
        .iter()
        .any(|e| matches!(e, mtg_engine::events::Event::SpellCast { .. })));
    assert!(compile(
        "Target spell's controller exiles it with two time counters on it.\nAt the beginning of each of that player's upkeeps, if that card is exiled, remove a time counter from it. If the card has no delay counters on it, the player puts it onto the stack as a copy of the original spell.",
        "Instant",
    )
    .is_err());
}

/// "{X}: You may choose a creature card in your hand whose mana cost could be paid by some
/// amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face
/// down as a 2/2 creature spell without paying its mana cost. If the creature that spell
/// becomes ... instead it's turned face up and ..." (Illusionary Mask's constructs): with
/// another activation restriction; "the mana you spent on {X}" needs the cost {X}.
#[test]
fn a_creature_card_cast_face_down_for_the_mana_spent_on_x() {
    cr!("708.4", "614.1a");
    let body = "You may choose a creature card in your hand whose mana cost could be paid by some amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face down as a 2/2 creature spell without paying its mana cost. If the creature that spell becomes as it resolves has not been turned face up and would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up and assigns or deals damage, is dealt damage, or becomes tapped.";
    let a = compile(
        &format!("{{X}}: {body} Activate only once each turn."),
        "Artifact",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(
        s.contains("face down as a 2/2") && s.contains("max_per_turn: Some(1)"),
        "{s}"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let giant = t.hand(P0, "Hill Giant");
    let mask = enter(
        &mut t,
        P0,
        custom(
            "Neutral Mask",
            "Artifact",
            None,
            &format!("{{X}}: {body} Activate only once each turn."),
        ),
    );
    t.lands(P0, "Mountain", 4);
    t.answer(P0, DecisionKind::X, Answer::Number(4));
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.answer_yes(P0, true);
    t.activate(P0, mask, 0, &[]).unwrap();
    t.resolve_all();
    t.g.recompute();
    let fd =
        t.g.battlefield
            .iter()
            .copied()
            .find(|o| t.obj(*o).face_down)
            .expect("a face-down creature");
    assert_eq!(t.pt(fd), (2, 2));
    // It would become tapped: it's turned face up instead, then becomes tapped.
    t.g.tap(fd);
    t.g.recompute();
    assert!(!t.obj_now(fd).face_down && t.obj_now(fd).tapped);
    assert_eq!(t.obj_now(fd).chars.name, "Hill Giant");
    // Once each turn.
    t.lands(P0, "Mountain", 2);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    assert!(t.activate(P0, mask, 0, &[]).is_err());
    assert!(compile(&format!("{{2}}: {body}"), "Artifact").is_err());
}
