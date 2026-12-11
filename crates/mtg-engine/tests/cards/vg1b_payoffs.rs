//! Structure-coverage tests (item `verified-gap-1`, half B): "whenever <event>, <payoff>"
//! triggers — a +1/+1 counter on itself, a pump, life or a card — whose structures differ
//! only in their trigger event, each alone keeping a round-trip card from being verified.
//! Each row names its card, provokes its event (and, where cheap, a near miss that must
//! not trigger it), and checks the payoff it got.

use super::vg1b_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// What the payoff adds up to, from before the provocation to after it.
#[derive(Clone, Copy, Debug)]
enum Payoff {
    /// +1/+1 counters on the card.
    Counters(u32),
    /// A power/toughness change of the card (this turn).
    Pump(i32, i32),
    /// Life P0 gained.
    Life(i32),
    /// Cards P0 drew.
    Draw(usize),
}

struct Row {
    card: &'static str,
    /// +1/+1 counters the card starts with.
    start: u32,
    /// Provokes the trigger event (the card's object is passed in).
    go: fn(&mut TestGame, ObjectId),
    payoff: Payoff,
}

fn run(rs: &[Row]) {
    rows(
        rs,
        |r| r.card,
        |r| {
            supported(r.card);
            let mut t = TestGame::new(2);
            let c = if r.start > 0 {
                with_p1p1(&mut t, P0, r.card, r.start)
            } else {
                t.battlefield(P0, r.card)
            };
            let pt = t.pt(c);
            let hand = t.hand_size(P0);
            (r.go)(&mut t, c);
            t.resolve_all();
            match r.payoff {
                Payoff::Counters(n) => assert_eq!(t.counters(c, "+1/+1"), r.start + n),
                Payoff::Pump(p, q) => assert_eq!(t.pt(c), (pt.0 + p, pt.1 + q)),
                Payoff::Life(n) => assert_eq!(t.life(P0), 20 + n),
                Payoff::Draw(n) => assert_eq!(t.hand_size(P0), hand + n),
            }
        },
    );
}

/// P1 casts `name` (Lightning Bolt aims at P0) during P0's turn and it resolves.
fn p1_casts(t: &mut TestGame, name: &str) {
    let targets = if name == "Lightning Bolt" {
        vec![Entity::Player(P0)]
    } else {
        vec![]
    };
    cast_resolve(t, P1, name, &targets);
}

fn upkeep(t: &mut TestGame) {
    t.advance_to(P0, Step::Upkeep);
}

#[test]
fn whenever_event_put_a_counter_on_this() {
    cr!("603.2", "122.1");
    use Payoff::Counters as C;
    run(&[
        // "Whenever another artifact you control enters, ..."
        Row {
            card: "Machinesmith Automaton",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                etb(t, P1, "Sol Ring");
                etb(t, P0, "Sol Ring");
            },
        },
        // "Whenever another Human creature dies, ..."
        Row {
            card: "Village Cannibals",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                let h = t.battlefield(P1, "Elite Vanguard");
                let b = t.battlefield(P1, "Grizzly Bears");
                kill(t, h);
                kill(t, b);
            },
        },
        // "Whenever an opponent casts a spell, ..."
        Row {
            card: "Ishai, Ojutai Dragonspeaker",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                cast_resolve(t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
                p1_casts(t, "Lightning Bolt");
            },
        },
        // "Whenever a creature dies, ..."
        Row {
            card: "Lumberknot",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                let b = t.battlefield(P1, "Grizzly Bears");
                kill(t, b);
            },
        },
        // "Whenever you cast an artifact spell, ..."
        Row {
            card: "Patchwork Automaton",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                cast_resolve(t, P0, "Sol Ring", &[]);
                cast_resolve(t, P0, "Grizzly Bears", &[]);
            },
        },
        // "Whenever a player casts a green spell, ..."
        Row {
            card: "Titania's Chosen",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                cast_resolve(t, P0, "Grizzly Bears", &[]);
                cast_resolve(t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
            },
        },
        // "At the beginning of your upkeep, ..."
        Row {
            card: "Myr Prototype",
            start: 0,
            payoff: C(1),
            go: |t, _| upkeep(t),
        },
        // "At the beginning of your end step, ..."
        Row {
            card: "Warden of the Grove",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                t.advance_to(P0, Step::End);
            },
        },
        // "Whenever another permanent leaves the battlefield, ..."
        Row {
            card: "Super Shredder",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                let b = t.battlefield(P1, "Sol Ring");
                kill(t, b);
            },
        },
        // "Whenever another artifact enters, ..."
        Row {
            card: "Arcbound Crusher",
            start: 1,
            payoff: C(1),
            go: |t, _| {
                etb(t, P1, "Sol Ring");
            },
        },
        // "Whenever a player casts a noncreature spell, ..."
        Row {
            card: "Medusa, Inhuman Queen",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                cast_resolve(t, P0, "Grizzly Bears", &[]);
                p1_casts(t, "Lightning Bolt");
            },
        },
        // "Whenever another creature or artifact you control dies, ..."
        Row {
            card: "Judge Magister Gabranth",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                let mine = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                kill(t, mine);
                kill(t, theirs);
            },
        },
        // "Whenever ~ deals combat damage to a player or planeswalker, ..."
        Row {
            card: "Dreadhorde Butcher",
            start: 0,
            payoff: C(1),
            go: |t, c| {
                t.attack(&[(c, Entity::Player(P1))], &[]);
            },
        },
        // "Whenever you sacrifice another creature or artifact, ..."
        Row {
            card: "Lightless Evangel",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                let b = t.battlefield(P0, "Grizzly Bears");
                t.g.sacrifice(b, P0);
            },
        },
        // "Whenever a token you control enters, ..."
        Row {
            card: "Wildwood Mentor",
            start: 0,
            payoff: C(1),
            go: |t, _| {
                etb(t, P0, "Jungleborn Pioneer");
            },
        },
    ]);
}

#[test]
fn whenever_event_this_gets_a_bonus_until_end_of_turn() {
    cr!("603.2", "611.2a", "613.4c");
    use Payoff::Pump as P;
    run(&[
        // "Whenever you gain life, ~ gets +1/+1 until end of turn."
        Row {
            card: "Malakir Familiar",
            start: 0,
            payoff: P(1, 1),
            go: |t, _| {
                t.g.gain_life(P1, 1);
                t.g.gain_life(P0, 1);
            },
        },
        // "Whenever an opponent casts a spell, ~ gets +2/+2 ..."
        Row {
            card: "Mogg Sentry",
            start: 0,
            payoff: P(2, 2),
            go: |t, _| {
                cast_resolve(t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
                p1_casts(t, "Lightning Bolt");
            },
        },
        // "Constellation — Whenever an enchantment you control enters, ..."
        Row {
            card: "Setessan Skirmisher",
            start: 0,
            payoff: P(1, 1),
            go: |t, _| {
                etb(t, P0, "Ajani's Welcome");
            },
        },
        // "Whenever a creature dies, ~ gets +2/+2 ..."
        Row {
            card: "Gristle Grinner",
            start: 0,
            payoff: P(2, 2),
            go: |t, _| {
                let b = t.battlefield(P1, "Grizzly Bears");
                kill(t, b);
            },
        },
        // "Whenever another red creature you control enters, ~ gets +1/+0 ..."
        Row {
            card: "Foundry Street Denizen",
            start: 0,
            payoff: P(1, 0),
            go: |t, _| {
                etb(t, P0, "Raging Goblin");
                etb(t, P0, "Grizzly Bears");
                etb(t, P1, "Raging Goblin");
            },
        },
        // "Whenever you sacrifice another permanent, ~ gets +1/+0 ..."
        Row {
            card: "Giant Fly",
            start: 0,
            payoff: P(1, 0),
            go: |t, _| {
                let r = t.battlefield(P0, "Sol Ring");
                t.g.sacrifice(r, P0);
            },
        },
        // "Whenever an artifact enters, ~ gets +4/+4 ..."
        Row {
            card: "Vermiculos",
            start: 0,
            payoff: P(4, 4),
            go: |t, _| {
                etb(t, P1, "Sol Ring");
            },
        },
        // "Whenever another artifact you control enters, ~ gets +1/+0 ..."
        Row {
            card: "Towashi Songshaper",
            start: 0,
            payoff: P(1, 0),
            go: |t, _| {
                etb(t, P1, "Sol Ring");
                etb(t, P0, "Sol Ring");
            },
        },
        // "Whenever you cast a multicolored spell, ~ gets +3/+3 ..."
        Row {
            card: "Gloryscale Viashino",
            start: 0,
            payoff: P(3, 3),
            go: |t, _| {
                cast_resolve(t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
                cast_resolve(t, P0, "Lightning Helix", &[Entity::Player(P1)]);
            },
        },
        // "Whenever a land is put into a graveyard from the battlefield, ~ gets +1/+0 ..."
        Row {
            card: "Akki Raider",
            start: 0,
            payoff: P(1, 0),
            go: |t, _| {
                let f = t.battlefield(P1, "Forest");
                kill(t, f);
            },
        },
        // "Whenever a creature you control with flying enters, ~ gets +1/+1 ..."
        Row {
            card: "Waterkin Shaman",
            start: 0,
            payoff: P(1, 1),
            go: |t, _| {
                etb(t, P0, "Wind Drake");
                etb(t, P0, "Grizzly Bears");
            },
        },
    ]);
}

#[test]
fn whenever_event_you_gain_life() {
    cr!("603.2", "119.3");
    use Payoff::Life as L;
    run(&[
        // "Whenever you cast a noncreature spell, you gain 2 life."
        Row {
            card: "Student of Ojutai",
            start: 0,
            payoff: L(2),
            go: |t, _| {
                cast_resolve(t, P0, "Grizzly Bears", &[]);
                cast_resolve(t, P0, "Sol Ring", &[]);
            },
        },
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, you gain 1
        // life."
        Row {
            card: "Witherbloom Pledgemage",
            start: 0,
            payoff: L(1),
            go: |t, _| {
                cast_resolve(t, P0, "Grizzly Bears", &[]);
                cast_resolve(t, P0, "Divination", &[]);
            },
        },
        // "Whenever you cast a green spell or a Forest you control enters, you gain 1 life."
        Row {
            card: "Staff of the Wild Magus",
            start: 0,
            payoff: L(2),
            go: |t, _| {
                cast_resolve(t, P0, "Grizzly Bears", &[]);
                etb(t, P0, "Forest");
                etb(t, P1, "Forest");
            },
        },
        // "Whenever this creature or another creature you control dies, you gain 1 life."
        Row {
            card: "Panicked Bystander // Cackling Culprit",
            start: 0,
            payoff: L(1),
            go: |t, _| {
                let b = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                kill(t, b);
                kill(t, theirs);
            },
        },
        // "Whenever a creature attacks, you gain 1 life."
        Row {
            card: "Righteous Cause",
            start: 0,
            payoff: L(2),
            go: |t, _| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Grizzly Bears");
                t.attack(&[(a, Entity::Player(P1)), (b, Entity::Player(P1))], &[]);
            },
        },
        // "Whenever a creature token you control enters, you gain 1 life."
        Row {
            card: "Anointer Priest",
            start: 0,
            payoff: L(1),
            go: |t, _| {
                etb(t, P0, "Jungleborn Pioneer");
            },
        },
        // "Whenever an artifact or enchantment is put into your graveyard from the
        // battlefield, you gain 1 life."
        Row {
            card: "Scrapheap",
            start: 0,
            payoff: L(1),
            go: |t, _| {
                let r = t.battlefield(P0, "Sol Ring");
                let theirs = t.battlefield(P1, "Sol Ring");
                kill(t, r);
                kill(t, theirs);
            },
        },
        // "When this creature enters or dies, you gain 2 life." (Dies; enters below.)
        Row {
            card: "Apex Witchstalker",
            start: 0,
            payoff: L(2),
            go: |t, c| kill(t, c),
        },
        // "Whenever a white creature you control attacks, you gain 1 life."
        Row {
            card: "Linden, the Steadfast Queen",
            start: 0,
            payoff: L(2),
            go: |t, c| {
                let b = t.battlefield(P0, "Grizzly Bears");
                let l = t.battlefield(P0, "Savannah Lions");
                t.attack(
                    &[
                        (c, Entity::Player(P1)),
                        (b, Entity::Player(P1)),
                        (l, Entity::Player(P1)),
                    ],
                    &[],
                );
            },
        },
    ]);
    // Apex Witchstalker's other trigger event: it enters.
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Apex Witchstalker");
    assert_eq!(t.life(P0), 22, "enters: 2 life");
}

#[test]
fn whenever_event_draw_a_card() {
    cr!("603.2", "121.1");
    use Payoff::Draw as D;
    run(&[
        // "Whenever another nontoken creature you control dies, draw a card."
        Row {
            card: "Grim Haruspex",
            start: 0,
            payoff: D(1),
            go: |t, _| {
                let b = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                kill(t, b);
                kill(t, theirs);
            },
        },
        // "Whenever you cast an artifact spell, draw a card."
        Row {
            card: "Vedalken Archmage",
            start: 0,
            payoff: D(1),
            go: |t, _| {
                cast_resolve(t, P0, "Sol Ring", &[]);
                cast_resolve(t, P0, "Grizzly Bears", &[]);
            },
        },
        // "At the beginning of your upkeep, draw a card."
        Row {
            card: "Staff of Nin",
            start: 0,
            payoff: D(1),
            go: |t, _| upkeep(t),
        },
        // "Whenever you attack, draw a card."
        Row {
            card: "Bard, Heir of Girion",
            start: 0,
            payoff: D(1),
            go: |t, _| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Grizzly Bears");
                t.attack(&[(a, Entity::Player(P1)), (b, Entity::Player(P1))], &[]);
            },
        },
        // "Whenever this creature becomes blocked, draw a card."
        Row {
            card: "Slith Strider",
            start: 0,
            payoff: D(1),
            go: |t, c| {
                let b = t.battlefield(P1, "Wall of Stone");
                t.attack(&[(c, Entity::Player(P1))], &[(b, c)]);
            },
        },
        // "Whenever an artifact creature you control deals combat damage to a player, draw
        // a card."
        Row {
            card: "Research Thief",
            start: 0,
            payoff: D(1),
            go: |t, c| {
                let b = t.battlefield(P0, "Grizzly Bears");
                t.attack(&[(c, Entity::Player(P1)), (b, Entity::Player(P1))], &[]);
            },
        },
        // "Whenever an Aura you control enters, draw a card."
        Row {
            card: "Tanglespan Lookout",
            start: 0,
            payoff: D(1),
            go: |t, _| {
                let b = t.battlefield(P1, "Grizzly Bears");
                cast_resolve(t, P0, "Pacifism", &[obj(b)]);
                etb(t, P0, "Glorious Anthem");
            },
        },
        // "Whenever an artifact you control enters, draw a card."
        Row {
            card: "Fateful Discovery",
            start: 0,
            payoff: D(1),
            go: |t, _| {
                etb(t, P1, "Sol Ring");
                etb(t, P0, "Sol Ring");
            },
        },
    ]);
}
