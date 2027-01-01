//! Notes on cards of Mystery Booster Commander Edition, Reality Fracture and Star Trek (item
//! rulings-notes-4): abilities that trigger when a spell is cast, and copies of spells.

use crate::r_notes1_common::*;
use crate::r_s01_common::{stack_library, supported};
use crate::r_s05_common::{enter, move_to, tokens_with_subtype};
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s13_common::add;
use crate::r_s25_common::{abilities_from, spell_copies, targets_of, x_of};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// What becomes of a spell while the ability it triggered waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    Resolves,
    Countered,
    Returned,
}

const FATES: [Fate; 3] = [Fate::Resolves, Fate::Countered, Fate::Returned];

fn meets(t: &mut TestGame, spell: ObjectId, fate: Fate) {
    let answer = match fate {
        Fate::Resolves => return,
        Fate::Countered => "Counterspell",
        Fate::Returned => "Unsubstantiate",
    };
    cast_rich(t, P1, answer, &[e(spell)]);
    // What P1's spell triggers, if anything, first.
    t.resolve();
    assert!(!t.g.stack.contains(&spell));
}

fn count_x_or_costs(t: &TestGame, from: usize) -> usize {
    (t.offered_since(from).iter())
        .filter(|(_, d)| matches!(d, Decision::ChooseX { .. } | Decision::OptionalCost { .. }))
        .count()
}

// --- The Everforger ----------------------------------------------------------------------------------

const FORGER: &str = "The Everforger";

#[test]
fn the_everforgers_copy_comes_first_whatever_becomes_of_the_spell() {
    cr!("603.2", "405.5", "608.2h", "707.10", "707.10f", "608.3f", "111.13");
    release_note!("The Everforger", "deaa2488");
    release_note!("The Everforger", "b39aa989");
    supported(FORGER);
    for name in ["Ornithopter", "Bonesplitter"] {
        for fate in FATES {
            let case = format!("{name} {fate:?}");
            let mut t = TestGame::new(2);
            let forger = t.battlefield(P0, FORGER);
            // They would see a token being created.
            let bats = t.battlefield(P0, "Mirkwood Bats");
            t.battlefield(P0, "Anointed Procession");
            // It sees creatures enter.
            let warden = t.battlefield(P0, "Soul Warden");
            let spell = cast_rich(&mut t, P0, name, &[]);
            t.settle();
            assert_eq!(t.g.stack[0], spell);
            assert_eq!(waiting(&t, forger), 1, "{case}");
            meets(&mut t, spell, fate);
            t.answer_yes(P0, true);
            t.resolve();
            let copies = spell_copies(&t);
            assert_eq!(copies.len(), 1, "{case}");
            assert_eq!(*t.g.stack.last().unwrap(), copies[0]);
            t.resolve();
            let made = t.named_on_battlefield(name);
            assert_eq!(made.len(), 1, "{case}");
            assert!(t.g.obj(made[0]).is_token());
            assert_eq!(t.g.obj(made[0]).owner, P0);
            assert_eq!(waiting(&t, bats), 0, "{case}");
            assert_eq!(waiting(&t, warden), usize::from(name == "Ornithopter"));
            assert_eq!(t.g.stack.contains(&spell), fate == Fate::Resolves, "{case}");
            t.resolve_all();
            assert_eq!(t.life(P1), 20);
            let n = 1 + usize::from(fate == Fate::Resolves);
            assert_eq!(t.named_on_battlefield(name).len(), n, "{case}");
            // Once each turn: a second spell isn't copied.
            cast_rich(&mut t, P0, name, &[]);
            t.settle();
            assert_eq!(waiting(&t, forger), 0);
        }
    }
    // Not copying doesn't count; and a spell of the same kind in the next turn is copied again.
    let mut t = TestGame::new(2);
    let forger = t.battlefield(P0, FORGER);
    cast_rich(&mut t, P0, "Ornithopter", &[]);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Ornithopter").len(), 1);
    // An artifact that is neither an Equipment nor a creature.
    cast_rich(&mut t, P0, "Sol Ring", &[]);
    t.settle();
    assert_eq!(waiting(&t, forger), 0);
    t.resolve_all();
    cast_rich(&mut t, P0, "Memnite", &[]);
    t.settle();
    assert_eq!(waiting(&t, forger), 1);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Memnite").len(), 2);
}

#[test]
fn the_everforgers_copy_was_paid_for_as_the_spell_was() {
    cr!("707.10", "702.33a", "702.157a", "107.3m");
    release_note!("The Everforger", "e941d6e4");
    // Skyclave Sentinel, kicked or not: both enter with two counters or neither.
    for paid in [true, false] {
        for fate in FATES {
            let mut t = TestGame::new(2);
            t.battlefield(P0, FORGER);
            let card = t.hand(P0, "Skyclave Sentinel");
            rich(&mut t, P0);
            let spell = t.cast(P0, card).kicked(paid).go();
            t.settle();
            meets(&mut t, spell, fate);
            let from = t.asked().len();
            let mana = mana_left(&t, P0);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(count_x_or_costs(&t, from), 0);
            assert_eq!(mana_left(&t, P0), mana);
            let all = t.named_on_battlefield("Skyclave Sentinel");
            assert_eq!(all.len(), 1 + usize::from(fate == Fate::Resolves));
            for s in all {
                assert_eq!(plus1(&t, s), if paid { 2 } else { 0 }, "{fate:?}");
            }
        }
    }
    // Squad, paid twice: each of the two makes two tokens.
    let mut t = TestGame::new(2);
    t.battlefield(P0, FORGER);
    let card = t.hand(P0, "Roadkill Rodney");
    only_mana(&mut t, P0, "CCCCCCCC");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(2));
    t.cast(P0, card).go();
    assert_eq!(mana_left(&t, P0), 0);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Roadkill Rodney").len(), 6);
    // Hangarback Walker with X = 2.
    let mut t = TestGame::new(2);
    t.battlefield(P0, FORGER);
    let card = t.hand(P0, "Hangarback Walker");
    only_mana(&mut t, P0, "CCCC");
    t.cast(P0, card).x(2).go();
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(x_of(&t, spell_copies(&t)[0]), Some(2));
    t.resolve_all();
    let all = t.named_on_battlefield("Hangarback Walker");
    assert_eq!(all.len(), 2);
    assert!(all.iter().all(|w| plus1(&t, *w) == 2));
}

// --- Grakk, Grandmother Goby and Gustha Ebbasdotter -----------------------------------------------------

const GRAKK: &str = "Grakk the Pacifist";

#[test]
fn grakks_card_comes_first_whatever_becomes_of_the_aura() {
    cr!("603.2", "405.5", "603.3b", "115.1b", "702.103a");
    release_note!("Grakk the Pacifist", "c76610ba");
    supported(GRAKK);
    for fate in FATES {
        let mut t = TestGame::new(2);
        let grakk = t.battlefield(P0, GRAKK);
        let giant = t.battlefield(P1, "Hill Giant");
        let spell = cast_rich(&mut t, P0, "Pacifism", &[e(giant)]);
        t.settle();
        let waits = abilities_from(&t, grakk);
        assert_eq!(t.g.stack, vec![spell, waits[0]]);
        meets(&mut t, spell, fate);
        let hand = t.hand_size(P0);
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + 1, "{fate:?}");
        assert_eq!(t.g.stack.contains(&spell), fate == Fate::Resolves);
        t.resolve_all();
        let there = t.named_on_battlefield("Pacifism");
        assert_eq!(there.len(), usize::from(fate == Fate::Resolves));
        // The second Aura of the turn, whatever became of the first.
        cast_rich(&mut t, P0, "Pacifism", &[e(giant)]);
        t.settle();
        assert_eq!(waiting(&t, grakk), 0);
    }
    // A bestowed creature is an Aura spell; an Aura for P0's own creature, or a player, isn't
    // what Grakk is waiting for, nor is another kind of spell.
    let mut t = TestGame::new(2);
    let grakk = t.battlefield(P0, GRAKK);
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_rich(&mut t, P0, "Flight", &[e(bears)]);
    t.resolve_all();
    cast_rich(&mut t, P0, "Curse of Bloodletting", &[P1.into()]);
    cast_rich(&mut t, P0, "Giant Growth", &[e(giant)]);
    t.settle();
    assert_eq!(waiting(&t, grakk), 0);
    t.resolve_all();
    let satyr = t.hand(P0, "Boon Satyr");
    rich(&mut t, P0);
    let bestow = (crate::r_s07_common::cast_methods(&mut t, P0, satyr).into_iter())
        .find(|m| *m != CastMethod::Normal)
        .expect("bestow");
    t.cast(P0, satyr).method(bestow).target(e(giant)).go();
    t.settle();
    assert_eq!(waiting(&t, grakk), 1);
}

const GOBY: &str = "Grandmother Goby";

#[test]
fn grandmother_gobys_merfolk_come_even_if_the_spell_isnt_countered() {
    cr!("608.2c", "608.2h", "701.6a", "603.2");
    release_note!("Grandmother Goby", "b24d36a6");
    supported(GOBY);
    let fish = |t: &TestGame| tokens_with_subtype(t, P0, "Merfolk").len();
    // Lightning Helix for {R}{W}: countered, and two Merfolk; or the spell is gone already.
    for fate in FATES {
        let mut t = TestGame::new(2);
        let goby = t.battlefield(P0, GOBY);
        let spell = cast_rich(&mut t, P0, "Lightning Helix", &[P1.into()]);
        t.settle();
        assert_eq!(waiting(&t, goby), 1);
        meets(&mut t, spell, fate);
        t.resolve_all();
        assert_eq!(fish(&t), 2, "{fate:?}");
        assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        let to = match fate {
            Fate::Returned => Zone::Hand(P0),
            _ => Zone::Graveyard(P0),
        };
        assert_eq!(t.zone(spell), to);
    }
    // It can't be countered: it resolves too, after the Merfolk came.
    let mut t = TestGame::new(2);
    t.battlefield(P0, GOBY);
    let giant = t.battlefield(P1, "Grizzly Bears");
    let spell = cast_rich(&mut t, P0, "Abrupt Decay", &[e(giant)]);
    t.resolve();
    assert_eq!((fish(&t), t.g.stack.clone()), (2, vec![spell]));
    assert!(t.on_battlefield(giant));
    t.resolve_all();
    assert!(!t.on_battlefield(giant));
    // The mana that was spent: with X, less or more than the mana cost, a kicker, none.
    // (Spell, mana, X, another permanent, Merfolk.)
    for (name, mana, x, other, n) in [
        ("Blaze", "RCCC", Some(3), None, 4),
        ("Lava Spike", "R", None, None, 1),
        ("Divination", "UC", None, Some("Goblin Electromancer"), 2),
        ("Divination", "UCCC", None, Some("Sphere of Resistance"), 4),
        ("Mishra's Bauble", "", None, None, 0),
    ] {
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, GOBY);
            if let Some(o) = other {
                t.battlefield(P0, o);
            }
            only_mana(&mut t, P0, mana);
            let card = t.hand(P0, name);
            t.answer_targets(P0, &[P1.into()]);
            let c = t.cast(P0, card);
            let spell = match x {
                Some(x) => c.x(x).go(),
                None => c.go(),
            };
            assert_eq!(mana_left(&t, P0), 0, "{name}");
            t.settle();
            if gone {
                meets(&mut t, spell, Fate::Returned);
            }
            t.resolve_all();
            assert_eq!(fish(&t), n, "{name} {gone}");
            assert_eq!(t.life(P1), 20);
        }
    }
    // Convoke taps creatures; that's no mana. A creature spell is none of her business.
    let mut t = TestGame::new(2);
    let goby = t.battlefield(P0, GOBY);
    let helpers = [
        t.battlefield(P0, "Hill Giant"),
        t.battlefield(P0, "Hill Giant"),
    ];
    only_mana(&mut t, P0, "RR");
    let card = t.hand(P0, "Stoke the Flames");
    t.answer_choose(P0, &[e(helpers[0]), e(helpers[1])]);
    t.cast(P0, card).target(P1).go();
    t.resolve_all();
    assert_eq!((fish(&t), t.life(P1)), (2, 20));
    cast_rich(&mut t, P0, "Grizzly Bears", &[]);
    t.settle();
    assert_eq!(waiting(&t, goby), 0);
}

const GUSTHA: &str = "Gustha Ebbasdotter";

#[test]
fn gusthas_cards_come_first_whatever_becomes_of_the_spell() {
    cr!("603.2", "405.5", "608.2c", "121.1");
    release_note!("Gustha Ebbasdotter", "203b784f");
    release_note!("Gustha Ebbasdotter", "eb0df199");
    supported(GUSTHA);
    for fate in FATES {
        // One of the cards put back was drawn, one not; or two of one kind.
        for (a, b) in [(0, 3), (3, 4), (1, 0)] {
            let mut t = TestGame::new(3);
            let gustha = t.battlefield(P0, GUSTHA);
            let mut cards = stack_library(&mut t, P0, &["Forest", "Island", "Swamp"]);
            cards.extend([t.hand(P0, "Plains"), t.hand(P0, "Mountain")]);
            let keeper = (0..5).find(|i| *i != a && *i != b).unwrap();
            // On P2's turn.
            t.set_step(P2, Step::PrecombatMain);
            let spell = cast_rich(&mut t, P0, "Shock", &[P1.into()]);
            t.settle();
            assert_eq!(waiting(&t, gustha), 1);
            meets(&mut t, spell, fate);
            let hand = t.hand_size(P0);
            let size = t.library_size(P0);
            t.answer_choose_moved(P0, &[e(cards[a]), e(cards[b])]);
            t.resolve();
            assert_eq!(t.g.stack.contains(&spell), fate == Fate::Resolves);
            assert_eq!(t.hand_size(P0), hand + 1);
            assert_eq!(t.library_size(P0), size - 1);
            let top: Vec<ObjectId> = t.g.player(P0).library[size - 3..].to_vec();
            for c in [a, b] {
                assert!(top.contains(&t.g.current(cards[c])), "{fate:?} {a} {b}");
            }
            assert_eq!(t.zone(cards[keeper]), Zone::Hand(P0));
            t.resolve_all();
            assert_eq!(t.life(P1) < 20, fate == Fate::Resolves);
            // Once each turn.
            cast_rich(&mut t, P0, "Shock", &[P1.into()]);
            t.settle();
            assert_eq!(waiting(&t, gustha), 0);
        }
    }
    // Not on P0's own turn; and not for the second spell if the first was cast before she came.
    let mut t = TestGame::new(2);
    let gustha = t.battlefield(P0, GUSTHA);
    cast_rich(&mut t, P0, "Shock", &[P1.into()]);
    t.settle();
    assert_eq!(waiting(&t, gustha), 0);
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    cast_rich(&mut t, P0, "Shock", &[P1.into()]);
    t.resolve_all();
    let gustha = t.battlefield(P0, GUSTHA);
    cast_rich(&mut t, P0, "Shock", &[P1.into()]);
    t.settle();
    assert_eq!(waiting(&t, gustha), 0);
    // P0 draws nothing (Notion Thief): cards go back from the hand all the same, as many as
    // there are, up to two.
    for held in 0..=3usize {
        let mut t = TestGame::new(2);
        t.battlefield(P0, GUSTHA);
        t.battlefield(P1, "Notion Thief");
        t.set_step(P1, Step::PrecombatMain);
        for _ in 0..held {
            t.hand(P0, "Wastes");
        }
        cast_rich(&mut t, P0, "Shock", &[P1.into()]);
        let size = t.library_size(P0);
        t.resolve();
        let back = held.min(2);
        assert_eq!(t.hand_size(P0), held - back);
        assert_eq!(t.library_size(P0), size + back);
        assert_eq!(t.hand_size(P1), 3);
    }
}

// --- Elda, Conjurer of Spectacle -------------------------------------------------------------------------

const ELDA: &str = "Elda, Conjurer of Spectacle";

/// P0 chooses this opponent.
fn choose_player(t: &mut TestGame, p: PlayerId) {
    t.answer_choose(P0, &[p.into()]);
}

#[test]
fn eldas_opponent_copies_the_spell_right_after_you_do() {
    cr!("702.144a", "707.10", "707.10f", "405.5", "608.2c", "608.2h");
    release_note!("Elda, Conjurer of Spectacle", "23a7faf5");
    supported(ELDA);
    for fate in FATES {
        for who in [P1, P2] {
            let mut t = TestGame::new(3);
            t.battlefield(P0, ELDA);
            // A legendary creature spell first: it has no demonstrate, and isn't the first
            // nonlegendary one.
            let dog = cast_rich(&mut t, P0, "Isamaru, Hound of Konda", &[]);
            t.settle();
            assert_eq!(t.g.stack, vec![dog]);
            t.resolve_all();
            let spell = cast_rich(&mut t, P0, "Grizzly Bears", &[]);
            t.settle();
            assert_eq!(t.stack_len(), 2);
            meets(&mut t, spell, fate);
            t.answer_yes(P0, true);
            choose_player(&mut t, who);
            t.resolve();
            let copies = spell_copies(&t);
            assert_eq!(copies.len(), 2, "{fate:?}");
            let who_has: Vec<PlayerId> = copies.iter().map(|c| t.g.obj(*c).controller).collect();
            assert_eq!(who_has, vec![P0, who]);
            assert_eq!(t.g.stack.last(), Some(&copies[1]));
            t.resolve();
            let first = t.named_on_battlefield("Grizzly Bears");
            assert_eq!(first.len(), 1);
            let o = t.g.obj(first[0]);
            assert!(o.is_token() && o.controller == who && o.owner == who);
            t.resolve_all();
            let all = t.named_on_battlefield("Grizzly Bears");
            assert_eq!(all.len(), 2 + usize::from(fate == Fate::Resolves));
            // The next nonlegendary creature spell of the turn has no demonstrate.
            let next = cast_rich(&mut t, P0, "Hill Giant", &[]);
            t.settle();
            assert_eq!(t.g.stack, vec![next]);
        }
    }
    // Not copied: nobody is chosen, nobody copies it. Elda may be gone by then.
    for yes in [true, false] {
        let mut t = TestGame::new(3);
        let elda = t.battlefield(P0, ELDA);
        cast_rich(&mut t, P0, "Grizzly Bears", &[]);
        t.settle();
        move_to(&mut t, elda, Zone::Exile);
        assert_eq!(t.stack_len(), 2);
        let from = t.offered().len();
        t.answer_yes(P0, yes);
        t.resolve();
        assert_eq!(spell_copies(&t).len(), if yes { 2 } else { 0 });
        let chose = t.offered()[from..]
            .iter()
            .filter(|(_, d)| matches!(d, Decision::ChooseEntities { .. }))
            .count();
        assert_eq!(chose, usize::from(yes));
    }
}

#[test]
fn eldas_copies_of_a_mutating_creature_spell_have_targets_of_their_own() {
    cr!("702.140a", "702.140b", "702.140c", "707.10c", "731.2", "731.2d", "608.3f", "702.144a");
    release_note!("Elda, Conjurer of Spectacle", "366f3ede");
    const GEMRAZER: &str = "Gemrazer";
    supported(GEMRAZER);
    // P1 changes the target of P1's copy to a creature P1 owns, or leaves it as it is: a
    // creature P1 doesn't own.
    for changes in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, ELDA);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let wolf = t.battlefield(P1, "Watchwolf");
        let human = t.battlefield(P1, "Elite Vanguard");
        let rings = [t.battlefield(P0, "Sol Ring"), t.battlefield(P1, "Sol Ring")];
        let gem = t.hand(P0, GEMRAZER);
        only_mana(&mut t, P0, "GGC");
        let from = t.asked().len();
        let spell = t
            .cast(P0, gem)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(e(bears))
            .go();
        t.settle();
        assert_eq!(targets_of(&t, spell), vec![e(bears)]);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(giant)]);
        t.answer_yes(P1, changes);
        if changes {
            t.answer_targets(P1, &[e(wolf)]);
        }
        t.resolve();
        let copies = spell_copies(&t);
        assert_eq!(copies.len(), 2);
        assert_eq!(targets_of(&t, copies[0]), vec![e(giant)]);
        let theirs = if changes { wolf } else { bears };
        assert_eq!(targets_of(&t, copies[1]), vec![e(theirs)]);
        // P1 could only choose a creature P1 owns that isn't a Human.
        if changes {
            let offered = crate::r_s02_common::target_candidates(&t, P1, from);
            assert!(!offered.is_empty());
            for c in offered {
                assert!(c.contains(&e(wolf)));
                for other in [bears, giant, human] {
                    assert!(!c.contains(&e(other)) || e(other) == e(bears), "{c:?}");
                }
            }
        }
        // P1's first.
        t.resolve();
        let gems = t.named_on_battlefield(GEMRAZER);
        assert_eq!(gems.len(), 1, "{changes}");
        assert_eq!(t.g.obj(gems[0]).controller, P1);
        assert!(t.g.obj(gems[0]).is_token());
        // It mutated onto the Wolf, which it still is; or it came as a creature of its own.
        assert_eq!(gems[0] == wolf, changes);
        assert_eq!(waiting(&t, gems[0]), usize::from(changes));
        t.answer_targets(P0, &[e(rings[1])]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(rings[0]), !changes);
        assert!(!t.on_battlefield(rings[1]));
        // P0's copy is on the Giant, the card on the Bears.
        for (id, token) in [(giant, true), (bears, false)] {
            assert_eq!(t.g.current(id), id, "the same permanent");
            assert_eq!(t.g.obj(id).chars.name, GEMRAZER);
            assert_eq!(t.g.obj(id).is_token(), token);
            assert!(has_kw(&t, id, KeywordKind::Trample));
        }
        // What leaves the battlefield: the card under the token goes to the graveyard.
        move_to(&mut t, giant, Zone::Graveyard(P0));
        assert!(t.in_graveyard(P0, "Hill Giant"));
        assert!(!t.in_graveyard(P0, GEMRAZER));
    }
}

#[test]
fn a_mutating_creature_spells_target_can_be_changed_and_its_copy_can_be_given_another() {
    cr!("702.140a", "115.7d", "115.7a", "707.10e", "702.140b");
    let onto = |t: &mut TestGame, p: PlayerId, target: ObjectId| -> ObjectId {
        let gem = t.hand(p, "Gemrazer");
        rich(t, p);
        t.cast(p, gem)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(e(target))
            .go()
    };
    // Another creature with the spell's owner that isn't a Human; whose it is now doesn't
    // matter.
    for (name, stolen) in [
        ("Redirect", false),
        ("Imp's Mischief", false),
        ("Redirect", true),
    ] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let human = t.battlefield(P0, "Elite Vanguard");
        let wolf = t.battlefield(P1, "Watchwolf");
        if stolen {
            crate::r_s06_common::give_control(&mut t, giant, P1);
        }
        let spell = onto(&mut t, P0, bears);
        let from = t.asked().len();
        cast_rich(&mut t, P1, name, &[e(spell)]);
        t.answer_yes(P1, true);
        t.answer_targets(P1, &[e(giant)]);
        let life = t.life(P1);
        t.resolve();
        let offered = crate::r_s02_common::target_candidates(&t, P1, from);
        let last = offered.last().unwrap();
        assert!(last.contains(&e(giant)), "{name}");
        assert!(!last.contains(&e(human)) && !last.contains(&e(wolf)));
        assert_eq!(targets_of(&t, spell), vec![e(giant)]);
        if name != "Redirect" {
            assert_eq!(t.life(P1), life - 4);
        }
        t.resolve_all();
        assert_eq!(t.obj_now(giant).chars.name, "Gemrazer");
        assert_eq!(t.obj_now(bears).chars.name, "Grizzly Bears");
    }
    // Ivy's copy of P0's spell mutates onto her. She isn't a legal target for a spell P1
    // owns; if P1 owns her, she isn't one for P0's copy.
    interp!("copy-target-legality-original-or-copy");
    for (caster, ivys_owner) in [(P0, P0), (P1, P0), (P1, P1)] {
        let mut t = TestGame::new(2);
        let ivy = t.battlefield(ivys_owner, "Ivy, Gleeful Spellthief");
        if ivys_owner == P1 {
            crate::r_s06_common::give_control(&mut t, ivy, P0);
        }
        let wolf = t.battlefield(caster, "Watchwolf");
        t.set_step(caster, Step::PrecombatMain);
        let spell = onto(&mut t, caster, wolf);
        t.settle();
        assert_eq!(waiting(&t, ivy), 1);
        t.answer_yes(P0, true);
        t.resolve();
        let copies = spell_copies(&t);
        assert_eq!(copies.len(), usize::from(caster == P0));
        if caster == P0 {
            assert_eq!(targets_of(&t, copies[0]), vec![e(ivy)]);
            t.resolve();
            assert_eq!(t.obj_now(ivy).chars.name, "Gemrazer");
            assert!(has_kw(&t, ivy, KeywordKind::Flying));
        }
        assert!(t.g.stack.contains(&spell));
        t.resolve_all();
        assert_eq!(t.obj_now(wolf).chars.name, "Gemrazer");
    }
}

// --- Consign to Memory ------------------------------------------------------------------------------------

const CONSIGN: &str = "Consign to Memory";

#[test]
fn consign_to_memory_is_copied_for_each_time_its_replicate_cost_was_paid() {
    cr!("702.56a", "601.2b", "601.2f", "707.10", "707.10c", "603.4");
    release_note!("Consign to Memory", "102ea65d");
    supported(CONSIGN);
    // (Times paid, what becomes of the spell or its ability, abilities countered.)
    for (n, fate, stifled, want) in [
        (0usize, Fate::Resolves, false, 1),
        (1, Fate::Resolves, false, 2),
        (2, Fate::Resolves, false, 3),
        (2, Fate::Countered, false, 2),
        (2, Fate::Returned, false, 2),
        (2, Fate::Resolves, true, 1),
    ] {
        let case = format!("{n} {fate:?} {stifled}");
        let mut t = TestGame::new(2);
        // Three triggered abilities of P1's.
        let visionaries: Vec<ObjectId> = (0..3)
            .map(|_| enter(&mut t, P1, "Elvish Visionary"))
            .collect();
        let waits: Vec<ObjectId> = visionaries
            .iter()
            .map(|v| abilities_from(&t, *v)[0])
            .collect();
        only_mana(&mut t, P0, &format!("U{}", "C".repeat(n)));
        let card = t.hand(P0, CONSIGN);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(n as i64));
        let spell = t.cast(P0, card).target(e(waits[0])).go();
        assert_eq!(mana_left(&t, P0), 0, "{case}");
        t.settle();
        let own = abilities_from(&t, spell);
        assert_eq!(own.len(), usize::from(n > 0), "{case}");
        t.clear_answers();
        meets(&mut t, spell, fate);
        if stifled {
            cast_rich(&mut t, P1, "Stifle", &[e(own[0])]);
            t.resolve();
        }
        if !own.is_empty() && !stifled {
            // New targets for each copy.
            for w in &waits[1..=n] {
                t.answer_yes(P0, true);
                t.answer_targets(P0, &[e(*w)]);
            }
            t.resolve();
            let copies = spell_copies(&t);
            assert_eq!(copies.len(), n, "{case}");
            for (c, w) in copies.iter().zip(&waits[1..]) {
                assert_eq!(targets_of(&t, *c), vec![e(*w)], "{case}");
                // A copy isn't cast: it has no such ability to trigger.
                assert!(abilities_from(&t, *c).is_empty());
            }
        }
        let hand = t.hand_size(P1);
        t.resolve_all();
        assert_eq!(t.hand_size(P1), hand + 3 - want, "{case}");
    }
    // A copy made by another spell is a copy of a spell whose replicate cost was paid, but it
    // wasn't cast. Colorless spells can be countered too, others can't.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let ring = cast_rich(&mut t, P1, "Sol Ring", &[]);
    let satyr = cast_rich(&mut t, P1, "Boon Satyr", &[]);
    only_mana(&mut t, P0, "UC");
    let card = t.hand(P0, CONSIGN);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(1));
    let from = t.asked().len();
    let spell = t.cast(P0, card).target(e(ring)).go();
    let offered = &crate::r_s02_common::target_candidates(&t, P0, from)[0];
    assert!(offered.contains(&e(ring)) && !offered.contains(&e(satyr)));
    t.settle();
    t.clear_answers();
    let twin = cast_rich(&mut t, P0, "Twincast", &[e(spell)]);
    assert!(t.g.stack.contains(&twin));
    t.resolve();
    assert_eq!(spell_copies(&t).len(), 1);
    assert_eq!(
        t.stack_len(),
        5,
        "Sol Ring, Satyr, Consign, its ability, a copy"
    );
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Sol Ring"));
    assert_eq!(t.named_on_battlefield("Boon Satyr").len(), 1);
}

// --- Stella Lee and Riku: modal spells -----------------------------------------------------------------------

#[test]
fn a_copied_modal_spell_has_the_same_modes_and_is_no_dilemma() {
    cr!("707.10", "700.2g", "700.17");
    release_note!("Stella Lee, Wild Card", "15dfe56a");
    const STELLA: &str = "Stella Lee, Wild Card";
    const SEVEN: &str = "Seven of Nine";
    supported(STELLA);
    let mut t = TestGame::new(2);
    let stella = t.battlefield(P0, STELLA);
    let seven = t.battlefield(P0, SEVEN);
    for _ in 0..2 {
        let shock = cast_rich(&mut t, P0, "Shock", &[P1.into()]);
        t.settle();
        t.answer_targets(P0, &[e(shock)]);
        activate_containing(&mut t, P0, stella, "Copy target").unwrap_err();
        t.clear_answers();
        t.resolve_all();
    }
    assert_eq!(t.life(P1), 16);
    // Kolaghan's Command: P1 discards a card, and 2 damage.
    let cards = [t.hand(P1, "Forest"), t.hand(P1, "Forest")];
    let bears = t.battlefield(P1, "Grizzly Bears");
    let card = t.hand(P0, "Kolaghan's Command");
    rich(&mut t, P0);
    let spell = (t.cast(P0, card)).modes(&[1, 3]).target(P1).target(P1).go();
    t.settle();
    assert_eq!(waiting(&t, seven), 1, "choosing two modes is one dilemma");
    t.resolve();
    let hand = t.hand_size(P0);
    t.answer_targets(P0, &[e(spell)]);
    activate_containing(&mut t, P0, stella, "Copy target").unwrap();
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P1.into()]);
    t.answer_targets(P0, &[e(bears)]);
    t.resolve();
    let copy = spell_copies(&t)[0];
    assert_eq!(crate::r_s26_common::modes_on_stack(&t, copy), vec![1, 3]);
    assert_eq!(targets_of(&t, copy), vec![P1.into(), e(bears)]);
    assert!(!t.asked()[from..]
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseModes { .. })));
    assert_eq!(waiting(&t, seven), 0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand, "no card for the copy");
    assert!(cards.iter().all(|c| t.zone(*c) == Zone::Graveyard(P1)));
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.life(P1), 14);
}

#[test]
fn riku_counts_the_modes_of_any_modal_spell() {
    cr!("700.2", "700.2b", "702.172a", "702.183a", "702.120a", "603.3c");
    release_note!("Riku of Many Paths", "aa5ae710");
    const RIKU: &str = "Riku of Many Paths";
    supported(RIKU);
    // (Spell, modes chosen, how many of Riku's may be chosen; `None`: it isn't modal.)
    let cases: &[(&str, &[usize], Option<u32>)] = &[
        ("Boros Charm", &[0], Some(1)),
        // "Choose one or more", with escalate.
        ("Collective Brutality", &[0, 2], Some(2)),
        ("Kolaghan's Command", &[1, 3], Some(2)),
        // Spree, tiered.
        ("Requisition Raid", &[0], Some(1)),
        ("Requisition Raid", &[0, 1, 2], Some(3)),
        ("Thunder Magic", &[1], Some(1)),
        // A choice on resolution, and a choice of targets, aren't modes.
        ("Shock", &[], None),
        ("Cathartic Reunion", &[], None),
        ("Fact or Fiction", &[], None),
    ];
    for (name, modes, want) in cases {
        supported(name);
        let mut t = TestGame::new(2);
        let riku = t.battlefield(P0, RIKU);
        t.battlefield(P1, "Sol Ring");
        t.battlefield(P1, "Glorious Anthem");
        t.battlefield(P1, "Hill Giant");
        for _ in 0..3 {
            t.hand(P0, "Wastes");
        }
        rich(&mut t, P0);
        let card = t.hand(P0, name);
        let from = t.asked().len();
        t.cast(P0, card).modes(modes).go();
        // None of Riku's: the ability is removed from the stack.
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![]));
        t.settle();
        let n = (t.offered_since(from).iter()).find_map(|(_, d)| match d {
            Decision::ChooseModes { modes, max, .. } if modes[2].contains("Bird") => Some(*max),
            _ => None,
        });
        assert_eq!(n, *want, "{name}");
        assert_eq!(waiting(&t, riku), 0, "no mode was chosen: {name}");
    }
}

// --- Sapphire Collector: flashback for an X spell ---------------------------------------------------------------

const SAPPHIRE: &str = "Sapphire Collector";

#[test]
fn a_spell_with_x_cast_with_sapphire_collectors_flashback_has_its_x_paid() {
    cr!("702.34a", "107.3a", "601.2b", "601.2f");
    release_note!("Sapphire Collector", "16089dc2");
    for (mana, x, can) in [("RCC", 2, true), ("R", 0, true), ("CC", 0, false)] {
        let mut t = TestGame::new(2);
        let collector = t.battlefield(P0, SAPPHIRE);
        let blaze = t.graveyard(P0, "Blaze");
        t.g.turn.priority = Some(P0);
        assert!(crate::r_s07_common::cast_methods(&mut t, P0, blaze).is_empty());
        only_mana(&mut t, P0, "UCC");
        t.answer_targets(P0, &[e(blaze)]);
        activate_containing(&mut t, P0, collector, "flashback").unwrap();
        t.resolve_all();
        only_mana(&mut t, P0, mana);
        let ways = crate::r_s07_common::cast_methods(&mut t, P0, blaze);
        assert_eq!(!ways.is_empty(), can, "{mana}");
        if !can {
            continue;
        }
        let from = t.asked().len();
        let spell = t
            .cast(P0, blaze)
            .method(ways[0].clone())
            .x(x)
            .target(P1)
            .go();
        let most = t.offered_since(from).iter().find_map(|(_, d)| match d {
            Decision::ChooseX { max, .. } => Some(*max),
            _ => None,
        });
        assert_eq!(most.map(|m| m as i64), Some(x), "{mana}");
        assert_eq!(x_of(&t, spell), Some(x as i32));
        assert_eq!(mana_left(&t, P0), 0);
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - x as i32);
        assert_eq!(t.zone(blaze), Zone::Exile);
    }
}

// --- Flesh Duplicate, Decree of Pain -------------------------------------------------------------------------------

const TIME: &str = counters::TIME;

#[test]
fn flesh_duplicates_vanishing_is_three_abilities() {
    cr!("702.63a", "603.2", "707.9a");
    release_note!("Flesh Duplicate", "6445d6b7");
    const DUPLICATE: &str = "Flesh Duplicate";
    supported(DUPLICATE);
    let duplicate = |t: &mut TestGame| -> ObjectId {
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(giant)]);
        let id = enter(t, P0, DUPLICATE);
        assert_eq!(t.obj_now(id).chars.name, "Hill Giant");
        assert_eq!(t.counters(id, TIME), 3);
        id
    };
    let next = |t: &mut TestGame| {
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 0, "only in P0's upkeep");
        t.advance_to(P0, Step::Upkeep);
        t.settle();
    };
    // One goes in each of P0's upkeeps, and with the last the creature.
    for stifled in [false, true] {
        let mut t = TestGame::new(2);
        let id = duplicate(&mut t);
        for left in [2, 1, 0] {
            next(&mut t);
            assert_eq!((waiting(&t, id), t.counters(id, TIME)), (1, left + 1));
            t.resolve();
            assert_eq!(t.counters(id, TIME), left);
            assert_eq!(waiting(&t, id), usize::from(left == 0));
        }
        assert!(t.on_battlefield(id));
        if stifled {
            let last = abilities_from(&t, id)[0];
            cast_rich(&mut t, P0, "Stifle", &[e(last)]);
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(id), stifled);
        if stifled {
            // It stays: without a time counter nothing triggers.
            next(&mut t);
            assert_eq!(t.stack_len(), 0);
            // A counter that comes again is the last one again.
            add(&mut t, id, TIME, 1);
            next(&mut t);
            t.resolve_all();
            assert!(!t.on_battlefield(id));
        }
    }
    // The last counter can be removed by anything, at any time (Vampire Hexmage); the
    // creature is someone else's by then: its controller sacrifices it.
    let mut t = TestGame::new(2);
    let id = duplicate(&mut t);
    crate::r_s06_common::give_control(&mut t, id, P1);
    let hexmage = t.battlefield(P0, "Vampire Hexmage");
    t.answer_targets(P0, &[e(id)]);
    activate_containing(&mut t, P0, hexmage, "Remove all counters").unwrap();
    t.resolve();
    assert_eq!((t.counters(id, TIME), waiting(&t, id)), (0, 1));
    t.resolve();
    assert_eq!(t.zone(id), Zone::Graveyard(P0));
}

#[test]
fn decree_of_pain_draws_though_its_triggered_ability_is_countered() {
    cr!("702.29a", "702.29c", "603.3b", "113.7a");
    release_note!("Decree of Pain", "f4af66a2");
    const DECREE: &str = "Decree of Pain";
    supported(DECREE);
    // (The triggered ability is countered; the cycling ability is.)
    for (trigger, cycling) in [(false, false), (true, false), (false, true), (true, true)] {
        let case = format!("{trigger} {cycling}");
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let card = t.hand(P0, DECREE);
        only_mana(&mut t, P0, "BBCCC");
        activate_containing(&mut t, P0, card, "Cycling").unwrap();
        t.settle();
        assert_eq!(t.zone(card), Zone::Graveyard(P0));
        assert_eq!(t.stack_len(), 2);
        // The triggered ability is on top.
        let [cycle, decree] = t.g.stack[..] else {
            panic!("two abilities");
        };
        for (counter, ability) in [(trigger, decree), (cycling, cycle)] {
            if counter {
                cast_rich(&mut t, P1, "Stifle", &[e(ability)]);
                t.resolve();
            }
        }
        let hand = t.hand_size(P0);
        if !trigger {
            t.resolve();
            assert!(!t.on_battlefield(bears), "{case}");
            assert_eq!(t.hand_size(P0), hand, "before the card is drawn");
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(bears), trigger, "{case}");
        assert_eq!(t.hand_size(P0), hand + usize::from(!cycling), "{case}");
    }
}
