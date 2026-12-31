//! A player who must choose all there is has no choice, and isn't asked (CR 608.2d; register
//! `questions-only-for-a-choice`), unless the order they name them in matters.

use super::r506_common::apply;
use mtg_engine::ability::*;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The choices of objects or players asked of `p` from the `from`th question on.
fn choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<Entity>> {
    let asked = t.asked();
    let of_objects = asked[from..].iter().filter_map(|(q, d)| match d {
        Decision::ChooseEntities { candidates, .. } if *q == p => Some(candidates.clone()),
        _ => None,
    });
    of_objects.collect()
}

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        let u = c.unsupported_text();
        assert!(u.is_empty(), "{name}: {u:?}");
    }
}

/// Diabolic Edict: "Target player sacrifices a creature of their choice."
#[test]
fn a_player_with_one_creature_isnt_asked_which_to_sacrifice() {
    cr!("608.2d", "701.21a");
    interp!("questions-only-for-a-choice");
    supported(&["Diabolic Edict"]);
    for creatures in [1, 2] {
        let mut t = TestGame::new(2);
        let all: Vec<_> = (0..creatures)
            .map(|_| t.battlefield(P1, "Memnite"))
            .collect();
        t.lands(P0, "Swamp", 2);
        let edict = t.hand(P0, "Diabolic Edict");
        let from = t.asked().len();
        t.cast(P0, edict).target(P1).go();
        t.resolve();
        assert_eq!(choices(&t, P1, from).len(), creatures - 1);
        let gone = all.iter().filter(|c| !t.on_battlefield(**c)).count();
        assert_eq!(gone, 1);
    }
}

/// Discarding as many cards as there are in the hand, by an effect, conniving and in the
/// cleanup step: only their order in the graveyard is asked, by the question every group of
/// cards put into a graveyard together has.
#[test]
fn a_player_who_discards_their_whole_hand_orders_the_cards_only_once() {
    cr!("608.2d", "701.9a", "404.3", "701.50a", "514.1");
    interp!("questions-only-for-a-choice");
    let orders = |t: &TestGame, from: usize| {
        let asked = t.asked();
        let of = asked[from..].iter();
        of.filter(|(p, d)| *p == P0 && matches!(d, Decision::Order { .. }))
            .count()
    };
    // Mind Rot, with two cards in hand.
    supported(&[
        "Mind Rot",
        "Raffine's Informant",
        "Jin-Gitaxias, Core Augur",
    ]);
    let mut t = TestGame::new(2);
    for c in ["Shock", "Opt"] {
        t.hand(P0, c);
    }
    t.lands(P1, "Swamp", 3);
    t.set_step(P1, Step::PrecombatMain);
    let rot = t.hand(P1, "Mind Rot");
    let from = t.asked().len();
    t.cast(P1, rot).target(P0).go();
    t.resolve();
    assert_eq!(choices(&t, P0, from), Vec::<Vec<Entity>>::new());
    assert_eq!(orders(&t, from), 1);
    assert_eq!(t.hand_size(P0), 0);
    // Raffine's Informant connives with an empty hand: the card drawn is discarded.
    let mut t = TestGame::new(2);
    t.library_top(P0, "Shock");
    let from = t.asked().len();
    let informant = t.enter(P0, "Raffine's Informant");
    t.resolve_all();
    assert_eq!(choices(&t, P0, from), Vec::<Vec<Entity>>::new());
    assert!(t.in_graveyard(P0, "Shock"));
    assert_eq!(t.counters(informant, "+1/+1"), 1);
    // A maximum hand size of zero (Jin-Gitaxias), two cards in hand.
    let mut t = TestGame::new(2);
    for c in ["Shock", "Opt"] {
        t.hand(P0, c);
    }
    t.battlefield(P1, "Jin-Gitaxias, Core Augur");
    t.set_step(P0, Step::PostcombatMain);
    let from = t.asked().len();
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(choices(&t, P0, from), Vec::<Vec<Entity>>::new());
    assert_eq!(orders(&t, from), 1);
    assert_eq!(t.g.players[P0.idx()].graveyard.len(), 2);
}

/// How many recipients each division asked of `p` had, from the `from`th question on.
fn divisions(t: &TestGame, p: PlayerId, from: usize) -> Vec<usize> {
    let asked = t.asked();
    let of = asked[from..].iter().filter_map(|(q, d)| match d {
        Decision::Divide { recipients, .. } if *q == p => Some(recipients.len()),
        _ => None,
    });
    of.collect()
}

/// Arc Lightning: "Arc Lightning deals 3 damage divided as you choose among one, two, or
/// three targets." Each is dealt at least 1, so there's one way with one target or with three.
#[test]
fn how_damage_is_divided_is_asked_only_with_more_than_one_way_to() {
    cr!("601.2d");
    interp!("questions-only-for-a-choice");
    supported(&["Arc Lightning"]);
    for (want, asked) in [(vec![3], 0), (vec![1, 2], 1), (vec![1, 1, 1], 0)] {
        let mut t = TestGame::new(2);
        let wurms = want.iter().map(|_| t.battlefield(P1, "Craw Wurm"));
        let wurms: Vec<_> = wurms.collect();
        t.lands(P0, "Mountain", 3);
        let arc = t.hand(P0, "Arc Lightning");
        let from = t.asked().len();
        let answer = want.iter().map(|n| i64::from(*n)).collect();
        t.answer(P0, DecisionKind::Divide, Answer::Numbers(answer));
        let targets: Vec<_> = wurms.iter().map(|w| Entity::Object(*w)).collect();
        t.cast(P0, arc).targets(&targets).go();
        assert_eq!(divisions(&t, P0, from).len(), asked, "{want:?}");
        t.resolve();
        let dealt: Vec<u32> = wurms.iter().map(|w| t.obj_now(*w).damage).collect();
        assert_eq!(dealt, want);
    }
}

/// The same of what's divided as an ability or a spell resolves: Master of the Wild Hunt
/// ("... That creature deals damage equal to its power divided as its controller chooses among
/// any number of those Wolves.") and Blessing of Frost ("Distribute X +1/+1 counters among any
/// number of creatures you control, where X is the amount of {S} spent to cast this spell").
#[test]
fn whats_divided_on_resolution_among_one_isnt_asked() {
    cr!("608.2d");
    interp!("questions-only-for-a-choice");
    supported(&["Master of the Wild Hunt", "Blessing of Frost"]);
    ruling!(
        "Master of the Wild Hunt",
        "that player does so as the ability resolves"
    );
    ruling!(
        "Blessing of Frost",
        "you determine how the +1/+1 counters will be distributed as Blessing of Frost resolves"
    );
    for wolves in [1, 2] {
        let mut t = TestGame::new(2);
        let master = t.battlefield(P0, "Master of the Wild Hunt");
        let all: Vec<_> = (0..wolves)
            .map(|_| t.battlefield(P0, "Watchwolf"))
            .collect();
        let bears = t.battlefield(P1, "Grizzly Bears");
        let from = t.asked().len();
        t.activate(P0, master, 0, &[Entity::Object(bears)]).unwrap();
        t.resolve();
        let asked = divisions(&t, P1, from);
        assert_eq!(asked, if wolves == 1 { vec![] } else { vec![2] });
        let dealt: u32 = all.iter().map(|w| t.obj_now(*w).damage).sum();
        assert_eq!(dealt, 2);
    }
    for creatures in [1, 2] {
        let mut t = TestGame::new(2);
        let all: Vec<_> = (0..creatures)
            .map(|_| t.battlefield(P0, "Memnite"))
            .collect();
        t.lands(P0, "Snow-Covered Forest", 4);
        let blessing = t.hand(P0, "Blessing of Frost");
        t.cast(P0, blessing).go();
        let chosen: Vec<_> = all.iter().map(|c| Entity::Object(*c)).collect();
        t.answer_choose(P0, &chosen);
        let from = t.asked().len();
        t.resolve();
        // With one creature there's nothing to choose at all.
        let asked = (choices(&t, P0, from).len(), divisions(&t, P0, from));
        let wanted = if creatures == 1 {
            (0, vec![])
        } else {
            (1, vec![2])
        };
        assert_eq!(asked, wanted);
        let put: u32 = all.iter().map(|c| t.counters(*c, "+1/+1")).sum();
        assert_eq!(put, 4);
    }
}

/// "Put two cards from your hand on top of your library" as a cost: which goes first is a
/// choice even with no other cards in hand.
#[test]
fn the_order_of_objects_that_must_all_be_chosen_is_asked_where_it_matters() {
    cr!("608.2d", "401.4");
    interp!("questions-only-for-a-choice");
    let mut t = TestGame::new(2);
    let [shock, opt] = ["Shock", "Opt"].map(|c| t.hand(P0, c));
    let all = [shock, opt].map(Entity::Object);
    for turned in [false, true] {
        let mut wanted = all.to_vec();
        if turned {
            wanted.reverse();
        }
        t.answer_choose(P0, &wanted);
        let from = t.asked().len();
        let cards = vec![shock, opt];
        let got =
            t.g.ask_objects_in_order(P0, None, "Choose cards", cards, 2, 2);
        let got: Vec<_> = got.into_iter().map(Entity::Object).collect();
        assert_eq!(got, wanted);
        assert_eq!(choices(&t, P0, from), vec![all.to_vec()]);
    }
    // One card can't be ordered, nor is anything asked where the order doesn't matter.
    let from = t.asked().len();
    let got =
        t.g.ask_objects_in_order(P0, None, "Choose a card", vec![opt], 1, 1);
    assert_eq!(got, vec![opt]);
    let got =
        t.g.ask_objects(P0, None, "Choose cards", vec![shock, opt], 2, 2);
    assert_eq!(got, vec![shock, opt]);
    // "Up to one" and "any number of" are choices with one candidate, too.
    assert_eq!(choices(&t, P0, from), Vec::<Vec<Entity>>::new());
    t.g.ask_objects(P0, None, "Choose up to one", vec![opt], 0, 1);
    assert_eq!(choices(&t, P0, from).len(), 1);
}

/// Sword-Point Diplomacy against two opponents: the player who cast it chooses which card
/// they decide about next.
#[test]
fn sword_point_diplomacy_its_controller_orders_the_cards() {
    cr!("608.2f", "101.4");
    ruling!(
        "Sword-Point Diplomacy",
        "each opponent in turn order chooses whether to pay life for one card before proceeding to the next card. You choose the order to perform this process for the cards"
    );
    supported(&["Sword-Point Diplomacy"]);
    let mut t = TestGame::new(3);
    let [fog, opt, shock] = ["Fog", "Opt", "Shock"].map(|c| t.library_top(P0, c));
    t.lands(P0, "Swamp", 3);
    let spell = t.hand(P0, "Sword-Point Diplomacy");
    // Fog first (the last revealed), then Shock, then Opt.
    t.answer_choose(P0, &[Entity::Object(fog)]);
    t.answer_choose(P0, &[Entity::Object(shock)]);
    // P1 pays for none; P2 for the second.
    for (p, pays) in [
        (P1, false),
        (P2, false),
        (P1, false),
        (P2, true),
        (P1, false),
        (P2, false),
    ] {
        t.answer_yes(p, pays);
    }
    let from = t.asked().len();
    t.cast(P0, spell).go();
    t.resolve();
    let asked = t.asked();
    let about: Vec<(PlayerId, &str)> = asked[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::YesNo { prompt, .. } => {
                let named = ["Fog", "Shock", "Opt"].into_iter();
                Some((*p, named.into_iter().find(|n| prompt.contains(n))?))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        about,
        [
            (P1, "Fog"),
            (P2, "Fog"),
            (P1, "Shock"),
            (P2, "Shock"),
            (P1, "Opt"),
            (P2, "Opt"),
        ]
    );
    assert_eq!(choices(&t, P0, from).len(), 2, "not for the last card");
    assert_eq!((t.life(P1), t.life(P2)), (20, 17));
    assert_eq!(t.zone(shock), Zone::Exile);
    assert_eq!((t.zone(fog), t.zone(opt)), (Zone::Hand(P0), Zone::Hand(P0)));
}

/// "Each player puts [cards and permanents they own] onto the battlefield": what's there
/// already isn't put there again, as for an instruction performed once.
#[test]
fn each_players_permanents_arent_put_onto_the_battlefield_again() {
    cr!("101.3", "400.7");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.graveyard(P0, "Hill Giant");
    t.graveyard(P1, "Craw Wurm");
    let own = |zone| {
        Filter::and(vec![
            Filter::InZone(zone),
            Filter::Type(mtg_engine::types::CardType::Creature),
            Filter::OwnedByPlayer(Box::new(PlayerRef::Iterated)),
        ])
    };
    apply(
        &mut t,
        P0,
        Effect::ForEachPlayer {
            who: PlayerRef::EachPlayer,
            effect: Box::new(Effect::Move {
                what: Sel::Union(vec![
                    Sel::All(own(ZoneKind::Battlefield)),
                    Sel::All(own(ZoneKind::Graveyard)),
                ]),
                to: Destination::zone(ZoneKind::Battlefield),
            }),
        },
        &[],
    );
    assert_eq!(t.g.battlefield.len(), 3);
    assert!(t.g.is_live(bears), "the same object");
}

/// "You may [do something] if [something is true]": that's checked as the instruction is followed,
/// and there's nothing to choose when it isn't true, or when that can't be done.
#[test]
fn what_may_be_done_if_something_is_true_is_offered_only_while_it_is() {
    cr!("608.2c", "608.2d", "121.2b");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    ruling!(
        "Deathbringer Liege",
        "When the ability resolves, check whether the creature is tapped or not. If it's tapped, you may destroy it. If it's not tapped, the ability does nothing."
    );
    ruling!(
        "Rayne, Academy Chancellor",
        "You check if this card is enchanted when the ability resolves and draw 1 or 2 cards."
    );
    let questions = |t: &TestGame, from: usize| {
        (t.asked()[from..].iter())
            .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
            .count()
    };
    // Deathbringer Liege: "Whenever you cast a black spell, you may destroy target creature if it's
    // tapped."
    supported(&["Deathbringer Liege", "Dark Ritual"]);
    // Whether it's tapped as the ability is put on the stack, and as it resolves.
    for (before, after) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Deathbringer Liege");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Swamp", 1);
        if before {
            t.g.tap(bears);
        }
        let ritual = t.hand(P0, "Dark Ritual");
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.cast(P0, ritual).go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        match after {
            true => t.g.tap(bears),
            false => t.g.untap(bears),
        };
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), usize::from(after), "{before} {after}");
        assert_eq!(t.on_battlefield(bears), !after, "{before} {after}");
    }
    // Rayne: "Whenever you or a permanent you control becomes the target of a spell or ability an
    // opponent controls, you may draw a card. You may draw an additional card if Rayne is
    // enchanted." Spirit of the Labyrinth: "Each player can't draw more than one card each turn."
    supported(&["Rayne, Academy Chancellor", "Spirit of the Labyrinth"]);
    for (enchanted, spirit, cards) in [
        (false, false, 1),
        (true, false, 2),
        (false, true, 1),
        (true, true, 1),
    ] {
        let mut t = TestGame::new(2);
        let rayne = t.battlefield(P0, "Rayne, Academy Chancellor");
        if enchanted {
            let aura = t.battlefield(P0, "Holy Strength");
            assert!(t.g.attach(aura, Entity::Object(rayne)));
        }
        if spirit {
            t.battlefield(P1, "Spirit of the Labyrinth");
        }
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Mountain", 1);
        let shock = t.hand(P1, "Shock");
        t.cast(P1, shock).target(P0).go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), cards, "{enchanted} {spirit}");
        assert_eq!(t.hand_size(P0), cards, "{enchanted} {spirit}");
    }
    // Containment Construct: "Whenever you discard a card, you may exile that card from your
    // graveyard. If you do, you may play that card this turn." Rest in Peace: "If a card or token
    // would be put into a graveyard from anywhere, exile it instead."
    supported(&["Containment Construct", "Rest in Peace"]);
    for in_graveyard in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Containment Construct");
        if !in_graveyard {
            t.battlefield(P1, "Rest in Peace");
        }
        t.lands(P0, "Forest", 2);
        let bears = t.hand(P0, "Grizzly Bears");
        t.g.discard(P0, bears, None).expect("discarded");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        assert_eq!(t.in_graveyard(P0, "Grizzly Bears"), in_graveyard);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), usize::from(in_graveyard));
        let bears = t.g.current(bears);
        assert_eq!(t.zone(bears), Zone::Exile);
        t.g.turn.priority = Some(P0);
        let listed = (t.g.legal_actions(P0).iter())
            .any(|a| matches!(a, Action::Cast { card, .. } if *card == bears));
        assert_eq!(listed, in_graveyard);
        if in_graveyard {
            t.cast(P0, bears).go();
            t.resolve();
            assert!(t.on_battlefield(bears));
        }
    }
}
