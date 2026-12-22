//! Structure-coverage tests (item `verified-gap-3`, round 2): triggered abilities that draw
//! cards (often with a rider: discard, life, a condition, a payment) — on entering, leaving
//! and dying, at upkeep and end step, on spells, on other permanents entering, on drawing,
//! in combat — each alone keeping a round-trip card from being verified. Each case
//! provokes its trigger, counts the cards drawn (and the riders), provokes a near miss for
//! every qualifier and declines every "may" once.

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

fn hs(t: &TestGame) -> (usize, usize) {
    (t.hand_size(P0), t.hand_size(P1))
}

fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

fn yes_no_asked(t: &TestGame) -> bool {
    yes_no_since(t, 0)
}

/// Whether a yes/no question was asked after the first `i` decisions.
fn yes_no_since(t: &TestGame, i: usize) -> bool {
    t.asked()[i..]
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
}

fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) {
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(t, P1, name, targets);
}

fn p1_upkeep(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
}

/// Puts a filler card into P0's hand (to be discarded) and returns it.
fn spare(t: &mut TestGame) -> ObjectId {
    t.hand(P0, "Grizzly Bears")
}

#[test]
fn draw_on_entering_and_leaving() {
    cr!("603.2", "603.6a", "603.6c", "121.1");
    cases(&[
        // "When this creature enters, if you control an Equipment, draw a card."
        ("Settlement Blacksmith", |t, n| {
            t.battlefield(P1, "Bonesplitter");
            etb(t, P0, n);
            assert_eq!(hs(t), (0, 0), "an opponent's Equipment");
            t.battlefield(P0, "Bonesplitter");
            etb(t, P0, n);
            assert_eq!(hs(t), (1, 0));
        }),
        // "When this creature leaves the battlefield, you draw two cards and each opponent
        // draws a card."
        ("Clockwork Fox", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.g.move_object(
                c,
                Zone::Hand(P0),
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            t.resolve_all();
            assert_eq!(
                (t.hand_size(P0), t.hand_size(P1), t.hand_size(PlayerId(2))),
                (3, 1, 1)
            );
        }),
        // "Adamant — When this creature enters, if at least three mana of the same color
        // was spent to cast it, draw a card."
        ("Clockwork Servant", |t, n| {
            t.lands(P0, "Mountain", 3);
            let c = t.hand(P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            let mut t2 = TestGame::new(2);
            t2.lands(P0, "Mountain", 2);
            t2.battlefield(P0, "Forest");
            let c = t2.hand(P0, n);
            t2.cast(P0, c).go();
            t2.resolve_all();
            assert_eq!(t2.hand_size(P0), 0, "two of one color");
        }),
        // "When enchanted creature dies, draw three cards, then discard one of them."
        ("Casting of Bones", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let s = spare(t);
            let other = t.battlefield(P0, "Grizzly Bears");
            kill(t, other);
            assert_eq!(t.hand_size(P0), 1, "not the enchanted creature");
            let top = top(t, P0);
            t.answer_choose(P0, &[obj(top)]);
            kill(t, b);
            assert_eq!(t.hand_size(P0), 3, "drew three, discarded one");
            let o = last_offered(t);
            assert!(!o.contains(&obj(s)), "one of them");
            assert!(t.in_hand(P0, "Grizzly Bears"));
        }),
        // "When this artifact enters or is put into a graveyard from the battlefield, you
        // draw a card and you lose 1 life."
        ("Mephitic Draught", |t, n| {
            let c = etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));
            kill(t, c);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18));
            let mut t2 = TestGame::new(2);
            let c = etb(&mut t2, P0, n);
            cast_resolve(&mut t2, P0, "Boomerang", &[obj(c)]);
            assert!(t2.in_hand(P0, n), "returned to hand");
            assert_eq!(
                (t2.hand_size(P0), t2.life(P0)),
                (2, 19),
                "not put into a graveyard"
            );
        }),
        // "When this creature enters, target opponent draws a card and you draw three
        // cards."
        ("Sphinx of Enlightenment", |t, n| {
            t.answer_targets(P0, &[pl(P1)]);
            etb(t, P0, n);
            assert!(!target_choices(t, P0)[0].contains(&pl(P0)), "an opponent");
            assert_eq!(hs(t), (3, 1));
        }),
        // "When this creature enters, if you control another Zombie, you may draw a card.
        // If you do, discard a card."
        ("Lamplighter of Selhoff", |t, n| {
            etb(t, P0, n);
            assert!(!yes_no_asked(t), "it's the only Zombie");
            let mut t3 = TestGame::new(2);
            t3.battlefield(P1, "Walking Corpse");
            etb(&mut t3, P0, n);
            assert!(!yes_no_asked(&t3), "an opponent's Zombie");
            t.battlefield(P0, "Walking Corpse");
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, "Walking Corpse");
            let lib = t2.library_size(P0);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(yes_no_asked(&t2));
            assert_eq!(t2.library_size(P0), lib, "declined: nothing drawn");
            assert_eq!(t2.graveyard_size(P0), 0, "declined: nothing discarded");
        }),
        // "When this creature enters, draw a card for each black creature your opponents
        // control."
        ("Pygmy Kavu", |t, n| {
            t.battlefield(P1, "Walking Corpse");
            t.battlefield(P1, "Dross Crocodile");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Walking Corpse");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "When this creature enters, draw a card. Then if you don't control a legendary
        // creature, put a card from your hand on the bottom of your library."
        ("Errand-Rider of Gondor", |t, n| {
            let s = spare(t);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.g.player(P0).library[0], t.g.current(s), "on the bottom");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, "Zuko, Avatar Hunter");
            etb(&mut t2, P0, n);
            assert_eq!(t2.hand_size(P0), 1, "a legendary creature: keeps it");
            let mut t3 = TestGame::new(2);
            t3.battlefield(P1, "Zuko, Avatar Hunter");
            let s = spare(&mut t3);
            t3.answer_choose(P0, &[obj(s)]);
            etb(&mut t3, P0, n);
            assert_eq!(t3.hand_size(P0), 1, "an opponent's legendary creature");
            assert_eq!(t3.g.player(P0).library[0], t3.g.current(s), "on the bottom");
        }),
        // "When this creature enters, draw a card. If you control another Hero, you gain 2
        // life."
        ("Hero in Training", |t, n| {
            etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 20), "no other Hero");
            t.battlefield(P0, "Black Widow, Intel Expert");
            etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 22));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P1, "Black Widow, Intel Expert");
            etb(&mut t2, P0, n);
            assert_eq!(
                (t2.hand_size(P0), t2.life(P0)),
                (1, 20),
                "an opponent's Hero"
            );
            t2.battlefield(P0, "Black Widow, Intel Expert");
            etb(&mut t2, P0, n);
            assert_eq!((t2.hand_size(P0), t2.life(P0)), (2, 22), "your Hero");
        }),
        // "When this creature enters, draw a card and you get {E}{E}."
        ("Rogue Refiner", |t, n| {
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(
                t.g.player(P0).counters.get("energy").copied().unwrap_or(0),
                2
            );
        }),
        // "When Eye of Vecna enters, you draw a card and you lose 2 life. At the beginning
        // of your upkeep, you may pay {2}. If you do, you draw a card and you lose 2 life."
        ("Eye of Vecna", |t, n| {
            etb(t, P0, n);
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 18));
            t.lands(P0, "Wastes", 2);
            p1_upkeep(t);
            assert!(!yes_no_asked(t), "an opponent's upkeep");
            t.answer_yes(P0, true);
            p0_upkeep(t);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 16));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.lands(P0, "Wastes", 2);
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert_eq!((t2.hand_size(P0), t2.life(P0)), (0, 20), "declined");
        }),
        // "Kicker {2}{G}. When this creature enters, if it was kicked, draw two cards."
        ("Citanul Woodreaders", |t, n| {
            let c = pay(t, P0, n);
            t.battlefield(P0, "Forest");
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 2);
            let mut t2 = TestGame::new(2);
            cast_resolve(&mut t2, P0, n, &[]);
            assert_eq!(t2.hand_size(P0), 0, "unkicked");
        }),
        // "When this creature enters, choose one — • Tap target creature. • Untap target
        // creature. • Draw a card, then discard a card."
        ("Divining Duelist", |t, n| {
            let s = spare(t);
            mode(t, 2);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            mode(&mut t2, 0);
            t2.answer_targets(P0, &[obj(b)]);
            etb(&mut t2, P0, n);
            let ch = target_choices(&t2, P0);
            assert!(!ch[ch.len() - 1].contains(&obj(r)), "a creature");
            assert!(tapped(&t2, b));
            assert_eq!(t2.hand_size(P0), 0);
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P0, "Grizzly Bears");
            t3.g.tap(b);
            mode(&mut t3, 1);
            t3.answer_targets(P0, &[obj(b)]);
            etb(&mut t3, P0, n);
            assert!(!tapped(&t3, b), "untapped");
            assert_eq!(t3.hand_size(P0), 0);
        }),
        // "When this creature enters, if you control two or more Gates, you may draw a
        // card."
        ("Opal Lake Gatekeepers", |t, n| {
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Azorius Guildgate");
            etb(t, P0, n);
            assert!(!yes_no_asked(t), "one Gate you control");
            t.battlefield(P0, "Azorius Guildgate");
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            t.answer_yes(P0, false);
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1, "declined");
        }),
        // "Raid — When this creature enters, if you attacked this turn, you may draw a
        // card. If you do, discard a card."
        ("Shipwreck Looter", |t, n| {
            etb(t, P0, n);
            assert!(!yes_no_asked(t), "didn't attack");
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            let lib = t.library_size(P0);
            t.answer_yes(P0, false);
            etb(t, P0, n);
            assert_eq!(t.library_size(P0), lib, "declined");
            assert_eq!(t.graveyard_size(P0), 1, "declined");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let asked = t.asked().len();
            etb(t, P0, n);
            assert!(!yes_no_since(t, asked), "attacked in an earlier turn");
            let mut t2 = TestGame::new(2);
            t2.set_step(P1, Step::PrecombatMain);
            let x = t2.battlefield(P1, "Grizzly Bears");
            t2.attack(&[(x, pl(P0))], &[]);
            t2.resolve_all();
            assert_eq!(t2.life(P0), 18);
            etb(&mut t2, P0, n);
            assert!(!yes_no_asked(&t2), "an opponent attacked");
        }),
        // "When this creature leaves the battlefield, you may pay {2}. If you do, draw a
        // card."
        ("Papercraft Decoy", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Wastes", 2);
            t.answer_yes(P0, true);
            kill(t, c);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(untapped(t, P0, "Wastes"), 0, "paid {{2}}");
            let c = t.battlefield(P0, n);
            t.lands(P0, "Wastes", 2);
            let asked = t.asked().len();
            t.answer_yes(P0, false);
            kill(t, c);
            assert!(yes_no_since(t, asked), "able to pay");
            assert_eq!(t.hand_size(P0), 1, "declined");
            assert_eq!(untapped(t, P0, "Wastes"), 2, "declined");
        }),
        // "Whenever this creature enters or attacks, each opponent loses 2 life. You gain 2
        // life and draw a card."
        ("Shroudstomper", |t, n| {
            *t = TestGame::new(3);
            let c = etb(t, P0, n);
            assert_eq!((t.life(P0), t.life(P1), t.life(PlayerId(2))), (22, 18, 18));
            assert_eq!(t.hand_size(P0), 1);
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let h = t.hand_size(P0);
            attack_p1(t, &[c]);
            assert_eq!(t.hand_size(P0), h + 1, "attacks");
            assert_eq!(t.life(PlayerId(2)), 16);
        }),
    ]);
}

#[test]
fn draw_on_events() {
    cr!("603.2", "603.6a", "603.10a", "121.1");
    cases(&[
        // "Whenever an artifact you control enters, you may discard a card. If you do, draw
        // a card."
        ("Quicksmith Genius", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert!(!yes_no_asked(t), "an opponent's artifact; not an artifact");
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, "Sol Ring");
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            t.answer_yes(P0, false);
            etb(t, P0, "Sol Ring");
            assert_eq!(t.graveyard_size(P0), 1, "declined");
        }),
        // "Whenever another nontoken artifact creature or Vehicle you control enters, draw
        // a card."
        ("Canoptek Spyder", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Sol Ring");
            etb(t, P1, "Ornithopter");
            assert_eq!(t.hand_size(P0), 0, "noncreature artifact; an opponent's");
            etb(t, P0, "Ornithopter");
            assert_eq!(t.hand_size(P0), 1);
            etb(t, P0, "Cryptcaller Chariot");
            assert_eq!(t.hand_size(P0), 2, "a Vehicle");
            etb(t, P0, "Whirler Rogue");
            assert_eq!(tokens(t, P0, "Thopter").len(), 2);
            assert_eq!(t.hand_size(P0), 2, "artifact creature tokens");
            let mut t2 = TestGame::new(2);
            etb(&mut t2, P0, n);
            assert_eq!(t2.hand_size(P0), 0, "another: not itself");
        }),
        // "Whenever you play a land or cast a spell, you draw a card and you lose 1 life."
        ("Infernal Sovereign", |t, n| {
            t.battlefield(P0, n);
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).unwrap();
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));
            etb(t, P0, "Forest");
            assert_eq!(t.hand_size(P0), 1, "put onto the battlefield, not played");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18));
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(t.hand_size(P0), 2, "an opponent's spell");
        }),
        // "Constellation — Whenever an enchantment you control enters, you may draw a card.
        // If you do, discard a card."
        ("Shoal Kraken", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Glorious Anthem");
            assert!(!yes_no_asked(t), "an opponent's enchantment");
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, "Glorious Anthem");
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            t.clear_answers();
            let asked = t.asked().len();
            etb(t, P0, "Sol Ring");
            assert!(
                !t.asked()[asked..]
                    .iter()
                    .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. })),
                "not an enchantment"
            );
            let lib = t.library_size(P0);
            t.answer_yes(P0, false);
            etb(t, P0, "Glorious Anthem");
            assert_eq!(t.library_size(P0), lib, "declined");
            assert_eq!(t.graveyard_size(P0), 1, "declined");
        }),
        // "Whenever another creature dies, you may draw a card. If you do, discard a card."
        ("Murder of Crows", |t, n| {
            t.battlefield(P0, n);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            assert!(!yes_no_asked(t), "not a creature");
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            kill(t, b);
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, false);
            kill(t, b);
            assert_eq!(t.graveyard_size(P0), 1, "declined");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            kill(&mut t2, c);
            assert!(!yes_no_asked(&t2), "another creature: not itself");
        }),
        // "Whenever a creature dies, that creature's controller may draw a card."
        ("Fecundity", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P1, true);
            kill(t, b);
            assert_eq!(hs(t), (0, 1), "its controller");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, false);
            kill(t, b);
            assert_eq!(hs(t), (0, 1), "declined");
        }),
        // "Whenever you draw your second card each turn, this creature loses defender and
        // gains vigilance until end of turn."
        ("Jaded Analyst", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.draw_cards(P1, 2);
            t.resolve_all();
            assert!(kw(t, c, K::Defender), "an opponent's second card");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert!(kw(t, c, K::Defender), "the first card");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert!(!kw(t, c, K::Defender) && kw(t, c, K::Vigilance));
            next_turn(t);
            assert!(
                kw(t, c, K::Defender) && !kw(t, c, K::Vigilance),
                "until end of turn"
            );
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert!(kw(t, c, K::Defender), "the next turn's first card");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert!(!kw(t, c, K::Defender), "the next turn's second card");
        }),
        // "Whenever an artifact you control enters, you may draw a card. If you do, discard
        // a card."
        ("Skyswimmer Koi", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            assert!(!yes_no_asked(t));
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, "Sol Ring");
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            let lib = t.library_size(P0);
            t.answer_yes(P0, false);
            etb(t, P0, "Sol Ring");
            assert_eq!(t.library_size(P0), lib, "declined");
            assert_eq!(t.graveyard_size(P0), 1, "declined");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            etb(&mut t2, P0, "Grizzly Bears");
            assert!(!yes_no_asked(&t2), "not an artifact");
        }),
        // "Whenever this creature becomes tapped, you may sacrifice another creature or
        // artifact. If you do, draw a card."
        ("Swarm Culler", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            t.battlefield(P1, "Mind Stone");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(r)]);
            t.g.tap(c);
            t.resolve_all();
            let o = last_offered(t);
            assert!(o.contains(&obj(b)), "a creature");
            assert_eq!(
                o.len(),
                2,
                "another creature or artifact you control: {o:?}"
            );
            assert!(!o.contains(&obj(c)) && !o.contains(&obj(f)));
            assert!(!t.on_battlefield(r));
            assert_eq!(t.hand_size(P0), 1);
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let r = t2.battlefield(P0, "Sol Ring");
            t2.answer_yes(P0, false);
            t2.g.tap(c);
            t2.resolve_all();
            assert!(t2.on_battlefield(r));
            assert_eq!(t2.hand_size(P0), 0, "declined");
        }),
        // "Whenever this creature becomes the target of an Aura spell, you draw a card."
        ("Fugitive Druid", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(t.hand_size(P0), 0, "not an Aura spell");
            cast_resolve(t, P0, "Pacifism", &[obj(c)]);
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Whenever one or more creatures you control with mana value 3 or less enter, draw
        // a card. This ability triggers only once each turn."
        ("Tocasia's Welcome", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Hill Giant");
            etb(t, P1, "Grizzly Bears");
            assert_eq!(t.hand_size(P0), 0, "mana value 4; an opponent's");
            etb(t, P0, "Keepers of the Faith");
            assert_eq!(t.hand_size(P0), 1, "mana value 3");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.hand_size(P0), 1, "only once each turn");
            next_turn(t);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.hand_size(P0), 2, "the next turn");
        }),
        // "Whenever another artifact you control enters, you may draw a card. If you do,
        // discard a card."
        ("Rook Turret", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            assert!(!yes_no_asked(t));
            let s = spare(t);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            etb(t, P0, "Sol Ring");
            assert_eq!(t.hand_size(P0), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            t.answer_yes(P0, false);
            etb(t, P0, "Sol Ring");
            assert_eq!(t.graveyard_size(P0), 1, "declined");
            let mut t2 = TestGame::new(2);
            etb(&mut t2, P0, n);
            assert!(!yes_no_asked(&t2), "another artifact: not itself");
        }),
        // "Whenever you draw your second card each turn, this creature gets +2/+0 until end
        // of turn."
        ("Steelgaze Griffin", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.draw_cards(P1, 2);
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(t.pt(c), (2, 4));
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 4));
            next_turn(t);
            assert_eq!(t.pt(c), (2, 4));
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(t.pt(c), (2, 4), "the next turn's first card");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 4), "the next turn's second card");
        }),
        // "Whenever this creature enters or attacks, you may sacrifice an artifact. If you
        // do, draw a card."
        ("Benthic Criminologists", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Mind Stone");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(r)]);
            let c = etb(t, P0, n);
            assert_eq!(last_offered(t), vec![obj(r)], "an artifact you control");
            assert!(t.on_battlefield(b));
            assert!(!t.on_battlefield(r));
            assert_eq!(t.hand_size(P0), 1);
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, false);
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let h = t.hand_size(P0);
            attack_p1(t, &[c]);
            assert!(t.on_battlefield(r), "declined");
            assert_eq!(t.hand_size(P0), h);
        }),
        // "Whenever another nontoken Elf or Berserker you control dies, you draw a card and
        // you lose 1 life."
        ("Skemfar Avenger", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Llanowar Elves");
            kill(t, b);
            kill(t, theirs);
            assert_eq!(t.hand_size(P0), 0, "not an Elf; an opponent's Elf");
            let e = t.battlefield(P0, "Llanowar Elves");
            kill(t, e);
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));
            cast_resolve(t, P0, "Elvish Promenade", &[]);
            let tok = all_tokens(t, P0)[0];
            kill(t, tok);
            assert_eq!(t.hand_size(P0), 1, "a token Elf");
            let g = t.battlefield(P0, "Raging Goblin");
            kill(t, g);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18), "a Berserker");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            kill(&mut t2, c);
            assert_eq!(
                (t2.hand_size(P0), t2.life(P0)),
                (0, 20),
                "another: not itself"
            );
        }),
        // "Whenever an opponent draws a card, you may pay {1}. If you do, draw a card."
        ("Mind's Eye", |t, n| {
            t.battlefield(P0, n);
            t.lands(P0, "Wastes", 1);
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert!(!yes_no_asked(t), "you drew");
            t.answer_yes(P0, true);
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert_eq!(hs(t), (2, 1));
            assert_eq!(untapped(t, P0, "Wastes"), 0, "paid {{1}}");
            t.lands(P0, "Wastes", 1);
            let asked = t.asked().len();
            t.answer_yes(P0, false);
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert!(yes_no_since(t, asked), "able to pay");
            assert_eq!(hs(t), (2, 2), "declined");
            assert_eq!(untapped(t, P0, "Wastes"), 1, "declined");
        }),
        // "Whenever you draw a card, target opponent loses 1 life and you gain 1 life."
        ("Queza, Augur of Agonies", |t, n| {
            t.battlefield(P0, n);
            t.g.draw_cards(P1, 1);
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 20), "an opponent drew");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.g.draw_cards(P0, 2);
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (22, 18), "one trigger per card");
            let ch = target_choices(t, P0);
            assert_eq!(ch.len(), 2);
            assert!(!ch[0].contains(&pl(P0)), "target opponent");
        }),
        // "Whenever a creature you control dies, you draw a card and you lose 1 life."
        ("Dark Prophecy", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            assert_eq!(t.hand_size(P0), 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));
        }),
        // "Whenever a creature with power 4 or greater enters, its controller draws a
        // card."
        ("Kavu Lair", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Hill Giant");
            assert_eq!(hs(t), (0, 0), "power 3");
            etb(t, P1, "Serra Angel");
            assert_eq!(hs(t), (0, 1), "power 4: its controller");
            etb(t, P0, "Serra Angel");
            assert_eq!(hs(t), (1, 1), "power 4: its controller");
        }),
        // "Whenever you cast a Spirit or Arcane spell, you may sacrifice this creature. If
        // you do, draw a card."
        ("Dreamcatcher", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(!yes_no_asked(t), "not Spirit or Arcane");
            t.answer_yes(P0, false);
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(t.on_battlefield(c), "declined");
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Raging Poltergeist", &[]);
            assert!(!t.on_battlefield(c));
            assert_eq!(t.hand_size(P0), 1);
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Ethereal Haze", &[]);
            assert!(!yes_no_asked(&t2), "an opponent's Arcane spell");
            assert!(t2.on_battlefield(c));
        }),
    ]);
}

#[test]
fn draw_at_upkeep_end_step_and_combat() {
    cr!("503.1a", "513.1a", "508.1m", "603.2", "121.1");
    cases(&[
        // "At the beginning of your end step, draw a card and blight 1."
        ("Sinister Gnarlbark", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(b)]);
            p0_end(t);
            assert_eq!(t.hand_size(P0), 1);
            assert!(
                !last_offered(t).contains(&obj(theirs)),
                "a creature you control"
            );
            assert_eq!((t.counters(b, "-1/-1"), t.counters(c, "-1/-1")), (1, 0));
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "an opponent's end step");
            assert_eq!(t.counters(b, "-1/-1") + t.counters(c, "-1/-1"), 1);
        }),
        // "At the beginning of your upkeep, target player draws a card and loses 1 life."
        ("Bloodgift Demon", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!(t.life(P1), 20, "an opponent's upkeep");
            t.answer_targets(P0, &[pl(P1)]);
            p0_upkeep(t);
            assert_eq!(
                (t.hand_size(P1), t.life(P1)),
                (2, 19),
                "one drawn in its draw step"
            );
            assert_eq!(t.life(P0), 20);
            let ch = target_choices(t, P0);
            assert_eq!(ch.len(), 1);
            assert!(
                ch[0].contains(&pl(P0)) && ch[0].contains(&pl(P1)),
                "target player"
            );
        }),
        // "At the beginning of each upkeep, you draw a card and you lose 1 life."
        ("Baleful Force", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!((t.hand_size(P0), t.life(P0), t.hand_size(P1)), (1, 19, 0));
            p0_upkeep(t);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18));
        }),
        // "Raid — At the beginning of your end step, if you attacked this turn, you may
        // draw a card. If you do, discard a card."
        ("Marauding Looter", |t, n| {
            let c = t.battlefield(P0, n);
            p0_end(t);
            assert!(!yes_no_asked(t), "didn't attack");
            let mut t2 = TestGame::new(2);
            let c2 = t2.battlefield(P0, n);
            attack_p1(&mut t2, &[c2]);
            let s = spare(&mut t2);
            t2.answer_yes(P0, true);
            t2.answer_choose(P0, &[obj(s)]);
            p0_end(&mut t2);
            assert_eq!(t2.hand_size(P0), 1);
            assert!(t2.in_graveyard(P0, "Grizzly Bears"));
            let mut t3 = TestGame::new(2);
            let c3 = t3.battlefield(P0, n);
            attack_p1(&mut t3, &[c3]);
            let lib = t3.library_size(P0);
            t3.answer_yes(P0, false);
            p0_end(&mut t3);
            assert!(yes_no_asked(&t3));
            assert_eq!(
                (t3.library_size(P0), t3.graveyard_size(P0)),
                (lib, 0),
                "declined"
            );
            let asked = t3.asked().len();
            next_turn(&mut t3);
            p0_end(&mut t3);
            assert!(!yes_no_since(&t3, asked), "attacked in an earlier turn");
            let _ = c;
        }),
        // "At the beginning of your upkeep, draw a card for each Shrine you control."
        ("Honden of Seeing Winds", |t, n| {
            t.battlefield(P0, n);
            t.battlefield(P0, "Go-Shintai of Shared Purpose");
            t.battlefield(P1, n);
            p0_upkeep(t);
            assert_eq!(t.hand_size(P0), 2, "two Shrines you control");
        }),
        // "At the beginning of your upkeep, you draw X cards and lose X life, where X is
        // the number of Zombies you control."
        ("Graveborn Muse", |t, n| {
            t.battlefield(P0, n);
            t.battlefield(P0, "Walking Corpse");
            t.battlefield(P1, "Walking Corpse");
            p0_upkeep(t);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18));
        }),
        // "At the beginning of your end step, if you control no untapped lands, draw a
        // card."
        ("Well of Discovery", |t, n| {
            t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            p0_end(t);
            assert_eq!(t.hand_size(P0), 0, "an untapped land");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let f = t2.battlefield(P0, "Forest");
            t2.g.tap(f);
            t2.battlefield(P1, "Forest");
            p0_end(&mut t2);
            assert_eq!(t2.hand_size(P0), 1);
            t2.advance_to(P1, Step::End);
            t2.resolve_all();
            assert!(tapped(&t2, f), "still tapped in the opponent's turn");
            assert_eq!(t2.hand_size(P0), 1, "an opponent's end step");
        }),
        // "At the beginning of your upkeep, if you have 5 or less life, you gain 3 life
        // and draw a card."
        ("Convalescent Care", |t, n| {
            t.battlefield(P0, n);
            t.g.lose_life(P0, 14);
            p0_upkeep(t);
            assert_eq!((t.life(P0), t.hand_size(P0)), (6, 0), "6 life");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.g.lose_life(P0, 15);
            p0_upkeep(&mut t2);
            assert_eq!((t2.life(P0), t2.hand_size(P0)), (8, 1));
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            t3.g.lose_life(P0, 15);
            p1_upkeep(&mut t3);
            assert_eq!(
                (t3.life(P0), t3.hand_size(P0)),
                (5, 0),
                "an opponent's upkeep"
            );
        }),
        // "At the beginning of each player's upkeep, that player loses 2 life and draws two
        // cards."
        ("Seizan, Perverter of Truth", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!(
                (t.life(P1), t.hand_size(P1), t.life(P0), t.hand_size(P0)),
                (18, 2, 20, 0)
            );
            p0_upkeep(t);
            assert_eq!((t.life(P0), t.hand_size(P0)), (18, 2));
        }),
        // "At the beginning of the upkeep of enchanted creature's controller, that player
        // draws a card."
        ("Super Intelligence", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            p1_upkeep(t);
            assert_eq!(hs(t), (0, 1));
            p0_upkeep(t);
            assert_eq!(t.hand_size(P0), 0, "not your upkeep");
        }),
        // "Whenever one or more Merfolk you control attack a player, draw a card." (Other
        // Merfolk you control get +1/+1.)
        ("Attuma, Atlantean Warlord", |t, n| {
            t.battlefield(P0, n);
            let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(m), (2, 2));
            attack_p1(t, &[b]);
            assert_eq!(t.hand_size(P0), 0, "not a Merfolk");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let m = t2.battlefield(P0, "Merfolk of the Pearl Trident");
            let m2 = t2.battlefield(P0, "Merfolk of the Pearl Trident");
            attack_p1(&mut t2, &[m, m2]);
            assert_eq!(t2.hand_size(P0), 1, "one or more: one card");
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            let m = t3.battlefield(P0, "Merfolk of the Pearl Trident");
            let pw = t3.battlefield(P1, "Ajani Goldmane");
            t3.attack(&[(m, obj(pw))], &[]);
            t3.resolve_all();
            assert_eq!(t3.counters(pw, "loyalty"), 2, "attacked by a 2/2 Merfolk");
            assert_eq!(
                t3.hand_size(P0),
                0,
                "attacking a planeswalker, not a player"
            );
            let mut t4 = TestGame::new(2);
            t4.battlefield(P0, n);
            let x = t4.battlefield(P1, "Merfolk of the Pearl Trident");
            t4.set_step(P1, Step::PrecombatMain);
            t4.attack(&[(x, pl(P0))], &[]);
            t4.resolve_all();
            assert_eq!(t4.hand_size(P0), 0, "an opponent's Merfolk");
        }),
        // "Whenever this creature attacks, you may sacrifice another creature. If you do,
        // draw a card and this creature can't be blocked this turn."
        ("Vampire Gourmand", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let bl = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(b)]);
            t.attack(&[(c, pl(P1))], &[(bl, c)]);
            t.resolve_all();
            assert_eq!(last_offered(t), vec![obj(b)], "another creature");
            assert!(!t.on_battlefield(b));
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.life(P1), 18, "unblockable: the block was refused");
            // Its next attack, declined: it can be blocked again.
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let b2 = t.battlefield(P0, "Grizzly Bears");
            let h = t.hand_size(P0);
            t.answer_yes(P0, false);
            t.attack(&[(c, pl(P1))], &[(bl, c)]);
            t.resolve_all();
            assert!(t.on_battlefield(b2), "declined");
            assert_eq!(t.hand_size(P0), h, "declined");
            assert_eq!(t.life(P1), 18, "blocked: \"this turn\" is over");
            assert!(!t.on_battlefield(c) && !t.on_battlefield(bl), "they traded");
        }),
        // "Whenever this creature becomes blocked, defending player discards all the cards
        // in their hand, then draws that many cards."
        ("Robber Fly", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.hand(P1, "Hill Giant");
            t.hand(P1, "Hill Giant");
            let mine = t.hand(P0, "Grizzly Bears");
            let bl = t.battlefield(P1, "Sunspire Griffin");
            t.attack(&[(c, pl(P1))], &[(bl, c)]);
            t.resolve_all();
            assert!(
                t.in_hand(P0, "Grizzly Bears") && t.zone(mine) == Zone::Hand(P0),
                "defending player only"
            );
            assert_eq!(t.hand_size(P1), 2);
            assert_eq!(t.zone(h), Zone::Graveyard(P1));
            assert!(t.in_graveyard(P1, "Hill Giant"));
        }),
        // "Whenever this creature attacks, if there are three or more creature cards in
        // your graveyard, draw a card."
        ("Gaea's Courser", |t, n| {
            let c = t.battlefield(P0, n);
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Grizzly Bears");
            attack_p1(t, &[c]);
            assert_eq!(t.hand_size(P0), 0, "two creature cards");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            for _ in 0..3 {
                t2.graveyard(P0, "Grizzly Bears");
            }
            attack_p1(&mut t2, &[c]);
            assert_eq!(t2.hand_size(P0), 1);
        }),
        // "Whenever a creature attacks you or a planeswalker you control, you may draw a
        // card."
        ("Isperia, Supreme Judge", |t, n| {
            t.battlefield(P0, n);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            t.attack(&[(a, pl(P0)), (b, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "two triggers, one declined");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let pw = t2.battlefield(P0, "Ajani Goldmane");
            t2.set_step(P1, Step::PrecombatMain);
            let a = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_yes(P0, true);
            t2.attack(&[(a, obj(pw))], &[]);
            t2.resolve_all();
            assert_eq!(t2.counters(pw, "loyalty"), 2);
            assert_eq!(t2.hand_size(P0), 1, "a planeswalker you control");
            let mut t3 = TestGame::new(3);
            t3.battlefield(P0, n);
            t3.set_step(P1, Step::PrecombatMain);
            let a = t3.battlefield(P1, "Grizzly Bears");
            t3.answer_yes(P0, true);
            t3.attack(&[(a, pl(P2))], &[]);
            t3.resolve_all();
            assert_eq!(t3.life(P2), 18);
            assert!(!yes_no_asked(&t3), "a creature attacking another player");
            assert_eq!(t3.hand_size(P0), 0);
        }),
    ]);
}

#[test]
fn draw_rulings() {
    cr!("603.2", "603.10a", "702.33d");
    cases(&[
        ("Rogue Refiner", |t, n| {
            ruling!(
                "Rogue Refiner",
                "If an effect says you get one or more {E}, you get that many energy counters."
            );
            etb(t, P0, n);
            etb(t, P0, n);
            assert_eq!(
                t.g.player(P0).counters.get("energy").copied().unwrap_or(0),
                4
            );
        }),
        ("Citanul Woodreaders", |t, n| {
            ruling!("Citanul Woodreaders", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it.");
            etb(t, P0, n);
            assert_eq!(t.hand_size(P0), 0);
            // Cast and kicked, it draws: the trigger is there to miss.
            let c = pay(t, P0, n);
            t.battlefield(P0, "Forest");
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 2, "cast kicked");
        }),
        ("Steelgaze Griffin", |t, n| {
            ruling!("Steelgaze Griffin", "If an effect instructs you to draw multiple cards, the ability triggers after you draw whichever is the second one for the turn.");
            let c = t.battlefield(P0, n);
            t.g.draw_cards(P0, 3);
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 4), "one trigger");
        }),
        ("Murder of Crows", |t, n| {
            ruling!("Murder of Crows", "If another creature dies at the same time as Murder of Crows, its last ability triggers.");
            t.battlefield(P0, n);
            t.battlefield(P1, "Grizzly Bears");
            let s = t.hand(P0, "Hill Giant");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(s)]);
            cast_resolve(t, P0, "Cleansing Nova", &[]);
            assert!(t.in_graveyard(P0, "Hill Giant"), "looted once");
            assert_eq!(t.hand_size(P0), 1);
        }),
        ("Robber Fly", |t, n| {
            ruling!(
                "Robber Fly",
                "It triggers only once even if blocked by more than one creature."
            );
            let c = t.battlefield(P0, n);
            t.hand(P1, "Hill Giant");
            t.hand(P1, "Hill Giant");
            let a = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Sunspire Griffin");
            t.attack(&[(c, pl(P1))], &[(a, c), (b, c)]);
            t.resolve_all();
            assert_eq!(t.hand_size(P1), 2);
            assert_eq!(t.graveyard_size(P1), 2, "discarded once");
        }),
    ]);
}
