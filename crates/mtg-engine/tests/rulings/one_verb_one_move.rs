//! More of item `research-settled-1`, point 4 (interpretation
//! `dig-chosen-then-rest-separate-moves`; the basic cases are in
//! `and_the_rest_moves_together.rs`): what one verb puts in several places is put there by one
//! action, also when one of the places is a library, or when the objects aren't cards looked at
//! ("return a creature card and a land card", "exiles a creature they control and their
//! graveyard").
//!
//! * A card put on top of a library is still there after another card of the same action is
//!   shuffled into it (CR 701.24g).
//! * No card is revealed on top of the library in between (CR 401.5).
//! * What sees one or more cards move sees one event (CR 603.2c).

use crate::r_p076_common::mana;
use crate::r_residue_counters_common::*;
use crate::r_s25_common::creature_tokens;
use mtg_engine::decision::Answer;
use mtg_engine::events::Event;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The names of the top `n` cards of `p`'s library, from the top.
fn top(t: &TestGame, p: PlayerId, n: usize) -> Vec<String> {
    let library = &t.g.player(p).library;
    let cards = library.iter().rev().take(n);
    cards.map(|o| t.g.obj(*o).chars.name.to_string()).collect()
}

/// The cards revealed on top of `p`'s library, by an effect that keeps its top card revealed,
/// since event `from`.
fn revealed_on_top(t: &TestGame, p: PlayerId, from: usize) -> Vec<String> {
    t.g.turn_events[from..]
        .iter()
        .filter_map(|e| match e {
            Event::Custom {
                name,
                player: Some(q),
                obj: Some(o),
                ..
            } if name == mtg_engine::zones::TOP_REVEALED && *q == p => {
                Some(t.g.obj(*o).chars.name.to_string())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn cards_put_on_top_arent_shuffled_away_with_a_card_put_into_the_graveyard() {
    cr!("608.2c", "608.2f", "701.24g");
    interp!("dig-chosen-then-rest-separate-moves");
    // "If Progenitus would be put into a graveyard from anywhere, reveal Progenitus and
    // shuffle it into its owner's library instead." Likewise Darksteel Colossus.
    for shuffler in ["Progenitus", "Darksteel Colossus"] {
        supported(shuffler);
        // "Put one of those cards into that player's graveyard and the rest on top of their
        // library in any order."
        supported("Cruel Fate");
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let ids = stack_library(&mut t, P1, &["Shock", shuffler, "Opt", "Forest", "Swamp"]);
        t.answer_choose(P0, &[obj(ids[1])]);
        cast_new(&mut t, P0, "Cruel Fate", &[Entity::Player(P1)]);
        t.resolve_all();
        assert_eq!(
            top(&t, P1, 4),
            ["Shock", "Opt", "Forest", "Swamp"],
            "Cruel Fate"
        );
        assert_eq!(t.graveyard_size(P1), 0);
        assert_eq!(t.library_size(P1), 35);

        // "Put one back and the rest into that player's graveyard."
        supported("Dimir Charm");
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let ids = stack_library(&mut t, P1, &["Shock", shuffler, "Opt"]);
        lands_for_cost(&mut t, P0, "Dimir Charm");
        let charm = t.hand(P0, "Dimir Charm");
        t.answer_choose(P0, &[obj(ids[2])]);
        t.cast(P0, charm).modes(&[2]).target(P1).go();
        t.resolve_all();
        assert_eq!(top(&t, P1, 1), ["Opt"], "Dimir Charm");
        assert!(t.in_graveyard(P1, "Shock"));
        assert_eq!(t.library_size(P1), 32);

        // "Look at the top four cards of your library, then put up to two of them back on top
        // of your library in any order and the rest into your graveyard." Then the spell has
        // you draw the two.
        supported("Rowan's Grim Search");
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let ids = stack_library(&mut t, P0, &["Shock", shuffler, "Opt", "Forest"]);
        let stone = t.battlefield(P0, "Mind Stone");
        lands_for_cost(&mut t, P0, "Rowan's Grim Search");
        let search = t.hand(P0, "Rowan's Grim Search");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_choose(P0, &[obj(stone)]);
        t.answer_choose(P0, &[obj(ids[0]), obj(ids[3])]);
        t.cast(P0, search).go();
        t.resolve_all();
        assert!(t.in_hand(P0, "Shock"), "Rowan's Grim Search");
        assert!(t.in_hand(P0, "Forest"), "Rowan's Grim Search");
        assert!(t.in_graveyard(P0, "Opt"));
        assert_eq!(t.library_size(P0), 31);
    }
}

#[test]
fn cards_put_into_the_graveyard_with_one_shuffled_into_the_library_get_there() {
    cr!("608.2f", "701.20d", "701.24g");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Cavalier of Thorns");
    // "When this creature enters, reveal the top five cards of your library. Put a land card
    // from among them onto the battlefield and the rest into your graveyard." The cards below
    // the Colossus were revealed too, and aren't shuffled with it.
    for order in [
        ["Darksteel Colossus", "Forest", "Shock", "Opt", "Hill Giant"],
        ["Shock", "Darksteel Colossus", "Opt", "Forest", "Hill Giant"],
        ["Shock", "Opt", "Hill Giant", "Forest", "Darksteel Colossus"],
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let ids = stack_library(&mut t, P0, &order);
        let forest = order.iter().position(|n| *n == "Forest").unwrap();
        t.answer_choose(P0, &[obj(ids[forest])]);
        t.answer_yes(P0, false);
        t.enter(P0, "Cavalier of Thorns");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Forest").len(), 1);
        for c in ["Shock", "Opt", "Hill Giant"] {
            assert!(t.in_graveyard(P0, c), "{order:?}: {c}\n{}", t.dump_log());
        }
        assert_eq!(t.graveyard_size(P0), 3);
        assert_eq!(t.library_size(P0), 31);
    }
}

/// P0's spell or permanent `name` resolves, or enters and its ability resolves, with `cards`
/// on top of the library, whose top card is revealed (Goblin Spy: "Play with the top card of
/// your library revealed."), P0 choosing those at `chosen` one after the other. Returns what
/// was revealed on top meanwhile, and the game.
fn revealed_while_resolving(
    name: &str,
    x: i64,
    cards: &[&str],
    chosen: &[&[usize]],
) -> (Vec<String>, TestGame) {
    supported(name);
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let ids = stack_library(&mut t, P0, cards);
    t.battlefield(P0, "Goblin Spy");
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        mana(&mut t, P0, ty, 4);
    }
    t.g.recompute();
    t.g.flush_events();
    let from = if card(name)
        .front()
        .chars
        .is(mtg_engine::types::CardType::Creature)
    {
        let from = t.g.turn_events.len();
        for c in chosen {
            let c: Vec<Entity> = c.iter().map(|i| obj(ids[*i])).collect();
            t.answer_choose_moved(P0, &c);
        }
        t.enter(P0, name);
        from
    } else {
        let spell = t.hand(P0, name);
        t.cast(P0, spell).x(x).go();
        for c in chosen {
            let c: Vec<Entity> = c.iter().map(|i| obj(ids[*i])).collect();
            t.answer_choose_moved(P0, &c);
        }
        t.g.turn_events.len()
    };
    t.resolve_all();
    (revealed_on_top(&t, P0, from), t)
}

#[test]
fn no_card_is_revealed_on_top_between_the_places_one_verb_names() {
    cr!("401.5", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Goblin Spy");
    // "Put one of them into your hand and the other on the bottom of your library."
    let (seen, t) =
        revealed_while_resolving("Sleight of Hand", 0, &["Shock", "Opt", "Forest"], &[&[0]]);
    assert!(t.in_hand(P0, "Shock"));
    assert_eq!(seen, ["Forest"], "Sleight of Hand");
    // "Put two of them into your hand and the rest on the bottom of your library in any
    // order."
    let (seen, t) = revealed_while_resolving(
        "Dig Through Time",
        0,
        &[
            "Shock",
            "Opt",
            "Hill Giant",
            "Island",
            "Plains",
            "Swamp",
            "Mountain",
            "Forest",
        ],
        &[&[0, 1]],
    );
    assert!(t.in_hand(P0, "Shock") && t.in_hand(P0, "Opt"));
    assert_eq!(seen, ["Forest"], "Dig Through Time");
    // "Put one of those cards into your hand, one on top of your library, and one on the
    // bottom of your library."
    let (seen, t) = revealed_while_resolving(
        "Telling Time",
        0,
        &["Shock", "Opt", "Forest", "Swamp"],
        &[&[0], &[2]],
    );
    assert!(t.in_hand(P0, "Shock"));
    assert_eq!(seen, ["Forest"], "Telling Time");
    // "Put one of those cards into your hand, one into your graveyard, and one on the bottom
    // of your library."
    let (seen, t) = revealed_while_resolving(
        "Moment of Truth",
        0,
        &["Shock", "Opt", "Forest", "Swamp"],
        &[&[0], &[1]],
    );
    assert!(t.in_hand(P0, "Shock") && t.in_graveyard(P0, "Opt"));
    assert_eq!(seen, ["Swamp"], "Moment of Truth");
    // "Choose a creature card and/or a land card from among them. Put those cards into your
    // hand and the rest on the bottom of your library in a random order. If X is 5 or more,
    // instead put the chosen cards onto the battlefield or into your hand and the rest on
    // the bottom of your library in a random order."
    let cards = [
        "Hill Giant",
        "Shock",
        "Opt",
        "Pacifism",
        "Giant Growth",
        "Divination",
        "Forest",
        "Swamp",
    ];
    for (x, next) in [(1, "Opt"), (5, "Forest")] {
        let (seen, _) = revealed_while_resolving("Green Sun's Twilight", x, &cards, &[&[0]]);
        assert_eq!(seen, [next], "Green Sun's Twilight, X is {x}");
    }
    // "For each color pair, choose a card that's exactly those colors from among them. Put
    // the chosen cards into your hand and the rest on the bottom of your library in a random
    // order."
    let cards = [
        "Lightning Helix",
        "Shock",
        "Opt",
        "Pacifism",
        "Giant Growth",
        "Divination",
        "Terminate",
        "Plains",
        "Swamp",
        "Mountain",
        "Forest",
    ];
    let (seen, t) = revealed_while_resolving("Niv-Mizzet Reborn", 0, &cards, &[]);
    assert!(t.in_hand(P0, "Lightning Helix") && t.in_hand(P0, "Terminate"));
    assert_eq!(seen, ["Forest"], "Niv-Mizzet Reborn");
}

#[test]
fn creature_cards_go_to_the_hand_as_the_rest_go_to_the_bottom() {
    cr!("401.4", "401.5", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Goblin Spy");
    // "+1: Reveal the top five cards of your library. Put all creature cards revealed this way
    // into your hand and the rest on the bottom of your library in any order."
    supported("Garruk, Caller of Beasts");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let cards = [
        "Hill Giant",
        "Shock",
        "Opt",
        "Grizzly Bears",
        "Swamp",
        "Forest",
    ];
    stack_library(&mut t, P0, &cards);
    t.battlefield(P0, "Goblin Spy");
    let garruk = t.battlefield(P0, "Garruk, Caller of Beasts");
    t.g.recompute();
    t.g.flush_events();
    t.activate(P0, garruk, 0, &[]).unwrap();
    // The Swamp above Shock above Opt.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![2, 0, 1]));
    let from = t.g.turn_events.len();
    t.resolve_all();
    assert!(t.in_hand(P0, "Hill Giant") && t.in_hand(P0, "Grizzly Bears"));
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(revealed_on_top(&t, P0, from), ["Forest"]);
    let library = &t.g.player(P0).library;
    let bottom = library.iter().take(3).rev();
    let bottom: Vec<_> = bottom.map(|o| t.g.obj(*o).chars.name.as_str()).collect();
    assert_eq!(bottom, ["Swamp", "Shock", "Opt"]);
}

#[test]
fn no_card_is_revealed_on_top_between_a_shuffle_and_the_cards_put_on_top_with_it() {
    cr!("401.5", "701.24g");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Goblin Spy");
    // "Then shuffle and put the last cards you looked at this way on top in any order." No
    // card of the shuffled library is revealed before those are put on top, as with the
    // tutors ("The "shuffle and put the card on top" is a single action", Vampiric Tutor's
    // ruling, `r_s33_library_order.rs`).
    let cards = ["Shock", "Opt", "Forest", "Pacifism", "Divination", "Swamp"];
    let (seen, t) = revealed_while_resolving("Lim-Dûl's Vault", 0, &cards, &[]);
    assert_eq!(top(&t, P0, 5), cards[..5]);
    assert_eq!(seen, ["Shock"], "Lim-Dûl's Vault");
}

#[test]
fn a_card_is_revealed_on_top_between_two_actions() {
    cr!("401.5", "608.2c");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Goblin Spy");
    // "You may put up to one land card from among them onto the battlefield tapped and up to
    // one Elf card from among them into your hand. Put the rest on the bottom of your library
    // in a random order.": the land and the Elf leave the library together, and the card
    // below them is on top until the second sentence.
    let (seen, t) = revealed_while_resolving(
        "Bounty of Skemfar",
        0,
        &[
            "Forest",
            "Llanowar Elves",
            "Shock",
            "Opt",
            "Pacifism",
            "Divination",
            "Swamp",
        ],
        &[&[0], &[1]],
    );
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert!(t.in_hand(P0, "Llanowar Elves"));
    assert_eq!(seen, ["Shock", "Swamp"], "Bounty of Skemfar");
}

#[test]
fn a_replaced_draw_puts_the_cards_away_in_one_move() {
    cr!("121.2", "608.2c", "614.11", "701.24g");
    interp!("dig-chosen-then-rest-separate-moves");
    // Commander creatures you own have "The first time you would draw a card each turn, instead
    // look at the top two cards of your library. Put one of them into your graveyard and the
    // other back on top of your library. Then draw a card." Progenitus is shuffled into the
    // library, and the card put back is drawn. The second draw isn't replaced.
    supported("Scion of Halaster");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Scion of Halaster");
    let commander = t.battlefield(P0, "Grizzly Bears");
    t.g.objects[commander.0 as usize].is_commander = true;
    t.g.dirty = true;
    let ids = stack_library(&mut t, P0, &["Progenitus", "Shock"]);
    t.answer_choose(P0, &[obj(ids[0])]);
    t.g.draw_cards(P0, 2);
    t.settle();
    assert!(t.in_hand(P0, "Shock"));
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(t.library_size(P0), 30);

    // "If you would draw a card, look at the top three cards of your library instead. Put one
    // of those cards into your hand and the rest on the bottom of your library in any order."
    // "If you would draw a card, instead reveal the top three cards of your library. Put all
    // creature cards revealed this way into your hand and the rest on the bottom of your
    // library in any order." Each draw is replaced by one such move (Goblin Spy: "Play with the
    // top card of your library revealed.").
    for name in ["Tomorrow, Azami's Familiar", "Sages of the Anima"] {
        supported(name);
        let mut t = TestGame::new(2);
        let cards = [
            "Hill Giant",
            "Shock",
            "Opt",
            "Craw Wurm",
            "Forest",
            "Swamp",
            "Island",
        ];
        let ids = stack_library(&mut t, P0, &cards);
        t.battlefield(P0, name);
        t.battlefield(P0, "Goblin Spy");
        t.g.recompute();
        t.g.flush_events();
        let from = t.g.turn_events.len();
        if name != "Sages of the Anima" {
            t.answer_choose(P0, &[obj(ids[0])]);
            t.answer_choose(P0, &[obj(ids[3])]);
        }
        t.g.draw_cards(P0, 2);
        t.settle();
        assert_eq!(t.hand_size(P0), 2, "{name}");
        assert!(t.in_hand(P0, "Hill Giant"), "{name}");
        assert!(t.in_hand(P0, "Craw Wurm"), "{name}");
        assert_eq!(
            revealed_on_top(&t, P0, from),
            ["Craw Wurm", "Island"],
            "{name}"
        );
    }
}

/// The Zombies Tormod has made for P0.
fn zombies(t: &TestGame) -> usize {
    creature_tokens(t, P0)
}

#[test]
fn cards_one_verb_takes_out_of_a_graveyard_leave_it_together() {
    cr!("603.2c", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    ruling!(
        "Tormod, the Desecrator",
        "You create one Zombie token each time Tormod, the Desecrator's ability resolves, no matter how many cards left your graveyard."
    );
    supported("Tormod, the Desecrator");
    // Tormod: "Whenever one or more cards leave your graveyard, create a tapped 2/2 black
    // Zombie creature token." Two cards leave each time: one trigger, and one token as it
    // resolves.
    for name in ["Sudden Reclamation", "Druidic Ritual"] {
        // "Mill four cards, then return a creature card and a land card from your graveyard to
        // your hand.", "You may mill three cards. Then return up to one creature card and up
        // to one land card from your graveyard to your hand."
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Tormod, the Desecrator");
        let giant = t.graveyard(P0, "Hill Giant");
        let forest = t.graveyard(P0, "Forest");
        t.answer_yes(P0, false);
        t.answer_choose(P0, &[obj(giant)]);
        t.answer_choose(P0, &[obj(forest)]);
        cast_new(&mut t, P0, name, &[]);
        t.resolve();
        assert_eq!(t.stack_len(), 1, "{name}");
        t.resolve_all();
        assert!(t.in_hand(P0, "Hill Giant"), "{name}");
        assert!(t.in_hand(P0, "Forest"), "{name}");
        assert_eq!(zombies(&t), 1, "{name}");
    }
    // A Dryad Arbor chosen as the creature card isn't there to be the land card too.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.g.players[0].library.clear();
    t.battlefield(P0, "Tormod, the Desecrator");
    let arbor = t.graveyard(P0, "Dryad Arbor");
    t.graveyard(P0, "Forest");
    t.answer_choose(P0, &[obj(arbor)]);
    cast_new(&mut t, P0, "Sudden Reclamation", &[]);
    t.resolve();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.in_hand(P0, "Dryad Arbor"));
    assert!(t.in_hand(P0, "Forest"));
    assert_eq!(zombies(&t), 1);
    // "Return up to two target creature cards from your graveyard to your hand. If this spell
    // was bargained, you may put one of those cards with mana value 4 or less onto the
    // battlefield instead of putting it into your hand."
    supported("Back for Seconds");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Tormod, the Desecrator");
    let stone = t.battlefield(P0, "Darksteel Ingot");
    let giant = t.graveyard(P0, "Hill Giant");
    let wurm = t.graveyard(P0, "Craw Wurm");
    lands_for_cost(&mut t, P0, "Back for Seconds");
    let spell = t.hand(P0, "Back for Seconds");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_choose(P0, &[obj(stone)]);
    t.cast(P0, spell).targets(&[obj(giant), obj(wurm)]).go();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(giant)]);
    t.resolve();
    assert_eq!(t.stack_len(), 1, "Back for Seconds");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    assert!(t.in_hand(P0, "Craw Wurm"));
    assert_eq!(zombies(&t), 1, "Back for Seconds");
}

#[test]
fn an_aura_and_the_creature_it_puts_back_leave_the_graveyard_together() {
    cr!("603.2c", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Avatar Destiny");
    supported("Tormod, the Desecrator");
    // "When enchanted creature dies, mill cards equal to its power. Return this card to its
    // owner's hand and up to one creature card milled this way to the battlefield under your
    // control."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Tormod, the Desecrator");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ids = stack_library(&mut t, P0, &["Hill Giant", "Shock", "Opt"]);
    cast_new(&mut t, P0, "Avatar Destiny", &[obj(bears)]);
    t.resolve_all();
    assert_eq!(t.pt(bears), (2, 2));
    t.answer_choose_moved(P0, &[obj(ids[0])]);
    destroy(&mut t, bears);
    t.resolve_all();
    assert!(t.in_hand(P0, "Avatar Destiny"), "{}", t.dump_log());
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
    assert!(t.in_graveyard(P0, "Shock"));
    assert_eq!(zombies(&t), 1);
}

#[test]
fn a_creature_and_a_graveyard_one_verb_exiles_are_exiled_together() {
    cr!("603.2c", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Strategic Betrayal");
    supported("Ketramose, the New Dawn");
    // "Target opponent exiles a creature they control and their graveyard." Ketramose:
    // "Whenever one or more cards are put into exile from graveyards and/or the battlefield
    // during your turn, you draw a card and lose 1 life."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Ketramose, the New Dawn");
    let giant = t.battlefield(P1, "Hill Giant");
    let shock = t.graveyard(P1, "Shock");
    let opt = t.graveyard(P1, "Opt");
    cast_new(&mut t, P0, "Strategic Betrayal", &[Entity::Player(P1)]);
    t.resolve_all();
    for o in [giant, shock, opt] {
        assert_eq!(t.zone(o), Zone::Exile);
    }
    assert_eq!(t.life(P0), 19);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn the_two_piles_one_verb_exiles_are_exiled_together() {
    cr!("603.2c", "608.2c", "608.2f", "406.3");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("The Celestial Toymaker");
    supported("The War Doctor");
    // "Whenever The Celestial Toymaker attacks, look at the top three cards of your library.
    // Exile any number of them in a face-down pile and the rest in a face-up pile. Defending
    // player chooses one of those piles. Put that pile into your hand." The War Doctor:
    // "Whenever one or more other permanents phase out and whenever one or more other cards
    // are put into exile from anywhere, put a time counter on The War Doctor."
    let mut t = TestGame::new(2);
    let toymaker = t.battlefield(P0, "The Celestial Toymaker");
    let doctor = t.battlefield(P0, "The War Doctor");
    let ids = stack_library(&mut t, P0, &["Shock", "Opt", "Forest"]);
    t.answer_choose(P0, &[obj(ids[1])]);
    t.set_step(P0, Step::BeginningOfCombat);
    attack_with(&mut t, &[(toymaker, Entity::Player(P1))]);
    t.resolve_all();
    assert_eq!(t.counters(doctor, "time"), 1, "{}", t.dump_log());
    // P0, who looked at them, may look at the face-down one.
    let exiled: Vec<&str> = ["Shock", "Opt", "Forest"]
        .into_iter()
        .filter(|n| !t.in_hand(P0, n))
        .collect();
    assert!(
        exiled == ["Opt"] || exiled == ["Shock", "Forest"],
        "{exiled:?}"
    );
    for (name, id) in ["Shock", "Opt", "Forest"].into_iter().zip(ids) {
        if exiled.contains(&name) {
            let now = t.obj_now(id);
            assert_eq!(now.zone, Zone::Exile);
            assert_eq!(now.face_down, name == "Opt", "{name}");
        }
    }
}

#[test]
fn each_sentence_of_verdant_mastery_is_a_move() {
    cr!("603.4", "608.2c");
    interp!("dig-chosen-then-rest-separate-moves");
    ruling!(
        "Archaeomancer's Map",
        "The last ability triggers only if that opponent controls more lands than you after the land enters the battlefield."
    );
    supported("Verdant Mastery");
    supported("Archaeomancer's Map");
    // "Put one of them onto the battlefield tapped under an opponent's control if the {3}{G}
    // cost was paid. Put two of them onto the battlefield tapped under your control and the
    // rest into your hand." Archaeomancer's Map: "Whenever a land an opponent controls enters,
    // if that player controls more lands than you, you may put a land card from your hand
    // onto the battlefield."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Archaeomancer's Map");
    t.lands(P0, "Forest", 4);
    t.lands(P1, "Island", 4);
    let wanted: Vec<Entity> = ["Swamp", "Mountain", "Plains", "Island"]
        .into_iter()
        .map(|n| obj(t.library_top(P0, n)))
        .collect();
    let spell = t.hand(P0, "Verdant Mastery");
    let alternative = t
        .cast_options(P0, spell)
        .into_iter()
        .map(|o| o.method)
        .find(|m| matches!(m, CastMethod::Alternative(_)))
        .expect("{3}{G}");
    t.answer_choose(P0, &wanted);
    t.cast(P0, spell).method(alternative).go();
    t.resolve();
    assert_eq!(
        triggers_on_stack(&t, "if that player controls more lands"),
        1
    );
}

#[test]
fn cards_revealed_until_a_land_are_put_into_the_graveyard_together() {
    cr!("603.2c", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    ruling!(
        "Balustrade Spy",
        "The land card they reveal, if any, is included in the cards put into their graveyard."
    );
    ruling!(
        "Devourer of Memory",
        "grants it just +1/+1 each time cards are put into your graveyard from your library, no matter how many cards are put there at once."
    );
    // "[Someone] reveals cards from the top of their library until they reveal a land card, then
    // puts those cards into their graveyard." Devourer of Memory, 2/1: "Whenever one or more
    // cards are put into your graveyard from your library, this creature gets +1/+1 until end
    // of turn and can't be blocked this turn."
    supported("Devourer of Memory");
    for name in [
        "Balustrade Spy",
        "Undercity Informer",
        "Destroy the Evidence",
        "Consuming Aberration",
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let who = if name == "Consuming Aberration" {
            P1
        } else {
            P0
        };
        let devourer = t.battlefield(who, "Devourer of Memory");
        stack_library(&mut t, who, &["Shock", "Opt", "Forest", "Island"]);
        match name {
            "Balustrade Spy" => {
                t.answer_targets(P0, &[Entity::Player(P0)]);
                t.enter(P0, name);
            }
            "Undercity Informer" => {
                let informer = t.battlefield(P0, name);
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.lands(P0, "Swamp", 1);
                t.answer_choose(P0, &[obj(bears)]);
                t.activate(P0, informer, 0, &[Entity::Player(P0)])
                    .expect("activated");
            }
            "Destroy the Evidence" => {
                let land = t.battlefield(P0, "Island");
                cast_new(&mut t, P0, name, &[obj(land)]);
            }
            _ => {
                t.battlefield(P0, name);
                cast_new(&mut t, P0, "Divination", &[]);
            }
        }
        t.resolve_all();
        for card in ["Shock", "Opt", "Forest"] {
            assert!(t.in_graveyard(who, card), "{name}: {card}");
        }
        assert_eq!(t.pt(devourer), (3, 2), "{name}\n{}", t.dump_log());
    }
}

#[test]
fn an_ability_another_creature_gained_puts_the_cards_away_in_one_move() {
    cr!("401.5", "608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Symbiote Spider-Man");
    // "Find New Host — {2}{U/B}, Exile this card from your graveyard: Put a +1/+1 counter on
    // target creature you control. It gains this card's other abilities.": "Whenever this
    // creature deals combat damage to a player, look at that many cards from the top of your
    // library. Put one of them into your hand and the rest into your graveyard." The Opt under
    // the card put into the hand is never on top (Goblin Spy).
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let spider = t.graveyard(P0, "Symbiote Spider-Man");
    let ids = stack_library(&mut t, P0, &["Shock", "Opt", "Hill Giant", "Forest"]);
    t.battlefield(P0, "Goblin Spy");
    mana(&mut t, P0, ManaType::U, 3);
    t.activate(P0, spider, 0, &[obj(bears)]).expect("activated");
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 3));
    let from = t.g.turn_events.len();
    t.answer_choose_moved(P0, &[obj(ids[0])]);
    attack_with(&mut t, &[(bears, Entity::Player(P1))]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.life(P1), 17);
    assert!(t.in_hand(P0, "Shock"), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, "Opt"));
    assert!(t.in_graveyard(P0, "Hill Giant"));
    assert_eq!(revealed_on_top(&t, P0, from), ["Forest"]);
}

#[test]
fn the_card_aladdins_lamp_leaves_on_top_isnt_put_into_the_library() {
    cr!("400.7", "701.24g");
    ruling!(
        "Wan Shi Tong, All-Knowing",
        "It won't trigger when you scry, surveil, or otherwise reorder cards in your library."
    );
    supported("Aladdin's Lamp");
    supported("Wan Shi Tong, All-Knowing");
    // "The next time you would draw a card this turn, instead look at the top X cards of your
    // library, put all but one of them on the bottom of your library in a random order, then
    // draw a card." Wan Shi Tong: "Whenever one or more cards are put into a library from
    // anywhere, create two 1/1 colorless Spirit creature tokens ..."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let lamp = t.battlefield(P0, "Aladdin's Lamp");
    t.battlefield(P0, "Wan Shi Tong, All-Knowing");
    let ids = stack_library(&mut t, P0, &["Shock", "Opt", "Forest", "Island"]);
    mana(&mut t, P0, ManaType::U, 3);
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.activate(P0, lamp, 0, &[]).expect("activated");
    t.resolve_all();
    t.answer_choose(P0, &[obj(ids[2])]);
    t.g.draw_cards(P0, 1);
    t.settle();
    t.resolve_all();
    assert!(t.in_hand(P0, "Forest"), "{}", t.dump_log());
    assert_eq!(top(&t, P0, 1), ["Island"]);
    assert_eq!(creature_tokens(&t, P0), 0);
}

#[test]
fn no_card_is_revealed_between_two_mills_that_replace_damage_dealt_at_once() {
    cr!("401.5", "510.2", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    supported("Undead Alchemist");
    // "If a Zombie you control would deal combat damage to a player, instead that player mills
    // that many cards." The damage of both Zombies is one event, so both mills are, and only
    // the card on top after both is revealed (Goblin Spy: "Play with the top card of your
    // library revealed.").
    let mut t = TestGame::new(2);
    let alchemist = t.battlefield(P0, "Undead Alchemist");
    let corpse = t.battlefield(P0, "Walking Corpse");
    t.battlefield(P1, "Goblin Spy");
    let cards = [
        "Shock", "Opt", "Forest", "Island", "Swamp", "Plains", "Mountain",
    ];
    stack_library(&mut t, P1, &cards);
    t.resolve_all();
    let from = t.g.turn_events.len();
    let player = Entity::Player(P1);
    attack_with(&mut t, &[(alchemist, player), (corpse, player)]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.graveyard_size(P1), 6, "{}", t.dump_log());
    assert_eq!(top(&t, P1, 1), ["Mountain"]);
    assert_eq!(revealed_on_top(&t, P1, from), ["Mountain"]);
}
