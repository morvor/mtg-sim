//! CR 614.4, 614.17a: replacement effects and "can't" effects that apply to an event are
//! those that exist before it. The losses of the game one effect causes are one event (CR
//! 104.4a), and so are all the actions of a check of state-based actions (CR 704.3): what
//! replaces one player's loss ("instead shuffle ... all permanents you own into your
//! library", Lich's Mirror) doesn't take another's Mirror or Platinum Angel, or Leyline of
//! the Void, from the rest of the event.

use crate::r506_common::custom_with;
use crate::r614_audit_common::{cast_resolve, obj, supported};
use mtg_data::{cr, ruling};
use mtg_engine::ability::*;
use mtg_engine::decision::Answer;
use mtg_engine::game::{GameConfig, GameResult};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// Twelve cards in each player's library.
fn libraries(t: &mut TestGame, players: &[PlayerId]) {
    for p in players {
        for _ in 0..12 {
            t.library_top(*p, "Forest");
        }
    }
}

/// `p`'s permanent `name`, which the next check of state-based actions puts into its owner's
/// graveyard: a creature with toughness 0 or less (CR 704.5f), a Saga with a lore counter
/// for each chapter (CR 704.5s).
fn dying(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let c = t.battlefield(p, name);
    let (kind, n) = if t.obj_now(c).chars.has_subtype("Saga") {
        (counters::LORE, 3)
    } else {
        (counters::MINUS1, 5)
    };
    t.g.objects[c.0 as usize].counters.insert(kind.into(), n);
    t.g.dirty = true;
    c
}

/// P0 has lent P1 a card `name` that P0 owns (Donate).
fn lent(t: &mut TestGame, name: &str) -> ObjectId {
    let c = t.battlefield(P0, name);
    cast_resolve(t, P0, "Donate", &[Entity::Player(P1), obj(c)]);
    assert_eq!(t.obj_now(c).controller, P1);
    c
}

/// P0's Triskaidekaphobia trigger, "Each player with exactly 13 life loses the game, then
/// each player gains 1 life", resolves with every player at 13 life.
fn thirteen(t: &mut TestGame) {
    supported("Triskaidekaphobia");
    for p in &mut t.g.players {
        p.life = 13;
    }
    t.battlefield(P0, "Triskaidekaphobia");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
}

#[test]
fn leyline_of_the_void_shuffled_away_in_the_check_exiles_the_permanents_dying_in_it() {
    cr!("614.4", "704.3", "704.5f", "704.5s", "614.6");
    supported("Lich's Mirror");
    supported("Leyline of the Void");
    for permanents in [
        &["Grizzly Bears"][..],
        &["Grizzly Bears", "Hill Giant"],
        &["History of Benalia"],
    ] {
        let mut t = TestGame::new(2);
        libraries(&mut t, &[P0]);
        t.battlefield(P0, "Lich's Mirror");
        let leyline = t.battlefield(P0, "Leyline of the Void");
        for name in permanents {
            dying(&mut t, P1, name);
        }
        t.g.players[P0.idx()].life = 0;
        t.settle();
        assert_eq!(t.life(P0), 20, "{}", t.dump_log());
        assert!(!t.on_battlefield(leyline));
        for name in permanents {
            assert!(t.in_exile(name), "{name}: {}", t.dump_log());
        }
    }
}

#[test]
fn a_lent_mirror_shuffled_away_by_its_owners_replaces_its_controllers_loss_too() {
    ruling!(
        "Lich's Mirror",
        "Lich's Mirror shuffles permanents you own into your library, regardless of who controls them."
    );
    cr!("614.4", "104.4a", "704.3");
    // Both players lose at once: as state-based actions, and as an effect says so.
    for by_effect in [false, true] {
        let mut t = TestGame::new(2);
        libraries(&mut t, &[P0, P1]);
        t.battlefield(P0, "Lich's Mirror");
        lent(&mut t, "Lich's Mirror");
        let life = if by_effect {
            thirteen(&mut t);
            21
        } else {
            for p in &mut t.g.players {
                p.life = 0;
            }
            t.settle();
            20
        };
        assert!(!t.has_lost(P0) && !t.has_lost(P1), "{}", t.dump_log());
        assert_eq!((t.life(P0), t.life(P1)), (life, life));
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (7, 7));
        assert!(t.named_on_battlefield("Lich's Mirror").is_empty());
    }
}

#[test]
fn a_lent_platinum_angel_shuffled_away_still_keeps_its_controller_from_losing() {
    cr!("614.17a", "101.2", "104.4a");
    ruling!(
        "Platinum Angel",
        "No game effect can cause you to lose the game or cause any opponent to win the game while you control Platinum Angel."
    );
    let mut t = TestGame::new(2);
    libraries(&mut t, &[P0]);
    t.battlefield(P0, "Lich's Mirror");
    lent(&mut t, "Platinum Angel");
    thirteen(&mut t);
    // P0's Mirror took the Angel away as P0's loss was replaced, but P1 couldn't lose in
    // that event.
    assert!(t.named_on_battlefield("Platinum Angel").is_empty());
    assert!(!t.has_lost(P0) && !t.has_lost(P1), "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (21, 14));
}

#[test]
fn what_replaces_a_loss_and_the_checks_deaths_are_one_event() {
    cr!("704.3", "614.6", "603.2c", "121.7");
    // "Whenever one or more permanents you control leave the battlefield, scry 1" triggers
    // once for Exquisite Archangel's exile ("instead exile this creature and your life
    // total becomes equal to your starting life total") and a death in the same check.
    supported("Nefarious Imp");
    supported("Exquisite Archangel");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Nefarious Imp");
    t.battlefield(P0, "Exquisite Archangel");
    dying(&mut t, P0, "Grizzly Bears");
    t.g.players[P0.idx()].life = 0;
    t.settle();
    assert_eq!(t.life(P0), 20);
    assert!(t.in_exile("Exquisite Archangel") && t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());

    // P0's Lich's Mirror shuffles a permanent that P1 controls into P0's library as a
    // creature of P1's dies: only the draws and the new life total come after the check (CR
    // 121.7).
    let mut t = TestGame::new(2);
    libraries(&mut t, &[P0]);
    t.battlefield(P0, "Lich's Mirror");
    let lent = lent(&mut t, "Platinum Angel");
    t.battlefield(P1, "Nefarious Imp");
    dying(&mut t, P1, "Grizzly Bears");
    t.g.players[P0.idx()].life = 0;
    t.settle();
    assert_eq!((t.life(P0), t.hand_size(P0)), (20, 7));
    assert!(!t.on_battlefield(lent) && t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}

#[test]
fn what_comes_before_a_draw_in_a_sequence_within_the_effect_is_in_the_event_too() {
    // "If you would lose the game, instead exile this enchantment, then draw a card, and
    // your life total becomes 5" (no card has it), its instructions grouped.
    cr!("121.7", "614.6", "603.2c");
    let n = |n| Value::Const(n);
    let effect = Effect::Seq(vec![
        Effect::Seq(vec![
            Effect::Move {
                what: Sel::This,
                to: Destination::zone(ZoneKind::Exile),
            },
            Effect::Draw {
                who: PlayerRef::You,
                n: n(1),
            },
        ]),
        Effect::SetLife {
            who: PlayerRef::You,
            n: n(5),
        },
    ]);
    let def = ReplacementDef {
        event: ReplacementEvent::LoseGame(PlayerFilter::You),
        action: ReplacementAction::Instead(Box::new(effect)),
        self_replacement: false,
        optional: false,
    };
    let ability = AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(def))),
        "",
    );
    let ward = custom_with("Probe Ward 614", "Enchantment", None, vec![ability]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Nefarious Imp");
    t.custom(P0, ward, Zone::Battlefield);
    dying(&mut t, P0, "Grizzly Bears");
    let hand = t.hand_size(P0);
    t.g.players[P0.idx()].life = 0;
    t.settle();
    assert_eq!((t.life(P0), t.hand_size(P0)), (5, hand + 1));
    assert!(t.in_exile("Probe Ward 614") && t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
}

#[test]
fn a_team_saved_by_lichs_mirror_wins_as_the_other_team_loses_in_the_same_check() {
    cr!("810.8a", "704.3", "104.2a");
    ruling!(
        "Lich's Mirror",
        "In a Two-Headed Giant game, if your team would lose the game and you control Lich's Mirror, your team won't lose."
    );
    ruling!(
        "Lich's Mirror",
        "If all the players remaining in a game would lose simultaneously but one of them controls Lich's Mirror, that player does what Lich's Mirror says instead of losing, and everyone else loses."
    );
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    libraries(&mut t, &[P1]);
    t.battlefield(P1, "Lich's Mirror");
    for p in &mut t.g.players {
        p.life = 0;
    }
    t.settle();
    assert!(!t.has_lost(P0) && !t.has_lost(P1), "{}", t.dump_log());
    assert!(t.has_lost(P2) && t.has_lost(P3));
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P0, P1])));
}

#[test]
fn players_who_lose_instead_of_being_dealt_damage_lose_at_the_same_time() {
    cr!("104.4a", "104.2a", "614.6", "800.4a");
    ruling!(
        "Lich's Mirror",
        "If Lich's Mirror weren't in the picture, then the game would be a draw."
    );
    // Nefarious Lich: "If damage would be dealt to you, exile that many cards from your
    // graveyard instead. If you can't, you lose the game." Flame Rift: "Flame Rift deals 4
    // damage to each player."
    supported("Nefarious Lich");
    // The number of players; the cards in P0's and in P1's graveyard, who each have a Lich.
    for (players, cards, result) in [
        // Neither can exile four cards.
        (2, [0, 0], GameResult::Draw),
        (2, [3, 3], GameResult::Draw),
        (2, [4, 0], GameResult::Win(vec![P0])),
        (2, [0, 4], GameResult::Win(vec![P1])),
        // P2, dealt 4 damage, is the only player left in the game.
        (3, [0, 0], GameResult::Win(vec![P2])),
    ] {
        let mut t = TestGame::new(players);
        for (p, n) in [P0, P1].into_iter().zip(cards) {
            t.battlefield(p, "Nefarious Lich");
            for _ in 0..n {
                t.graveyard(p, "Island");
            }
        }
        cast_resolve(&mut t, P0, "Flame Rift", &[]);
        assert_eq!(t.g.result, Some(result), "{cards:?}: {}", t.dump_log());
    }
    // P1's Lich's Mirror replaces P1's loss, so only P0 loses.
    let mut t = TestGame::new(2);
    libraries(&mut t, &[P1]);
    for p in [P0, P1] {
        t.battlefield(p, "Nefarious Lich");
    }
    t.battlefield(P1, "Lich's Mirror");
    cast_resolve(&mut t, P0, "Flame Rift", &[]);
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P1])));
}
