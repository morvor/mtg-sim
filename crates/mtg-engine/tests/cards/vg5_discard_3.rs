//! Structure-coverage tests (item `verified-gap-5`): discarding a card as a cost — of an
//! activated ability, of one an Aura or a Sliver grants, of casting a spell, or rather than
//! paying a spell's mana cost — and Slivers that make players discard, each alone keeping a
//! round-trip card from being verified. Each case checks which cards pay the cost, that it
//! can't be used without paying, who has a granted ability, and what it does.

use super::vg5_discard_common::*;
use super::vg5_spell_draw::sliver_relic;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

#[test]
fn granted_abilities_that_discard() {
    cr!("604.1", "613.1f", "602.2b", "118.3", "701.9a", "701.9b", "109.5");
    cases(&[
        // "All Slivers have '{1}, Sacrifice this permanent: Each player discards a card.'"
        ("Mindlash Sliver", |t, n| {
            cr!("701.21a", "101.4");
            const TEXT: &str = "each player discards a card";
            *t = TestGame::new(3);
            let mindlash = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(!has_ability(t, bear, TEXT), "not a Sliver");
            let relic = sliver_relic(t, P0);
            assert!(has_ability(t, relic, TEXT), "not only creatures");
            refused(t, P0, mine, TEXT, &[]); // No mana.
            let h0 = in_hand(t, P0, &["Shock", "Forest"]);
            let h1 = in_hand(t, P1, &["Shock", "Forest"]);
            t.lands(P0, "Wastes", 1);
            t.lands(P1, "Wastes", 1);
            refused(t, P0, theirs, TEXT, &[]); // P1's Sliver.
            refused(t, P1, mine, TEXT, &[]);
            t.answer_choose(P0, &[obj(h0[1])]);
            t.answer_choose(P1, &[obj(h1[1])]);
            uses(t, P0, mine, TEXT, &[]);
            assert_eq!(t.zone(mine), Zone::Graveyard(P0), "sacrificed");
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{1}} was paid");
            discarded_n(t, P0, 0);
            t.resolve_all();
            chose_from(t, P0, &h0, (1, 1));
            chose_from(t, P1, &h1, (1, 1));
            discarded(t, P0, &h0[1..], Some(P0));
            discarded(t, P1, &h1[1..], Some(P0));
            discarded_n(t, P2, 0); // An empty hand.
                                   // "All Slivers": P1's has it too.
            uses(t, P1, theirs, TEXT, &[]);
            t.resolve_all();
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [0, 0]);
            // Two instances of the ability are cumulative.
            ruling!("Mindlash Sliver", "are cumulative");
            let sliver = t.battlefield(P0, "Metallic Sliver");
            assert_eq!(instances(t, sliver, TEXT), 1);
            let second = t.battlefield(P1, n);
            assert_eq!(instances(t, sliver, TEXT), 2);
            gone(t, second);
            // It has the ability itself.
            t.lands(P0, "Wastes", 1);
            let h1 = in_hand(t, P1, &["Opt"]);
            uses(t, P0, mindlash, TEXT, &[]);
            assert!(!has_ability(t, sliver, TEXT), "Mindlash Sliver is gone");
            t.resolve_all();
            binned(t, P1, &h1);
        }),
        // "All Slivers have '{T}: Choose a card name. Target opponent reveals a card at
        // random from their hand. If that card has the chosen name, that player discards it.
        // Activate only during your turn.'"
        ("Dementia Sliver", |t, n| {
            cr!("201.4", "602.5", "701.20a", "115.1", "302.6");
            const TEXT: &str = "choose a card name";
            let dementia = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let idle = t.battlefield(P0, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let relic = sliver_relic(t, P0);
            assert!(!has_ability(t, bear, TEXT), "not a Sliver");
            assert!(has_ability(t, sick, TEXT));
            assert!(has_ability(t, relic, TEXT), "not only creatures");
            refused(t, P0, sick, TEXT, &[pl(P1)]); // Summoning sick.
            refused(t, P0, theirs, TEXT, &[pl(P1)]);
            refused(t, P1, theirs, TEXT, &[pl(P0)]); // Not its controller's turn.
            let hand = in_hand(t, P1, &["Shock"]);
            let own = in_hand(t, P0, &["Shock"]);
            // Another name: revealed, not discarded.
            names(t, P0, "Opt");
            uses(t, P0, mine, TEXT, &[pl(P1)]);
            legal(t, &[pl(P1)]);
            assert!(tapped(t, mine));
            t.resolve_all();
            showed(t, P1, &hand);
            kept(t, P1, &hand);
            // The chosen name: discarded.
            names(t, P0, "Shock");
            uses(t, P0, dementia, TEXT, &[pl(P1)]);
            t.resolve_all();
            discarded(t, P1, &hand, Some(P0));
            not_asked(t, P0);
            not_asked(t, P1);
            kept(t, P0, &own);
            showed(t, P0, &[]);
            // On P1's turn: P1's Sliver, and not P0's.
            assert!(can(t, P0, idle, TEXT));
            t.advance_to(P1, Step::PrecombatMain);
            assert!(!tapped(t, idle));
            refused(t, P0, idle, TEXT, &[pl(P1)]);
            names(t, P1, "Shock");
            for c in hand_ids(t, P0).into_iter().filter(|c| *c != own[0]) {
                gone(t, c);
            }
            uses(t, P1, theirs, TEXT, &[pl(P0)]);
            t.resolve_all();
            discarded(t, P0, &own, Some(P1));
            gone(t, dementia);
            assert!(!has_ability(t, mine, TEXT));
            // Of several cards, one at random is revealed, and it's discarded only if it's
            // the one named.
            let mut shown = BTreeSet::new();
            for seed in 1..=12 {
                let mut t = TestGame::with_config(
                    2,
                    game::GameConfig {
                        seed,
                        ..Default::default()
                    },
                );
                let s = t.battlefield(P0, n);
                let hand = in_hand(&mut t, P1, &["Shock", "Forest"]);
                names(&mut t, P0, "Shock");
                uses(&mut t, P0, s, TEXT, &[pl(P1)]);
                t.resolve_all();
                let r = revealed_by(&t, P1);
                assert_eq!(r.len(), 1, "one card");
                let hit = r[0] == hand[0];
                discarded(&t, P1, &hand[..hit as usize], Some(P0));
                not_asked(&t, P1);
                shown.insert(hit);
            }
            assert_eq!(shown.len(), 2, "at random");
        }),
        // "Enchanted creature doesn't untap during its controller's untap step. / Enchanted
        // creature has '{1}, Discard a card: Untap this creature.'"
        ("Immobilizing Ink", |t, n| {
            cr!("502.3", "701.26b");
            const TEXT: &str = "discard a card: untap";
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let free = t.battlefield(P1, "Grizzly Bears");
            let ink = on(t, n, theirs);
            for c in [theirs, free] {
                t.g.objects[c.0 as usize].tapped = true;
            }
            t.lands(P0, "Wastes", 1);
            t.hand(P0, "Shock");
            assert!(!has_ability(t, free, TEXT), "only the enchanted creature");
            refused(t, P0, theirs, TEXT, &[]); // P1's creature.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(tapped(t, theirs) && !tapped(t, free), "it doesn't untap");
            let hand = hand_ids(t, P1);
            assert_eq!(hand.len(), 1, "drawn this turn");
            refused(t, P1, theirs, TEXT, &[]); // No mana.
            t.lands(P1, "Wastes", 2);
            let more = t.hand(P1, "Shock");
            t.answer_choose(P1, &[obj(more)]);
            uses(t, P1, theirs, TEXT, &[]);
            chose_from(t, P1, &[hand[0], more], (1, 1));
            discarded(t, P1, &[more], None);
            assert_eq!(untapped(t, P1, "Wastes"), 1, "{{1}} was paid");
            assert!(tapped(t, theirs));
            t.resolve_all();
            assert!(!tapped(t, theirs), "untapped");
            gone(t, hand[0]);
            refused(t, P1, theirs, TEXT, &[]); // An empty hand.
            gone(t, ink);
            t.hand(P1, "Shock");
            assert!(!has_ability(t, theirs, TEXT));
            t.g.objects[theirs.0 as usize].tapped = true;
            t.advance_to(P0, Step::Upkeep);
            t.advance_to(P1, Step::Upkeep);
            assert!(!tapped(t, theirs), "it untaps again");
        }),
        // "Enchanted creature has 'Discard a card: This creature gets +1/+1 until end of
        // turn.'"
        ("Oblivion Crown", |t, n| {
            cr!("514.2");
            const TEXT: &str = "discard a card: ~ gets +1/+1";
            let bear = t.battlefield_sick(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let crown = on(t, n, bear);
            assert!(!has_ability(t, other, TEXT), "only the enchanted creature");
            assert_eq!(pt(t, bear), (2, 2));
            refused(t, P0, bear, TEXT, &[]); // An empty hand.
            let mine = in_hand(t, P0, &["Shock", "Forest", "Opt"]);
            t.hand(P1, "Shock");
            refused(t, P1, bear, TEXT, &[]);
            t.answer_choose(P0, &[obj(mine[1])]);
            uses(t, P0, bear, TEXT, &[]);
            chose_from(t, P0, &mine, (1, 1));
            discarded(t, P0, &mine[1..2], None);
            assert_eq!(pt(t, bear), (2, 2), "not yet");
            t.resolve_all();
            assert_eq!(pt(t, bear), (3, 3));
            t.answer_choose(P0, &[obj(mine[2])]);
            uses(t, P0, bear, TEXT, &[]);
            t.resolve_all();
            assert_eq!((pt(t, bear), pt(t, other)), ((4, 4), (2, 2)));
            kept(t, P0, &mine[..1]);
            after_turn(t);
            assert_eq!(pt(t, bear), (2, 2), "until end of turn");
            // On P1's creature, P1 uses it.
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(t.g.attach(crown, obj(theirs)));
            refused(t, P0, theirs, TEXT, &[]);
            uses(t, P1, theirs, TEXT, &[]);
            t.resolve_all();
            assert_eq!(pt(t, theirs), (3, 3));
            t.hand(P1, "Shock");
            gone(t, crown);
            assert!(!has_ability(t, theirs, TEXT) && !has_ability(t, bear, TEXT));
        }),
        // "When this Aura enters, tap enchanted permanent. / Enchanted permanent doesn't
        // untap during its controller's untap step. / Enchanted permanent has 'Discard two
        // artifact cards: Untap this permanent.'"
        ("Psychic Overload", |t, n| {
            cr!("502.3", "701.26b");
            const TEXT: &str = "discard two artifact cards";
            // A noncreature permanent will do.
            let theirs = t.battlefield(P1, "Thran Dynamo");
            let free = t.battlefield(P1, "Thran Dynamo");
            let aura = pay(t, P0, n);
            t.cast(P0, aura).target(obj(theirs)).go();
            t.resolve_all();
            assert!(tapped(t, theirs) && !tapped(t, free), "it taps it");
            assert!(!has_ability(t, free, TEXT), "only the enchanted permanent");
            in_hand(t, P0, &["Mind Stone", "Ornithopter"]);
            refused(t, P0, theirs, TEXT, &[]); // P1's permanent.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(tapped(t, theirs), "it doesn't untap");
            let other = in_hand(t, P1, &["Shock", "Grizzly Bears", "Forest"]);
            let first = t.hand(P1, "Mind Stone");
            refused(t, P1, theirs, TEXT, &[]); // One artifact card.
            let more = in_hand(t, P1, &["Seat of the Synod", "Ornithopter"]);
            t.answer_choose(P1, &ents(&more));
            uses(t, P1, theirs, TEXT, &[]);
            chose_from(t, P1, &[first, more[0], more[1]], (2, 2));
            discarded(t, P1, &more, None);
            kept(t, P1, &other);
            kept(t, P1, &[first]);
            assert!(tapped(t, theirs));
            t.resolve_all();
            assert!(!tapped(t, theirs), "untapped");
            in_hand(t, P1, &["Mind Stone"]);
            assert!(can(t, P1, theirs, TEXT));
            gone(t, aura);
            assert!(!has_ability(t, theirs, TEXT));
        }),
    ]);
}

/// The number of activated abilities of `id` whose text contains `text`.
fn instances(t: &mut TestGame, id: ObjectId, text: &str) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| a.text.to_lowercase().contains(text))
        .count()
}

#[test]
fn discarding_as_an_activation_cost() {
    cr!("602.2a", "602.2b", "118.3", "701.9a", "115.1");
    cases(&[
        // "{G}, Discard a card: Target creature gets +2/+2 until end of turn. / {G},
        // Sacrifice this enchantment: Target creature gets +2/+2 until end of turn."
        ("Narcissism", |t, n| {
            cr!("514.2");
            const TEXT: &str = "discard a card: target creature gets +2/+2";
            let src = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Mind Stone");
            let forest = t.lands(P0, "Forest", 1)[0];
            refused(t, P0, src, TEXT, &[obj(b)]); // An empty hand.
            let mine = in_hand(t, P0, &["Shock", "Opt"]);
            t.g.objects[forest.0 as usize].tapped = true;
            refused(t, P0, src, TEXT, &[obj(b)]); // {C} isn't {G}.
            t.g.objects[forest.0 as usize].tapped = false;
            t.answer_choose(P0, &[obj(mine[1])]);
            uses(t, P0, src, TEXT, &[obj(b)]);
            legal(t, &ents(&[a, b]));
            chose_from(t, P0, &mine, (1, 1));
            discarded(t, P0, &mine[1..], None);
            assert!(tapped(t, forest), "{{G}} was paid");
            t.resolve_all();
            assert_eq!((pt(t, b), pt(t, a)), ((5, 5), (2, 2)));
            assert!(t.on_battlefield(src), "it isn't sacrificed");
            after_turn(t);
            assert_eq!(pt(t, b), (3, 3), "until end of turn");
        }),
        // "Channel — {3}{U}, Discard this card: Counter target spell unless its controller
        // pays {4}."
        ("Ghost-Lit Warder", |t, n| {
            cr!("118.12a", "701.6a", "113.6j");
            const TEXT: &str = "pays {4}";
            // (P1's lands besides the one that pays for Shock; whether P1 pays.)
            for (lands, pays) in [(4, true), (4, false), (3, false)] {
                let mut t = TestGame::new(2);
                let bear = t.battlefield(P0, "Grizzly Bears");
                let w = t.hand(P0, n);
                let other = t.hand(P0, "Opt");
                let shock = pay(&mut t, P1, "Shock");
                let s = t.cast(P1, shock).target(obj(bear)).go();
                t.lands(P1, "Wastes", lands);
                t.lands(P0, "Wastes", 4);
                refused(&mut t, P0, w, TEXT, &[obj(s)]); // No {U}.
                t.lands(P0, "Island", 1);
                uses(&mut t, P0, w, TEXT, &[obj(s)]);
                legal(&t, &[obj(s)]);
                discarded(&t, P0, &[w], None);
                kept(&t, P0, &[other]);
                assert_eq!(
                    t.g.permanents()
                        .filter(|o| o.controller == P0 && o.tapped)
                        .count(),
                    4
                );
                if lands == 4 {
                    t.answer_yes(P1, pays);
                }
                t.resolve();
                assert_eq!(yes_nos(&t, P1).len(), (lands == 4) as usize, "can P1 pay?");
                let left = untapped(&t, P1, "Wastes");
                assert_eq!(left, if pays { 0 } else { lands });
                assert_eq!(t.stack_len(), pays as usize, "countered unless paid for");
                t.resolve_all();
                assert_eq!(t.on_battlefield(bear), !pays, "Shock kills the Bears");
                assert_eq!(t.zone(s), Zone::Graveyard(P1));
            }
            // Only from the hand.
            let w = t.battlefield(P0, n);
            t.lands(P0, "Island", 4);
            let shock = pay(t, P1, "Shock");
            let s = t.cast(P1, shock).target(pl(P0)).go();
            refused(t, P0, w, TEXT, &[obj(s)]);
        }),
    ]);
}

/// The options of every "choose an option" decision asked of P0.
fn asked_options(t: &TestGame) -> Vec<Vec<String>> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseOption { options, .. } if p == P0 => Some(options),
            _ => None,
        })
        .collect()
}

#[test]
fn discarding_to_cast_a_spell() {
    cr!("601.2b", "601.2h", "118.3", "701.9a", "115.1");
    cases(&[
        // "As an additional cost to cast this spell, discard a card or pay 3 life. / Destroy
        // target creature or planeswalker."
        ("Bitter Triumph", |t, n| {
            cr!("118.8", "119.4");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let jace = t.battlefield(P1, "Jace Beleren");
            t.battlefield(P1, "Mind Stone");
            let own = t.battlefield(P0, "Hill Giant");
            // Both can be paid: the choice is P0's.
            let mine = in_hand(t, P0, &["Shock", "Forest"]);
            option(t, P0, 0);
            t.answer_choose(P0, &[obj(mine[1])]);
            plays(t, n, &[], &[obj(bear)]);
            legal(t, &ents(&[bear, jace, own]));
            assert_eq!(asked_options(t).len(), 1, "discard or pay life");
            assert_eq!(asked_options(t)[0].len(), 2);
            chose_from(t, P0, &mine, (1, 1));
            discarded(t, P0, &mine[1..], None);
            assert_eq!(t.life(P0), 20);
            assert_eq!(t.zone(bear), Zone::Graveyard(P1));
            option(t, P0, 1);
            plays(t, n, &[], &[obj(jace)]);
            assert_eq!(t.life(P0), 17);
            discarded_n(t, P0, 1);
            kept(t, P0, &mine[..1]);
            assert_eq!(t.zone(jace), Zone::Graveyard(P1));
            // Only one of them can be paid: (cards in hand, life, the life left).
            for (cards, life, left) in [(0, 20, 17), (0, 3, 0), (1, 2, 2)] {
                let mut t = TestGame::new(2);
                let bear = t.battlefield(P1, "Grizzly Bears");
                let mine = in_hand(&mut t, P0, &["Shock"][..cards]);
                t.g.players[0].life = life;
                let c = pay(&mut t, P0, n);
                assert!(castable(&mut t, P0, c));
                t.cast(P0, c).target(obj(bear)).go();
                assert!(asked_options(&t).is_empty(), "no choice");
                assert_eq!(t.life(P0), left);
                discarded(&t, P0, &mine, None);
            }
        }),
        // "You may discard a Plains card rather than pay this spell's mana cost. / Destroy
        // target artifact or enchantment."
        ("Abolish", |t, n| {
            cr!("118.9", "118.9c", "205.3i");
            let stone = t.battlefield(P1, "Mind Stone");
            let ench = t.battlefield(P1, "Bitterblossom");
            t.battlefield(P1, "Grizzly Bears");
            let c = t.hand(P0, n);
            // A Forest card, a white card and a Plains on the battlefield pay for nothing.
            let other = in_hand(t, P0, &["Forest", "Savannah Lions"]);
            t.battlefield(P0, "Plains");
            assert!(!castable(t, P0, c), "no Plains card in hand");
            // Savannah is a Forest Plains.
            let plains = in_hand(t, P0, &["Plains", "Savannah"]);
            let alt = alternatives(t, P0, c);
            assert_eq!(alt.len(), 1);
            t.answer_choose(P0, &[obj(plains[1])]);
            let s = t.cast(P0, c).method(alt[0].clone()).target(obj(stone)).go();
            legal(t, &ents(&[stone, ench]));
            chose_from(t, P0, &plains, (1, 1));
            discarded(t, P0, &plains[1..], None);
            kept(t, P0, &[&other[..], &plains[..1]].concat());
            assert_eq!(untapped(t, P0, "Plains"), 1, "no mana");
            assert_eq!(t.g.obj(s).chars.mana_value(), 3);
            t.resolve_all();
            assert_eq!(t.zone(stone), Zone::Graveyard(P1));
            // For its mana cost: no card is discarded.
            plays(t, n, &[], &[obj(ench)]);
            assert_eq!(t.zone(ench), Zone::Graveyard(P1));
            discarded_n(t, P0, 1);
        }),
        // "You may discard a Swamp card rather than pay this spell's mana cost. / Choose a
        // creature type. All creatures of that type get -1/-1 until end of turn."
        ("Outbreak", |t, n| {
            cr!("118.9", "205.3m", "514.2", "704.5f");
            let c = t.hand(P0, n);
            let other = in_hand(t, P0, &["Forest", "Bitterblossom"]);
            t.battlefield(P0, "Swamp");
            assert!(!castable(t, P0, c), "no Swamp card in hand");
            let swamps = in_hand(t, P0, &["Swamp", "Bayou"]);
            let krenko = t.battlefield(P0, "Krenko, Mob Boss");
            let piker = t.battlefield(P1, "Goblin Piker");
            let warrior = t.battlefield(P1, "Elvish Warrior");
            let outcast = t.battlefield(P1, "Changeling Outcast");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let alt = alternatives(t, P0, c);
            assert_eq!(alt.len(), 1);
            t.answer_choose(P0, &[obj(swamps[1])]);
            chooses_type(t, n, "Goblin");
            t.cast(P0, c).method(alt[0].clone()).go();
            chose_from(t, P0, &swamps, (1, 1));
            discarded(t, P0, &swamps[1..], None);
            kept(t, P0, &[&other[..], &swamps[..1]].concat());
            assert_eq!(untapped(t, P0, "Swamp"), 1, "no mana");
            t.resolve_all();
            assert_eq!(pt(t, krenko), (2, 2), "a Goblin, whoever controls it");
            assert_eq!(t.zone(piker), Zone::Graveyard(P1), "a 2/1 Goblin");
            assert_eq!(t.zone(outcast), Zone::Graveyard(P1), "every creature type");
            assert_eq!((pt(t, warrior), pt(t, bear)), ((2, 3), (2, 2)));
            after_turn(t);
            assert_eq!(pt(t, krenko), (3, 3), "until end of turn");
            // For its mana cost: no card is discarded.
            t.advance_to(P0, Step::PrecombatMain);
            let hand = t.hand_size(P0);
            chooses_type(t, n, "Bear");
            plays(t, n, &[], &[]);
            assert_eq!((pt(t, krenko), pt(t, bear)), ((3, 3), (1, 1)));
            assert_eq!(t.hand_size(P0), hand);
        }),
    ]);
}

/// A spell with a choice between additional costs can be cast if one of them can be paid: with
/// none, it isn't offered.
#[test]
fn one_of_a_choice_of_additional_costs_must_be_payable() {
    cr!("118.3", "119.4", "601.2b", "601.2h", "701.61a", "701.68b");
    ruling!(
        "Wild Unraveling",
        "If you can't place -1/-1 counters on any creatures you control (probably because you control no creatures), you can't choose to blight."
    );
    ruling!(
        "Feed the Cycle",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    type Put = fn(&mut TestGame);
    // The spell ("As an additional cost to cast this spell, ..."); what almost pays for one
    // of the costs, or would for another player; and what pays for each.
    let rows: [(&str, Put, &[Put]); 9] = [
        // "... discard a card or pay 3 life."
        (
            "Bitter Triumph",
            |t| {
                t.g.players[0].life = 2;
                t.hand(P1, "Forest");
            },
            &[
                |t| {
                    t.hand(P0, "Forest");
                },
                |t| t.g.players[0].life = 3,
            ],
        ),
        // "... discard a card or pay {5}."
        (
            "Lightning Axe",
            |t| {
                t.lands(P0, "Wastes", 4);
            },
            &[
                |t| {
                    t.hand(P0, "Forest");
                },
                |t| {
                    t.battlefield(P0, "Wastes");
                },
            ],
        ),
        // "... sacrifice a creature, discard a card, or pay 4 life."
        (
            "Dusk Mangler",
            |t| {
                t.g.players[0].life = 3;
                t.battlefield(P0, "Bonesplitter");
            },
            &[
                |t| {
                    t.battlefield(P0, "Memnite");
                },
                |t| {
                    t.hand(P0, "Forest");
                },
                |t| t.g.players[0].life = 4,
            ],
        ),
        // "... reveal a Kithkin card from your hand or pay {3}."
        (
            "Goldmeadow Stalwart",
            |t| {
                t.hand(P0, "Memnite");
                t.battlefield(P0, "Goldmeadow Harrier");
                t.lands(P0, "Wastes", 2);
            },
            &[
                |t| {
                    t.hand(P0, "Goldmeadow Harrier");
                },
                |t| {
                    t.battlefield(P0, "Wastes");
                },
            ],
        ),
        // "... behold an Elf or pay {2}."
        (
            "Lys Alana Dignitary",
            |t| {
                t.hand(P0, "Memnite");
                t.graveyard(P0, "Elvish Warrior");
                t.battlefield(P1, "Elvish Warrior");
                t.battlefield(P0, "Wastes");
            },
            &[
                |t| {
                    t.hand(P0, "Elvish Warrior");
                },
                |t| {
                    t.battlefield(P0, "Elvish Warrior");
                },
                |t| {
                    t.battlefield(P0, "Wastes");
                },
            ],
        ),
        // "... exile two cards from your graveyard or pay {1}{W}."
        (
            "Soaring Stoneglider",
            |t| {
                t.graveyard(P0, "Forest");
                t.graveyard(P1, "Forest");
                t.battlefield(P0, "Wastes");
            },
            &[
                |t| {
                    t.graveyard(P0, "Shock");
                },
                |t| {
                    t.battlefield(P0, "Plains");
                },
            ],
        ),
        // "... forage or pay {B}." (Exile three cards from your graveyard or sacrifice a Food.)
        (
            "Feed the Cycle",
            |t| {
                t.graveyard(P0, "Forest");
                t.graveyard(P0, "Shock");
                t.battlefield(P1, "Gingerbrute");
                t.battlefield(P0, "Wastes");
            },
            &[
                |t| {
                    t.graveyard(P0, "Forest");
                },
                |t| {
                    t.battlefield(P0, "Gingerbrute");
                },
                |t| {
                    t.battlefield(P0, "Swamp");
                },
            ],
        ),
        // "... blight 2 or pay {1}." (Put two -1/-1 counters on a creature you control.)
        (
            "Wild Unraveling",
            |t| {
                t.battlefield(P0, "Bonesplitter");
            },
            &[
                |t| {
                    t.battlefield(P0, "Memnite");
                },
                |t| {
                    t.battlefield(P0, "Wastes");
                },
            ],
        ),
        // "... tap an untapped artifact you control or pay {1}."
        (
            "Disruption Protocol",
            |t| {
                let tapped = t.battlefield(P0, "Bonesplitter");
                t.g.tap(tapped);
                t.battlefield(P1, "Bonesplitter");
                t.battlefield(P0, "Glorious Anthem");
            },
            &[
                |t| {
                    t.battlefield(P0, "Bonesplitter");
                },
                |t| {
                    t.battlefield(P0, "Wastes");
                },
            ],
        ),
    ];
    for (n, almost, payers) in rows {
        // P1's creature, and P1's spell for the two that counter one.
        let start = || {
            let mut t = TestGame::new(2);
            t.battlefield(P1, "Grizzly Bears");
            if matches!(n, "Wild Unraveling" | "Disruption Protocol") {
                t.set_step(P1, Step::PrecombatMain);
                let s = pay(&mut t, P1, "Hill Giant");
                t.cast(P1, s).go();
            }
            let c = pay(&mut t, P0, n);
            almost(&mut t);
            (t, c)
        };
        let (mut t, c) = start();
        assert!(!castable(&mut t, P0, c), "{n}: none of them can be paid");
        assert!(t.cast(P0, c).try_go().is_err(), "{n}");
        assert_eq!(t.zone(c), Zone::Hand(P0), "{n}: taken back");
        for (i, payer) in payers.iter().enumerate() {
            let (mut t, c) = start();
            payer(&mut t);
            assert!(castable(&mut t, P0, c), "{n}: with cost {i}");
            forget(&mut t);
            t.cast(P0, c).go();
            assert_eq!(t.zone(c), Zone::Stack, "{n}: with cost {i}");
            let one = |d: &Decision| matches!(d, Decision::ChooseOption { .. });
            assert!(!t.asked().iter().any(|(_, d)| one(d)), "{n}: only cost {i}");
        }
    }
}

/// A spell being cast is on the stack as its costs are paid: it's neither a card in hand to
/// behold nor one in the graveyard to exile.
#[test]
fn a_spell_doesnt_pay_for_itself() {
    cr!("601.2a", "601.2h", "701.4a", "701.61a");
    // "As an additional cost to cast this spell, behold a Goblin and exile it." (It's a
    // Goblin.)
    let mut t = TestGame::new(2);
    let champion = pay(&mut t, P0, "Champion of the Weird");
    assert!(!castable(&mut t, P0, champion), "no other Goblin");
    let goblin = t.hand(P0, "Raging Goblin");
    assert!(castable(&mut t, P0, champion));
    t.cast(P0, champion).go();
    assert_eq!(t.zone(goblin), Zone::Exile);
    // "{T}: Until end of turn, you may cast creature spells from your graveyard by foraging
    // in addition to paying their other costs."
    ruling!(
        "Osteomancer Adept",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    let mut t = TestGame::new(2);
    let adept = t.battlefield(P0, "Osteomancer Adept");
    let thopter = t.graveyard(P0, "Ornithopter");
    let mut others = vec![t.graveyard(P0, "Forest"), t.graveyard(P0, "Shock")];
    uses(&mut t, P0, adept, "cast creature spells", &[]);
    t.resolve_all();
    assert!(!castable(&mut t, P0, thopter), "two other cards");
    others.push(t.graveyard(P0, "Forest"));
    assert!(castable(&mut t, P0, thopter));
    t.cast(P0, thopter).go();
    for c in others {
        assert_eq!(t.zone(c), Zone::Exile);
    }
}

/// P0 will choose the creature type `ty` as `name` (which costs what its lands pay for)
/// resolves.
fn chooses_type(t: &mut TestGame, name: &str, ty: &str) {
    let mut probe = TestGame::new(2);
    plays(&mut probe, name, &[], &[]);
    let i = last_options(&probe).iter().position(|o| o == ty);
    option(t, P0, i.expect("a creature type"));
}
