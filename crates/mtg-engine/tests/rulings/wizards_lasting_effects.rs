//! How long effects last and what they leave behind: control once a player leaves the game, and the
//! subtypes of permanents whose card types change. What Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s04_common::{crew, is_creature};
use crate::r_s06_common::has_kw;
use crate::r_s25_common::{cast_new, legendary, name_now};
use crate::wizards_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::LOYALTY;
use mtg_engine::types::*;
use mtg_engine::*;

/// Who controls the permanent, if it's still on the battlefield.
fn controller(t: &TestGame, id: ObjectId) -> Option<PlayerId> {
    (t.g.is_live(id) && t.on_battlefield(id)).then(|| t.obj(id).controller)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lnvmxac7is2h (Matt Tabak, Apr 28, 2025, "it
/// probably means"): an effect gave several players control of different objects, and one of them
/// leaves the game. Only its parts about the objects that player controls end (800.4a); what it did
/// to the others goes on. Aminatou ("Choose left or right. Each player gains control of all nonland
/// permanents other than Aminatou controlled by the next player in the chosen direction."), and the
/// same with each creature chosen (Order of Succession) or two exchanged (Switcheroo), with each of
/// the players leaving.
#[test]
fn a_player_leaving_ends_only_their_part_of_an_effect_on_control() {
    cr!("800.4a", "611.2a");
    // Each player owns one creature, which `after` says who controls once the effect has resolved.
    let leave_in_turn = |players: &[PlayerId], after: &[PlayerId], play: &dyn Fn(&mut TestGame)| {
        for leaver in players {
            let mut t = game_of(players.len());
            let creatures: Vec<ObjectId> = players
                .iter()
                .map(|p| t.battlefield(*p, "Hill Giant"))
                .collect();
            play(&mut t);
            let now: Vec<_> = creatures.iter().map(|c| controller(&t, *c)).collect();
            let all: Vec<_> = after.iter().map(|p| Some(*p)).collect();
            assert_eq!(now, all, "{}", t.dump_log());
            t.g.lose_game(*leaver);
            t.settle();
            for ((creature, owner), p) in creatures.iter().zip(players).zip(after) {
                let now = match (owner == leaver, p == leaver) {
                    (true, _) => None,
                    (false, true) => Some(*owner),
                    (false, false) => Some(*p),
                };
                assert_eq!(controller(&t, *creature), now, "{leaver:?} {owner:?}");
            }
        }
    };
    let left = Answer::Index(0);
    leave_in_turn(&[P0, P1, P2], &[P2, P0, P1], &|t| {
        supported("Aminatou, the Fateshifter");
        let aminatou = t.battlefield(P0, "Aminatou, the Fateshifter");
        put_counters(t, aminatou, LOYALTY, 4);
        t.answer(P0, DecisionKind::Option, left.clone());
        // "−6", the third ability.
        t.activate(P0, aminatou, 2, &[]).unwrap();
        t.resolve_all();
    });
    leave_in_turn(&[P0, P1, P2, P3], &[P3, P0, P1, P2], &|t| {
        supported("Order of Succession");
        t.answer(P0, DecisionKind::Option, left.clone());
        cast_new(t, P0, "Order of Succession", &[]);
        t.resolve_all();
    });
    leave_in_turn(&[P0, P1, P2], &[P0, P2, P1], &|t| {
        supported("Switcheroo");
        let theirs = [P1, P2].map(|p| {
            let mut creatures = t.g.permanents().filter(|o| o.controller == p);
            obj(creatures.next().expect("a creature").id)
        });
        rich(t, P0);
        let card = t.hand(P0, "Switcheroo");
        t.cast(P0, card).targets(&theirs).go();
        t.resolve_all();
    });
}

/// See above: one player gained control of objects of several (Insurrection: "Untap all creatures and
/// gain control of them until end of turn. ..."). As that player leaves, each goes back.
#[test]
fn what_one_player_took_from_several_goes_back_as_that_player_leaves() {
    cr!("800.4a");
    supported("Insurrection");
    for leaver in [P0, P1] {
        let mut t = game_of(3);
        let creatures = [P1, P2].map(|p| t.battlefield(p, "Hill Giant"));
        cast_new(&mut t, P0, "Insurrection", &[]);
        t.resolve_all();
        assert_eq!(creatures.map(|c| controller(&t, c)), [Some(P0); 2]);
        t.g.lose_game(leaver);
        t.settle();
        let now = if leaver == P0 {
            [Some(P1), Some(P2)]
        } else {
            [None, Some(P0)]
        };
        assert_eq!(creatures.map(|c| controller(&t, c)), now);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lpkftcfdwk2b (Matt Tabak, May 19, 2025):
/// Grizzly Bears under Swift Reconfiguration ("Enchanted permanent is a Vehicle artifact with crew 5
/// and it loses all other card types.") have no creature types, crewed or not, until Swift
/// Reconfiguration goes away. Then they're a Bear at once, and an artifact only for as long as the
/// crew ability has made them one.
#[test]
fn grizzly_bears_are_a_bear_again_once_swift_reconfiguration_is_gone() {
    cr!("205.1a", "611.3b");
    interp!("subtypes-removed-with-a-card-type-stay-removed-once-it-returns");
    supported("Swift Reconfiguration");
    for crewed in [true, false] {
        let mut t = game_of(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giants = [P0; 2].map(|p| t.battlefield(p, "Hill Giant"));
        cast_new(&mut t, P0, "Swift Reconfiguration", &[obj(bears)]);
        t.resolve_all();
        let swift = t.named_on_battlefield("Swift Reconfiguration")[0];
        if crewed {
            assert!(crew(&mut t, P0, bears, &giants));
            t.resolve_all();
        }
        assert_eq!(is_creature(&t, bears), crewed);
        assert!(!is_a(&mut t, bears, "Bear") && is_a(&mut t, bears, "Vehicle"));
        destroy(&mut t, swift);
        assert!(is_creature(&t, bears));
        assert!(is_a(&mut t, bears, "Bear") && !is_a(&mut t, bears, "Vehicle"));
        assert_eq!(t.obj_now(bears).is(CardType::Artifact), crewed);
        t.advance_to(P1, Step::Upkeep);
        assert!(is_creature(&t, bears) && is_a(&mut t, bears, "Bear"));
        assert!(!t.obj_now(bears).is(CardType::Artifact));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lzm437tf622t (Matt Tabak, Sep 24, 2025): a
/// copy of something that isn't a creature doesn't get the creature type an exception would add, and
/// doesn't have it later either, once it's a creature. Ratadrabik of Urborg ("Whenever another
/// legendary creature you control dies, create a token that's a copy of that creature, except it's
/// not legendary and it's a 2/2 black Zombie in addition to its other colors and types.") with a
/// crewed Skysovereign: crewed in turn, the token is a 2/2 and black, but no Zombie, so Ratadrabik
/// ("Other Zombies you control have vigilance.") gives it no vigilance.
#[test]
fn ratadrabiks_copy_of_a_crewed_vehicle_is_never_a_zombie() {
    cr!("205.3d", "707.9b", "208.3");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    supported("Ratadrabik of Urborg");
    supported("Skysovereign, Consul Flagship");
    let mut t = game_of(2);
    t.battlefield(P0, "Ratadrabik of Urborg");
    let flagship = t.battlefield(P0, "Skysovereign, Consul Flagship");
    let giants = [P0; 2].map(|p| t.battlefield(p, "Hill Giant"));
    // "Crew 3", a 6/5.
    assert!(crew(&mut t, P0, flagship, &giants[..1]));
    t.resolve_all();
    assert_eq!(t.pt(flagship), (6, 5));
    destroy(&mut t, flagship);
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    assert_eq!(name_now(&t, token), "Skysovereign, Consul Flagship");
    assert!(!is_creature(&t, token) && !legendary(&t, token));
    assert!(is_a(&mut t, token, "Vehicle") && !is_a(&mut t, token, "Zombie"));
    assert!(t.obj_now(token).chars.colors.contains(Color::Black));
    assert!(crew(&mut t, P0, token, &giants[1..]));
    t.resolve_all();
    assert!(is_creature(&t, token));
    assert_eq!(t.pt(token), (2, 2));
    assert!(!is_a(&mut t, token, "Zombie"));
    assert!(!has_kw(&t, token, KeywordKind::Vigilance));
    // The copy of a creature card is one.
    let isamaru = t.battlefield(P0, "Isamaru, Hound of Konda");
    destroy(&mut t, isamaru);
    t.resolve_all();
    let token = tokens(&t, P0)[1];
    assert_eq!(name_now(&t, token), "Isamaru, Hound of Konda");
    assert!(is_a(&mut t, token, "Dog") && is_a(&mut t, token, "Zombie"));
    assert!(has_kw(&t, token, KeywordKind::Vigilance));
}
