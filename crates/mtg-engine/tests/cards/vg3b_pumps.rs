//! Structure-coverage tests (item `verified-gap-3`, round 2): triggered abilities that change
//! power and toughness until end of turn (often with a keyword) — on entering, on other
//! permanents entering, on spells, in combat, at the beginning of combat and on other
//! events — each alone keeping a round-trip card from being verified. Each case provokes
//! its trigger, checks the change and its keyword, checks that it ends with the turn, and
//! gives every qualifier a near miss, every target restriction a decoy and every "may" a
//! decline.

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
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

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

fn yes_no_asked(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
}

/// Moves past the turn's cleanup step and asserts `id` is back to `pt`.
fn ends(t: &mut TestGame, id: ObjectId, pt: (i32, i32)) {
    next_turn(t);
    assert_eq!(t.pt(id), pt, "until end of turn");
}

/// P1 casts `name` during its own turn (aimed at `targets`); it resolves.
fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) {
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(t, P1, name, targets);
}

fn begin_combat(t: &mut TestGame) {
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
}

/// `p` cycles the card `c` from its hand (paying with lands added for it).
fn cycle(t: &mut TestGame, p: PlayerId, c: ObjectId, lands: &[&str]) {
    for l in lands {
        t.battlefield(p, l);
    }
    super::structure_activated_2::act(t, p, c, "cycling", &[]).expect("cycling");
    t.resolve_all();
}

#[test]
fn pumps_on_entering() {
    cr!("603.2", "603.6a", "611.2a", "514.2");
    cases(&[
        // "This land enters tapped. When this land enters, target creature gets +1/+1 and
        // gains vigilance until end of turn."
        ("Sandstone Bridge", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            let l = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(tapped(t, l), "enters tapped");
            assert_eq!(t.pt(b), (3, 3));
            assert!(kw(t, b, K::Vigilance));
            ends(t, b, (2, 2));
            assert!(!kw(t, b, K::Vigilance));
        }),
        // "When this creature enters, choose one — • Target creature gets +2/+0 until end
        // of turn. • Target creature gets -0/-2 until end of turn."
        ("Tormentor Exarch", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            mode(t, 0);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (4, 2));
            ends(t, b, (2, 2));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Hill Giant");
            mode(&mut t2, 1);
            t2.answer_targets(P0, &[obj(b)]);
            etb(&mut t2, P0, n);
            assert_eq!(t2.pt(b), (3, 1), "-0/-2");
            ends(&mut t2, b, (3, 3));
        }),
        // "When this creature enters, up to one target creature an opponent controls gets
        // -2/-0 until end of turn."
        ("Nebelgast Intruder", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(w)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(mine)), "an opponent controls");
            assert_eq!(t.pt(w), (4, 4));
            ends(t, w, (6, 4));
        }),
        // "When this creature enters, target creature gets +X/+X until end of turn, where
        // X is the number of creature cards in your graveyard."
        ("Gnarlroot Pallbearer", |t, n| {
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Craw Wurm");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (4, 4), "two creature cards in your graveyard");
            ends(t, b, (2, 2));
        }),
        // "When this creature enters, target Vampire you control gets +1/+1 and gains
        // menace until end of turn."
        ("Voracious Vampire", |t, n| {
            let v = t.battlefield(P0, "Voldaren Epicure");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Voldaren Epicure");
            t.answer_targets(P0, &[obj(v)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)) && !offered(t).contains(&obj(theirs)));
            assert_eq!(t.pt(v), (2, 2));
            assert!(kw(t, v, K::Menace));
            ends(t, v, (1, 1));
            assert!(!kw(t, v, K::Menace));
        }),
        // "When this creature enters, another target Knight you control gets +2/+2 and
        // gains trample and haste until end of turn."
        ("Burning-Yard Trainer", |t, n| {
            let k = t.battlefield(P0, "Attended Knight");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Attended Knight");
            t.answer_targets(P0, &[obj(k)]);
            let c = etb(t, P0, n);
            for d in [b, theirs, c] {
                assert!(!offered(t).contains(&obj(d)), "another Knight you control");
            }
            assert_eq!(t.pt(k), (4, 4));
            assert!(kw(t, k, K::Trample) && kw(t, k, K::Haste));
            ends(t, k, (2, 2));
            assert!(!kw(t, k, K::Trample));
        }),
        // "When this creature enters, target Human you control gets +2/+2 until end of
        // turn."
        ("Patagia Tiger", |t, n| {
            let h = t.battlefield(P0, "Elite Vanguard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            t.answer_targets(P0, &[obj(h)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)) && !offered(t).contains(&obj(theirs)));
            assert_eq!(t.pt(h), (4, 3));
            ends(t, h, (2, 1));
        }),
        // "When this creature enters, another target Human you control gets +2/+2 until
        // end of turn."
        ("Intrepid Provisioner", |t, n| {
            let h = t.battlefield(P0, "Elite Vanguard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            t.answer_targets(P0, &[obj(h)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(b)) && !offered(t).contains(&obj(c)));
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(h), (4, 3));
            ends(t, h, (2, 1));
        }),
        // "When this creature enters, target creature gets +2/+2 and gains deathtouch
        // until end of turn."
        ("Rampart Hunter", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (4, 4));
            assert!(kw(t, b, K::Deathtouch));
            ends(t, b, (2, 2));
            assert!(!kw(t, b, K::Deathtouch));
        }),
        // "When this creature enters, another target creature you control gets +1/+1 and
        // gains flying until end of turn."
        ("Imperial Aerosaur", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(theirs)) && !offered(t).contains(&obj(c)));
            assert_eq!(t.pt(b), (3, 3));
            assert!(kw(t, b, K::Flying));
            ends(t, b, (2, 2));
            assert!(!kw(t, b, K::Flying));
        }),
        // "When this creature enters, another target creature or Vehicle you control gets
        // +2/+2 until end of turn."
        ("Fang Guardian", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let v = t.battlefield(P0, "Cryptcaller Chariot");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(theirs)) && !offered(t).contains(&obj(c)));
            assert!(offered(t).contains(&obj(v)), "a Vehicle");
            assert!(!offered(t).contains(&obj(r)), "a creature or Vehicle");
            assert_eq!(t.pt(b), (4, 4));
            ends(t, b, (2, 2));
        }),
        // "When this creature enters, other creatures you control get +0/+1 until end of
        // turn."
        ("Drogskol Shieldmate", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = etb(t, P0, n);
            assert_eq!((t.pt(b), t.pt(theirs), t.pt(c)), ((2, 3), (2, 2), (2, 3)));
            ends(t, b, (2, 2));
        }),
        // "When this creature enters, other Mercenary creatures get +1/+1 until end of
        // turn."
        ("Phyrexian Driver", |t, n| {
            let m = t.battlefield(P0, "Death Charmer");
            let theirs = t.battlefield(P1, "Death Charmer");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = etb(t, P0, n);
            assert_eq!((t.pt(m), t.pt(theirs)), ((3, 3), (3, 3)), "every Mercenary");
            assert_eq!((t.pt(b), t.pt(c)), ((2, 2), (1, 1)), "other; Mercenaries");
            ends(t, m, (2, 2));
        }),
        // "When this creature enters, if you control two or more Gates, target creature an
        // opponent controls gets -2/-2 until end of turn."
        ("Ubul Sar Gatekeepers", |t, n| {
            let b = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Azorius Guildgate");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            t.clear_answers();
            assert_eq!(t.pt(b), (3, 3), "one Gate you control");
            t.battlefield(P0, "Azorius Guildgate");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(mine)), "an opponent controls");
            assert_eq!(t.pt(b), (1, 1));
            ends(t, b, (3, 3));
        }),
        // "Kicker {R}. Trample. When this creature enters, if it was kicked, it gets +1/+1
        // and gains haste until end of turn."
        ("Yavimaya Iconoclast", |t, n| {
            ruling!("Yavimaya Iconoclast", "kicker cost was paid, the spell is");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Mountain");
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            let c = t.named_on_battlefield(n)[0];
            assert_eq!(t.pt(c), (4, 3));
            assert!(kw(t, c, K::Haste));
            ends(t, c, (3, 2));
            let mut t2 = TestGame::new(2);
            cast_resolve(&mut t2, P0, n, &[]);
            let c = t2.named_on_battlefield(n)[0];
            assert_eq!(t2.pt(c), (3, 2), "unkicked");
            assert!(!kw(&t2, c, K::Haste));
        }),
        // "When this artifact enters, target creature gets +2/+2 until end of turn. Untap
        // it."
        ("Guac & Marshmallow Pizza", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(b);
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (4, 4));
            assert!(!tapped(t, b));
            ends(t, b, (2, 2));
        }),
        // "Exploit. When this creature exploits a creature, target creature gets -3/-3
        // until end of turn."
        ("Silumgar Butcher", |t, n| {
            ruling!("Silumgar Butcher", "when the controller of the exploit ability sacrifices a creature as that ability resolves");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(b)]);
            t.answer_targets(P0, &[obj(g)]);
            let c = etb(t, P0, n);
            let o = last_offered(t);
            assert!(
                o.contains(&obj(b)) && o.contains(&obj(c)),
                "a creature: {o:?}"
            );
            assert!(
                !o.contains(&obj(g)) && !o.contains(&obj(mine)),
                "a creature you control"
            );
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!t.on_battlefield(b), "exploited");
            assert_eq!(t.pt(g), (3, 1));
            ends(t, g, (6, 4));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let g = t2.battlefield(P1, "Craw Wurm");
            t2.answer_yes(P0, false);
            t2.answer_targets(P0, &[obj(g)]);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(b));
            assert_eq!(t2.pt(g), (6, 4), "didn't exploit");
        }),
    ]);
}

#[test]
fn pumps_on_permanents_entering() {
    cr!("603.2", "603.6a", "611.2a", "514.2");
    cases(&[
        // "Whenever Beregond or another Human you control enters, creatures you control get
        // +1/+1 and gain vigilance until end of turn."
        ("Beregond of the Guard", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert_eq!((t.pt(b), t.pt(theirs)), ((3, 3), (2, 2)));
            assert!(kw(t, b, K::Vigilance));
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Elite Vanguard");
            assert_eq!(t.pt(b), (3, 3), "not a Human; an opponent's Human");
            etb(t, P0, "Elite Vanguard");
            assert_eq!(t.pt(b), (4, 4));
            ends(t, b, (2, 2));
            assert!(!kw(t, b, K::Vigilance));
        }),
        // "Whenever Nighthawk or another Hero you control enters, target creature gets
        // +1/+1 until end of turn."
        ("Nighthawk, Dark Defender", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (3, 3));
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Black Widow, Intel Expert");
            assert_eq!(t.pt(b), (3, 3), "not a Hero; an opponent's Hero");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, "Black Widow, Intel Expert");
            assert_eq!(t.pt(b), (4, 4));
            ends(t, b, (2, 2));
        }),
        // "Whenever another Knight you control enters, this creature gets +1/+1 and gains
        // vigilance until end of turn."
        ("Zhalfirin Lancer", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P1, "Attended Knight");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.pt(c), (3, 3), "an opponent's Knight; not a Knight");
            etb(t, P0, "Attended Knight");
            assert_eq!(t.pt(c), (4, 4));
            assert!(kw(t, c, K::Vigilance));
            ends(t, c, (3, 3));
            assert!(!kw(t, c, K::Vigilance));
            let mut t2 = TestGame::new(2);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.pt(c), (3, 3), "another Knight: not itself");
        }),
        // "Whenever this creature or another Ally you control enters, you may have Ally
        // creatures you control get +1/+0 until end of turn."
        ("Akoum Battlesinger", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            let c = etb(t, P0, n);
            assert_eq!((t.pt(c), t.pt(b)), ((2, 1), (2, 2)), "Allies only");
            ends(t, c, (1, 1));
            let mut t2 = TestGame::new(2);
            t2.answer_yes(P0, false);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.pt(c), (1, 1), "declined");
            // Another Ally you control entering; an opponent's Ally isn't pumped.
            let mut t3 = TestGame::new(2);
            let c = t3.battlefield(P0, n);
            let theirs = t3.battlefield(P1, "Expedition Envoy");
            etb(&mut t3, P1, "Expedition Envoy");
            assert_eq!(t3.pt(c), (1, 1), "an opponent's Ally entering");
            t3.answer_yes(P0, true);
            let e = etb(&mut t3, P0, "Expedition Envoy");
            assert_eq!(
                (t3.pt(c), t3.pt(e), t3.pt(theirs)),
                ((2, 1), (3, 1), (2, 1))
            );
        }),
        // "Whenever another creature you control enters, that creature gets +3/+3 until
        // end of turn."
        ("Primal Forcemage", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = etb(t, P1, "Grizzly Bears");
            let b = etb(t, P0, "Grizzly Bears");
            assert_eq!((t.pt(b), t.pt(theirs), t.pt(c)), ((5, 5), (2, 2), (2, 2)));
            let c2 = etb(t, P0, n);
            assert_eq!(t.pt(c2), (5, 5), "the first Forcemage pumps it; not itself");
            ends(t, b, (2, 2));
            let mut t2 = TestGame::new(2);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.pt(c), (2, 2), "another creature: not itself");
        }),
        // "Alliance — Whenever another creature you control enters, target creature other
        // than this creature gets +1/+1 and gains trample until end of turn."
        ("Elegant Entourage", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            etb(t, P1, "Grizzly Bears");
            assert_eq!(t.pt(theirs), (2, 2), "an opponent's creature entering");
            t.answer_targets(P0, &[obj(theirs)]);
            etb(t, P0, "Grizzly Bears");
            assert!(!offered(t).contains(&obj(c)), "other than this creature");
            assert_eq!(t.pt(theirs), (3, 3));
            assert!(kw(t, theirs, K::Trample));
            ends(t, theirs, (2, 2));
        }),
        // "Whenever this creature or another Kithkin you control enters, target creature
        // you control gets +1/+1 and gains trample until end of turn."
        ("Thoughtweft Lieutenant", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(b), (3, 3));
            assert!(kw(t, b, K::Trample));
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.pt(b), (3, 3), "not a Kithkin");
            etb(t, P1, "Goldmeadow Stalwart");
            assert_eq!(t.pt(b), (3, 3), "an opponent's Kithkin");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, "Goldmeadow Stalwart");
            assert_eq!(t.pt(b), (4, 4), "another Kithkin");
            ends(t, b, (2, 2));
        }),
        // "Constellation — Whenever this creature or another enchantment you control
        // enters, target creature gets +1/+1 until end of turn."
        ("Oakheart Dryads", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (3, 3));
            etb(t, P1, "Pacifism");
            t.clear_answers();
            assert_eq!(t.pt(b), (3, 3), "an opponent's enchantment");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, "Glorious Anthem");
            assert_eq!(t.pt(b), (5, 5), "+1/+1 and the Anthem's +1/+1");
            next_turn(t);
            assert_eq!(t.pt(b), (3, 3), "until end of turn (the Anthem stays)");
        }),
        // "Whenever an artifact you control enters, this creature gets +2/+0 and gains
        // trample until end of turn."
        ("Salivating Gremlins", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.pt(c), (2, 3), "an opponent's artifact; not an artifact");
            etb(t, P0, "Sol Ring");
            assert_eq!(t.pt(c), (4, 3));
            assert!(kw(t, c, K::Trample));
            ends(t, c, (2, 3));
        }),
        // "Whenever a creature enters, enchanted creature gets +2/+2 until end of turn."
        ("Mantle of Leadership", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let other = t.battlefield(P0, "Grizzly Bears");
            etb(t, P0, "Sol Ring");
            assert_eq!(t.pt(b), (2, 2), "not a creature");
            etb(t, P1, "Grizzly Bears");
            assert_eq!(t.pt(b), (4, 4), "any creature");
            assert_eq!(t.pt(other), (2, 2), "enchanted creature only");
            ends(t, b, (2, 2));
        }),
        // "Landfall — Whenever a land you control enters, you may have target creature get
        // -1/-1 until end of turn."
        ("Caustic Crawler", |t, n| {
            t.battlefield(P0, n);
            let e = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            etb(t, P1, "Swamp");
            assert!(!yes_no_asked(t), "an opponent's land");
            t.answer_targets(P0, &[obj(e)]);
            t.answer_yes(P0, true);
            etb(t, P0, "Swamp");
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(e), (2, 2));
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            etb(t, P0, "Swamp");
            assert_eq!(t.pt(b), (2, 2), "declined");
            ends(t, e, (3, 3));
        }),
        // "Whenever Quickbeam or another Treefolk you control enters, up to two target
        // creatures each get +2/+2 and gain trample until end of turn."
        ("Quickbeam, Upstart Ent", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "creatures");
            assert_eq!((t.pt(a), t.pt(b)), ((4, 4), (4, 4)));
            assert!(kw(t, a, K::Trample) && kw(t, b, K::Trample));
            etb(t, P0, "Grizzly Bears");
            assert_eq!(t.pt(a), (4, 4), "not a Treefolk");
            etb(t, P1, "Oakgnarl Warrior");
            assert_eq!(t.pt(a), (4, 4), "an opponent's Treefolk");
            t.answer_targets(P0, &[obj(a)]);
            etb(t, P0, "Oakgnarl Warrior");
            assert_eq!(t.pt(a), (6, 6), "another Treefolk");
            ends(t, a, (2, 2));
        }),
    ]);
}

#[test]
fn pumps_on_spells() {
    cr!("601.2i", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever a player casts a green spell, you may pay {1}. If you do, target
        // creature gets +1/+1 until end of turn."
        ("Nurturer Initiate", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P0, "Wastes");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert!(!yes_no_asked(t), "not a green spell");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            p1_casts(t, "Grizzly Bears", &[]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (3, 3), "any player's green spell");
            assert!(tapped(t, w), "paid {{1}}");
            let w2 = t.battlefield(P0, "Wastes");
            let asked = t.asked().len();
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            p1_casts(t, "Grizzly Bears", &[]);
            assert!(
                t.asked()[asked..]
                    .iter()
                    .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. })),
                "able to pay"
            );
            assert_eq!(t.pt(b), (3, 3), "declined");
            assert!(!tapped(t, w2), "declined");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "Whenever you cast an artifact spell, you may have target creature get +2/+0 and
        // gain deathtouch until end of turn."
        ("Painsmith", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(!yes_no_asked(t), "not an artifact spell");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Sol Ring", &[]);
            assert_eq!(t.pt(b), (4, 2));
            assert!(kw(t, b, K::Deathtouch));
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, "Sol Ring", &[]);
            assert_eq!(t.pt(b), (4, 2), "declined");
            let r = t.named_on_battlefield("Sol Ring")[0];
            assert!(!offered(t).contains(&obj(r)), "a creature");
            ends(t, b, (2, 2));
            assert!(!kw(t, b, K::Deathtouch));
            p1_casts(t, "Sol Ring", &[]);
            assert!(
                target_choices(t, P0).len() == 2,
                "an opponent's artifact spell"
            );
        }),
        // "Repartee — Whenever you cast an instant or sorcery spell that targets a
        // creature, this creature gets +1/+1 until end of turn."
        ("Rehearsed Debater", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(t.pt(c), (3, 3), "targets a player");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(b)]);
            assert_eq!(t.pt(c), (4, 4));
            ends(t, c, (3, 3));
            t.advance_to(P0, Step::PrecombatMain);
            let x = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, "Pacifism", &[obj(x)]);
            assert_eq!(t.pt(c), (3, 3), "an Aura spell targeting a creature");
            cast_resolve(t, P0, "Flame Slash", &[obj(x)]);
            assert_eq!(t.pt(c), (4, 4), "a sorcery targeting a creature");
            ends(t, c, (3, 3));
            let y = t.battlefield(P1, "Hill Giant");
            p1_casts(t, "Lightning Bolt", &[obj(y)]);
            assert_eq!(t.pt(c), (3, 3), "an opponent's instant");
        }),
        // "Whenever you cast a Spirit or Arcane spell, each other creature you control
        // gets +1/+1 and gains trample until end of turn."
        ("Kodama of the South Tree", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(b), (2, 2), "not a Spirit or Arcane spell");
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert_eq!((t.pt(b), t.pt(theirs), t.pt(c)), ((3, 3), (2, 2), (4, 4)));
            assert!(kw(t, b, K::Trample));
            cast_resolve(t, P0, "Raging Poltergeist", &[]);
            assert_eq!(t.pt(b), (4, 4), "a Spirit spell");
            ends(t, b, (2, 2));
            p1_casts(t, "Raging Poltergeist", &[]);
            assert_eq!(t.pt(b), (2, 2), "an opponent's Spirit spell");
        }),
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, creatures you
        // control get +1/+1 until end of turn."
        ("Leonin Lightscribe", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(c), (2, 2), "a creature spell");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!((t.pt(c), t.pt(theirs)), ((3, 3), (2, 2)));
            p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(t.pt(theirs), (2, 2), "an opponent's spell");
            assert_eq!(t.pt(c), (3, 3), "an opponent's spell");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.pt(c), (2, 2), "until end of turn");
            // Casting Twincast and copying the Bolt: three triggers.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let bolt = pay(&mut t2, P0, "Lightning Bolt");
            let s = t2.cast(P0, bolt).target(pl(P1)).go();
            let tw = pay(&mut t2, P0, "Twincast");
            t2.cast(P0, tw).target(obj(s)).go();
            t2.resolve_all();
            assert_eq!(t2.life(P1), 14, "the Bolt and its copy");
            assert_eq!(t2.pt(c), (5, 5), "cast, cast, copy");
        }),
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, target
        // creature gets +1/+0 until end of turn."
        ("Silverquill Apprentice", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(b), (2, 2), "a creature spell");
            let bolt = pay(t, P0, "Lightning Bolt");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[obj(b)]);
            t.cast(P0, bolt).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            assert_eq!(t.pt(b), (3, 2));
            ends(t, b, (2, 2));
            p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(target_choices(t, P0).len(), 2, "an opponent's spell");
            // Twincast copying the Bolt: three triggers.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let r = t2.battlefield(P0, "Sol Ring");
            let bolt = pay(&mut t2, P0, "Lightning Bolt");
            t2.answer_targets(P0, &[pl(P1)]);
            t2.answer_targets(P0, &[obj(b)]);
            let s = t2.cast(P0, bolt).go();
            t2.resolve();
            let tw = pay(&mut t2, P0, "Twincast");
            t2.answer_targets(P0, &[obj(s)]);
            t2.answer_targets(P0, &[obj(b)]);
            t2.cast(P0, tw).go();
            t2.answer_targets(P0, &[obj(b)]);
            t2.resolve_all();
            assert!(!offered(&t2).contains(&obj(r)), "a creature");
            assert_eq!(t2.life(P1), 14);
            assert_eq!(t2.pt(b), (5, 2), "cast, cast, copy");
        }),
        // "Flurry — Whenever you cast your second spell each turn, this creature gets
        // +1/+1 until end of turn."
        ("Jeskai Devotee", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(c), (2, 2), "the first spell");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(c), (3, 3));
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(c), (3, 3), "the third spell");
            ends(t, c, (2, 2));
            // In the next turn (an opponent's), your second spell again.
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(t.pt(c), (2, 2), "the next turn's first spell");
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(t.pt(c), (3, 3), "the next turn's second spell");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Grizzly Bears", &[]);
            cast_resolve(&mut t2, P1, "Grizzly Bears", &[]);
            assert_eq!(t2.pt(c), (2, 2), "an opponent's second spell");
        }),
        // "Whenever you cast a spell with mana value 4 or greater, this creature gets +2/+0
        // and gains vigilance until end of turn."
        ("Kulrath Mystic", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.pt(c), (2, 4), "mana value 2");
            cast_resolve(t, P0, "Hill Giant", &[]);
            assert_eq!(t.pt(c), (4, 4), "mana value 4");
            assert!(kw(t, c, K::Vigilance));
            ends(t, c, (2, 4));
            assert!(!kw(t, c, K::Vigilance));
            p1_casts(t, "Hill Giant", &[]);
            assert_eq!(t.pt(c), (2, 4), "an opponent's spell");
        }),
        // "Whenever you cast a spell during an opponent's turn, you may have target
        // creature get -1/-1 until end of turn."
        ("Dreamspoiler Witches", |t, n| {
            t.battlefield(P0, n);
            let e = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(!yes_no_asked(t), "your own turn");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Ethereal Haze", &[]);
            assert!(!yes_no_asked(t), "an opponent's spell");
            t.answer_targets(P0, &[obj(e)]);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(e), (2, 2));
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert_eq!(t.pt(b), (2, 2), "declined");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.pt(e), (3, 3), "until end of turn");
        }),
    ]);
}

#[test]
fn pumps_in_combat() {
    cr!("508.1m", "509.1h", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever this creature attacks, other attacking creatures get +1/+1 until end
        // of turn."
        ("Jelenn Sphinx", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c, a]);
            assert_eq!((t.pt(a), t.pt(home), t.pt(c)), ((3, 3), (2, 2), (1, 5)));
            assert_eq!(t.life(P1), 16);
            ends(t, a, (2, 2));
        }),
        // "Whenever this creature blocks or becomes blocked, it gets -1/-1 until end of
        // turn."
        ("Goblin Elite Infantry", |t, n| {
            let c = t.battlefield(P0, n);
            let o = t.battlefield(P1, "Ornithopter");
            t.attack(&[(c, pl(P1))], &[(o, c)]);
            t.resolve_all();
            assert_eq!(t.pt(c), (1, 1), "became blocked");
            ends(t, c, (2, 2));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            let o = t2.battlefield(P1, "Phyrexian Walker");
            t2.attack(&[(o, pl(P0))], &[(c, o)]);
            t2.resolve_all();
            assert_eq!(t2.pt(c), (1, 1), "blocks");
            let mut t3 = TestGame::new(2);
            let c = t3.battlefield(P0, n);
            attack_p1(&mut t3, &[c]);
            assert_eq!(t3.pt(c), (2, 2), "unblocked");
        }),
        // "Whenever this creature attacks, you may sacrifice another creature or artifact.
        // If you do, this creature gets +2/+0 until end of turn."
        ("Comet Crawler", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Forest");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(r)]);
            attack_p1(t, &[c]);
            let o = last_offered(t);
            assert!(o.contains(&obj(b)), "a creature");
            assert!(
                !o.contains(&obj(c)) && !o.contains(&obj(f)),
                "another creature or artifact"
            );
            assert!(!t.on_battlefield(r));
            assert_eq!(t.pt(c), (4, 3));
            assert_eq!((t.life(P0), t.life(P1)), (24, 16), "lifelink");
            ends(t, c, (2, 3));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let r = t2.battlefield(P0, "Sol Ring");
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[c]);
            assert!(t2.on_battlefield(r));
            assert_eq!(t2.pt(c), (2, 3), "declined");
        }),
        // "Whenever you attack, target attacking Goblin you control gets +1/+0 until end
        // of turn."
        ("Boggart Prankster", |t, n| {
            t.battlefield(P0, n);
            let g = t.battlefield(P0, "Swab Goblin");
            let home = t.battlefield(P0, "Swab Goblin");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(g)]);
            attack_p1(t, &[g, b]);
            assert!(!offered(t).contains(&obj(home)), "attacking");
            assert!(!offered(t).contains(&obj(b)), "a Goblin");
            assert_eq!(t.pt(g), (3, 2));
            ends(t, g, (2, 2));
            t.set_step(P1, Step::PrecombatMain);
            let x = t.battlefield(P1, "Swab Goblin");
            t.attack(&[(x, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent attacked");
            assert_eq!(t.pt(x), (2, 2));
        }),
        // "Whenever you attack, target creature you control gets +1/+0 and gains menace
        // until end of turn."
        ("Battlesong Berserker", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[b]);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(b), (3, 2));
            assert!(kw(t, b, K::Menace));
            ends(t, b, (2, 2));
            assert!(!kw(t, b, K::Menace));
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(theirs, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent attacked");
            assert!(!kw(t, b, K::Menace) && !kw(t, theirs, K::Menace));
        }),
        // "Whenever this creature attacks, target creature you control without flying gets
        // +1/+1 until end of turn."
        ("Seedpod Squire", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Ornithopter");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(o)) && !offered(t).contains(&obj(c)));
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(b), (3, 3));
            ends(t, b, (2, 2));
        }),
        // "Whenever this creature attacks, it gets +1/+0 until end of turn for each other
        // attacking creature."
        ("Rampaging Classmate", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c, a, b]);
            assert_eq!(t.pt(c), (5, 2), "two other attackers");
            ends(t, c, (3, 2));
        }),
        // "Whenever this creature blocks a creature with flying, this creature gets +0/+2
        // until end of turn."
        ("Woolly Spider", |t, n| {
            let c = t.battlefield(P0, n);
            t.set_step(P1, Step::PrecombatMain);
            let f = t.battlefield(P1, "Birds of Paradise");
            t.attack(&[(f, pl(P0))], &[(c, f)]);
            t.resolve_all();
            assert_eq!(t.pt(c), (2, 5));
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.pt(c), (2, 3), "until end of turn");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            let e = t2.battlefield(P1, "Llanowar Elves");
            t2.attack(&[(e, pl(P0))], &[(c, e)]);
            t2.resolve_all();
            assert_eq!(t2.pt(c), (2, 3), "without flying");
        }),
        // "Whenever this creature becomes blocked, it gets +3/+0 and gains trample until
        // end of turn."
        ("Dwarven Berserker", |t, n| {
            let c = t.battlefield(P0, n);
            let o = t.battlefield(P1, "Ornithopter");
            t.attack(&[(c, pl(P1))], &[(o, c)]);
            t.resolve_all();
            assert!(!t.on_battlefield(o));
            assert_eq!(t.pt(c), (4, 1));
            assert!(kw(t, c, K::Trample));
            assert_eq!(t.life(P1), 18, "2 tramples over");
            ends(t, c, (1, 1));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            attack_p1(&mut t2, &[c]);
            assert_eq!(t2.pt(c), (1, 1), "unblocked");
        }),
        // "Whenever this creature blocks, it gets +1/+0 and gains first strike until end
        // of turn."
        ("Root Spider", |t, n| {
            let c = t.battlefield(P0, n);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Hill Giant");
            t.attack(&[(a, pl(P0))], &[(c, a)]);
            t.resolve_all();
            assert!(!t.on_battlefield(a), "3 first-strike damage");
            assert!(t.on_battlefield(c));
            assert_eq!(t.pt(c), (3, 2));
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.pt(c), (2, 2), "until end of turn");
            assert!(!kw(t, c, K::FirstStrike));
        }),
        // "Whenever this creature attacks, it gets +1/+1 until end of turn for each Forest
        // you control."
        ("Timbermaw Larva", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 2);
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Forest");
            attack_p1(t, &[c]);
            assert_eq!(t.pt(c), (4, 4));
            ends(t, c, (2, 2));
        }),
        // "Whenever another creature you control attacks, it gets +0/+1 until end of turn."
        ("Glory Bearers", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c, a]);
            assert_eq!((t.pt(a), t.pt(home), t.pt(c)), ((2, 3), (2, 2), (3, 4)));
            ends(t, a, (2, 2));
            t.advance_to(P1, Step::PrecombatMain);
            let x = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(x, pl(P0))], &[]);
            assert_eq!(t.pt(x), (2, 2), "an opponent's creature attacking");
            t.resolve_all();
        }),
        // "Whenever this creature attacks, Human creatures you control get +1/+0 until end
        // of turn."
        ("Riot Ringleader", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.battlefield(P0, "Elite Vanguard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            attack_p1(t, &[c]);
            assert_eq!((t.pt(c), t.pt(h)), ((3, 2), (3, 1)));
            assert_eq!((t.pt(b), t.pt(theirs)), ((2, 2), (2, 1)));
            ends(t, h, (2, 1));
        }),
        // "Whenever this creature attacks, it gets +1/+1 until end of turn for each other
        // creature you control."
        ("Eagle of the Great Shelf", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            attack_p1(t, &[c]);
            assert_eq!(t.pt(c), (4, 7));
            ends(t, c, (2, 5));
        }),
        // "Whenever this creature attacks, if you control no untapped lands, it gets +3/+0
        // until end of turn."
        ("Keldon Berserker", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Mountain");
            t.g.tap(f);
            t.battlefield(P1, "Mountain");
            attack_p1(t, &[c]);
            assert_eq!(t.pt(c), (5, 3));
            ends(t, c, (2, 3));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.battlefield(P0, "Mountain");
            attack_p1(&mut t2, &[c]);
            assert_eq!(t2.pt(c), (2, 3), "an untapped land");
        }),
        // "Whenever this creature attacks, it gets +1/+1 until end of turn for each land
        // you control."
        ("Rampaging Brontodon", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 3);
            t.battlefield(P1, "Forest");
            attack_p1(t, &[c]);
            assert_eq!(t.pt(c), (10, 10));
            ends(t, c, (7, 7));
        }),
        // "Whenever you attack, target attacking creature gets +1/+0 and gains first strike
        // until end of turn."
        ("Most Valuable Slayer", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(a)]);
            attack_p1(t, &[a]);
            assert!(!offered(t).contains(&obj(home)), "attacking");
            assert_eq!(t.pt(a), (3, 2));
            assert!(kw(t, a, K::FirstStrike));
            ends(t, a, (2, 2));
            assert!(!kw(t, a, K::FirstStrike));
            t.set_step(P1, Step::PrecombatMain);
            let x = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(x, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent attacked");
        }),
        // "Whenever a creature you control attacks alone, it gets +1/+1 until end of turn.
        // Tap up to one target creature defending player controls."
        ("Strategic Intervention", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Llanowar Elves");
            t.answer_targets(P0, &[obj(theirs)]);
            attack_p1(t, &[a]);
            assert!(
                !offered(t).contains(&obj(mine)),
                "defending player controls"
            );
            assert_eq!(t.pt(a), (3, 3));
            assert!(tapped(t, theirs));
            ends(t, a, (2, 2));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let a = t2.battlefield(P0, "Grizzly Bears");
            let b = t2.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t2, &[a, b]);
            assert_eq!(t2.pt(a), (2, 2), "not alone");
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            t3.set_step(P1, Step::PrecombatMain);
            let x = t3.battlefield(P1, "Grizzly Bears");
            t3.attack(&[(x, pl(P0))], &[]);
            assert_eq!(t3.pt(x), (2, 2), "an opponent's creature attacking alone");
            t3.resolve_all();
            assert!(target_choices(&t3, P0).is_empty());
        }),
        // "Whenever this creature attacks, other attacking creatures you control with
        // flying get +2/+2 until end of turn."
        ("Steel-Plume Marshal", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Ornithopter");
            let b = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Ornithopter");
            attack_p1(t, &[c, f, b]);
            assert_eq!(
                (t.pt(f), t.pt(b), t.pt(home), t.pt(c)),
                ((2, 4), (2, 2), (0, 2), (3, 3))
            );
            ends(t, f, (0, 2));
        }),
    ]);
}

#[test]
fn pumps_at_beginning_of_combat_and_other_events() {
    cr!("603.2b", "611.2a", "514.2");
    cases(&[
        // "At the beginning of combat on your turn, target artifact creature you control
        // gets +2/+0 until end of turn."
        ("Weldfast Engineer", |t, n| {
            t.battlefield(P0, n);
            let o = t.battlefield(P0, "Ornithopter");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Ornithopter");
            t.answer_targets(P0, &[obj(o)]);
            begin_combat(t);
            assert!(!offered(t).contains(&obj(b)) && !offered(t).contains(&obj(theirs)));
            assert_eq!(t.pt(o), (2, 2));
            ends(t, o, (0, 2));
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent's turn");
            assert_eq!(t.pt(o), (0, 2));
        }),
        // "At the beginning of combat on your turn, target creature you control gets +1/+0
        // and gains first strike until end of turn."
        ("Molecular Modifier", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            begin_combat(t);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!(t.pt(b), (3, 2));
            assert!(kw(t, b, K::FirstStrike));
            ends(t, b, (2, 2));
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(t.pt(b), (2, 2), "an opponent's combat");
            assert_eq!(target_choices(t, P0).len(), 1, "no trigger");
        }),
        // "At the beginning of combat on your turn, up to two target creatures you control
        // each get +1/+0 until end of turn."
        ("Markov Waltzer", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            begin_combat(t);
            assert!(!offered(t).contains(&obj(theirs)));
            assert_eq!((t.pt(a), t.pt(b)), ((3, 2), (3, 2)));
            ends(t, a, (2, 2));
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent's turn");
        }),
        // "At the beginning of combat on your turn, target creature you control with power
        // 2 or less gets +1/+0 and gains deathtouch until end of turn."
        ("Slimy Dualleech", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            begin_combat(t);
            assert!(!offered(t).contains(&obj(w)), "power 2 or less");
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(b), (3, 2));
            assert!(kw(t, b, K::Deathtouch));
            ends(t, b, (2, 2));
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent's turn");
        }),
        // "At the beginning of combat on your turn, target Spider you control gets +2/+2
        // until end of turn."
        ("Ezekiel Sims, Spider-Totem", |t, n| {
            let c = t.battlefield(P0, n);
            let s = t.battlefield(P0, "Woolly Spider");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Woolly Spider");
            t.answer_targets(P0, &[obj(s)]);
            begin_combat(t);
            assert!(!offered(t).contains(&obj(b)), "a Spider");
            assert!(offered(t).contains(&obj(c)), "it is a Spider itself");
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(s), (4, 5));
            ends(t, s, (2, 3));
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent's turn");
        }),
        // "At the beginning of combat on your turn, you may have target Vampire get +2/+0
        // until end of turn."
        ("Anointed Deacon", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(c)]);
            t.answer_yes(P0, true);
            begin_combat(t);
            assert!(!offered(t).contains(&obj(b)), "a Vampire");
            assert_eq!(t.pt(c), (5, 3));
            ends(t, c, (3, 3));
            t.advance_to(P1, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent's turn");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_targets(P0, &[obj(c)]);
            t2.answer_yes(P0, false);
            begin_combat(&mut t2);
            assert_eq!(t2.pt(c), (3, 3), "declined");
        }),
        // "Inspired — Whenever this creature becomes untapped, target creature an opponent
        // controls gets -3/-0 until end of turn."
        ("Deepwater Hypnotist", |t, n| {
            ruling!(
                "Deepwater Hypnotist",
                "Inspired abilities trigger no matter how the creature becomes untapped"
            );
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            t.answer_targets(P0, &[obj(w)]);
            t.g.untap(c);
            t.resolve_all();
            assert!(!offered(t).contains(&obj(mine)), "an opponent controls");
            assert_eq!(t.pt(w), (3, 4));
            ends(t, w, (6, 4));
        }),
        // "Whenever this creature becomes tapped, target creature an opponent controls gets
        // -3/-0 until end of turn."
        ("Wanderwine Distracter", |t, n| {
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(w)]);
            t.g.tap(c);
            t.resolve_all();
            assert!(!offered(t).contains(&obj(mine)), "an opponent controls");
            assert_eq!(t.pt(w), (3, 4));
            ends(t, w, (6, 4));
        }),
        // "Whenever a Cleric creature you control becomes the target of a spell or ability,
        // it gets +0/+2 until end of turn."
        ("Daru Spiritualist", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Keepers of the Faith");
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            assert_eq!(t.pt(b), (5, 5), "not a Cleric");
            cast_resolve(t, P0, "Giant Growth", &[obj(theirs)]);
            assert_eq!(t.pt(theirs), (5, 6), "an opponent's Cleric");
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(t.pt(c), (4, 6));
            ends(t, c, (1, 1));
            t.set_step(P1, Step::PrecombatMain);
            let s = t.battlefield(P1, "Prodigal Sorcerer");
            t.activate(P1, s, 0, &[obj(c)]).expect("Prodigal Sorcerer");
            t.resolve_all();
            assert!(
                t.on_battlefield(c),
                "an ability: +0/+2 first, then 1 damage"
            );
            assert_eq!((t.pt(c), damage(t, c)), ((1, 3), 1));
        }),
        // "When you cycle this card, Elf creatures get +2/+2 until end of turn."
        ("Gempalm Strider", |t, n| {
            let e = t.battlefield(P0, "Llanowar Elves");
            let theirs = t.battlefield(P1, "Llanowar Elves");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.hand(P0, n);
            cycle(t, P0, c, &["Forest", "Forest", "Wastes", "Wastes"]);
            assert_eq!((t.pt(e), t.pt(theirs), t.pt(b)), ((3, 3), (3, 3), (2, 2)));
            assert_eq!(t.hand_size(P0), 1);
            ends(t, e, (1, 1));
        }),
        // "When you cycle this card, Soldier creatures get +1/+1 and gain first strike
        // until end of turn."
        ("Gempalm Avenger", |t, n| {
            let s = t.battlefield(P0, "Elite Vanguard");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.hand(P0, n);
            cycle(t, P0, c, &["Plains", "Wastes", "Wastes"]);
            assert_eq!((t.pt(s), t.pt(theirs), t.pt(b)), ((3, 2), (3, 2), (2, 2)));
            assert!(kw(t, s, K::FirstStrike) && !kw(t, b, K::FirstStrike));
            ends(t, s, (2, 1));
            assert!(!kw(t, s, K::FirstStrike));
        }),
    ]);
}
