//! CR 118.1, 601.2h, 603.2c, 603.10: to pay a cost, a player carries out its instructions. What
//! one instruction does to several objects is one event ("Sacrifice a Swamp and a Forest"),
//! and a cost's instructions are carried out one after another, each checked for triggers
//! right after it (register `a-costs-instructions-are-separate-events`: one verb is one action).

use crate::r603_audit_common::*;
use mtg_engine::casting::CastOption;
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase(cards: &[&str]) -> TestGame {
    cards.iter().for_each(|c| supported(c));
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// P0 activates the ability of `source` whose text contains `text`.
fn activate(t: &mut TestGame, source: ObjectId, text: &str) {
    let abilities = &t.g.obj(source).chars.abilities;
    let uid = abilities
        .iter()
        .find(|a| a.text.contains(text))
        .unwrap()
        .uid;
    t.g.activate_ability(P0, source, uid).unwrap();
    t.settle();
}

/// "Sacrifice a Swamp and a Forest", "Sacrifice two lands", "Sacrifice this artifact and any
/// number of creatures you control": the lands or creatures go together.
#[test]
fn permanents_sacrificed_by_one_instruction() {
    cr!("118.1", "602.2b", "601.2h", "603.2c", "608.2f");
    interp!("a-costs-instructions-are-separate-events");
    ruling!(
        "The Gitrog Monster",
        "If multiple land cards are put into your graveyard at once, The Gitrog Monster's last ability triggers only once."
    );
    let frog = "The Gitrog Monster";
    let mut t = main_phase(&[frog, "Jarad, Golgari Lich Lord"]);
    t.battlefield(P0, frog);
    let jarad = t.graveyard(P0, "Jarad, Golgari Lich Lord");
    let lands = ["Swamp", "Forest"].map(|l| t.battlefield(P0, l));
    activate(&mut t, jarad, "Sacrifice a Swamp and a Forest");
    assert!(lands.iter().all(|l| !t.on_battlefield(*l)));
    assert_eq!(triggers_of(&t, frog), 1);

    let mut t = main_phase(&["Keldon Arsonist"]);
    t.battlefield(P0, frog);
    let arsonist = t.battlefield(P0, "Keldon Arsonist");
    t.lands(P0, "Mountain", 2);
    let theirs = t.battlefield(P1, "Plains");
    t.g.players[0].mana_pool.add_type(ManaType::C, 1);
    t.answer_targets(P0, &[theirs.into()]);
    activate(&mut t, arsonist, "Sacrifice two lands");
    assert!(t.named_on_battlefield("Mountain").is_empty());
    assert_eq!(triggers_of(&t, frog), 1);

    let mut t = main_phase(&["Sword of the Ages", "Vengeful Townsfolk"]);
    t.battlefield(P0, "Vengeful Townsfolk");
    let sword = t.battlefield(P0, "Sword of the Ages");
    let two = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
    t.answer_targets(P0, &[P1.into()]);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &two.map(Entity::from));
    activate(&mut t, sword, "any number of creatures");
    assert!(two.iter().all(|c| !t.on_battlefield(*c)));
    assert_eq!(triggers_of(&t, "Vengeful Townsfolk"), 1);
}

/// "Discard an Island card and another card", "Exile this card and two other cards named Say
/// Its Name from your graveyard".
#[test]
fn cards_discarded_or_exiled_by_one_instruction() {
    cr!("118.1", "118.9", "601.2h", "602.2b", "603.2c", "608.2f");
    interp!("a-costs-instructions-are-separate-events");
    ruling!(
        "Attuned Hunter",
        "If multiple cards leave your graveyard at the same time, Attuned Hunter’s last ability will trigger only once."
    );
    let mut t = main_phase(&["Foil", "Magmakin Artillerist"]);
    t.battlefield(P0, "Magmakin Artillerist");
    let bolt = t.hand(P1, "Lightning Bolt");
    t.lands(P1, "Mountain", 1);
    t.cast_with(P1, bolt, &[P0.into()]).unwrap();
    let foil = t.hand(P0, "Foil");
    for card in ["Island", "Forest"] {
        t.hand(P0, card);
    }
    let bolt = t.g.current(bolt);
    t.answer_targets(P0, &[bolt.into()]);
    t.g.turn.priority = Some(P0);
    let options = t.g.cast_options(P0, foil);
    let free = |o: &CastOption| o.alt_cost.is_some();
    let method = options.into_iter().find(free).unwrap().method;
    t.g.cast_spell(P0, foil, method).unwrap();
    t.settle();
    assert_eq!(t.hand_size(P0), 0);
    assert_eq!(triggers_of(&t, "Magmakin Artillerist"), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 18));

    let mut t = main_phase(&["Attuned Hunter", "Say Its Name"]);
    t.battlefield(P0, "Attuned Hunter");
    let say = [(); 3].map(|_| t.graveyard(P0, "Say Its Name"));
    activate(&mut t, say[0], "Exile ~ and two other cards");
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(triggers_of(&t, "Attuned Hunter"), 1);
}

/// Ruthless Disposal: "As an additional cost to cast this spell, discard a card and sacrifice
/// a creature." A land discarded and a land creature sacrificed aren't put into the graveyard
/// together, and Archfiend of Ifnir ("Whenever you cycle or discard another card, ...") is
/// there as the card is discarded, though it's the creature sacrificed next. The same goes
/// for a spell cast as another one resolves.
#[test]
fn two_instructions_are_two_events() {
    cr!("118.1", "601.2h", "603.2", "603.2c", "603.10");
    interp!("a-costs-instructions-are-separate-events");
    let disposal = "Ruthless Disposal";
    let electro = "Electrodominance";
    for (creature, watcher, triggers) in [
        ("Dryad Arbor", "The Gitrog Monster", 2),
        ("Archfiend of Ifnir", "Archfiend of Ifnir", 1),
    ] {
        for by_an_effect in [false, true] {
            let mut t = main_phase(&[disposal, electro, creature, watcher]);
            if watcher != creature {
                t.battlefield(P0, watcher);
            }
            let creature = t.battlefield(P0, creature);
            let theirs = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P1, c));
            let spell = t.hand(P0, disposal);
            let pool = |t: &mut TestGame, ty, n| t.g.players[0].mana_pool.add_type(ty, n);
            if by_an_effect {
                pool(&mut t, ManaType::R, 7);
                let electro = t.hand(P0, electro);
                t.answer(P0, DecisionKind::X, Answer::Number(5));
                t.answer_targets(P0, &[P1.into()]);
                t.cast(P0, electro).go();
                t.answer_choose(P0, &[spell.into()]);
            } else {
                pool(&mut t, ManaType::B, 5);
            }
            let plains = t.hand(P0, "Plains");
            t.answer_targets(P0, &theirs.map(Entity::from));
            t.answer_choose(P0, &[plains.into()]);
            t.answer_choose(P0, &[creature.into()]);
            if by_an_effect {
                t.resolve();
            } else {
                t.g.turn.priority = Some(P0);
                t.cast(P0, spell).go();
            }
            t.settle();
            assert_eq!(
                t.hand_size(P0),
                0,
                "{watcher}, by an effect: {by_an_effect}"
            );
            assert!(!t.on_battlefield(creature));
            let n = triggers_of(&t, watcher);
            assert_eq!(n, triggers, "{watcher}, by an effect: {by_an_effect}");
        }
    }
}

/// What several players pay at the same time is one event, though each pays a cost: Fandaniel
/// ("At the beginning of your end step, each opponent may sacrifice a nontoken creature of their
/// choice. Each opponent who doesn't loses 2 life for each instant and sorcery card in your
/// graveyard.") and Chainsaw ("Whenever one or more creatures die, put a rev counter on this
/// Equipment.").
#[test]
fn what_several_players_pay_at_the_same_time_is_one_event() {
    cr!("101.4", "118.12", "603.2c", "608.2e");
    ruling!(
        "Fandaniel, Telophoroi Ascian",
        "Then each of the chosen creatures are sacrificed simultaneously."
    );
    let fandaniel = "Fandaniel, Telophoroi Ascian";
    supported(fandaniel);
    supported("Chainsaw");
    let mut t = TestGame::new(3);
    t.battlefield(P0, fandaniel);
    t.graveyard(P0, "Divination");
    let saw = t.battlefield(P0, "Chainsaw");
    let theirs = [P1, P2].map(|p| {
        let bears = t.battlefield(p, "Grizzly Bears");
        t.answer_choose(p, &[bears.into()]);
        t.answer_yes(p, true);
        bears
    });
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(theirs.iter().all(|b| !t.on_battlefield(*b)));
    assert_eq!((t.life(P1), t.life(P2)), (20, 20));
    assert_eq!(t.counters(saw, "rev"), 1);
}

/// What players pay as permanents enter together is paid together, as part of that event
/// (register `entries-worked-out-before-anything-moves`): each of two opponents pays 1 life for
/// a Phyrexian Processor ("As this artifact enters, pay any amount of life.") that Open the
/// Vaults returns, with Ob Nixilis ("Whenever one or more opponents each lose exactly 1 life,
/// put a +1/+1 counter on Ob Nixilis. ...").
#[test]
fn what_is_paid_as_permanents_enter_together_is_one_event() {
    cr!("603.2c", "614.1c", "614.6");
    interp!("entries-worked-out-before-anything-moves");
    ruling!(
        "Ob Nixilis, Captive Kingpin",
        "Ob Nixilis's last ability will trigger if an opponent is dealt exactly 1 damage, pays exactly 1 life"
    );
    let nixilis = "Ob Nixilis, Captive Kingpin";
    for c in [nixilis, "Open the Vaults", "Phyrexian Processor"] {
        supported(c);
    }
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, nixilis);
    for p in [P1, P2] {
        t.graveyard(p, "Phyrexian Processor");
        t.answer(p, DecisionKind::Number, Answer::Number(1));
    }
    t.lands(P0, "Plains", 6);
    let vaults = t.hand(P0, "Open the Vaults");
    t.cast(P0, vaults).go();
    t.resolve();
    t.settle();
    assert_eq!(t.named_on_battlefield("Phyrexian Processor").len(), 2);
    assert_eq!((t.life(P1), t.life(P2)), (19, 19));
    assert_eq!(triggers_of(&t, nixilis), 1);
}
