//! Structure-coverage tests (item `verified-gap-3`, round 2): static abilities that change
//! power and toughness (often with a keyword) — conditional self-pumps, lords, Auras and
//! Equipment, counts — each alone keeping a round-trip card from being verified. Each case
//! checks the affected objects with the condition true and false, and a decoy for every
//! qualifier ("you control", "other", a creature type, "attacking", "during your turn").

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

/// Power and toughness after recomputing characteristics.
fn p(t: &mut TestGame, id: ObjectId) -> (i32, i32) {
    t.g.recompute();
    t.pt(id)
}

fn kw(t: &mut TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.g.recompute();
    t.obj_now(id).has_keyword(k)
}

/// Attaches the Equipment or Aura `e` to `to`.
fn attach(t: &mut TestGame, e: ObjectId, to: ObjectId) {
    assert!(t.g.attach(e, obj(to)));
    t.g.recompute();
}

/// Puts `name` (an Equipment or Aura) onto P0's battlefield attached to `to`.
fn on(t: &mut TestGame, name: &str, to: ObjectId) -> ObjectId {
    let e = t.battlefield(P0, name);
    attach(t, e, to);
    e
}

fn gy_n(t: &mut TestGame, p: PlayerId, name: &str, n: usize) {
    for _ in 0..n {
        t.graveyard(p, name);
    }
}

fn hand_n(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.hand(p, "Grizzly Bears");
    }
}

/// P0 declares `attackers` attacking P1; stops in the declare attackers step.
fn declared(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

#[test]
fn static_pumps_conditional_self() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "As long as you control seven or more lands, this creature gets +3/+0."
        ("Scorpion Sentinel", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Island", 6);
            t.lands(P1, "Island", 7);
            assert_eq!(p(t, c), (1, 4), "six lands you control");
            t.battlefield(P0, "Island");
            assert_eq!(p(t, c), (4, 4));
        }),
        // "As long as you control an artifact, this creature gets +2/+0 and has flying."
        ("Aerial Engineer", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sol Ring");
            assert_eq!(p(t, c), (2, 4), "an opponent's artifact");
            assert!(!kw(t, c, K::Flying));
            t.battlefield(P0, "Sol Ring");
            assert_eq!(p(t, c), (4, 4));
            assert!(kw(t, c, K::Flying));
        }),
        // "As long as you control another multicolored permanent, this creature gets
        // +1/+1 and has haste."
        ("Jund Hackblade", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "General Ferrous Rokiric");
            t.battlefield(P0, "Grizzly Bears");
            assert_eq!(p(t, c), (2, 1), "itself; an opponent's; monocolored");
            assert!(!kw(t, c, K::Haste));
            t.battlefield(P0, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (3, 2));
            assert!(kw(t, c, K::Haste));
        }),
        // "As long as you control another multicolored permanent, this creature gets
        // +1/+1 and has first strike."
        ("Bant Sureblade", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (2, 1));
            t.battlefield(P0, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (3, 2));
            assert!(kw(t, c, K::FirstStrike));
        }),
        // "As long as you control another multicolored permanent, this creature gets
        // +1/+1 and has shroud."
        ("Naya Hushblade", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (2, 1));
            assert!(!kw(t, c, K::Shroud));
            t.battlefield(P0, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (3, 2));
            assert!(kw(t, c, K::Shroud));
        }),
        // "As long as you control another multicolored permanent, this creature gets
        // +1/+1 and has flying."
        ("Esper Stormblade", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (2, 1));
            t.battlefield(P0, "General Ferrous Rokiric");
            assert_eq!(p(t, c), (3, 2));
            assert!(kw(t, c, K::Flying));
        }),
        // "This creature gets -1/-1 for each other creature on the battlefield."
        ("Mogg Squad", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(p(t, c), (3, 3));
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            assert_eq!(p(t, c), (1, 1), "two other creatures, any controller");
        }),
        // "As long as this creature is enchanted, it gets +2/+2 and has flying, first
        // strike, and trample."
        ("Thran Golem", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(p(t, c), (3, 3));
            on(t, "Pacifism", c);
            assert_eq!(p(t, c), (5, 5));
            for k in [K::Flying, K::FirstStrike, K::Trample] {
                assert!(kw(t, c, k));
            }
        }),
        // "As long as you have more cards in hand than each opponent, this creature gets
        // +3/+3."
        ("Okina Nightwatch", |t, n| {
            let c = t.battlefield(P0, n);
            hand_n(t, P0, 2);
            hand_n(t, P1, 2);
            assert_eq!(p(t, c), (4, 3), "the same number");
            hand_n(t, P0, 1);
            assert_eq!(p(t, c), (7, 6));
            // Two opponents: more than one of them isn't enough.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            hand_n(t, P0, 2);
            hand_n(t, P1, 1);
            hand_n(t, P2, 3);
            assert_eq!(p(t, c), (4, 3), "not more than each opponent");
            hand_n(t, P0, 2);
            assert_eq!(p(t, c), (7, 6));
        }),
        // "This creature gets +2/+1 as long as an opponent has 10 or less life."
        ("Ruthless Cullblade", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.lose_life(P0, 15);
            t.g.lose_life(P1, 9);
            assert_eq!(p(t, c), (2, 1), "an opponent at 11; you at 5");
            t.g.lose_life(P1, 1);
            assert_eq!(p(t, c), (4, 2), "at 10");
        }),
        // "As long as you control a token, this creature gets +2/+0 and has trample."
        ("Druid of the Spade", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P1, "Attended Knight");
            assert_eq!(p(t, c), (2, 3), "an opponent's token");
            etb(t, P0, "Attended Knight");
            assert_eq!(p(t, c), (4, 3));
            assert!(kw(t, c, K::Trample));
        }),
        // "Delirium — This creature gets +2/+2 as long as there are four or more card types
        // among cards in your graveyard."
        ("Gnarlwood Dryad", |t, n| {
            let c = t.battlefield(P0, n);
            for x in ["Grizzly Bears", "Forest", "Lightning Bolt"] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Sol Ring");
            assert_eq!(p(t, c), (1, 1), "three card types in your graveyard");
            t.graveyard(P0, "Sol Ring");
            assert_eq!(p(t, c), (3, 3));
        }),
        // "This creature gets +1/+2 as long as an opponent controls a nonbasic land."
        ("Skyshroud Elite", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Forest");
            assert_eq!(p(t, c), (1, 1), "your nonbasic land; an opponent's basic");
            t.battlefield(P1, "Azorius Guildgate");
            assert_eq!(p(t, c), (2, 3));
        }),
        // "As long as you have seven or more cards in hand, this creature gets +2/+1 and
        // has first strike."
        ("Akki Underling", |t, n| {
            let c = t.battlefield(P0, n);
            hand_n(t, P0, 6);
            hand_n(t, P1, 7);
            assert_eq!(p(t, c), (2, 1));
            hand_n(t, P0, 1);
            assert_eq!(p(t, c), (4, 2));
            assert!(kw(t, c, K::FirstStrike));
        }),
        // "As long as you control an artifact, this creature gets +2/+0 and has trample."
        ("Scrapyard Mongrel", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sol Ring");
            assert_eq!(p(t, c), (3, 3));
            t.battlefield(P0, "Sol Ring");
            assert_eq!(p(t, c), (5, 3));
            assert!(kw(t, c, K::Trample));
        }),
        // "As long as this creature is equipped, it gets +1/+1 and has vigilance."
        ("Leonin Den-Guard", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Bonesplitter");
            assert_eq!(p(t, c), (1, 3));
            let b = t.named_on_battlefield("Bonesplitter")[0];
            attach(t, b, c);
            assert_eq!(p(t, c), (4, 4), "+2/+0 and +1/+1");
            assert!(kw(t, c, K::Vigilance));
        }),
        // "Metalcraft — As long as you control three or more artifacts, this creature gets
        // +4/+4 and has trample."
        ("Ezuri's Brigade", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Sol Ring", 2);
            t.battlefield(P1, "Sol Ring");
            assert_eq!(p(t, c), (4, 4), "two artifacts you control");
            t.battlefield(P0, "Sol Ring");
            assert_eq!(p(t, c), (8, 8));
            assert!(kw(t, c, K::Trample));
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature gets +1/+1 and has protection from black."
        ("Mystic Familiar", |t, n| {
            let c = t.battlefield(P0, n);
            gy_n(t, P0, "Grizzly Bears", 6);
            gy_n(t, P1, "Grizzly Bears", 7);
            assert_eq!(p(t, c), (1, 2));
            assert!(!kw(t, c, K::Protection));
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(p(t, c), (2, 3));
            assert!(kw(t, c, K::Protection));
            let k = t.battlefield(P1, "Bellowing Fiend");
            let g = t.battlefield(P1, "Sunspire Griffin");
            declared(t, &[c]);
            assert!(
                !t.g.can_block(k, c),
                "protection from black: no black blocker"
            );
            assert!(t.g.can_block(g, c), "a white blocker");
        }),
        // "This creature gets +3/+2 as long as there are four or more creature cards in
        // your graveyard."
        ("Reclusive Taxidermist", |t, n| {
            let c = t.battlefield(P0, n);
            gy_n(t, P0, "Grizzly Bears", 3);
            t.graveyard(P0, "Forest");
            gy_n(t, P1, "Grizzly Bears", 4);
            assert_eq!(p(t, c), (1, 2));
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(p(t, c), (4, 4));
        }),
        // "This creature gets +2/+0 as long as it isn't attacking or blocking."
        ("Intrepid Ace", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(p(t, c), (4, 1));
            declared(t, &[c]);
            assert_eq!(p(t, c), (2, 1), "attacking");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let x = t2.battlefield(P1, "Hill Giant");
            t2.set_step(P1, Step::PrecombatMain);
            declare(&mut t2, &[(x, pl(P0))]);
            block(&mut t2, P0, &[(c, x)]);
            t2.advance_to(P1, Step::DeclareBlockers);
            assert_eq!(p(&mut t2, c), (2, 1), "blocking");
        }),
        // "This creature gets -2/-2 as long as white is the most common color among all
        // permanents or is tied for most common."
        ("Ruham Djinn", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(p(t, c), (3, 3), "white is the most common");
            t.battlefield(P1, "Grizzly Bears");
            assert_eq!(p(t, c), (3, 3), "tied");
            t.battlefield(P1, "Grizzly Bears");
            assert_eq!(p(t, c), (5, 5), "green is");
        }),
        // "As long as you control a Griffin creature, this creature gets +3/+3 and has
        // flying."
        ("Griffin Rider", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Sunspire Griffin");
            assert_eq!(p(t, c), (1, 1), "an opponent's Griffin");
            t.battlefield(P0, "Sunspire Griffin");
            assert_eq!(p(t, c), (4, 4));
            assert!(kw(t, c, K::Flying));
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // creature gets +1/+1 and has first strike."
        ("Battlewise Aven", |t, n| {
            let c = t.battlefield(P0, n);
            gy_n(t, P1, "Grizzly Bears", 7);
            gy_n(t, P0, "Grizzly Bears", 6);
            assert_eq!(p(t, c), (2, 2), "seven cards in an opponent's graveyard");
            assert!(!kw(t, c, K::FirstStrike));
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(p(t, c), (3, 3));
            assert!(kw(t, c, K::FirstStrike));
        }),
        // "As long as this creature is equipped, it gets +2/+0 and has menace."
        ("Armed Assailant", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Bonesplitter");
            assert_eq!(p(t, c), (1, 3));
            assert!(!kw(t, c, K::Menace));
            let b = t.named_on_battlefield("Bonesplitter")[0];
            attach(t, b, c);
            assert_eq!(p(t, c), (5, 3));
            assert!(kw(t, c, K::Menace));
        }),
        // "This creature gets +1/+1 for each untapped permanent your opponents control."
        ("Copperhoof Vorrac", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            let a = t.battlefield(P1, "Forest");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Forest");
            t.g.tap(a);
            assert_eq!(p(t, c), (4, 4), "two untapped permanents of the opponent's");
        }),
        // "This creature gets +2/+2 for each Equipment attached to it."
        ("Loxodon Punisher", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Bonesplitter");
            assert_eq!(p(t, c), (2, 2));
            on(t, "Bonesplitter", c);
            on(t, "Bonesplitter", c);
            assert_eq!(p(t, c), (10, 6), "two Equipment: +4/+4 and +4/+0");
        }),
        // "As long as you control another Dinosaur, this creature gets +2/+0 and has
        // trample."
        ("Thrash of Raptors", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Raptor Companion");
            assert_eq!(p(t, c), (3, 3), "itself; an opponent's Dinosaur");
            t.battlefield(P0, "Raptor Companion");
            assert_eq!(p(t, c), (5, 3));
            assert!(kw(t, c, K::Trample));
        }),
        // "As long as you control a Beast, this creature gets +2/+2 and has trample."
        ("Skirk Outrider", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Leopard-Spotted Jiao");
            assert_eq!(p(t, c), (2, 2));
            t.battlefield(P0, "Leopard-Spotted Jiao");
            assert_eq!(p(t, c), (4, 4));
            assert!(kw(t, c, K::Trample));
        }),
        // "This creature gets +1/+1 as long as no opponent controls a white or blue
        // creature."
        ("Skittish Kavu", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Savannah Lions");
            t.battlefield(P1, "Grizzly Bears");
            assert_eq!(p(t, c), (2, 2), "your own white creature doesn't count");
            t.battlefield(P1, "Blind Phantasm");
            assert_eq!(p(t, c), (1, 1), "an opponent's blue creature");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.battlefield(P1, "Glorious Anthem");
            assert_eq!(
                p(&mut t2, c),
                (2, 2),
                "an opponent's white noncreature permanent"
            );
            t2.battlefield(P1, "Savannah Lions");
            assert_eq!(p(&mut t2, c), (1, 1), "an opponent's white creature");
        }),
        // "This creature gets +1/+1 as long as an opponent controls a nontoken white
        // permanent."
        ("Beasts of Bogardan", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Savannah Lions");
            assert_eq!(p(t, c), (3, 3), "your own white permanent");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            assert_eq!(tokens(t, P1, "Soldier").len(), 2);
            assert_eq!(p(t, c), (3, 3), "an opponent's white tokens");
            etb(t, P1, "Omen of the Sun");
            assert_eq!(p(t, c), (4, 4), "a white enchantment of the opponent's");
        }),
        // "As long as this creature is equipped, it gets +1/+1 and has first strike."
        ("Auriok Glaivemaster", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(p(t, c), (1, 1));
            on(t, "Bonesplitter", c);
            assert_eq!(p(t, c), (4, 2));
            assert!(kw(t, c, K::FirstStrike));
        }),
        // "This creature gets +4/+4 as long as there are no cards in your graveyard."
        ("Gorilla Titan", |t, n| {
            let c = t.battlefield(P0, n);
            t.graveyard(P1, "Grizzly Bears");
            assert_eq!(p(t, c), (8, 8), "the opponent's graveyard doesn't count");
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(p(t, c), (4, 4));
        }),
        // "This creature gets +1/+1 for each Equipment attached to it."
        ("Myr Adapter", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Bonesplitter");
            assert_eq!(p(t, c), (1, 1));
            on(t, "Bonesplitter", c);
            assert_eq!(p(t, c), (4, 2));
            on(t, "Bonesplitter", c);
            assert_eq!(p(t, c), (7, 3), "for each Equipment");
        }),
        // "As long as you have more cards in hand than each opponent, this creature gets
        // +2/+2 and has flying."
        ("Secretkeeper", |t, n| {
            let c = t.battlefield(P0, n);
            hand_n(t, P0, 1);
            hand_n(t, P1, 1);
            assert_eq!(p(t, c), (2, 2));
            hand_n(t, P0, 1);
            assert_eq!(p(t, c), (4, 4));
            assert!(kw(t, c, K::Flying));
            // Two opponents: more than one of them isn't enough.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            hand_n(t, P0, 2);
            hand_n(t, P1, 1);
            hand_n(t, P2, 2);
            assert_eq!(p(t, c), (2, 2), "not more than each opponent");
            assert!(!kw(t, c, K::Flying));
            hand_n(t, P0, 1);
            assert_eq!(p(t, c), (4, 4));
        }),
        // "Domain — This creature gets +1/+1 for each basic land type among lands you
        // control."
        ("Wayfaring Giant", |t, n| {
            ruling!("Wayfaring Giant", "Domain abilities count the number of basic land types among lands you control, not how many lands you control");
            let c = t.battlefield(P0, n);
            for l in ["Plains", "Plains", "Island", "Forest"] {
                t.battlefield(P0, l);
            }
            t.battlefield(P1, "Swamp");
            assert_eq!(p(t, c), (4, 6));
        }),
    ]);
}

#[test]
fn static_pumps_lords_and_global() {
    cr!("604.2", "611.3a", "613.4c", "613.1f");
    cases(&[
        // "Other nontoken creatures you control get +1/+1 and have vigilance."
        ("Thraben Watcher", |t, n| {
            let c = t.battlefield(P0, n);
            let k = etb(t, P0, "Attended Knight");
            let tok = all_tokens(t, P0)[0];
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(p(t, k), (3, 3));
            assert!(kw(t, k, K::Vigilance));
            assert_eq!((p(t, tok), p(t, theirs), p(t, c)), ((1, 1), (2, 2), (2, 2)));
            assert!(!kw(t, tok, K::Vigilance));
        }),
        // "Metalcraft — Creatures you control get +3/+0 as long as you control three or
        // more artifacts."
        ("Jor Kadeen, the Prevailer", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Sol Ring", 2);
            assert_eq!(p(t, b), (2, 2), "two artifacts");
            t.battlefield(P0, "Sol Ring");
            assert_eq!((p(t, b), p(t, c), p(t, theirs)), ((5, 2), (8, 4), (2, 2)));
        }),
        // "During your turn, creatures you control get +1/+0 and have trample."
        ("Street Riot", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!((p(t, b), p(t, theirs)), ((3, 2), (2, 2)));
            assert!(kw(t, b, K::Trample));
            t.set_step(P1, Step::PrecombatMain);
            assert_eq!(p(t, b), (2, 2), "an opponent's turn");
            assert!(!kw(t, b, K::Trample));
        }),
        // "Attacking creatures you control get +1/+0 and have menace."
        ("Gruul War Chant", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            declared(t, &[a]);
            assert_eq!((p(t, a), p(t, home)), ((3, 2), (2, 2)));
            assert!(kw(t, a, K::Menace) && !kw(t, home, K::Menace));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let x = t2.battlefield(P1, "Grizzly Bears");
            t2.set_step(P1, Step::PrecombatMain);
            declare(&mut t2, &[(x, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            assert_eq!(p(&mut t2, x), (2, 2), "an opponent's attacking creature");
            assert!(!kw(&mut t2, x, K::Menace));
        }),
        // "During your turn, attacking creatures get +1/+0."
        ("Raph's Bravado", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Grizzly Bears");
            declared(t, &[a]);
            assert_eq!((p(t, a), p(t, home)), ((3, 2), (2, 2)));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.set_step(P1, Step::PrecombatMain);
            let x = t2.battlefield(P1, "Grizzly Bears");
            declare(&mut t2, &[(x, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            assert_eq!(p(&mut t2, x), (2, 2), "an opponent's turn");
        }),
        // "Sliver creatures you control get +0/+1."
        ("Steelform Sliver", |t, n| {
            let c = t.battlefield(P0, n);
            let s = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((p(t, c), p(t, s)), ((2, 3), (1, 2)));
            assert_eq!((p(t, theirs), p(t, b)), ((1, 1), (2, 2)));
        }),
        // "Illusion creatures you control get +1/+1 and have hexproof."
        ("Lord of the Unreal", |t, n| {
            t.battlefield(P0, n);
            let i = t.battlefield(P0, "Blind Phantasm");
            let theirs = t.battlefield(P1, "Blind Phantasm");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((p(t, i), p(t, theirs), p(t, b)), ((3, 4), (2, 3), (2, 2)));
            assert!(kw(t, i, K::Hexproof) && !kw(t, b, K::Hexproof));
        }),
        // "Attacking non-Human creatures you control get +1/+0 and have trample."
        ("Ferocity of the Wilds", |t, n| {
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let h = t.battlefield(P0, "Elite Vanguard");
            let home = t.battlefield(P0, "Grizzly Bears");
            declared(t, &[a, h]);
            assert_eq!((p(t, a), p(t, h), p(t, home)), ((3, 2), (2, 1), (2, 2)));
            assert!(kw(t, a, K::Trample) && !kw(t, h, K::Trample));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let x = t2.battlefield(P1, "Grizzly Bears");
            t2.set_step(P1, Step::PrecombatMain);
            declare(&mut t2, &[(x, pl(P0))]);
            t2.advance_to(P1, Step::DeclareAttackers);
            assert_eq!(p(&mut t2, x), (2, 2), "an opponent's attacking creature");
            assert!(!kw(&mut t2, x, K::Trample));
        }),
        // "Threshold — Other creatures you control get +2/+2 as long as there are seven or
        // more cards in your graveyard."
        ("Silver Seraph", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            gy_n(t, P1, "Grizzly Bears", 7);
            gy_n(t, P0, "Grizzly Bears", 6);
            assert_eq!(p(t, b), (2, 2), "seven cards in an opponent's graveyard");
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!((p(t, b), p(t, theirs), p(t, c)), ((4, 4), (2, 2), (6, 6)));
        }),
        // "Other creatures you control get +0/+2 and have vigilance."
        ("Oathsworn Giant", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!((p(t, b), p(t, theirs), p(t, c)), ((2, 4), (2, 2), (3, 4)));
            assert!(kw(t, b, K::Vigilance) && !kw(t, theirs, K::Vigilance));
        }),
        // "Creature tokens you control get +1/+1 and have vigilance."
        ("Intangible Virtue", |t, n| {
            t.battlefield(P0, n);
            let k = etb(t, P0, "Attended Knight");
            let tok = all_tokens(t, P0)[0];
            etb(t, P1, "Attended Knight");
            let theirs = all_tokens(t, P1)[0];
            assert_eq!((p(t, tok), p(t, k), p(t, theirs)), ((2, 2), (2, 2), (1, 1)));
            assert!(kw(t, tok, K::Vigilance));
        }),
        // "Other Goblin creatures you control get +1/+1 and have haste."
        ("Goblin Chieftain", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Swab Goblin");
            let theirs = t.battlefield(P1, "Swab Goblin");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(
                (p(t, g), p(t, theirs), p(t, b), p(t, c)),
                ((3, 3), (2, 2), (2, 2), (2, 2))
            );
            assert!(kw(t, g, K::Haste) && !kw(t, b, K::Haste));
        }),
        // "As long as you control exactly one creature, that creature gets +2/+0 and has
        // deathtouch and lifelink."
        ("Deadly Wanderings", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            assert_eq!(p(t, b), (4, 2));
            assert!(kw(t, b, K::Deathtouch) && kw(t, b, K::Lifelink));
            t.battlefield(P0, "Grizzly Bears");
            assert_eq!(p(t, b), (2, 2), "two creatures");
        }),
        // "Other Kobold creatures you control get +0/+1 and have trample."
        ("Kobold Drill Sergeant", |t, n| {
            let c = t.battlefield(P0, n);
            let k = t.battlefield(P0, "Crookshank Kobolds");
            let theirs = t.battlefield(P1, "Crookshank Kobolds");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((p(t, k), p(t, theirs), p(t, c)), ((0, 2), (0, 1), (1, 2)));
            assert!(kw(t, k, K::Trample));
            assert_eq!(p(t, b), (2, 2), "not a Kobold");
            assert!(!kw(t, b, K::Trample) && !kw(t, theirs, K::Trample) && !kw(t, c, K::Trample));
        }),
        // "Other Centaur creatures you control get +1/+1 and have vigilance and trample."
        ("Pheres-Band Warchief", |t, n| {
            let c = t.battlefield(P0, n);
            let k = t.battlefield(P0, "Centaur Courser");
            let theirs = t.battlefield(P1, "Centaur Courser");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(
                (p(t, k), p(t, theirs), p(t, b), p(t, c)),
                ((4, 4), (3, 3), (2, 2), (3, 3))
            );
            assert!(kw(t, k, K::Vigilance) && kw(t, k, K::Trample));
        }),
        // "Other Dinosaurs you control get +1/+1 and have hexproof."
        ("Devil Dinosaur", |t, n| {
            let c = t.battlefield(P0, n);
            let d = t.battlefield(P0, "Raptor Companion");
            let theirs = t.battlefield(P1, "Raptor Companion");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((p(t, d), p(t, theirs), p(t, c)), ((4, 2), (3, 1), (5, 5)));
            assert!(kw(t, d, K::Hexproof) && !kw(t, c, K::Hexproof));
            assert_eq!(p(t, b), (2, 2), "not a Dinosaur");
            assert!(!kw(t, b, K::Hexproof) && !kw(t, theirs, K::Hexproof));
        }),
    ]);
}

#[test]
fn static_pumps_auras_and_equipment() {
    cr!("604.2", "611.3a", "613.4c", "303.4");
    cases(&[
        // "Enchanted creature gets +1/+1 for each land you control and has trample."
        ("Crystalline Armor", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Forest", 3);
            t.battlefield(P1, "Forest");
            on(t, n, b);
            assert_eq!(p(t, b), (5, 5));
            assert!(kw(t, b, K::Trample));
        }),
        // "Enchanted creature gets +1/+1 for each Forest you control."
        ("Blanchwood Armor", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Forest", 2);
            t.battlefield(P0, "Plains");
            t.battlefield(P1, "Forest");
            on(t, n, b);
            assert_eq!(p(t, b), (4, 4));
        }),
        // "Equipped creature gets +2/+0 and has first strike, vigilance, trample, and
        // haste."
        ("Sword of Vengeance", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            on(t, n, b);
            assert_eq!((p(t, b), p(t, other)), ((4, 2), (2, 2)));
            for k in [K::FirstStrike, K::Vigilance, K::Trample, K::Haste] {
                assert!(kw(t, b, k) && !kw(t, other, k));
            }
        }),
        // "Enchanted creature gets -1/-1 and has '{T}: Target creature gets -1/-1 until
        // end of turn.'"
        ("Foul Presence", |t, n| {
            let w = t.battlefield(P0, "Craw Wurm");
            on(t, n, w);
            assert_eq!(p(t, w), (5, 3));
            let e = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            super::structure_activated_2::act(t, P0, w, "-1/-1", &[obj(e)])
                .expect("granted ability");
            t.resolve_all();
            let ch = target_choices(t, P0);
            assert!(
                !ch.is_empty() && !ch[ch.len() - 1].contains(&obj(r)),
                "a creature"
            );
            assert_eq!(p(t, e), (2, 2));
            assert!(t.obj_now(w).tapped, "{{T}}");
            next_turn(t);
            assert_eq!(p(t, e), (3, 3), "until end of turn");
        }),
        // "Enchanted creature gets +2/+2 and has flying and shroud."
        ("Zephid's Embrace", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            on(t, n, b);
            assert_eq!(p(t, b), (4, 4));
            assert!(kw(t, b, K::Flying) && kw(t, b, K::Shroud));
        }),
        // "Creatures you control that are enchanted get +1/+1 and can't be blocked except
        // by creatures with defender."
        ("Infiltrator's Magemark", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = t.battlefield(P0, "Grizzly Bears");
            let plain = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            on(t, n, b);
            on(t, "Zephid's Embrace", e);
            let z = t.battlefield(P0, "Zephid's Embrace");
            attach(t, z, theirs);
            assert_eq!((p(t, b), p(t, e), p(t, plain)), ((3, 3), (5, 5), (2, 2)));
            assert_eq!(
                p(t, theirs),
                (4, 4),
                "an opponent's enchanted creature: only the Embrace"
            );
            let wall = t.battlefield(P1, "Wall of Wood");
            let x = t.battlefield(P1, "Grizzly Bears");
            declared(t, &[b, plain]);
            assert!(!t.g.can_block(x, b) && t.g.can_block(wall, b));
            assert!(t.g.can_block(x, plain));
        }),
        // "Enchanted creature gets +1/+0 for each Mountain you control and has first
        // strike."
        ("Claws of Valakut", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Mountain", 2);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Mountain");
            on(t, n, b);
            assert_eq!(p(t, b), (4, 2));
            assert!(kw(t, b, K::FirstStrike));
        }),
        // "Equipped creature gets +1/+0 and has wither."
        ("Blight Sickle", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            on(t, n, b);
            assert_eq!(p(t, b), (3, 2));
            assert!(kw(t, b, K::Wither));
        }),
        // "Enchanted creature gets +1/+0 for each Mountain you control."
        ("Granite Grip", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Mountain", 3);
            t.battlefield(P1, "Mountain");
            on(t, n, b);
            assert_eq!(p(t, b), (5, 2));
        }),
        // "Enchanted creature gets +2/+0. Hellbent — Enchanted creature gets an additional
        // +2/+0 as long as you have no cards in hand."
        ("Taste for Mayhem", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            on(t, n, b);
            t.hand(P1, "Grizzly Bears");
            assert_eq!(p(t, b), (6, 2), "no cards in your hand");
            t.hand(P0, "Grizzly Bears");
            assert_eq!(p(t, b), (4, 2));
        }),
        // "Enchanted creature gets -X/-X, where X is the number of cards in your hand."
        ("Kagemaro's Clutch", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            on(t, n, w);
            hand_n(t, P0, 2);
            hand_n(t, P1, 3);
            assert_eq!(p(t, w), (4, 2), "your hand, not its controller's");
        }),
        // "Domain — Enchanted creature gets -1/-1 for each basic land type among lands you
        // control."
        ("Exotic Curse", |t, n| {
            let w = t.battlefield(P1, "Craw Wurm");
            on(t, n, w);
            for l in ["Swamp", "Swamp", "Forest"] {
                t.battlefield(P0, l);
            }
            t.battlefield(P1, "Island");
            assert_eq!(p(t, w), (4, 2));
        }),
        // "As long as enchanted permanent is a creature, it gets -3/-0 and loses flying."
        ("Short Circuit", |t, n| {
            let f = t.battlefield(P1, "Sunspire Griffin");
            on(t, n, f);
            assert_eq!(p(t, f), (-1, 3));
            assert!(!kw(t, f, K::Flying));
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            on(&mut t2, n, r);
            assert!(
                t2.on_battlefield(r),
                "a noncreature artifact can be enchanted"
            );
        }),
        // "Enchanted creature gets +1/+0 and has flying and first strike."
        ("Wings of Aesthir", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            on(t, n, b);
            assert_eq!(p(t, b), (3, 2));
            assert!(kw(t, b, K::Flying) && kw(t, b, K::FirstStrike));
        }),
    ]);
}
