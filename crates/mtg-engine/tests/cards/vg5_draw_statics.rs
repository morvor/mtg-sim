//! Structure-coverage tests (item `verified-gap-5`): static abilities that give permanents a
//! card-drawing ability — Auras, Equipment, Slivers, a Background and a lieutenant — each
//! alone keeping a round-trip card from being verified. Each case checks which permanents
//! have the granted ability and which don't, what the ability costs and that it can't be
//! used without paying, what it does and for whom (the enchanted or equipped creature's
//! controller, who needn't control the Aura or Equipment), and that it's gone with its
//! source.

use super::vg5_discard_common::*;
use super::vg5_spell_draw::sliver_relic;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const LOOT: &str = "discard a card: draw a card";

/// The number of cards `p` draws while `f` runs.
fn draws(t: &mut TestGame, p: PlayerId, f: impl FnOnce(&mut TestGame)) -> usize {
    let n = t.library_size(p);
    f(t);
    n - t.library_size(p)
}

/// `p` casts `name` (targeting P1 if it has a target) and resolves everything;
/// the number of cards P0 and P1 draw.
fn casting(t: &mut TestGame, p: PlayerId, name: &str) -> (usize, usize) {
    let before = (t.library_size(P0), t.library_size(P1));
    let c = pay(t, p, name);
    t.answer_targets(p, &[pl(P1)]);
    t.cast(p, c).go();
    t.resolve_all();
    t.clear_answers();
    assert_ne!(t.zone(c), Zone::Hand(p), "{name} was cast");
    (before.0 - t.library_size(P0), before.1 - t.library_size(P1))
}

/// `src`'s "{T}, Discard a card: Draw a card." works for `p`, paid with `cost` out of the
/// cards in `p`'s hand: it's offered, `p` chooses the discard among the whole hand, `src`
/// is tapped and the draw comes on resolution.
fn loots(t: &mut TestGame, p: PlayerId, src: ObjectId, cost: ObjectId) {
    let hand = hand_ids(t, p);
    let lib = t.library_size(p);
    let next = top(t, p);
    t.answer_choose(p, &[obj(cost)]);
    uses(t, p, src, LOOT, &[]);
    chose_from(t, p, &hand, (1, 1));
    binned(t, p, &[cost]);
    assert!(tapped(t, src), "{{T}} was paid");
    assert_eq!(t.library_size(p), lib, "nothing drawn before it resolves");
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.library_size(p), lib - 1, "one card drawn");
    assert_eq!(t.zone(next), Zone::Hand(p), "the top card");
    assert_eq!(t.hand_size(p), hand.len(), "one out, one in");
}

#[test]
fn granted_triggers_that_draw() {
    cr!("604.1", "611.3a", "613.1f", "508.3a", "109.5", "121.1");
    cases(&[
        // "Lieutenant — As long as you control your commander, this creature gets +2/+2 and
        // has 'Whenever this creature becomes blocked, you may draw two cards.'"
        ("Stormsurge Kraken", |t, n| {
            cr!("903.3d", "509.3c", "603.5");
            let k = t.battlefield(P0, n);
            let b1 = t.battlefield(P1, "Wall of Stone");
            let b2 = t.battlefield(P1, "Wall of Stone");
            t.battlefield(P0, "Isamaru, Hound of Konda");
            assert_eq!(pt(t, k), (5, 5), "a legendary creature, not a commander");
            // Your commander in the command zone, under an opponent's control, or an
            // opponent's commander under yours isn't "you control your commander".
            ruling!(
                "Stormsurge Kraken",
                "Lieutenant abilities refer only to whether you control your commander, not any other"
            );
            ruling!(
                "Stormsurge Kraken",
                "Lieutenant abilities apply only if your commander is on the battlefield and under your control."
            );
            let far = t.command(P0, "Krenko, Mob Boss");
            commander(t, far);
            assert_eq!(pt(t, k), (5, 5), "in the command zone");
            let theirs = lent(t, P1, "Ezuri, Renegade Leader", P0);
            commander(t, theirs);
            assert_eq!(pt(t, k), (5, 5), "another player's commander");
            let mine = lent(t, P0, "Kemba, Kha Regent", P1);
            commander(t, mine);
            assert_eq!(pt(t, k), (5, 5), "P1 controls it");
            // Blocked without the ability: no trigger.
            to_blocks(t, &[k], &[(b1, k)]);
            t.settle();
            assert_eq!(t.stack_len(), 0, "it doesn't have the ability");
            next_own_turn(t);
            gives(t, mine, P0);
            assert_eq!(pt(t, k), (7, 7), "you control your commander");
            assert_eq!(pt(t, mine), (2, 4), "only the Kraken");
            // Blocked by two creatures: one trigger (CR 509.3c); accepted.
            to_blocks(t, &[k], &[(b1, k), (b2, k)]);
            t.settle();
            assert_eq!(t.stack_len(), 1, "it triggers once");
            t.answer_yes(P0, true);
            let d = draws(t, P0, |t| t.resolve_all());
            assert_eq!(d, 2, "two cards");
            assert_eq!(yes_nos(t, P0).len(), 1);
            next_own_turn(t);
            // Unblocked: nothing.
            forget(t);
            to_blocks(t, &[k], &[]);
            t.settle();
            assert_eq!(t.stack_len(), 0, "it isn't blocked");
            next_own_turn(t);
            // Another blocked creature isn't "this creature".
            let bear = t.battlefield(P0, "Grizzly Bears");
            to_blocks(t, &[bear], &[(b2, bear)]);
            t.settle();
            assert_eq!(t.stack_len(), 0, "the Kraken isn't blocked");
            next_own_turn(t);
            // Declined.
            to_blocks(t, &[k], &[(b2, k)]);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.answer_yes(P0, false);
            let d = draws(t, P0, |t| t.resolve_all());
            assert_eq!(d, 0, "declined");
            assert_eq!(yes_nos(t, P0).len(), 1, "asked");
            next_own_turn(t);
            // The commander leaves in response: the trigger resolves all the same.
            ruling!(
                "Stormsurge Kraken",
                "in response to that trigger you lose control of your commander"
            );
            to_blocks(t, &[k], &[(b2, k)]);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            gives(t, mine, P1);
            assert_eq!(pt(t, k), (5, 5));
            t.answer_yes(P0, true);
            let d = draws(t, P0, |t| t.resolve_all());
            assert_eq!(d, 2, "it still resolves");
        }),
        // "Commander creatures you own have 'Whenever you cast a spell that shares a
        // creature type with this creature, draw a card. This ability triggers only once
        // each turn.'"
        ("Folk Hero", |t, n| {
            cr!("205.3m");
            let hero = t.battlefield(P0, n);
            commander(t, hero);
            let krenko = t.battlefield(P0, "Krenko, Mob Boss");
            assert_eq!(casting(t, P0, "Goblin Piker"), (0, 0), "not a commander");
            // An opponent's commander P0 controls doesn't have it either.
            let ezuri = lent(t, P1, "Ezuri, Renegade Leader", P0);
            commander(t, ezuri);
            assert_eq!(casting(t, P0, "Llanowar Elves"), (0, 0), "P1 owns it");
            commander(t, krenko);
            assert_eq!(
                casting(t, P0, "Grizzly Bears"),
                (0, 0),
                "no Goblin or Warrior"
            );
            assert_eq!(casting(t, P1, "Tarfire"), (0, 0), "an opponent casts it");
            assert_eq!(casting(t, P0, "Goblin Piker"), (1, 0), "a Goblin Warrior");
            assert_eq!(casting(t, P0, "Goblin Piker"), (0, 0), "once each turn");
            next_own_turn(t);
            assert_eq!(
                casting(t, P0, "Elvish Warrior"),
                (1, 0),
                "a Warrior, a turn later"
            );
            // Under an opponent's control it still has the ability, whose "you" is that
            // opponent (CR 109.5).
            next_own_turn(t);
            gives(t, krenko, P1);
            assert_eq!(casting(t, P0, "Goblin Piker"), (0, 0), "not its controller");
            assert_eq!(casting(t, P1, "Tarfire"), (0, 1), "its controller draws");
            gives(t, krenko, P0);
            next_own_turn(t);
            // Two commander creatures: each has the ability.
            ruling!("Folk Hero", "each of them will have that ability");
            let kiki = t.battlefield(P0, "Kiki-Jiki, Mirror Breaker");
            commander(t, kiki);
            assert_eq!(casting(t, P0, "Goblin Piker"), (2, 0), "one trigger each");
            next_own_turn(t);
            gone(t, hero);
            assert_eq!(casting(t, P0, "Goblin Piker"), (0, 0), "Folk Hero is gone");
        }),
        // "Enchanted creature gets +1/+0 and has flying and 'Whenever this creature attacks,
        // draw a card.'"
        ("Take Flight", |t, n| {
            cr!("702.9b");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let aura = on(t, n, bear);
            assert_eq!((pt(t, bear), pt(t, other)), ((3, 2), (2, 2)));
            works(t, bear, &[K::Flying]);
            assert!(!kw(t, other, K::Flying));
            let mine = draws(t, P0, |t| declared(t, &[other]));
            assert_eq!(mine, 0, "another creature attacks");
            next_own_turn(t);
            let lib1 = t.library_size(P1);
            let mine = draws(t, P0, |t| declared(t, &[bear]));
            assert_eq!(mine, 1, "it attacks");
            assert_eq!(t.library_size(P1), lib1);
            // The ability is the creature's: on P1's creature, P1 draws (CR 109.5).
            t.advance_to(P0, Step::End);
            assert!(t.g.attach(aura, obj(theirs)));
            t.advance_to(P1, Step::PrecombatMain);
            let (l0, l1) = (t.library_size(P0), t.library_size(P1));
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert_eq!((t.library_size(P0), t.library_size(P1)), (l0, l1 - 1));
            t.advance_to(P0, Step::PrecombatMain);
            t.advance_to(P1, Step::PrecombatMain);
            gone(t, aura);
            assert_eq!(pt(t, theirs), (2, 2));
            assert!(!kw(t, theirs, K::Flying));
            let l1 = t.library_size(P1);
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            t.resolve_all();
            assert!(t.g.is_attacking(theirs));
            assert_eq!(t.library_size(P1), l1, "the ability is gone");
        }),
        // "Equipped creature gets +2/+0 and has 'Whenever this creature attacks alone, you
        // draw a card and lose 1 life.'"
        ("Voltaic Whip", |t, n| {
            cr!("506.5", "119.3");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let whip = on(t, n, bear);
            assert_eq!((pt(t, bear), pt(t, other)), ((4, 2), (2, 2)));
            let d = draws(t, P0, |t| declared(t, &[bear, other]));
            assert_eq!((d, t.life(P0)), (0, 20), "not alone");
            next_own_turn(t);
            let d = draws(t, P0, |t| declared(t, &[other]));
            assert_eq!((d, t.life(P0)), (0, 20), "another creature attacks alone");
            next_own_turn(t);
            let l1 = t.life(P1);
            let d = draws(t, P0, |t| declared(t, &[bear]));
            assert_eq!((d, t.life(P0)), (1, 19), "alone");
            assert_eq!(t.life(P1), l1);
            next_own_turn(t);
            // Equipped to the other creature, it moves the bonus and the ability there.
            t.lands(P0, "Wastes", 2);
            super::structure_activated_2::act(t, P0, whip, "equip", &[obj(other)]).unwrap();
            t.resolve_all();
            assert_eq!((pt(t, bear), pt(t, other)), ((2, 2), (4, 2)));
            let d = draws(t, P0, |t| declared(t, &[bear]));
            assert_eq!((d, t.life(P0)), (0, 19), "no longer equipped");
            next_own_turn(t);
            let d = draws(t, P0, |t| declared(t, &[other]));
            assert_eq!((d, t.life(P0)), (1, 18), "the equipped creature");
        }),
        // "Equipped creature gets +1/+1 and has 'Whenever this creature attacks, draw a
        // card, then discard a card.'"
        ("Pirate Hat", |t, n| {
            cr!("608.2c", "701.9b");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let hat = on(t, n, bear);
            assert_eq!((pt(t, bear), pt(t, other)), ((3, 3), (2, 2)));
            let mine = in_hand(t, P0, &["Shock", "Forest"]);
            let theirs = t.hand(P1, "Shock");
            let d = draws(t, P0, |t| declared(t, &[other]));
            assert_eq!(d, 0, "another creature attacks");
            discarded_n(t, P0, 0);
            next_own_turn(t);
            forget(t);
            let next = t.library_top(P0, "Opt");
            t.answer_choose(P0, &[obj(mine[1])]);
            let had = hand_ids(t, P0);
            let d = draws(t, P0, |t| declared(t, &[bear]));
            assert_eq!(d, 1);
            // The card just drawn may be discarded: it's drawn first.
            let drawn = t.g.current(next);
            assert_eq!(t.zone(drawn), Zone::Hand(P0));
            let mut from = had.clone();
            from.push(drawn);
            chose_from(t, P0, &from, (1, 1));
            binned(t, P0, &[mine[1]]);
            kept(t, P0, &[mine[0], drawn]);
            kept(t, P1, &[theirs]);
            next_own_turn(t);
            // With an empty hand, the card drawn is the one discarded.
            for c in hand_ids(t, P0) {
                gone(t, c);
            }
            let next = t.library_top(P0, "Opt");
            let d = draws(t, P0, |t| declared(t, &[bear]));
            assert_eq!((d, t.hand_size(P0)), (1, 0));
            assert_eq!(t.zone(next), Zone::Graveyard(P0));
            next_own_turn(t);
            gone(t, hat);
            assert_eq!(pt(t, bear), (2, 2));
            let d = draws(t, P0, |t| declared(t, &[bear]));
            assert_eq!(d, 0, "the Hat is gone");
        }),
    ]);
}

#[test]
fn granted_loot_abilities() {
    cr!("604.1", "613.1f", "602.2b", "118.3", "302.6", "109.5", "121.1");
    cases(&[
        // "Enchanted creature has haste and '{T}, Discard a card: Draw a card.'"
        ("Prophetic Ravings", |t, n| {
            cr!("702.10c");
            let bear = t.battlefield_sick(P0, "Grizzly Bears");
            let other = t.battlefield_sick(P0, "Grizzly Bears");
            let aura = on(t, n, bear);
            assert!(kw(t, bear, K::Haste) && !kw(t, other, K::Haste));
            assert!(!has_ability(t, other, LOOT), "only the enchanted creature");
            refused(t, P0, bear, LOOT, &[]); // An empty hand: no card to discard.
            let mine = in_hand(t, P0, &["Shock", "Forest"]);
            t.hand(P1, "Shock");
            refused(t, P1, bear, LOOT, &[]); // It's P0's creature.
            loots(t, P0, bear, mine[1]);
            refused(t, P0, bear, LOOT, &[]); // It's tapped.
                                             // On P1's creature, P1 has the use of it.
            next_own_turn(t);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(t.g.attach(aura, obj(theirs)));
            assert!(!has_ability(t, bear, LOOT) && !kw(t, bear, K::Haste));
            refused(t, P0, theirs, LOOT, &[]);
            let c = hand_ids(t, P1)[0];
            loots(t, P1, theirs, c);
            gone(t, aura);
            assert!(!has_ability(t, theirs, LOOT) && !kw(t, theirs, K::Haste));
        }),
        // "Enchanted creature has '{R}, {T}, Discard a card: Draw a card.'"
        ("Epiphany Storm", |t, n| {
            let bear = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let aura = on(t, n, bear);
            let mine = in_hand(t, P0, &["Shock", "Forest"]);
            t.lands(P0, "Wastes", 2);
            refused(t, P0, bear, LOOT, &[]); // No {R}.
            let red = t.lands(P0, "Mountain", 1)[0];
            assert!(!has_ability(t, other, LOOT), "only the enchanted creature");
            t.hand(P1, "Shock");
            t.lands(P1, "Mountain", 1);
            refused(t, P1, bear, LOOT, &[]); // It's P0's creature.
            loots(t, P0, bear, mine[0]);
            assert!(tapped(t, red), "{{R}} was paid");
            next_own_turn(t);
            // It has no haste: a creature that just came under your control can't.
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            assert!(t.g.attach(aura, obj(sick)));
            refused(t, P0, sick, LOOT, &[]);
            refused_empty(t, bear, aura);
        }),
        // "Enchanted land has '{T}, Discard a card: Draw a card.'"
        ("Tin Street Market", |t, n| {
            // A land isn't a creature: it may be used the turn it comes.
            let isle = t.battlefield_sick(P0, "Island");
            let other = t.battlefield(P0, "Island");
            let aura = on(t, n, isle);
            assert!(!has_ability(t, other, LOOT), "only the enchanted land");
            refused(t, P0, isle, LOOT, &[]); // An empty hand.
            let mine = in_hand(t, P0, &["Shock", "Forest"]);
            let c = t.hand(P1, "Shock");
            refused(t, P1, isle, LOOT, &[]);
            loots(t, P0, isle, mine[0]);
            assert!(!tapped(t, other), "it costs no mana");
            refused(t, P0, isle, LOOT, &[]); // It's tapped.
            next_own_turn(t);
            assert!(has_ability(t, isle, "add {u}"), "it's still an Island");
            let theirs = t.battlefield(P1, "Island");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(!t.g.attach(aura, obj(bear)), "enchant land");
            assert!(t.g.attach(aura, obj(theirs)));
            refused(t, P0, theirs, LOOT, &[]);
            loots(t, P1, theirs, c);
            gone(t, aura);
            assert!(!has_ability(t, theirs, LOOT));
        }),
        // "Enchanted land has '{T}, Pay 1 life: Draw a card.'"
        ("Underworld Connections", |t, n| {
            cr!("119.4");
            let text = "pay 1 life: draw a card";
            let isle = t.battlefield(P0, "Island");
            let other = t.battlefield(P0, "Island");
            let aura = on(t, n, isle);
            assert!(!has_ability(t, other, text), "only the enchanted land");
            refused(t, P1, isle, text, &[]);
            let next = top(t, P0);
            uses(t, P0, isle, text, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 20), "life is paid at once");
            assert!(tapped(t, isle) && !tapped(t, other));
            assert_eq!(t.hand_size(P0), 0, "not drawn yet");
            t.resolve_all();
            assert_eq!(t.zone(next), Zone::Hand(P0));
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));
            refused(t, P0, isle, text, &[]); // It's tapped.
            next_own_turn(t);
            // On P1's land, P1 pays and draws.
            let theirs = t.battlefield(P1, "Island");
            assert!(t.g.attach(aura, obj(theirs)));
            refused(t, P0, theirs, text, &[]);
            let lib = t.library_size(P1);
            uses(t, P1, theirs, text, &[]);
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
            assert_eq!(t.library_size(P1), lib - 1);
            // A player with 1 life can pay it (and loses before the card is drawn).
            assert!(t.g.attach(aura, obj(isle)));
            t.g.players[0].life = 1;
            uses(t, P0, isle, text, &[]);
            assert_eq!(t.life(P0), 0);
            t.settle();
            assert!(t.has_lost(P0));
        }),
        // "Sliver creatures you control have '{T}, Discard a card: Draw a card.'"
        ("Hollowhead Sliver", |t, n| {
            let hollow = t.battlefield(P0, n);
            let sliver = t.battlefield(P0, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let relic = sliver_relic(t, P0);
            assert!(!has_ability(t, relic, LOOT), "not a creature");
            assert!(!has_ability(t, bear, LOOT), "not a Sliver");
            assert!(!has_ability(t, theirs, LOOT), "you don't control it");
            refused(t, P0, hollow, LOOT, &[]); // An empty hand.
            let mine = in_hand(t, P0, &["Shock", "Forest", "Opt"]);
            loots(t, P0, sliver, mine[1]);
            loots(t, P0, hollow, mine[0]);
            assert!(has_ability(t, sick, LOOT));
            refused(t, P0, sick, LOOT, &[]); // Summoning sick.
            next_own_turn(t);
            assert!(can(t, P0, sick, LOOT) && can(t, P0, sliver, LOOT));
            gone(t, hollow);
            assert!(!has_ability(t, sliver, LOOT), "Hollowhead Sliver is gone");
        }),
    ]);
}

/// With `aura` back on `bear`, P0 can't loot with an empty hand, and `bear` has no such
/// ability once `aura` is gone.
fn refused_empty(t: &mut TestGame, bear: ObjectId, aura: ObjectId) {
    assert!(t.g.attach(aura, obj(bear)));
    assert!(can(t, P0, bear, LOOT));
    for c in hand_ids(t, P0) {
        gone(t, c);
    }
    refused(t, P0, bear, LOOT, &[]);
    t.hand(P0, "Shock");
    gone(t, aura);
    assert!(!has_ability(t, bear, LOOT));
}
