//! Instructions in order, effects with several parts, and combat: what Wizards' rules team answered
//! on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::{attack_with, custom_card, supported, triggers_on_stack};
use crate::r_s06_common::{attach_new, give_control};
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::combat::block_options;
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::game::GameResult;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lsncbsu4722w and replies (Matt Tabak, Jun 28,
/// 2025): "You draw a card and gain 2 life", "You draw a card, then you gain 2 life" and "You draw a
/// card. You gain 2 life" mean the same: first the card is drawn, then the life is gained.
#[test]
fn a_card_is_drawn_before_the_life_is_gained_however_it_is_worded() {
    cr!("608.2c");
    let order = |t: &TestGame| -> Vec<&'static str> {
        let events = t.g.turn_events.iter();
        events
            .filter_map(|e| match e {
                Event::Drew { player, .. } if *player == P0 => Some("draw"),
                Event::LifeGained { player, .. } if *player == P0 => Some("life"),
                _ => None,
            })
            .collect()
    };
    // Printed wordings: "You draw a card and gain 1 life." and "... you draw a card and you gain 1
    // life." (with an artifact and an enchantment).
    for name in ["Oracle's Restoration", "Kami of Terrible Secrets"] {
        supported(name);
        let mut t = game_of(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P0, "Sol Ring");
        t.battlefield(P0, "Glorious Anthem");
        let targets = [obj(bears)];
        let targets: &[Entity] = if name == "Oracle's Restoration" {
            &targets
        } else {
            &[]
        };
        cast_new(&mut t, P0, name, targets);
        t.resolve_all();
        assert_eq!(order(&t), ["draw", "life"], "{name}");
    }
    for text in [
        "You draw a card and gain 2 life.",
        "You draw a card, then you gain 2 life.",
        "You draw a card. You gain 2 life.",
    ] {
        let mut t = game_of(2);
        let card = custom_card("Card and Life", "Sorcery", "{W}", None, text);
        let card = t.custom(P0, card, Zone::Hand(P0));
        rich(&mut t, P0);
        t.cast(P0, card).go();
        t.resolve_all();
        assert_eq!(order(&t), ["draw", "life"], "{text}");
        assert_eq!(t.life(P0), 22);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lsohy22q3k2w (Matt Tabak, Jun 28, 2025): both
/// parts of "gets +3/+3 and gains flying" are one continuous effect with one timestamp, and there's
/// no game state with only one of them. State triggers (custom cards) watch for a creature with
/// either part only; between two sentences, in either order, there is such a state.
#[test]
fn the_parts_of_one_continuous_effect_begin_and_end_together() {
    cr!("613.6", "613.7b", "603.8");
    supported("Angelic Blessing");
    let (pump, fly) = (
        "gets +3/+3 until end of turn",
        "gains flying until end of turn",
    );
    for parts in [None, Some((pump, fly)), Some((fly, pump))] {
        let mut t = game_of(2);
        let watch = |t: &mut TestGame, name: &str, what: &str| {
            let text = format!("When you control a creature {what}, sacrifice this enchantment.");
            let card = custom_card(name, "Enchantment", "{W}", None, &text);
            t.custom(P0, card, Zone::Battlefield)
        };
        let big = watch(
            &mut t,
            "Big Watch",
            "with power 5 or greater without flying",
        );
        let small = watch(&mut t, "Small Watch", "with power 2 or less with flying");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.settle();
        assert_eq!(t.stack_len(), 0);
        let before = t.g.effects.len();
        let card = if let Some((first, second)) = parts {
            let text = format!("Target creature {first}. It {second}.");
            let card = custom_card("Parted Blessing", "Sorcery", "{W}", None, &text);
            t.custom(P0, card, Zone::Hand(P0))
        } else {
            // "Target creature gets +3/+3 and gains flying until end of turn."
            t.hand(P0, "Angelic Blessing")
        };
        rich(&mut t, P0);
        t.cast(P0, card).target(obj(bears)).go();
        t.resolve();
        assert_eq!(t.pt(bears), (5, 5));
        assert!(t.obj_now(bears).has_keyword(KeywordKind::Flying));
        if parts.is_none() {
            assert_eq!(t.g.effects.len(), before + 1, "one effect");
        }
        assert_eq!(t.stack_len(), usize::from(parts.is_some()));
        t.resolve_all();
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        assert_eq!(t.pt(bears), (2, 2));
        assert_eq!(t.on_battlefield(big), parts != Some((pump, fly)));
        assert_eq!(t.on_battlefield(small), parts != Some((fly, pump)));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lseioymbj222 (Matt Tabak, Jun 24, 2025): a
/// blocker has to obey every restriction. Space Beleren's "Creatures in each sector can be blocked
/// this turn only by creatures in the same sector." and Raging River's "That creature can't be
/// blocked this combat except by creatures with flying and creatures in a pile with the chosen
/// label." both apply.
#[test]
fn a_blocker_is_in_the_attackers_sector_and_on_its_side_of_the_river() {
    cr!("509.1b", "702.158b", "702.158c", "702.158e");
    supported("Space Beleren");
    supported("Raging River");
    let (alpha, beta) = (0, 1);
    let (left, right) = (0, 1);
    for (with_beleren, with_river) in [(true, true), (true, false), (false, true)] {
        let mut t = game_of(2);
        // P1's creatures with their sector, and their pile if they don't fly.
        let setup = [
            ("Hill Giant", alpha, Some(left)),
            ("Gray Ogre", alpha, Some(right)),
            ("Craw Wurm", beta, Some(left)),
            ("Wind Drake", alpha, None),
            ("Storm Crow", beta, None),
        ];
        let blockers = setup.map(|(name, ..)| t.battlefield(P1, name));
        let bears = t.battlefield(P0, "Grizzly Bears");
        if with_beleren {
            for (_, sector, _) in setup {
                t.answer(P1, DecisionKind::Option, Answer::Index(sector));
            }
            t.answer(P0, DecisionKind::Option, Answer::Index(alpha));
            let beleren = t.battlefield(P0, "Space Beleren");
            t.settle();
            for (id, (name, sector, _)) in blockers.iter().zip(setup) {
                let in_it = t.obj_now(*id).sector.as_ref().map(|s| s.to_string());
                assert_eq!(in_it.as_deref(), Some(["alpha", "beta"][sector]), "{name}");
            }
            t.activate(P0, beleren, 0, &[]).unwrap();
            t.resolve_all();
        }
        if with_river {
            t.battlefield(P0, "Raging River");
            for pile in setup.iter().filter_map(|(_, _, pile)| *pile) {
                t.answer(P1, DecisionKind::Option, Answer::Index(pile));
            }
            t.answer(P0, DecisionKind::Option, Answer::Index(left));
        }
        attack_with(&mut t, &[(bears, pl(P1))]);
        t.resolve_all();
        let options = block_options(&t.g, &[P1]);
        for (id, (name, sector, pile)) in blockers.iter().zip(setup) {
            let can = options.iter().any(|(b, a)| b == id && a.contains(&bears));
            let in_sector = !with_beleren || sector == alpha;
            let on_side = !with_river || pile != Some(right);
            let what = format!("{name} {with_beleren} {with_river}");
            assert_eq!(can, in_sector && on_side, "{what}");
        }
    }
}

/// The sector a creature is in.
fn sector(t: &TestGame, id: ObjectId) -> String {
    let sector = t.obj_now(id).sector.as_ref();
    sector.map(|s| s.to_string()).unwrap_or_default()
}

/// See above, with an attacker in each sector: each is blocked only from its own. Creatures that
/// have entered since the ability resolved, an attacker with haste and a blocker, are assigned to a
/// sector as well, and held to it: the effect doesn't change characteristics (611.2c).
#[test]
fn each_attacker_is_blocked_only_from_its_own_sector() {
    cr!("509.1b", "611.2c", "702.158b", "702.158c", "702.158e", "704.5u");
    let sectors = ["alpha", "beta", "gamma"];
    let mut t = game_of(2);
    let mut blockers = ["Hill Giant", "Gray Ogre", "Craw Wurm"]
        .map(|name| t.battlefield(P1, name))
        .to_vec();
    let mut attackers = ["Grizzly Bears", "Savannah Lions", "Mons's Goblin Raiders"]
        .map(|name| t.battlefield(P0, name))
        .to_vec();
    // Those of the player without Space Beleren are assigned first, each player's in turn.
    for p in [P1, P0] {
        for i in 0..3 {
            t.answer(p, DecisionKind::Option, Answer::Index(i));
        }
    }
    let beleren = t.battlefield(P0, "Space Beleren");
    t.settle();
    for group in [&attackers, &blockers] {
        let of: Vec<String> = group.iter().map(|id| sector(&t, *id)).collect();
        assert_eq!(of, sectors);
    }
    t.activate(P0, beleren, 0, &[]).unwrap();
    t.resolve_all();
    let (beta, gamma) = (1, 2);
    t.answer(P0, DecisionKind::Option, Answer::Index(beta));
    attackers.push(t.enter(P0, "Raging Goblin"));
    t.settle();
    t.answer(P1, DecisionKind::Option, Answer::Index(gamma));
    blockers.push(t.enter(P1, "Wind Drake"));
    t.settle();
    assert_eq!(sector(&t, attackers[3]), sectors[beta]);
    assert_eq!(sector(&t, blockers[3]), sectors[gamma]);
    let attacks: Vec<(ObjectId, Entity)> = attackers.iter().map(|a| (*a, pl(P1))).collect();
    attack_with(&mut t, &attacks);
    t.resolve_all();
    let options = block_options(&t.g, &[P1]);
    for blocker in &blockers {
        for attacker in &attackers {
            let can = options
                .iter()
                .any(|(b, a)| b == blocker && a.contains(attacker));
            assert_eq!(can, sector(&t, *blocker) == sector(&t, *attacker));
        }
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3ltfjs7yuk22s (Matt Tabak, Jul 7, 2025): P1
/// controls P0's Bronze Bombshell ("When a player other than this creature's owner controls it, that
/// player sacrifices it.") and can't sacrifice it because of Assault Suit. The state trigger triggers
/// again each time it has resolved, so the game is a draw if nobody does anything about it.
#[test]
fn bronze_bombshell_that_cant_be_sacrificed_makes_the_game_a_draw() {
    cr!("603.8", "104.4b", "733.4");
    interp!("mandatory-loop-detection");
    supported("Bronze Bombshell");
    supported("Assault Suit");
    for suited in [true, false] {
        let mut t = game_of(2);
        let bombshell = t.battlefield(P0, "Bronze Bombshell");
        if suited {
            attach_new(&mut t, P0, "Assault Suit", bombshell);
        }
        t.set_step(P1, Step::PrecombatMain);
        give_control(&mut t, bombshell, P1);
        assert_eq!(triggers_on_stack(&t, "sacrifices it"), 1);
        let turn = t.g.turn.number;
        t.g.run_until(2000, |g| g.is_over() || g.turn.number != turn);
        let drawn = suited.then_some(GameResult::Draw);
        assert_eq!(t.g.result, drawn, "{suited}");
        assert_eq!(t.on_battlefield(bombshell), suited);
        assert_eq!(t.life(P1), if suited { 20 } else { 13 });
    }
}

/// See above, with Assault Suit's own ability ("At the beginning of each opponent's upkeep, you may
/// have that player gain control of equipped creature until end of turn. If you do, untap it."). If
/// P0 keeps the Bombshell, the turn goes by as usual.
#[test]
fn bronze_bombshell_lent_with_assault_suit_makes_the_game_a_draw() {
    cr!("603.8", "104.4b", "733.4");
    interp!("mandatory-loop-detection");
    for lent in [true, false] {
        let mut t = game_of(2);
        let bombshell = t.battlefield(P0, "Bronze Bombshell");
        attach_new(&mut t, P0, "Assault Suit", bombshell);
        t.advance_to(P1, Step::Upkeep);
        t.answer_yes(P0, lent);
        let turn = t.g.turn.number;
        t.g.run_until(4000, |g| g.is_over() || g.turn.number != turn);
        assert_eq!(t.g.result, lent.then_some(GameResult::Draw), "{lent}");
        assert!(t.on_battlefield(bombshell));
        let holder = if lent { P1 } else { P0 };
        assert_eq!(t.obj_now(bombshell).controller, holder);
        assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    }
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3meyxdae4ns2d and
/// https://bsky.app/profile/wotcjess.bsky.social/post/3mez2cpzjk22d (Jess Dunks, Feb 16, 2026);
/// https://bsky.app/profile/wotcjess.bsky.social/post/3n2adi5fhgs2k (Nov 14, 2026: no reflexive
/// trigger, same answer): Torpor Orb ("Creatures entering don't cause abilities to trigger.") doesn't
/// stop Superior Spider-Man ("You may have Superior Spider-Man enter as a copy of any creature card
/// in a graveyard, ... When you do, exile that card."): the choice made triggers that ability, not
/// the creature entering. The copied card's own enters ability doesn't trigger.
#[test]
fn torpor_orb_doesnt_keep_the_card_superior_spider_man_copies() {
    cr!("707.9g", "603.11", "603.2");
    supported("Superior Spider-Man");
    supported("Torpor Orb");
    for orb in [true, false] {
        let mut t = game_of(2);
        if orb {
            t.battlefield(P1, "Torpor Orb");
        }
        // "When this creature enters, draw a card."
        let dead = t.graveyard(P1, "Elvish Visionary");
        t.answer_choose(P0, &[obj(dead)]);
        let spider = t.enter(P0, "Superior Spider-Man");
        t.resolve_all();
        assert_eq!(t.pt(spider), (4, 4));
        assert!(is_a(&mut t, spider, "Elf") && is_a(&mut t, spider, "Spider"));
        assert_eq!(t.zone(dead), Zone::Exile, "{orb}");
        assert_eq!(drawn(&t, P0), usize::from(!orb));
    }
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3mfo7t4wtec2t (Jess Dunks, Feb 25, 2026): P0's
/// Grizzly Bears with Stitcher's Graft ("Whenever equipped creature attacks, it doesn't untap during
/// its controller's next untap step.") and Assault Suit ("At the beginning of each opponent's upkeep,
/// you may have that player gain control of equipped creature until end of turn. If you do, untap
/// it.") attacks for P1. Back with P0 it's P0's next untap step that it doesn't untap in: the effect
/// "tracks the permanent but not its controller".
#[test]
fn a_creature_that_attacked_for_another_player_doesnt_untap_for_its_owner() {
    cr!("502.3");
    interp!("until-its-controllers-next-step");
    supported("Stitcher's Graft");
    supported("Assault Suit");
    for graft in [true, false] {
        let mut t = game_of(3);
        let bears = t.battlefield(P0, "Grizzly Bears");
        attach_new(&mut t, P0, "Assault Suit", bears);
        if graft {
            attach_new(&mut t, P0, "Stitcher's Graft", bears);
        }
        t.advance_to(P1, Step::Upkeep);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.obj_now(bears).controller, P1);
        t.advance_to(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &[(bears, pl(P2))]);
        t.resolve_all();
        t.advance_to(P2, Step::Upkeep);
        assert!(t.obj_now(bears).tapped);
        assert_eq!(t.obj_now(bears).controller, P0);
        t.answer_yes(P0, false);
        t.resolve_all();
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(t.obj_now(bears).tapped, graft, "{}", t.dump_log());
        // The one after that is as usual.
        t.advance_to(P1, Step::Upkeep);
        t.answer_yes(P0, false);
        t.resolve_all();
        t.advance_to(P2, Step::Upkeep);
        t.answer_yes(P0, false);
        t.resolve_all();
        t.advance_to(P0, Step::Upkeep);
        assert!(!t.obj_now(bears).tapped);
    }
}
