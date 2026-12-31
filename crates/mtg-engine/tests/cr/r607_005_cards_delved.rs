//! CR 607.1, 607.2q, 607.5: "exiled with it" (Ethereal Forager, Murktide Regent) and "exiled with
//! this creature's delve ability" (Soulflayer) are about the cards exiled with the delve ability
//! linked to the ability that asks: not about those a creature exiled with another delve ability
//! before it became a copy of one of them. A copy of the spell finds the original's (CR 707.10).
//! (Gurmag Angler that becomes Soulflayer is in `tests/rulings/no_mercy_copies_and_layers.rs`.)

use super::r601_audit_common::{add_mana, choose_objects, supported};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// P0 casts `name` from their hand with mana `symbols`.
fn cast(t: &mut TestGame, name: &str, symbols: &str, targets: &[ObjectId]) -> ObjectId {
    supported(name);
    for s in symbols.chars() {
        let ty = match s {
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            'G' => ManaType::G,
            _ => ManaType::C,
        };
        add_mana(t, P0, ty, 1);
    }
    let card = t.hand(P0, name);
    let targets: Vec<Entity> = targets.iter().map(|o| Entity::Object(*o)).collect();
    let spell = t.cast_with(P0, card, &targets);
    spell.unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// P0 casts `name`, exiling `cards` with delve.
fn delve(t: &mut TestGame, name: &str, symbols: &str, cards: [&str; 2]) -> ObjectId {
    let fuel = cards.map(|c| t.graveyard(P0, c));
    choose_objects(t, P0, &fuel);
    let spell = cast(t, name, symbols, &[]);
    assert!(fuel.iter().all(|c| t.zone(*c) == Zone::Exile), "{name}");
    spell
}

/// The creatures named `name`: the token, then the card.
fn token_and_card(t: &TestGame, name: &str) -> [ObjectId; 2] {
    let all = t.named_on_battlefield(name);
    let (tokens, cards): (Vec<_>, Vec<_>) = all.into_iter().partition(|o| t.obj(*o).is_token());
    assert_eq!((tokens.len(), cards.len()), (1, 1), "{}", t.dump_log());
    [tokens[0], cards[0]]
}

#[test]
fn a_creature_that_becomes_a_forager_returns_none_of_the_cards_it_delved() {
    cr!("607.1", "607.5", "607.2q", "702.66a");
    // Ethereal Forager itself returns one as it attacks. Gurmag Angler that becomes a copy of
    // one has none to return, and nor has a Forager: the abilities it has acquired are linked to
    // each other alone.
    for (own, symbols, copied) in [
        ("Ethereal Forager", "UUCC", false),
        ("Gurmag Angler", "BCCCC", true),
        ("Ethereal Forager", "UUCC", true),
    ] {
        let mut t = main_phase();
        let it = delve(&mut t, own, symbols, ["Shock", "Lightning Bolt"]);
        t.resolve_all();
        let it = t.g.current(it);
        if copied {
            let forager = t.battlefield(P1, "Ethereal Forager");
            choose_objects(&mut t, P0, &[forager]);
            cast(&mut t, "Cytoshape", "GUC", &[it]);
            t.resolve_all();
        }
        assert_eq!(t.obj_now(it).chars.name, "Ethereal Forager");
        t.g.objects[it.0 as usize].summoning_sick = false;
        t.answer_yes(P0, true);
        t.attack(&[(it, Entity::Player(P1))], &[]);
        t.resolve_all();
        let returned = usize::from(!copied);
        assert_eq!(t.hand_size(P0), returned, "{own}: {}", t.dump_log());
        assert_eq!(t.g.exile.len(), 2 - returned);
    }
}

#[test]
fn a_clone_that_delved_enters_as_a_murktide_regent_without_counters() {
    cr!("607.5", "607.2q", "702.66a", "707.5", "614.12");
    // Teval, Arbiter of Virtue gives Clone delve.
    let mut t = main_phase();
    supported("Teval, Arbiter of Virtue");
    t.battlefield(P0, "Teval, Arbiter of Virtue");
    let regent = t.battlefield(P1, "Murktide Regent");
    let clone = delve(&mut t, "Clone", "UC", ["Shock", "Lightning Bolt"]);
    t.answer_yes(P0, true);
    choose_objects(&mut t, P0, &[regent]);
    t.resolve_all();
    assert_eq!(t.obj_now(clone).chars.name, "Murktide Regent");
    assert_eq!(t.counters(clone, "+1/+1"), 0, "{}", t.dump_log());
}

#[test]
fn a_copied_spells_token_finds_the_cards_the_original_delved() {
    cr!("707.10", "607.2q", "702.66a", "608.3f");
    ruling!(
        "Double Major",
        "The rules that apply to a permanent spell becoming a permanent apply to a copy of a spell becoming a token."
    );
    // Double Major's copy has an exception, that it isn't legendary; Lithoform Engine's has none.
    for major in [true, false] {
        let copy = |t: &mut TestGame, spell: ObjectId| {
            if major {
                cast(t, "Double Major", "GU", &[spell]);
            } else {
                supported("Lithoform Engine");
                let engine = t.battlefield(P0, "Lithoform Engine");
                add_mana(t, P0, ManaType::C, 4);
                let index = 2; // "{4}, {T}: Copy target permanent spell you control."
                t.activate(P0, engine, index, &[Entity::Object(spell)])
                    .expect("copying the spell");
            }
            t.resolve_all();
        };
        let mut t = main_phase();
        let cards = ["Wind Drake", "Thraben Valiant"];
        let spell = delve(&mut t, "Soulflayer", "BBCC", cards);
        copy(&mut t, spell);
        for it in token_and_card(&t, "Soulflayer") {
            for k in [KeywordKind::Flying, KeywordKind::Vigilance] {
                assert!(t.obj(it).has_keyword(k), "{major} {k:?}");
            }
        }
        let mut t = main_phase();
        let cards = ["Shock", "Lightning Bolt"];
        let spell = delve(&mut t, "Murktide Regent", "UUCCC", cards);
        copy(&mut t, spell);
        let regents = token_and_card(&t, "Murktide Regent");
        let counters = regents.map(|it| t.counters(it, "+1/+1"));
        assert_eq!(counters, [2, 2], "{major}: {}", t.dump_log());
    }
}

#[test]
fn a_copy_of_a_spells_copy_finds_the_cards_the_original_delved() {
    cr!("707.10", "707.3", "607.2q", "702.66a", "608.3f");
    let mut t = main_phase();
    let mut spell = delve(
        &mut t,
        "Soulflayer",
        "BBCC",
        ["Wind Drake", "Thraben Valiant"],
    );
    for _ in 0..2 {
        cast(&mut t, "Double Major", "GU", &[spell]);
        t.resolve();
        spell = *t.g.stack.last().expect("the copy");
    }
    t.resolve_all();
    let all = t.named_on_battlefield("Soulflayer");
    assert_eq!(all.len(), 3, "{}", t.dump_log());
    for it in all {
        let has = |k| t.obj(it).has_keyword(k);
        assert!(has(KeywordKind::Flying) && has(KeywordKind::Vigilance));
    }
}
