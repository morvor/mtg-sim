//! A copied miracle trigger, and the names of a Room with others' names: what Wizards' rules team
//! answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::enter_copying;
use crate::r_p108_common::obj;
use crate::r_s01_common::{supported, triggers_on_stack};
use crate::r_s04_common::{add_mana, top_of_stack};
use crate::r_s06_common::attach_new;
use crate::wizards_common::*;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `p` has drawn Terminus ("Put all creatures on the bottom of their owners' libraries. Miracle {W}")
/// as their first card of the turn and revealed it: its miracle trigger is on the stack. There's a
/// Hill Giant of P1's.
fn terminus_revealed(p: PlayerId) -> (TestGame, ObjectId, ObjectId) {
    supported("Terminus");
    let mut t = game_of(2);
    t.set_step(p, Step::PrecombatMain);
    t.battlefield(P1, "Hill Giant");
    let card = t.library_top(p, "Terminus");
    t.answer_yes(p, true);
    t.g.draw_cards(p, 1);
    t.g.flush_events();
    t.settle();
    assert_eq!(triggers_on_stack(&t, "Miracle"), 1);
    let card = t.g.current(card);
    assert_eq!(t.zone(card), Zone::Hand(p));
    let trigger = top_of_stack(&t);
    (t, card, trigger)
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3mkwc5mxop22i (Jess Dunks, May 3, 2026), on
/// Return the Favor ("Copy target ... triggered ability. You may choose new targets for the copy.")
/// copying the miracle trigger of another player's Terminus, whose controller may cast it then: "That
/// seems right to me, at least per current rules".
#[test]
fn the_controller_of_a_copied_miracle_trigger_may_cast_the_card() {
    cr!("702.94a", "707.10", "108.3");
    interp!("copied-miracle-trigger-casts-from-the-owners-hand");
    supported("Return the Favor");
    for cast in [true, false] {
        let (mut t, card, trigger) = terminus_revealed(P1);
        rich(&mut t, P0);
        let favor = t.hand(P0, "Return the Favor");
        t.cast(P0, favor).modes(&[0]).target(trigger).go();
        t.resolve();
        assert_eq!(triggers_on_stack(&t, "Miracle"), 2);
        no_mana(&mut t, P0);
        add_mana(&mut t, P0, ManaType::W, 1);
        add_mana(&mut t, P1, ManaType::W, 1);
        // The copy resolves first.
        t.answer_yes(P0, cast);
        t.answer_yes(P1, true);
        t.resolve();
        if cast {
            let spell = t.g.find_in_zone(Zone::Stack, "Terminus");
            assert_eq!(spell.len(), 1, "{}", t.dump_log());
            assert_eq!(t.obj(spell[0]).controller, P0);
            assert_eq!(mana(&t, P0), 0);
        } else {
            assert_eq!(t.zone(card), Zone::Hand(P1));
        }
        t.resolve_all();
        // The spell of the one who cast it, in its owner's graveyard. The original trigger then does
        // nothing if the copy cast it.
        assert_eq!(
            (mana(&t, P0), mana(&t, P1)),
            if cast { (0, 1) } else { (1, 0) }
        );
        assert!(t.in_graveyard(P1, "Terminus"));
        assert!(t.named_on_battlefield("Hill Giant").is_empty());
    }
}

/// One's own trigger copied (Strionic Resonator): the copy casts it, the original does nothing.
#[test]
fn a_copy_of_ones_own_miracle_trigger_casts_the_card_once() {
    cr!("702.94a", "707.10");
    interp!("copied-miracle-trigger-casts-from-the-owners-hand");
    let (mut t, _, trigger) = terminus_revealed(P0);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, resonator, 0, &[obj(trigger)]).unwrap();
    t.resolve();
    add_mana(&mut t, P0, ManaType::W, 2);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Terminus"));
    assert_eq!(mana(&t, P0), 1);
}

const STAIRS: &str = "Central Elevator // Promising Stairs";

/// A Room under P0's control with the doors of `unlocked` unlocked (0 left, 1 right).
fn room(t: &mut TestGame, name: &str, unlocked: &[usize]) -> ObjectId {
    supported(name);
    let id = t.battlefield(P0, name);
    for d in unlocked {
        assert!(rooms::unlock(&mut t.g, id, *d, P0));
    }
    t.g.stack.clear();
    t.g.pending_triggers.clear();
    t.recompute();
    id
}

/// Whether P0 wins in their next upkeep by Promising Stairs ("At the beginning of your upkeep, surveil
/// 1. You win the game if there are eight or more different names among unlocked doors of Rooms you
/// control.").
fn wins(t: &mut TestGame) -> bool {
    t.advance_to(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    t.has_lost(P1)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ma75bmdevs2b and .../post/3ma75yubdwc2b (Matt
/// Tabak, Dec 17, 2025): a Room that's a creature with Spy Kit ("Equipped creature gets +1/+1 and has
/// all names of nonlegendary creature cards in addition to its name.") has far more than eight names;
/// "look at the designations each Room has and ignore the appropriate characteristics".
#[test]
fn promising_stairs_counts_the_names_spy_kit_gives_a_room() {
    cr!("709.5", "612.7", "201.2");
    interp!("names-among-unlocked-doors-are-the-rooms-names");
    supported("Spy Kit");
    supported("Opalescence");
    for kit in [true, false] {
        let mut t = game_of(2);
        t.battlefield(P0, "Opalescence");
        let stairs = room(&mut t, STAIRS, &[1]);
        assert!(t.obj_now(stairs).is(CardType::Creature));
        if kit {
            attach_new(&mut t, P0, "Spy Kit", stairs);
        }
        assert_eq!(wins(&mut t), kit);
    }
}

/// A Room with both doors locked has no unlocked door for any name; an artifact that's a copy of a
/// Room (Machine God's Effigy) is no Room.
#[test]
fn promising_stairs_ignores_names_of_locked_rooms_and_other_permanents() {
    cr!("709.5", "612.7", "205.1a");
    interp!("names-among-unlocked-doors-are-the-rooms-names");
    let mut t = game_of(2);
    t.battlefield(P0, "Glorious Anthem");
    t.battlefield(P0, "Opalescence");
    room(&mut t, STAIRS, &[1]);
    let vents = room(&mut t, "Cramped Vents // Access Maze", &[]);
    t.settle();
    attach_new(&mut t, P0, "Spy Kit", vents);
    assert!(t.obj_now(vents).chars.has_name("Grizzly Bears"));
    assert!(!wins(&mut t), "{}", t.dump_log());

    supported("Machine God's Effigy");
    supported("Ensoul Artifact");
    let mut t = game_of(2);
    t.battlefield(P0, "Opalescence");
    let stairs = room(&mut t, STAIRS, &[1]);
    let effigy = enter_copying(&mut t, P0, "Machine God's Effigy", stairs);
    assert!(rooms::unlock(&mut t.g, effigy, 0, P0));
    t.g.stack.clear();
    t.g.pending_triggers.clear();
    attach_new(&mut t, P0, "Ensoul Artifact", effigy);
    attach_new(&mut t, P0, "Spy Kit", effigy);
    assert!(t.obj_now(effigy).chars.has_name("Grizzly Bears"));
    assert_eq!(rooms::unlocked(&t.g, effigy), [true, false]);
    assert!(!wins(&mut t), "{}", t.dump_log());
}
