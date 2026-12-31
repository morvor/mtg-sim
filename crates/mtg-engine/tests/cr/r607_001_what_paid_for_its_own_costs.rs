//! CR 607.1, 607.2q: "the sacrificed creature", "the discarded card", "the exiled card" and the
//! cards "exiled with" a permanent are what paid for the cost an ability of the spell itself asks
//! for: not what paid for a cost another ability adds to it (the casualty Anhelo, the Painter
//! gives it, retrace, jump-start) or lets it be cast for (the escape of Underworld Breach). A copy
//! of the spell finds what paid for the original (CR 707.10).

use super::r601_audit_common::{add_mana, choose_objects, supported};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const ESCAPE: CastMethod = CastMethod::Keyword(KeywordKind::Escape);

/// P0's precombat main phase, with P0's permanents `ours`.
fn main_phase(ours: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    for name in ours {
        supported(name);
        t.battlefield(P0, name);
    }
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn mana(t: &mut TestGame, symbols: &str) {
    for s in symbols.chars() {
        let ty = match s {
            'W' => ManaType::W,
            'U' => ManaType::U,
            'B' => ManaType::B,
            'R' => ManaType::R,
            'G' => ManaType::G,
            _ => ManaType::C,
        };
        add_mana(t, P0, ty, 1);
    }
}

/// `cards` in P0's graveyard.
fn graveyard<const N: usize>(t: &mut TestGame, cards: [&str; N]) -> [ObjectId; N] {
    cards.map(|c| t.graveyard(P0, c))
}

/// P0 casts `card` as `method` says with mana `symbols`, paying additional costs that are
/// optional if `optional`, and each part of the cost with `parts` in turn.
fn cast(
    t: &mut TestGame,
    card: ObjectId,
    method: CastMethod,
    symbols: &str,
    optional: bool,
    parts: &[&[ObjectId]],
) -> ObjectId {
    let name = t.obj(card).chars.name.to_string();
    supported(&name);
    mana(t, symbols);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(optional));
    for part in parts {
        choose_objects(t, P0, part);
    }
    let spell = t.cast(P0, card).method(method).try_go();
    spell.unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// The names of the cards in P0's hand.
fn hand(t: &TestGame) -> Vec<String> {
    let cards = t.g.player(P0).hand.iter();
    let mut names: Vec<String> = cards.map(|c| t.obj(*c).chars.name.to_string()).collect();
    names.sort();
    names
}

fn attack_p1(t: &mut TestGame, attacker: ObjectId) {
    t.g.objects[attacker.0 as usize].summoning_sick = false;
    t.attack(&[(attacker, Entity::Player(P1))], &[]);
    t.resolve_all();
}

#[test]
fn the_sacrificed_creature_paid_the_spells_own_cost_not_casualty() {
    cr!("607.1", "702.153a", "707.10", "601.2h");
    ruling!(
        "Fling",
        "You must sacrifice exactly one creature to cast this spell"
    );
    ruling!("Anhelo, the Painter", "Casualty N means");
    // The creature sacrificed for the casualty is chosen first, then the one for Fling's cost,
    // whose power Fling and its copy use.
    for (casualty, own, damage) in [
        ("Hill Giant", "Craw Wurm", 12),
        ("Craw Wurm", "Hill Giant", 6),
    ] {
        let mut t = main_phase(&["Anhelo, the Painter"]);
        let creatures = [casualty, own].map(|c| t.battlefield(P0, c));
        let fling = t.hand(P0, "Fling");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        let [a, b] = creatures;
        cast(&mut t, fling, CastMethod::Normal, "CR", true, &[&[a], &[b]]);
        assert!(!creatures.iter().any(|c| t.on_battlefield(*c)));
        t.resolve_all();
        assert_eq!(20 - t.life(P1), damage, "{own}: {}", t.dump_log());
    }
    // "Return that card and the sacrificed card to the battlefield ...": the one sacrificed for
    // Rescue from the Underworld.
    let mut t = main_phase(&["Anhelo, the Painter"]);
    let [a, b] = ["Hill Giant", "Craw Wurm"].map(|c| t.battlefield(P0, c));
    let bears = t.graveyard(P0, "Grizzly Bears");
    let rescue = t.hand(P0, "Rescue from the Underworld");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    cast(
        &mut t,
        rescue,
        CastMethod::Normal,
        "CCCCB",
        true,
        &[&[a], &[b]],
    );
    t.resolve_all();
    for p in [P1, P0] {
        t.advance_to(p, Step::Upkeep);
    }
    t.settle();
    t.resolve_all();
    let back = [a, b, bears].map(|c| t.on_battlefield(c));
    assert_eq!(back, [false, true, true], "{}", t.dump_log());
}

#[test]
fn the_discarded_card_paid_the_spells_own_cost_not_jump_start() {
    cr!("607.1", "702.133a", "601.2h");
    interp!("equal-costs-first-paid-is-the-spells-own");
    // Grab the Prize asks for a card to be discarded, and so does the jump-start that Filigree
    // Racer gives it. The first discarded is the one for its own cost.
    for (own, other, damage) in [
        ("Mountain", "Grizzly Bears", 0),
        ("Grizzly Bears", "Mountain", 2),
    ] {
        let mut t = main_phase(&["Filigree Racer", "Craw Wurm"]);
        let [racer, wurm] = ["Filigree Racer", "Craw Wurm"].map(|c| t.named_on_battlefield(c)[0]);
        t.g.players[0].counters.insert("energy".into(), 2);
        let grab = t.graveyard(P0, "Grab the Prize");
        let cards = [own, other].map(|c| t.hand(P0, c));
        for _ in 0..3 {
            t.library_top(P0, "Shock");
        }
        choose_objects(&mut t, P0, &[wurm]);
        t.activate(P0, racer, 0, &[]).expect("crewing");
        t.resolve_all();
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Object(grab)]);
        attack_p1(&mut t, racer);
        t.advance_to(P0, Step::PostcombatMain);
        let before = t.life(P1);
        let jump_start = CastMethod::Keyword(KeywordKind::JumpStart);
        let [a, b] = cards;
        cast(&mut t, grab, jump_start, "CR", false, &[&[a], &[b]]);
        t.resolve_all();
        assert!(cards.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
        assert_eq!(before - t.life(P1), damage, "{own}: {}", t.dump_log());
    }
}

#[test]
fn the_card_discarded_for_the_kicker_not_for_retrace() {
    cr!("607.1", "702.33a", "702.81a");
    // Six gives Dralnu's Pet retrace: "discard a land card" as an additional cost. The mana value
    // is that of the creature card discarded for its kicker, in whatever order they're paid.
    for land_first in [true, false] {
        let mut t = main_phase(&["Six"]);
        let pet = t.graveyard(P0, "Dralnu's Pet");
        let [wurm, land] = ["Craw Wurm", "Mountain"].map(|c| t.hand(P0, c));
        let order = match land_first {
            true => [land, wurm],
            false => [wurm, land],
        };
        let retrace = CastMethod::Keyword(KeywordKind::Retrace);
        let [a, b] = order;
        cast(&mut t, pet, retrace, "UUBCCC", true, &[&[a], &[b]]);
        t.resolve_all();
        let pet = t.named_on_battlefield("Dralnu's Pet")[0];
        assert_eq!(t.counters(pet, "+1/+1"), 6, "{}", t.dump_log());
    }
}

#[test]
fn the_discarded_card_is_found_wherever_it_went() {
    cr!("607.1", "702.33a", "702.35a", "608.2h");
    // A card with madness discarded for the kicker is exiled, and cast before Dralnu's Pet
    // resolves.
    let mut t = main_phase(&[]);
    let [pet, wurm] = ["Dralnu's Pet", "Arrogant Wurm"].map(|c| t.hand(P0, c));
    cast(&mut t, pet, CastMethod::Normal, "UUBCCC", true, &[&[wurm]]);
    mana(&mut t, "CCG");
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.on_battlefield(wurm), "{}", t.dump_log());
    let pet = t.named_on_battlefield("Dralnu's Pet")[0];
    assert_eq!(t.counters(pet, "+1/+1"), 5, "{}", t.dump_log());
}

#[test]
fn the_exiled_card_paid_the_spells_own_cost_not_an_escape_cost() {
    cr!("607.1", "702.138a", "601.2h");
    ruling!(
        "Corpse Lunge",
        "You must exile exactly one creature card from your graveyard to cast this spell"
    );
    ruling!(
        "Underworld Breach",
        "If it has any additional costs, you must pay those."
    );
    for (own, other, damage) in [
        ("Hill Giant", "Craw Wurm", 3),
        ("Craw Wurm", "Hill Giant", 6),
    ] {
        let mut t = main_phase(&["Underworld Breach"]);
        let [o, a, b, c, lunge] = graveyard(
            &mut t,
            [own, other, "Shock", "Lightning Bolt", "Corpse Lunge"],
        );
        let target = t.battlefield(P1, "Darksteel Colossus");
        t.answer_targets(P0, &[Entity::Object(target)]);
        cast(&mut t, lunge, ESCAPE, "CCB", false, &[&[a, b, c], &[o]]);
        assert_eq!(t.g.exile.len(), 4, "{}", t.dump_log());
        t.resolve_all();
        assert_eq!(t.obj(target).damage, damage, "{own}: {}", t.dump_log());
    }
}

#[test]
fn the_exiled_card_is_the_one_the_spells_effect_exiled() {
    cr!("607.1c", "702.138a", "608.2h");
    ruling!(
        "Scour the Desert",
        "checks the exiled card's toughness in the graveyard"
    );
    ruling!(
        "Sudden Disappearance",
        "the exiled cards will remain in exile indefinitely"
    );
    let escaped = |name: &str, symbols: &str, targets: &[Entity], own: Option<&str>| {
        let mut t = main_phase(&["Underworld Breach"]);
        t.battlefield(P1, "Wind Drake");
        t.library_top(P0, "Shock");
        let own = own.map(|c| Entity::Object(t.graveyard(P0, c)));
        let targets: Vec<Entity> = own.into_iter().chain(targets.iter().copied()).collect();
        let [a, b, c, card] = graveyard(&mut t, ["Craw Wurm", "Hill Giant", "Grizzly Bears", name]);
        t.answer_targets(P0, &targets);
        cast(&mut t, card, ESCAPE, symbols, false, &[&[a, b, c]]);
        t.resolve_all();
        t
    };
    // X is the toughness of the one creature card it exiles.
    let t = escaped("Scour the Desert", "CCCWW", &[], Some("Elvish Mystic"));
    assert_eq!(
        t.named_on_battlefield("Bird Token").len(),
        1,
        "{}",
        t.dump_log()
    );
    // The cards exiled for its escape don't return.
    let mut t = escaped(
        "Sudden Disappearance",
        "CCCCCW",
        &[Entity::Player(P1)],
        None,
    );
    assert!(t.named_on_battlefield("Wind Drake").is_empty());
    t.advance_to_step(Step::End);
    t.resolve_all();
    let back = |t: &TestGame, name: &str| t.named_on_battlefield(name).len();
    assert_eq!(back(&t, "Wind Drake"), 1, "{}", t.dump_log());
    assert_eq!(back(&t, "Craw Wurm") + back(&t, "Hill Giant"), 0);
    // The card found is put into its owner's hand, not those exiled for its escape.
    let t = escaped("Beseech the Mirror", "CBBB", &[], None);
    assert_eq!(hand(&t), ["Shock"], "{}", t.dump_log());
}

#[test]
fn a_card_exiled_for_an_escape_isnt_exiled_with_the_permanent() {
    cr!("607.1", "607.2a", "702.138a");
    ruling!(
        "Chrome Mox",
        "If no card is exiled with this artifact, it can’t add mana."
    );
    ruling!(
        "Skyclave Apparition",
        "If there's no exiled card when Skyclave Apparition leaves the battlefield"
    );
    let escaped = |name: &str, symbols: &str| {
        let mut t = main_phase(&["Underworld Breach"]);
        let [a, b, c, card] =
            graveyard(&mut t, ["Craw Wurm", "Hill Giant", "Lightning Bolt", name]);
        t.answer_yes(P0, false);
        cast(&mut t, card, ESCAPE, symbols, false, &[&[a, b, c]]);
        t.resolve_all();
        assert_eq!(t.g.exile.len(), 3, "{}", t.dump_log());
        let it = t.named_on_battlefield(name)[0];
        (t, it)
    };
    // Nothing imprinted.
    let (mut t, mox) = escaped("Chrome Mox", "");
    let _ = t.activate(P0, mox, 0, &[]);
    let pool = &t.g.player(P0).mana_pool;
    assert!(pool.mana.is_empty(), "{}", t.dump_log());
    // Nothing exiled as it entered.
    let (mut t, apparition) = escaped("Skyclave Apparition", "CWW");
    let murder = t.hand(P0, "Murder");
    t.answer_targets(P0, &[Entity::Object(apparition)]);
    cast(&mut t, murder, CastMethod::Normal, "CBB", false, &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(apparition));
    let tokens = t.g.battlefield.iter().filter(|o| t.obj(**o).is_token());
    assert_eq!(tokens.count(), 0, "{}", t.dump_log());
}

#[test]
fn exiled_with_a_permanent_that_escaped_are_the_cards_for_its_own_cost() {
    cr!("607.1", "607.2q", "702.138a");
    interp!("exiled-with-it-only-for-its-own-cost");
    // Redemptor Dreadnought: a 4/4, +X/+X if a card is exiled with it.
    for own_cost in [false, true] {
        let mut t = main_phase(&["Underworld Breach"]);
        let [own, a, b, c, dreadnought] = graveyard(
            &mut t,
            [
                "Hill Giant",
                "Craw Wurm",
                "Shock",
                "Lightning Bolt",
                "Redemptor Dreadnought",
            ],
        );
        let parts: [&[ObjectId]; 2] = [&[a, b, c], &[own]];
        cast(&mut t, dreadnought, ESCAPE, "CCCCC", own_cost, &parts);
        t.resolve_all();
        assert_eq!(t.g.exile.len(), 3 + usize::from(own_cost));
        let it = t.named_on_battlefield("Redemptor Dreadnought")[0];
        attack_p1(&mut t, it);
        let damage = if own_cost { 7 } else { 4 };
        assert_eq!(20 - t.life(P1), damage, "{}", t.dump_log());
    }
    // Nor are the cards exiled for the delve that Teval, Arbiter of Virtue gives it.
    let mut t = main_phase(&["Teval, Arbiter of Virtue"]);
    let fuel = graveyard(&mut t, ["Hill Giant", "Craw Wurm", "Shock"]);
    let dreadnought = t.hand(P0, "Redemptor Dreadnought");
    cast(
        &mut t,
        dreadnought,
        CastMethod::Normal,
        "CC",
        false,
        &[&fuel],
    );
    t.resolve_all();
    assert_eq!(t.g.exile.len(), 3, "{}", t.dump_log());
    let it = t.named_on_battlefield("Redemptor Dreadnought")[0];
    let before = t.life(P1);
    attack_p1(&mut t, it);
    assert_eq!(before - t.life(P1), 4, "{}", t.dump_log());
    // Gorex returns one of the cards exiled for its own cost as it attacks and as it dies: only
    // the one, the only one that made it cost less, too.
    let mut t = main_phase(&["Underworld Breach"]);
    let [own, a, b, c, gorex] = graveyard(
        &mut t,
        [
            "Hill Giant",
            "Craw Wurm",
            "Grizzly Bears",
            "Memnite",
            "Gorex, the Tombshell",
        ],
    );
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
    cast(&mut t, gorex, ESCAPE, "CCCCBB", true, &[&[a, b, c], &[own]]);
    assert!(t.g.player(P0).mana_pool.mana.is_empty());
    t.clear_answers();
    t.resolve_all();
    let it = t.named_on_battlefield("Gorex, the Tombshell")[0];
    attack_p1(&mut t, it);
    assert_eq!(hand(&t), ["Hill Giant"], "{}", t.dump_log());
    t.g.destroy(it, None);
    t.settle();
    t.resolve_all();
    assert_eq!(hand(&t), ["Hill Giant"], "{}", t.dump_log());
}

/// P0 casts `name`, exiling `fuel` for its own cost, which they agree to pay with `optional` if
/// it's optional, and copies it with Double Major. Returns the token the copy becomes and the
/// permanent the card becomes.
fn copied(
    t: &mut TestGame,
    name: &str,
    symbols: &str,
    optional: Answer,
    fuel: &[ObjectId],
) -> [ObjectId; 2] {
    let card = t.hand(P0, name);
    t.answer(P0, DecisionKind::OptionalCost, optional);
    let spell = cast(t, card, CastMethod::Normal, symbols, true, &[fuel]);
    t.clear_answers();
    let major = t.hand(P0, "Double Major");
    t.answer_targets(P0, &[Entity::Object(spell)]);
    cast(t, major, CastMethod::Normal, "GU", false, &[]);
    t.resolve_all();
    let both = t.named_on_battlefield(name);
    let (token, card): (Vec<_>, Vec<_>) = both.into_iter().partition(|o| t.obj(*o).is_token());
    [token[0], card[0]]
}

#[test]
fn a_copied_spells_token_finds_the_cards_exiled_for_the_original() {
    cr!("707.10", "607.2q", "608.3f");
    ruling!(
        "Double Major",
        "The rules that apply to a permanent spell becoming a permanent apply to a copy of a spell becoming a token."
    );
    // Each of the token and the card returns one of the two, Gorex's own.
    for first in [0, 1] {
        let mut t = main_phase(&[]);
        let fuel = graveyard(&mut t, ["Hill Giant", "Craw Wurm"]);
        let gorex = copied(
            &mut t,
            "Gorex, the Tombshell",
            "CCBB",
            Answer::Number(2),
            &fuel,
        );
        for (it, returned) in [(gorex[first], 1), (gorex[1 - first], 2)] {
            t.g.destroy(it, None);
            t.settle();
            t.resolve_all();
            assert_eq!(hand(&t).len(), returned, "{first}: {}", t.dump_log());
        }
    }
    // Each attacks as a 7/7 for the Giant exiled.
    for which in [0, 1] {
        let mut t = main_phase(&[]);
        let fuel = graveyard(&mut t, ["Hill Giant"]);
        let both = copied(
            &mut t,
            "Redemptor Dreadnought",
            "CCCCC",
            Answer::Bool(true),
            &fuel,
        );
        attack_p1(&mut t, both[which]);
        assert_eq!(20 - t.life(P1), 7, "{which}: {}", t.dump_log());
    }
    // The one that leaves the battlefield first returns the card.
    for first in [0, 1] {
        let mut t = main_phase(&[]);
        let kithkin = t.hand(P0, "Goldmeadow Harrier");
        let both = copied(
            &mut t,
            "Champion of the Clachan",
            "CCCW",
            Answer::Bool(true),
            &[kithkin],
        );
        assert_eq!(t.zone(kithkin), Zone::Exile);
        t.g.destroy(both[first], None);
        t.settle();
        t.resolve_all();
        assert_eq!(
            hand(&t),
            ["Goldmeadow Harrier"],
            "{first}: {}",
            t.dump_log()
        );
    }
}

#[test]
fn a_copied_spells_token_counts_the_type_chosen_for_the_original() {
    cr!("707.10", "607.2d", "608.3f");
    // "As an additional cost to cast this spell, choose a creature type."
    let mut t = main_phase(&["Raging Goblin", "Raging Goblin", "Grizzly Bears"]);
    let types = &mtg_engine::types::subtype_lists().creature;
    let goblin = types.iter().position(|x| x == "Goblin").expect("a type");
    t.answer(P0, DecisionKind::Option, Answer::Index(goblin));
    let name = "Caller of the Hunt";
    for it in copied(&mut t, name, "CCG", Answer::Bool(true), &[]) {
        assert_eq!(t.pt(it), (2, 2), "{}", t.dump_log());
    }
}
