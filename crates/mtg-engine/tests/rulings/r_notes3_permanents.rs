//! Notes on Marvel Super Heroes and Mystery Booster Commander Edition (item rulings-notes-3):
//! permanents that can't be sacrificed, unearth, phasing, power defined in every zone, and a
//! token copy of a card.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::{can_cast, destroy};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control, has_kw};
use crate::r_s26_common::modify_until_eot;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// --- Stilt-Man, Towering Terror ---------------------------------------------------------------------------

const STILT_MAN: &str = "Stilt-Man, Towering Terror";

/// P0's Stilt-Man hits P1 and takes P1's permanent `loot`.
fn rob(t: &mut TestGame, loot: ObjectId) {
    supported(STILT_MAN);
    let id = t.battlefield(P0, STILT_MAN);
    t.answer_targets(P0, &[e(loot)]);
    attack_with(t, &[(id, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(abilities(t), vec![(id, vec![e(loot)])]);
    t.resolve();
    assert_eq!(t.g.obj(t.g.current(loot)).controller, P0);
}

/// The permanents P0 was offered to sacrifice since `from`.
fn offers(t: &TestGame, from: usize) -> Vec<Vec<Entity>> {
    (t.asked()[from..].iter())
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn what_stilt_man_took_cant_be_sacrificed() {
    cr!("701.21a", "101.2", "601.2h", "602.2b");
    release_note!("Stilt-Man, Towering Terror", "1b057b6e");
    // Mind Stone's own ability has sacrificing it as a cost: "{1}, {T}, Sacrifice this artifact:
    // Draw a card." Atog: "Sacrifice an artifact: This creature gets +2/+2 until end of turn."
    for robbed in [true, false] {
        let mut t = TestGame::new(2);
        let owner = if robbed { P1 } else { P0 };
        let stone = t.battlefield(owner, "Mind Stone");
        let atog = t.battlefield(P0, "Atog");
        if robbed {
            rob(&mut t, stone);
        }
        rich(&mut t, P0);
        let can = crate::r_s02_common::can_activate(&mut t, P0, atog);
        assert_eq!(can, !robbed);
        assert_eq!(
            activate_containing(&mut t, P0, stone, "Draw a card").is_ok(),
            !robbed
        );
        assert_eq!(t.on_battlefield(stone), robbed);
    }
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P1, "Mind Stone");
    rob(&mut t, stone);
    let stilt = t.named_on_battlefield(STILT_MAN)[0];
    move_to(&mut t, stilt, Zone::Exile);
    // An effect that instructs P0 to sacrifice it, by name.
    let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
    ctx.targets = vec![vec![e(stone)]];
    t.g.exec(
        &Effect::SacrificeObjects {
            what: Sel::Target(0),
        },
        &mut ctx,
    );
    t.settle();
    assert!(t.on_battlefield(stone));
    // At the end of P0's next turn it can be sacrificed again, by P1.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.obj(t.g.current(stone)).controller, P0);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(t.g.obj(t.g.current(stone)).controller, P0);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.obj(t.g.current(stone)).controller, P1);
    rich(&mut t, P1);
    activate_containing(&mut t, P1, stone, "Draw a card").unwrap();
    assert!(!t.on_battlefield(stone));
}

#[test]
fn something_else_has_to_be_sacrificed_than_what_stilt_man_took() {
    cr!("701.21a", "101.2", "609.3");
    release_note!("Stilt-Man, Towering Terror", "42f2c78d");
    // Braids, Cabal Minion: "At the beginning of each player's upkeep, that player sacrifices an
    // artifact, creature, or land of their choice." P1's enters as P0's second turn comes, in
    // which P0 still controls the Mind Stone.
    const BRAIDS: &str = "Braids, Cabal Minion";
    supported(BRAIDS);
    for mine in 0..3 {
        let mut t = TestGame::new(2);
        let stone = t.battlefield(P1, "Mind Stone");
        rob(&mut t, stone);
        let stilt = t.named_on_battlefield(STILT_MAN)[0];
        move_to(&mut t, stilt, Zone::Exile);
        let own: Vec<ObjectId> = (0..mine)
            .map(|_| t.battlefield(P0, "Ornithopter"))
            .collect();
        t.advance_to(P1, Step::End);
        t.battlefield(P1, BRAIDS);
        let from = t.asked().len();
        t.answer_choose(P0, &[e(stone)]);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert!(t.on_battlefield(stone), "{mine}");
        assert!(offers(&t, from).iter().all(|c| !c.contains(&e(stone))));
        let gone = own.iter().filter(|c| !t.on_battlefield(**c)).count();
        assert_eq!(gone, mine.min(1), "{mine}");
    }
}

// --- Unearth -------------------------------------------------------------------------------------------------

const SENTINEL: &str = "Tri-Sentinel, Act of Vengeance";

#[test]
fn unearthing_tri_sentinel_isnt_casting_it() {
    cr!("702.84a", "602.2a", "601.2");
    release_note!("Tri-Sentinel, Act of Vengeance", "47109b83");
    supported(SENTINEL);
    // P0's Vedalken Archmage: "Whenever you cast an artifact spell, draw a card." P1 has
    // Counterspell ("Counter target spell") and Stifle ("Counter target activated or triggered
    // ability").
    for (unearth, answer) in [
        (true, None),
        (true, Some("Stifle")),
        (false, None),
        (false, Some("Counterspell")),
    ] {
        let mut t = TestGame::new(2);
        let archmage = t.battlefield(P0, "Vedalken Archmage");
        let card = if unearth {
            t.graveyard(P0, SENTINEL)
        } else {
            t.hand(P0, SENTINEL)
        };
        let counter = t.hand(P1, "Counterspell");
        let stifle = t.hand(P1, "Stifle");
        rich(&mut t, P0);
        rich(&mut t, P1);
        if unearth {
            activate_containing(&mut t, P0, card, "Unearth").unwrap();
            t.settle();
            assert_eq!(t.zone(card), Zone::Graveyard(P0));
        } else {
            t.cast(P0, card).go();
            t.settle();
            assert_eq!(t.zone(card), Zone::Stack);
            assert_eq!(waiting(&t, archmage), 1);
            t.resolve();
        }
        assert_eq!(waiting(&t, archmage), 0);
        let on_stack = t.g.stack[0];
        assert_eq!(t.stack_len(), 1);
        // It's the one thing on the stack that either of them could counter.
        let can = |t: &mut TestGame, c| can_cast(t, P1, c, CastMethod::Normal);
        assert_eq!(can(&mut t, counter), !unearth);
        assert_eq!(can(&mut t, stifle), unearth);
        if let Some(name) = answer {
            let spell = if name == "Stifle" { stifle } else { counter };
            t.cast(P1, spell).target(e(on_stack)).go();
            t.resolve_all();
        } else {
            t.resolve_all();
        }
        assert_eq!(t.on_battlefield(card), answer.is_none());
        assert_eq!(t.in_graveyard(P0, SENTINEL), answer.is_some());
        if answer.is_none() {
            assert_eq!(has_kw(&t, card, KeywordKind::Haste), unearth);
        }
    }
}

#[test]
fn an_unearthed_tri_sentinel_is_exiled_whatever_it_leaves_for() {
    cr!("702.84a", "614.1a", "400.7");
    release_note!("Tri-Sentinel, Act of Vengeance", "3797f8a6");
    let unearthed = |t: &mut TestGame| {
        let card = t.graveyard(P0, SENTINEL);
        rich(t, P0);
        activate_containing(t, P0, card, "Unearth").unwrap();
        t.resolve_all();
        assert!(t.on_battlefield(card));
        t.g.current(card)
    };
    for zone in [
        Zone::Graveyard(P0),
        Zone::Hand(P0),
        Zone::Library(P0),
        Zone::Exile,
    ] {
        let mut t = TestGame::new(2);
        let id = unearthed(&mut t);
        move_to(&mut t, id, zone);
        assert_eq!(t.zone(id), Zone::Exile, "{zone:?}");
        assert!(t.in_exile(SENTINEL));
    }
    // Destroyed, sacrificed: exiled too.
    let mut t = TestGame::new(2);
    let id = unearthed(&mut t);
    destroy(&mut t, id);
    assert_eq!(t.zone(id), Zone::Exile);
    // Cloudshift: "Exile target creature you control, then return that card to the battlefield
    // under your control." It succeeds, and what comes back stays, without haste; and it isn't
    // exiled if it leaves.
    let mut t = TestGame::new(2);
    let id = unearthed(&mut t);
    assert!(has_kw(&t, id, KeywordKind::Haste));
    cast_rich(&mut t, P0, "Cloudshift", &[e(id)]);
    t.resolve_all();
    let back = t.named_on_battlefield(SENTINEL)[0];
    assert_ne!(back, id);
    assert!(!has_kw(&t, back, KeywordKind::Haste));
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert!(t.on_battlefield(back));
    destroy(&mut t, back);
    assert!(t.in_graveyard(P0, SENTINEL));
    // Left alone, it's exiled at the beginning of the next end step.
    let mut t = TestGame::new(2);
    let id = unearthed(&mut t);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.zone(id), Zone::Exile);
}

// --- Vision ---------------------------------------------------------------------------------------------------

const VISION: &str = "Vision, Synthezoid Avenger";

fn out(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).phased_out
}

/// The player `p`, whose turn it isn't, casts an instant, and Vision's controller phases him out.
fn intangible(t: &mut TestGame, vision: ObjectId, p: PlayerId) {
    supported(VISION);
    assert_ne!(t.g.turn.active, p);
    let you = t.g.obj(vision).controller;
    t.answer(you, DecisionKind::Modes, Answer::Indices(vec![1]));
    cast_rich(t, p, "Angel's Mercy", &[]);
    t.settle();
    assert_eq!(waiting(t, vision), 1);
    t.resolve();
    assert!(out(t, vision));
    t.resolve_all();
}

#[test]
fn what_is_attached_to_vision_phases_with_him() {
    cr!("702.26g", "702.26a", "702.26d");
    release_note!("Vision, Synthezoid Avenger", "a61a5cab");
    let mut t = TestGame::new(2);
    let vision = t.battlefield(P0, VISION);
    let sword = attach_new(&mut t, P0, "Bonesplitter", vision);
    let pacifism = attach_new(&mut t, P1, "Pacifism", vision);
    let loose = t.battlefield(P0, "Bonesplitter");
    t.advance_to(P1, Step::PrecombatMain);
    intangible(&mut t, vision, P0);
    assert!(out(&t, sword) && out(&t, pacifism) && !out(&t, loose));
    // Not in P1's untap step, though Pacifism is P1's; in P0's.
    t.advance_to(P1, Step::End);
    assert!(out(&t, vision) && out(&t, sword) && out(&t, pacifism));
    t.advance_to(P0, Step::Upkeep);
    for id in [vision, sword, pacifism] {
        assert!(!out(&t, id) && t.on_battlefield(id));
    }
    assert_eq!(attached_to(&t, sword), Some(e(vision)));
    assert_eq!(attached_to(&t, pacifism), Some(e(vision)));
    assert_eq!(t.pt(vision), (5, 3));
}

#[test]
fn a_stolen_vision_phases_in_for_his_owner_in_the_thiefs_untap_step() {
    cr!("702.26a", "702.26f", "702.26n", "800.4a");
    release_note!("Vision, Synthezoid Avenger", "262ffdc7");
    // P1 has P0's Vision until end of turn (Act of Treason) and phases him out in P1's own turn;
    // the control change ends that turn.
    for leaves in [false, true] {
        let mut t = TestGame::new(3);
        let vision = t.battlefield(P0, VISION);
        t.advance_to(P1, Step::PrecombatMain);
        cast_rich(&mut t, P1, "Act of Treason", &[e(vision)]);
        t.settle();
        t.resolve_all();
        assert_eq!(t.g.obj(vision).controller, P1);
        intangible(&mut t, vision, P2);
        t.advance_to(P2, Step::Upkeep);
        assert!(out(&t, vision));
        if leaves {
            t.g.lose_game(P1);
            t.settle();
        }
        // P0's own untap step does nothing for him.
        t.advance_to(P0, Step::Upkeep);
        assert!(out(&t, vision), "{leaves}");
        t.advance_to(P0, Step::End);
        assert!(out(&t, vision), "{leaves}");
        // P1's next untap step, or the first after P1's turn would have begun: P2's.
        t.advance_to(if leaves { P2 } else { P1 }, Step::Upkeep);
        assert!(!out(&t, vision), "{leaves}");
        assert_eq!(t.g.obj(t.g.current(vision)).controller, P0);
        assert!(t.on_battlefield(vision));
    }
}

// --- Power in every zone -----------------------------------------------------------------------------------------

const DRAGON_MAN: &str = "Dragon Man, Reformed Robot";
const COLOSSUS: &str = "Flora Colossus";

#[test]
fn power_an_ability_defines_is_defined_in_every_zone() {
    cr!("604.3", "208.2a", "113.6a");
    release_note!("Dragon Man, Reformed Robot", "7f25d6bf");
    release_note!("Flora Colossus", "384110c0");
    supported(DRAGON_MAN);
    supported(COLOSSUS);
    let zones = [
        Zone::Battlefield,
        Zone::Graveyard(P0),
        Zone::Hand(P0),
        Zone::Library(P0),
        Zone::Exile,
        Zone::Command,
    ];
    for zone in zones {
        let mut t = TestGame::new(2);
        // Three lands and a Gilded Lotus (5) of P0's; a Divination (3), then Enter
        // the Infinite (12), in P0's graveyard. Creatures, and what is
        // P1's, don't count.
        t.lands(P0, "Forest", 3);
        t.lands(P1, "Forest", 5);
        t.battlefield(P0, "Gilded Lotus");
        t.battlefield(P0, "Colossal Dreadmaw");
        t.graveyard(P0, "Divination");
        t.graveyard(P0, "Colossal Dreadmaw");
        t.graveyard(P1, "Enter the Infinite");
        let man = t.hand(P0, DRAGON_MAN);
        let tree = t.hand(P0, COLOSSUS);
        move_to(&mut t, man, zone);
        move_to(&mut t, tree, zone);
        assert_eq!((t.zone(man), t.zone(tree)), (zone, zone));
        t.g.recompute();
        assert_eq!(t.pt(man), (5, 5), "{zone:?}");
        assert_eq!(t.pt(tree), (3, 3), "{zone:?}");
        t.graveyard(P0, "Enter the Infinite");
        t.lands(P0, "Forest", 1);
        t.g.dirty = true;
        t.g.recompute();
        assert_eq!(t.pt(man), (12, 5), "{zone:?}");
        assert_eq!(t.pt(tree), (4, 4), "{zone:?}");
    }
    // On the stack too.
    for (name, pt) in [(DRAGON_MAN, (5, 5)), (COLOSSUS, (1, 1))] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Gilded Lotus");
        t.lands(P0, "Forest", 1);
        let spell = cast_rich(&mut t, P0, name, &[]);
        assert_eq!(t.zone(spell), Zone::Stack);
        assert_eq!(t.pt(spell), pt);
    }
}

// --- Others -------------------------------------------------------------------------------------------------------

#[test]
fn killmongers_bonus_wears_off_at_end_of_turn() {
    cr!("514.2", "608.2h");
    release_note!("Killmonger, Ruthless Usurper", "45f85a0f");
    const KILLMONGER: &str = "Killmonger, Ruthless Usurper";
    supported(KILLMONGER);
    let mut t = TestGame::new(3);
    let id = t.battlefield(P0, KILLMONGER);
    for _ in 0..3 {
        t.battlefield(P1, "Ornithopter");
    }
    t.battlefield(P2, "Ornithopter");
    t.battlefield(P0, "Ornithopter");
    attack_with(&mut t, &[(id, P1.into())]);
    assert_eq!(waiting(&t, id), 1);
    t.resolve_all();
    assert_eq!(t.pt(id), (6, 3));
    // Fixed as the ability resolved.
    t.battlefield(P1, "Ornithopter");
    assert_eq!(t.pt(id), (6, 3));
    t.advance_to(P0, Step::End);
    assert_eq!(t.pt(id), (6, 3));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(id), (3, 3));
    // The next attack counts anew.
    t.advance_to(P0, Step::BeginningOfCombat);
    attack_with(&mut t, &[(id, P2.into())]);
    t.resolve_all();
    assert_eq!(t.pt(id), (4, 3));
}

#[test]
fn arzakons_token_is_the_card_black_lotus() {
    cr!("111.3", "111.10", "707.2");
    release_note!("Arzakon", "6e54511c");
    supported("Arzakon");
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, "Arzakon");
    let loyalty = t.counters(id, "loyalty");
    activate_containing(&mut t, P0, id, "Black Lotus").unwrap();
    t.resolve();
    assert_eq!(t.counters(id, "loyalty"), loyalty - 3);
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    let real = t.battlefield(P1, "Black Lotus");
    t.g.recompute();
    let (a, b) = (t.obj_now(made[0]).clone(), t.obj_now(real).clone());
    assert_eq!(a.chars.name, "Black Lotus");
    assert_eq!(a.chars.name, b.chars.name);
    assert_eq!(a.chars.card_types, b.chars.card_types);
    assert_eq!(a.chars.subtypes, b.chars.subtypes);
    assert_eq!(a.chars.colors, b.chars.colors);
    assert_eq!(
        format!("{:?}", a.chars.mana_cost),
        format!("{:?}", b.chars.mana_cost)
    );
    assert!(a.chars.mana_cost.is_some());
    // "{T}, Sacrifice this artifact: Add three mana of any one color."
    for (p, lotus) in [(P0, made[0]), (P1, real)] {
        assert_eq!(mana_left(&t, p), 0);
        t.activate(p, lotus, 0, &[]).unwrap();
        assert_eq!(mana_left(&t, p), 3);
        assert!(!t.on_battlefield(lotus));
    }
}

// --- Conjured cards --------------------------------------------------------------------------------------

#[test]
fn a_conjured_card_needs_no_copy_and_obeys_no_deck_rule() {
    // The note is printed for Pinchy McStingbutt, but its example is Overcooked's.
    release_note!("Pinchy McStingbutt", "7f659b17");
    cr!("100.2b");
    // Overcooked: "Celebration — At the beginning of your end step, create a Food token. If two or
    // more nonland permanents entered the battlefield under your control this turn, instead conjure
    // a card named Food Fight onto the battlefield."
    supported("Overcooked");
    supported("Food Fight");
    // A Limited deck with Overcooked, from a card pool without Food Fight, which can't be in it.
    let of = |names: &[(&str, usize)]| -> Vec<_> {
        (names.iter())
            .flat_map(|(name, n)| std::iter::repeat_with(|| card(name)).take(*n))
            .collect()
    };
    let pool = of(&[("Overcooked", 1), ("Grizzly Bears", 22)]);
    let deck = of(&[("Overcooked", 1), ("Grizzly Bears", 22), ("Forest", 17)]);
    assert_eq!(deck::check_limited(&deck, &pool), vec![]);
    let with_one = of(&[("Food Fight", 1), ("Grizzly Bears", 22), ("Forest", 17)]);
    assert!(matches!(
        &deck::check_limited(&with_one, &pool)[..],
        [deck::DeckProblem::NotInPool { name, .. }] if name == "Food Fight"
    ));
    // With none in the game, and as the fifth of a player who already has four.
    for had in [0, 4] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Overcooked");
        for _ in 0..had {
            t.battlefield(P0, "Food Fight");
        }
        for _ in 0..2 {
            enter(&mut t, P0, "Grizzly Bears");
        }
        t.settle();
        let named = |t: &TestGame| -> Vec<ObjectId> {
            (t.g.objects.iter())
                .filter(|o| o.chars.name == "Food Fight" && o.zone != Zone::Nowhere)
                .map(|o| o.id)
                .collect()
        };
        let before = named(&t);
        assert_eq!(before.len(), had);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(tokens(&t, P0), []);
        let new: Vec<ObjectId> = (named(&t).into_iter())
            .filter(|o| !before.contains(o))
            .collect();
        assert_eq!(new.len(), 1);
        let conjured = t.g.obj(new[0]);
        assert!(conjured.is_card() && !conjured.is_token());
        assert_eq!(
            (conjured.owner, conjured.zone),
            (P0, Zone::Battlefield),
            "{had}"
        );
        // It's the card, with its text: "Artifacts you control have '{2}, Sacrifice this artifact:
        // It deals damage to any target equal to 1 plus the number of permanents named Food Fight
        // you control.'"
        let artifact = t.battlefield(P0, "Ornithopter");
        t.lands(P0, "Forest", 2);
        t.g.turn.priority = Some(P0);
        t.answer_targets(P0, &[P1.into()]);
        let activated = activate_containing(&mut t, P0, artifact, "any target");
        activated.expect("the ability Food Fight gives");
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 2 - had as i32);
    }
}
