//! CR 614.15: what a resolving spell or ability says about how a permanent it puts onto the
//! battlefield enters ("It enters with two additional +1/+1 counters on it if it's a
//! creature", "If a Hero enters this way, ...") is a self-replacement effect of that
//! instruction. It's judged on the permanent as it would exist on the battlefield (614.12),
//! a copy as what it copies (register
//! `conditional-entry-of-an-instruction-judged-after-copy-effects`), and it is about what
//! the instruction itself puts onto the battlefield, while it's carried out.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::add_mana;
use mtg_engine::events::MoveCause;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const P1P1: &str = "+1/+1";

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// `spell` returns `card` from P0's graveyard to the battlefield, as a copy of `model`: its
/// name there and its +1/+1 counters.
fn returned_as(spell: &str, card: &str, model: &str) -> (String, u32) {
    let mut t = main_phase();
    t.lands(P0, "Plains", 7);
    let model = t.battlefield(P1, model);
    let c = t.graveyard(P0, card);
    let s = t.hand(P0, spell);
    if spell == "What Must Be Done" {
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    }
    t.answer_choose(P0, &[model.into()]);
    t.cast(P0, s).target(c).go();
    t.resolve_all();
    let now = t.g.current(c);
    assert_eq!(t.zone(now), Zone::Battlefield, "{spell} {card}");
    (t.obj_now(now).name().to_string(), t.counters(now, P1P1))
}

#[test]
fn counters_if_its_a_creature_depend_on_what_a_copy_enters_as() {
    cr!("614.12", "614.15", "616.1c");
    interp!("conditional-entry-of-an-instruction-judged-after-copy-effects");
    for (spell, card, model, n) in [
        // "It enters with two additional +1/+1 counters on it if it's a creature." Phyrexian
        // Metamorph is a creature card; Sculpting Steel isn't.
        ("What Must Be Done", "Phyrexian Metamorph", "Sol Ring", 0),
        ("What Must Be Done", "Phyrexian Metamorph", "Ornithopter", 2),
        ("What Must Be Done", "Sculpting Steel", "Ornithopter", 2),
        // "If a creature enters this way, it enters with an additional +1/+1 counter on it."
        ("Recommission", "Sculpting Steel", "Ornithopter", 1),
        ("Recommission", "Sculpting Steel", "Sol Ring", 0),
        // "If a Hero enters this way, it enters with two additional +1/+1 counters on it."
        (
            "Heroic Return",
            "Clone",
            "Captain America, First Avenger",
            2,
        ),
        ("Heroic Return", "Clone", "Grizzly Bears", 0),
    ] {
        assert_eq!(
            returned_as(spell, card, model),
            (model.to_string(), n),
            "{spell}, {card} as {model}"
        );
    }
}

#[test]
fn an_instructions_effect_is_applied_before_the_permanents_own() {
    cr!("614.15", "616.1", "616.1a", "616.1e");
    // Diregraf Ghoul's "This creature enters tapped" and an opponent's Authority of the Consuls
    // are P0's to order; What Must Be Done's counters come first, with nothing to choose among.
    let orders = |t: &TestGame| {
        let asked = t.asked();
        let order = |d: &Decision| matches!(d, Decision::ChooseReplacement { .. });
        asked.iter().filter(|(_, d)| order(d)).count()
    };
    let card = || {
        card_from_text(
            "Old Ghoul",
            "{B}",
            "Legendary Creature — Zombie",
            Some((2, 2)),
            "This creature enters tapped.",
        )
    };
    for (authority, n) in [(false, 0), (true, 1)] {
        let mut t = main_phase();
        t.lands(P0, "Plains", 5);
        if authority {
            t.battlefield(P1, "Authority of the Consuls");
        }
        let ghoul = t.custom(P0, card(), Zone::Graveyard(P0));
        let s = t.hand(P0, "What Must Be Done");
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        t.cast(P0, s).target(ghoul).go();
        t.resolve_all();
        let now = t.g.current(ghoul);
        assert!(t.obj_now(now).tapped);
        assert_eq!((t.counters(now, P1P1), orders(&t)), (2, n));
    }
}

#[test]
fn counters_an_instruction_gives_are_only_for_what_it_puts_onto_the_battlefield() {
    cr!("614.15", "702.82a");
    // Thromok the Insatiable devours a Grizzly Bears as What Must Be Done returns it: with
    // Kalitas, the Bears are exiled "and create a 2/2 black Zombie creature token" instead.
    // The Zombie isn't what the spell returns.
    let mut t = main_phase();
    t.lands(P0, "Plains", 5);
    t.battlefield(P1, "Kalitas, Traitor of Ghet");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let thromok = t.graveyard(P0, "Thromok the Insatiable");
    let s = t.hand(P0, "What Must Be Done");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.answer_choose(P0, &[bears.into()]);
    t.cast(P0, s).target(thromok).go();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(bears)), Zone::Exile);
    // One creature devoured (one counter), and the spell's two.
    assert_eq!(t.counters(t.g.current(thromok), P1P1), 3);
    let zombie = t.named_on_battlefield("Zombie Token")[0];
    assert_eq!((t.counters(zombie, P1P1), t.pt(zombie)), (0, (2, 2)));
}

#[test]
fn counters_an_instruction_gives_are_over_with_the_instruction() {
    cr!("614.15", "614.17d");
    // Chief Montgomery Scott puts a Clone onto the battlefield, which would enter as a copy
    // of Dryad Arbor: with Worms of the Earth ("Lands can't enter the battlefield") it stays
    // in the hand. Elvish Piper puts it onto the battlefield the same turn, once the Worms
    // are gone.
    let mut t = main_phase();
    let scott = t.battlefield(P0, "Chief Montgomery Scott");
    t.lands(P0, "Forest", 2);
    let arbor = t.battlefield(P1, "Dryad Arbor");
    let giant = t.battlefield(P1, "Hill Giant");
    let worms = t.battlefield(P1, "Worms of the Earth");
    let clone = t.hand(P0, "Clone");
    add_mana(&mut t, P0, ManaType::C, 6);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[clone.into()]);
    t.answer_choose(P0, &[arbor.into()]);
    t.activate(P0, scott, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(clone)), Zone::Hand(P0));
    t.g.move_object(worms, Zone::Graveyard(P1), MoveCause::Effect, Some(P0));
    t.settle();
    let piper = t.battlefield(P0, "Elvish Piper");
    add_mana(&mut t, P0, ManaType::G, 1);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[clone.into()]);
    t.answer_choose(P0, &[giant.into()]);
    t.activate(P0, piper, 0, &[]).unwrap();
    t.resolve_all();
    let now = t.g.current(clone);
    assert_eq!(t.obj_now(now).name(), "Hill Giant");
    assert_eq!((t.counters(now, P1P1), t.pt(now)), (0, (3, 3)));
}

#[test]
fn x_of_the_counters_an_instruction_gives_is_the_spells_or_abilitys() {
    cr!("614.15", "107.3a", "107.3i");
    let text = "You may put a creature card from your hand onto the battlefield. It enters \
                with X additional +1/+1 counters on it if it's an Elf.";
    for (card, n) in [("Llanowar Elves", 3), ("Grizzly Bears", 0)] {
        let mut t = main_phase();
        let def = card_from_text("Elven Muster", "{X}{G}", "Sorcery", None, text);
        let spell = t.custom(P0, def, Zone::Hand(P0));
        let c = t.hand(P0, card);
        add_mana(&mut t, P0, ManaType::G, 4);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[c.into()]);
        t.cast(P0, spell).x(3).go();
        t.resolve_all();
        let now = t.g.current(c);
        assert!(t.on_battlefield(now));
        assert_eq!(t.counters(now, P1P1), n, "{card}");
        // An activated ability's X isn't that of the permanent it's on.
        let mut t = main_phase();
        let ability = format!("{{X}}, {{T}}: {text}");
        let def = card_from_text("Elven Herald", "{G}", "Creature", Some((1, 1)), &ability);
        let herald = t.custom(P0, def, Zone::Battlefield);
        let c = t.hand(P0, card);
        add_mana(&mut t, P0, ManaType::G, 3);
        t.answer(P0, DecisionKind::X, Answer::Number(3));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[c.into()]);
        t.activate(P0, herald, 0, &[]).unwrap();
        t.resolve_all();
        let now = t.g.current(c);
        assert!(t.on_battlefield(now));
        assert_eq!(t.counters(now, P1P1), n, "{card}");
    }
}
