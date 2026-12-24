//! Review of the engine fixes of `engine_fixes_dec23_6.rs`, further boards: cards that were a
//! melded permanent before the effect that counts or chooses them.

use crate::r614_audit_common::{cast_resolve, mana_for, obj};
use mtg_engine::card::card;
use mtg_engine::game::Variant;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// `cards` melded into `back` under `p`'s control.
fn melded(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> ObjectId {
    let [a, b] = cards.map(|c| t.exile(p, c));
    let one = merge::meld(&mut t.g, a, b, card(back), p).expect("meld");
    t.g.recompute();
    t.g.flush_events();
    t.resolve_all();
    one
}

const RATS: [&str; 2] = ["Graf Rats", "Midnight Scavengers"];

fn objects(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|o| obj(*o)).collect()
}

// --- 1. Cards that were a melded permanent before --------------------------------------------

/// The cards of a melded permanent of `p` that died earlier this turn.
fn died(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> Vec<ObjectId> {
    let one = melded(t, p, cards, back);
    t.g.destroy(one, None);
    t.settle();
    t.resolve_all();
    let v = t.g.player(p).graveyard.clone();
    assert_eq!(v.len(), 2, "{}", t.dump_log());
    v
}

/// The cards of a Chittering Host of `p`'s an Unsummon returned to their hand.
fn returned(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    let host = melded(t, p, RATS, "Chittering Host");
    cast_resolve(t, P1, "Unsummon", &[obj(host)]);
    let v = t.g.player(p).hand.clone();
    assert_eq!(v.len(), 2, "{}", t.dump_log());
    v
}

#[test]
fn cards_in_a_graveyard_that_were_a_melded_permanent_are_counted_each() {
    cr!("400.7", "713.8c", "713.8e");
    // "... you may exile one or more creature cards from your graveyard. When you do, each
    // other creature gets -X/-X until end of turn, where X is the number of cards exiled this
    // way."
    let mut t = main_phase();
    let both = died(&mut t, P0, RATS, "Chittering Host");
    let wall = t.battlefield(P1, "Ancient Brontodon");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &objects(&both));
    cast_resolve(&mut t, P0, "Specter of Mortality", &[]);
    assert_eq!(t.graveyard_size(P0), 0, "{}", t.dump_log());
    assert_eq!(t.pt(wall), (7, 7), "{}", t.dump_log());
    // "Each player may exile any number of cards from their graveyard. Then each player loses
    // 1 life for each card in their graveyard."
    let mut t = main_phase();
    let both = died(&mut t, P0, RATS, "Chittering Host");
    t.library_top(P0, "Island");
    t.answer_choose(P0, &objects(&both));
    cast_resolve(&mut t, P0, "Grave Consequences", &[]);
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
    // "Return X target cards with different mana values from your graveyard to your hand. If
    // eight or more cards were returned to your hand this way, your life total becomes equal
    // to your starting life total."
    let mut t = main_phase();
    let mut eight = died(&mut t, P0, RATS, "Chittering Host");
    for name in [
        "Ornithopter",
        "Shock",
        "Trained Armodon",
        "Hill Giant",
        "Craw Wurm",
        "Ancient Brontodon",
    ] {
        eight.push(t.graveyard(P0, name));
    }
    t.g.players[0].life = 3;
    t.lands(P0, "Forest", 11);
    let rest = t.hand(P0, "Long Rest");
    let cast = t.cast(P0, rest).x(8);
    cast.targets(&objects(&eight)).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (8, 20), "{}", t.dump_log());
    // "For each permanent type, return up to one card of that type from your graveyard to the
    // battlefield. You lose 3 life for each card returned this way."
    let mut t = main_phase();
    let urza = ["Urza, Lord Protector", "The Mightstone and Weakstone"];
    let both = died(&mut t, P0, urza, "Urza, Planeswalker");
    let named = |t: &TestGame, name: &str| {
        let is = |o: &&ObjectId| t.g.obj(**o).chars.name == name;
        *both.iter().find(is).expect("in the graveyard")
    };
    let [creature, artifact] = urza.map(|n| named(&t, n));
    t.answer_choose(P0, &[obj(artifact)]);
    t.answer_choose(P0, &[obj(creature)]);
    cast_resolve(&mut t, P0, "Revival Experiment", &[]);
    assert!(t.on_battlefield(artifact) && t.on_battlefield(creature));
    assert_eq!(t.life(P0), 14, "{}", t.dump_log());
}

#[test]
fn cards_in_a_hand_that_were_a_melded_permanent_are_counted_each() {
    cr!("400.7", "713.8c", "713.8e");
    ruling!(
        "Scent of Nightshade",
        "You reveal cards, and thereby the value of X, on resolution."
    );
    // "Reveal any number of black cards in your hand. Target creature gets -X/-X until end of
    // turn, where X is the number of cards revealed this way."
    for n in [1, 2] {
        let mut t = main_phase();
        let both = returned(&mut t, P0);
        let wall = t.battlefield(P1, "Ancient Brontodon");
        t.answer_choose(P0, &objects(&both[..n]));
        cast_resolve(&mut t, P0, "Scent of Nightshade", &[obj(wall)]);
        let left = 9 - n as i32;
        assert_eq!(t.pt(wall), (left, left), "{}", t.dump_log());
    }
    // "Draw four cards, then choose X cards in your hand and discard the rest." (X is 0.)
    let mut t = main_phase();
    returned(&mut t, P0);
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    cast_resolve(&mut t, P0, "Breakthrough", &[]);
    assert_eq!(t.hand_size(P0), 0, "{}", t.dump_log());
    // "Exile any number of cards from your hand face down. Put that many cards from the top of
    // your library into your hand."
    let mut t = main_phase();
    let both = returned(&mut t, P0);
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    let rack = t.battlefield(P0, "Scroll Rack");
    t.lands(P0, "Island", 1);
    t.answer_choose(P0, &objects(&both));
    t.activate(P0, rack, 0, &[]).unwrap();
    t.resolve_all();
    let hand = t.g.player(P0).hand.iter();
    let names: Vec<_> = hand.map(|o| t.g.obj(*o).chars.name.as_str()).collect();
    assert_eq!(names, ["Island", "Island"], "{}", t.dump_log());
}

#[test]
fn choosing_a_card_that_was_part_of_a_melded_permanent_chooses_that_card_only() {
    cr!("400.7", "713.8c");
    for k in [0, 1] {
        // "Target player reveals their hand. You choose a nonland card from it. That player
        // discards that card."
        for name in ["Drill Bit", "Thoughtseize"] {
            let mut t = main_phase();
            let both = returned(&mut t, P1);
            t.answer_choose(P0, &[obj(both[k])]);
            cast_resolve(&mut t, P0, name, &[Entity::Player(P1)]);
            assert_eq!(t.g.player(P1).hand, [both[1 - k]], "{name} {k}");
        }
        // "Target player chooses a card in their hand and discards the rest."
        let mut t = main_phase();
        let both = returned(&mut t, P0);
        t.answer_choose(P0, &[obj(both[k])]);
        cast_resolve(&mut t, P0, "Monomania", &[Entity::Player(P0)]);
        assert_eq!(t.g.player(P0).hand, [both[k]], "{k}: {}", t.dump_log());
        // "Each opponent chooses a creature card in their graveyard. Put those cards onto the
        // battlefield under your control."
        let mut t = main_phase();
        let both = died(&mut t, P1, RATS, "Chittering Host");
        t.answer_choose(P1, &[obj(both[k])]);
        cast_resolve(&mut t, P0, "Dredge the Mire", &[]);
        assert_eq!(t.graveyard_size(P1), 1, "{k}: {}", t.dump_log());
        assert!(t.on_battlefield(both[k]), "{k}: {}", t.dump_log());
    }
    // "If {U} was spent to cast this spell, return up to one target creature to its owner's
    // hand. If {B} was spent to cast this spell, target player reveals their hand, you choose
    // a nonland card from it, then that player discards that card." The spell itself returned
    // the melded permanent, and still chooses one card.
    for pick in RATS {
        let mut t = main_phase();
        let host = melded(&mut t, P1, RATS, "Chittering Host");
        t.lands(P0, "Island", 2);
        t.lands(P0, "Swamp", 2);
        let grasp = t.hand(P0, "River's Grasp");
        t.cast(P0, grasp).target(host).target(P1).go();
        // The two cards become the next two objects as the spell resolves.
        let next = t.g.objects.len() + usize::from(pick == RATS[1]);
        t.answer_choose(P0, &[obj(ObjectId(next as u32))]);
        t.resolve_all();
        assert_eq!(t.hand_size(P1), 1, "{pick}: {}", t.dump_log());
        assert_eq!(t.graveyard_size(P1), 1, "{pick}: {}", t.dump_log());
        assert!(t.in_graveyard(P1, pick), "{pick}: {}", t.dump_log());
    }
}

#[test]
fn a_melded_commander_put_into_the_command_zone_is_one_card_fewer_returned() {
    cr!("713.8e", "903.9b", "903.9c");
    ruling!(
        "Paradoxical Outcome",
        "If a melded or merged permanent is returned to your hand this way, you'll draw a card for each of its components that are cards."
    );
    let angels = ["Bruna, the Fading Light", "Gisela, the Broken Blade"];
    for commander in 0..2 {
        for command in [false, true] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let cards = angels.map(|c| t.exile(P0, c));
            t.g.objects[cards[commander].0 as usize].is_commander = true;
            let back = card("Brisela, Voice of Nightmares");
            let brisela = merge::meld(&mut t.g, cards[0], cards[1], back, P0).expect("meld");
            t.g.recompute();
            t.g.flush_events();
            t.resolve_all();
            for _ in 0..3 {
                t.library_top(P0, "Island");
            }
            mana_for(&mut t, P0, "Paradoxical Outcome");
            let outcome = t.hand(P0, "Paradoxical Outcome");
            t.answer_yes(P0, command);
            t.answer_targets(P0, &[obj(brisela)]);
            t.cast(P0, outcome).go();
            t.resolve_all();
            // Each card returned, and one drawn for each.
            let returned = if command { 1 } else { 2 };
            assert_eq!(t.hand_size(P0), 2 * returned, "{}", t.dump_log());
            assert_eq!(t.g.command.len(), 2 - returned, "{}", t.dump_log());
        }
    }
}

#[test]
fn creatures_that_died_are_read_as_they_last_existed_on_the_battlefield() {
    cr!("608.2h", "713.8c", "713.8e");
    ruling!(
        "The Skullspore Nexus",
        "Use the power of the nontoken creatures that died as they last existed on the battlefield"
    );
    // A 5/5 (a Grizzly Bears with three +1/+1 counters) and a Chittering Host with one, 6/7:
    // the two creatures' total power is 11.
    let mut t = main_phase();
    t.battlefield(P0, "The Skullspore Nexus");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    t.g.add_counters(obj(bears), types::counters::PLUS1, 3, None);
    t.g.recompute();
    let total = t.pt(bears).0 + t.pt(host).0;
    cast_resolve(&mut t, P0, "Damnation", &[]);
    let dinosaur = t.named_on_battlefield("Fungus Dinosaur Token");
    assert_eq!(dinosaur.len(), 1, "{}", t.dump_log());
    assert_eq!(t.pt(dinosaur[0]), (total, total), "{}", t.dump_log());
}

// --- 5. Cards returned to a hand this way ----------------------------------------------------

#[test]
fn only_what_got_to_the_hand_was_returned_to_the_hand_this_way() {
    cr!("608.2c", "614.6", "903.9b", "704.5d");
    interp!("put-a-card-this-way-asks-where-it-went");
    ruling!(
        "The Eagles Are Coming!",
        "Any creature tokens that were returned to your hand are counted by the delayed triggered ability. You'll get a Bird Soldier token for each of them."
    );
    // P0's commander Isamaru and another creature of theirs are returned; Isamaru goes to the
    // command zone instead if `command`.
    for command in [false, true] {
        let board = |other: &str| {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let hound = t.battlefield(P0, "Isamaru, Hound of Konda");
            t.g.obj_mut(hound).is_commander = true;
            let second = match other {
                "Goblin Token" => {
                    cast_resolve(&mut t, P0, "Dragon Fodder", &[]);
                    t.named_on_battlefield(other)[0]
                }
                _ => t.battlefield(P0, other),
            };
            t.answer_yes(P0, command);
            (t, [obj(hound), obj(second)])
        };
        let hands = usize::from(!command);
        // "Return any number of target nonland, nontoken permanents you control to their
        // owners' hands. Draw a card for each card returned to your hand this way."
        let (mut t, both) = board("Grizzly Bears");
        for _ in 0..3 {
            t.library_top(P0, "Island");
        }
        mana_for(&mut t, P0, "Paradoxical Outcome");
        let outcome = t.hand(P0, "Paradoxical Outcome");
        t.answer_targets(P0, &both);
        t.cast(P0, outcome).go();
        t.resolve_all();
        assert_eq!(t.g.command.len(), usize::from(command));
        assert_eq!(t.hand_size(P0), 2 * (1 + hands), "{}", t.dump_log());
        // "Return one or two target nonland permanents to their owners' hands. Then if you
        // control a Merfolk, create a 1/1 white and blue Merfolk creature token for each
        // permanent returned to its owner's hand this way."
        let (mut t, both) = board("Goblin Token");
        t.battlefield(P0, "Merfolk of the Pearl Trident");
        mana_for(&mut t, P0, "Wanderwine Farewell");
        let farewell = t.hand(P0, "Wanderwine Farewell");
        t.cast(P0, farewell).targets(&both).go();
        t.resolve_all();
        let merfolk = t.named_on_battlefield("Merfolk Token").len();
        assert_eq!(merfolk, 1 + hands, "{}", t.dump_log());
        // "Return any number of target creatures you own to your hand [kicked]. At the
        // beginning of the next upkeep, create a 4/4 white Bird Soldier creature token with
        // flying for each creature returned to your hand this way."
        let (mut t, both) = board("Goblin Token");
        mana_for(&mut t, P0, "The Eagles Are Coming!");
        t.lands(P0, "Plains", 4);
        let eagles = t.hand(P0, "The Eagles Are Coming!");
        t.cast(P0, eagles).kicked(true).targets(&both).go();
        t.resolve_all();
        assert!(!t.on_battlefield(both[1].object().unwrap()));
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        let birds = t.named_on_battlefield("Bird Soldier Token").len();
        assert_eq!(birds, 1 + hands, "{}", t.dump_log());
    }
}
