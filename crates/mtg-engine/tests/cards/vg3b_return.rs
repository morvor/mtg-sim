//! Structure-coverage tests (item `verified-gap-3`, round 2): triggered abilities that return
//! permanents to hand ("bounce") or cards from a graveyard to hand or to the battlefield —
//! on entering (with targets, conditions and "unless" costs), at upkeep and end step, on
//! spells and targeting, in combat — each alone keeping a round-trip card from being
//! verified. Each case provokes its trigger, checks where the objects went, gives every
//! target restriction a decoy and declines every "may" once.

use super::vg3_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn yes_no_asked(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
}

fn in_hand_of(t: &TestGame, id: ObjectId, p: PlayerId) -> bool {
    t.zone(id) == Zone::Hand(p)
}

fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) {
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(t, P1, name, targets);
}

fn p1_upkeep(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
}

/// A graveyard-to-hand ETB: `card` enters with `good` (a legal card in P0's graveyard)
/// answered, `bad` must not be offered; if `may`, the trigger is also declined in a
/// second game.
fn regrowth(t: &mut TestGame, card: &str, good: &str, bad: &[&str], may: bool) {
    let g = t.graveyard(P0, good);
    let decoys: Vec<_> = bad.iter().map(|b| t.graveyard(P0, b)).collect();
    let theirs = t.graveyard(P1, good);
    t.answer_targets(P0, &[obj(g)]);
    if may {
        t.answer_yes(P0, true);
    }
    etb(t, P0, card);
    let o = offered(t);
    for d in decoys {
        assert!(!o.contains(&obj(d)), "{card}: a decoy was offered");
    }
    assert!(!o.contains(&obj(theirs)), "{card}: your graveyard");
    assert!(in_hand_of(t, g, P0), "{card}: returned");
    if may {
        let mut t2 = TestGame::new(2);
        let g = t2.graveyard(P0, good);
        t2.answer_targets(P0, &[obj(g)]);
        t2.answer_yes(P0, false);
        etb(&mut t2, P0, card);
        assert_eq!(t2.zone(g), Zone::Graveyard(P0), "{card}: declined");
    }
}

#[test]
fn return_on_entering() {
    cr!("603.2", "603.6a", "115.1", "400.7");
    cases(&[
        // "When this creature enters, return each other creature you control to its
        // owner's hand."
        ("Denizen of the Deep", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let c = etb(t, P0, n);
            assert!(in_hand_of(t, b, P0));
            assert!(t.on_battlefield(theirs) && t.on_battlefield(r) && t.on_battlefield(c));
        }),
        // "When this creature enters, you may return another target nonland permanent you
        // control to its owner's hand. If you do, scry 2."
        ("Stockpiling Celebrant", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(r)]);
            t.answer_yes(P0, true);
            let c = etb(t, P0, n);
            for d in [f, theirs, c] {
                assert!(
                    !offered(t).contains(&obj(d)),
                    "another nonland permanent you control"
                );
            }
            assert!(in_hand_of(t, r, P0));
            assert_eq!(scries(t), vec![2]);
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P0, "Sol Ring");
            t2.answer_targets(P0, &[obj(r)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(r));
            assert!(scries(&t2).is_empty(), "declined: no scry");
        }),
        // "When this creature enters, you may return up to two target creatures to their
        // owners' hands."
        ("Hoverguard Sweepers", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "creatures");
            assert!(in_hand_of(t, a, P1) && in_hand_of(t, b, P0) && t.on_battlefield(c));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(a)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(a), "declined");
        }),
        // "When this creature enters, return target Spirit, instant, or sorcery card from
        // your graveyard to your hand."
        ("Returned Pastcaller", |t, n| {
            regrowth(
                t,
                n,
                "Raging Poltergeist",
                &["Grizzly Bears", "Forest"],
                false,
            );
            let mut t2 = TestGame::new(2);
            regrowth(&mut t2, n, "Divination", &[], false);
            let mut t3 = TestGame::new(2);
            regrowth(&mut t3, n, "Lightning Bolt", &["Sol Ring"], false);
        }),
        // "When this creature enters, you may return target instant card from your
        // graveyard to your hand."
        ("Scrivener", |t, n| {
            regrowth(
                t,
                n,
                "Lightning Bolt",
                &["Divination", "Grizzly Bears"],
                true,
            )
        }),
        // "When this creature enters, return up to one target non-Spirit creature to its
        // owner's hand."
        ("Roaming Ghostlight", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P1, "Raging Poltergeist");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            assert!(
                !offered(t).contains(&obj(s)) && !offered(t).contains(&obj(c)),
                "non-Spirit"
            );
            assert!(in_hand_of(t, b, P1));
        }),
        // "When this creature enters, you may return up to two target land cards from your
        // graveyard to your hand."
        ("Tilling Treefolk", |t, n| {
            let a = t.graveyard(P0, "Forest");
            let b = t.graveyard(P0, "Plains");
            let x = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(x)), "land cards");
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert!(in_hand_of(t, a, P0) && in_hand_of(t, b, P0));
            let mut t2 = TestGame::new(2);
            let a = t2.graveyard(P0, "Forest");
            t2.answer_targets(P0, &[obj(a)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert_eq!(t2.zone(a), Zone::Graveyard(P0), "declined");
        }),
        // "When this creature enters, you may return target instant or sorcery card from
        // your graveyard to your hand."
        ("Mnemonic Wall", |t, n| {
            regrowth(t, n, "Divination", &["Grizzly Bears", "Sol Ring"], true);
            let mut t2 = TestGame::new(2);
            regrowth(&mut t2, n, "Lightning Bolt", &["Grizzly Bears"], false);
        }),
        // "When this creature enters, return target artifact card with mana value 1 or less
        // from your graveyard to your hand."
        ("Leonin Squire", |t, n| {
            regrowth(t, n, "Sol Ring", &["Mind Stone", "Grizzly Bears"], false)
        }),
        // "When this creature enters, you may return an enchantment you control to its
        // owner's hand. If you do, you gain 3 life."
        ("Geothermal Kami", |t, n| {
            let a = t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(a)]);
            etb(t, P0, n);
            assert_eq!(last_offered(t), vec![obj(a)], "an enchantment you control");
            assert!(in_hand_of(t, a, P0));
            assert_eq!(t.life(P0), 23);
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Glorious Anthem");
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(a));
            assert_eq!(t2.life(P0), 20, "declined: no life");
            let mut t3 = TestGame::new(2);
            t3.battlefield(P1, "Glorious Anthem");
            t3.answer_yes(P0, true);
            etb(&mut t3, P0, n);
            assert_eq!(t3.life(P0), 20, "no enchantment of yours to return");
        }),
        // "When this creature enters, return up to two target creature cards from your
        // graveyard to your hand."
        ("Baloth Null", |t, n| {
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            let f = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(a), obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(f)));
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert!(in_hand_of(t, a, P0) && in_hand_of(t, b, P0));
        }),
        // "When this creature enters, you may return target enchantment card from your
        // graveyard to your hand."
        ("Auramancer", |t, n| {
            regrowth(
                t,
                n,
                "Glorious Anthem",
                &["Sol Ring", "Grizzly Bears"],
                true,
            )
        }),
        // "When this creature enters, you may return target Mercenary card from your
        // graveyard to your hand."
        ("Strongarm Thug", |t, n| {
            regrowth(t, n, "Death Charmer", &["Grizzly Bears"], true)
        }),
        // "When this creature enters, return up to one target creature or Food card from
        // your graveyard to your hand."
        ("Ragamuffin Raptor", |t, n| {
            regrowth(t, n, "Grizzly Bears", &["Sol Ring", "Forest"], false);
            let mut t2 = TestGame::new(2);
            regrowth(&mut t2, n, "Guac & Marshmallow Pizza", &[], false);
        }),
        // "When this creature enters, you may return target Aura or Equipment card from
        // your graveyard to your hand."
        ("Ironclad Slayer", |t, n| {
            regrowth(t, n, "Pacifism", &["Glorious Anthem", "Sol Ring"], true);
            let mut t2 = TestGame::new(2);
            t2.answer_yes(P0, true);
            regrowth(&mut t2, n, "Bonesplitter", &[], false);
        }),
        // "When this creature enters, return up to one target tapped creature to its
        // owner's hand."
        ("Peerless Ropemaster", |t, n| {
            let a = t.battlefield(P1, "Grizzly Bears");
            let u = t.battlefield(P1, "Grizzly Bears");
            t.g.tap(a);
            t.answer_targets(P0, &[obj(a)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(u)), "tapped");
            assert!(in_hand_of(t, a, P1) && t.on_battlefield(u));
        }),
        // "When this creature enters, return target blue or red creature card from your
        // graveyard to your hand."
        ("Crypt Angel", |t, n| {
            regrowth(
                t,
                n,
                "Hill Giant",
                &["Grizzly Bears", "Lightning Bolt"],
                false,
            );
            let mut t2 = TestGame::new(2);
            regrowth(&mut t2, n, "Tolarian Scholar", &[], false);
        }),
        // "Raid — When this creature enters, if you attacked this turn, you may return
        // target creature to its owner's hand."
        ("Deadeye Rig-Hauler", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            etb(t, P0, n);
            assert!(t.on_battlefield(b), "didn't attack");
            let a = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            attack_p1(t, &[a]);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(in_hand_of(t, b, P1));
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            etb(t, P0, n);
            assert!(yes_no_asked(t));
            assert!(t.on_battlefield(b), "declined");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let b = t.battlefield(P1, "Grizzly Bears");
            let asked = t.asked().len();
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert_eq!(t.asked().len(), asked, "attacked in an earlier turn");
            assert!(t.on_battlefield(b));
            let mut t2 = TestGame::new(2);
            t2.set_step(P1, Step::PrecombatMain);
            let x = t2.battlefield(P1, "Grizzly Bears");
            t2.attack(&[(x, pl(P0))], &[]);
            t2.resolve_all();
            assert_eq!(t2.life(P0), 18);
            t2.answer_targets(P0, &[obj(x)]);
            t2.answer_yes(P0, true);
            etb(&mut t2, P0, n);
            assert!(target_choices(&t2, P0).is_empty(), "an opponent attacked");
            assert!(t2.on_battlefield(x));
        }),
        // "When this creature enters or dies, return up to one target Aura or Equipment
        // card from your graveyard to your hand."
        ("Super Mutant Scavenger", |t, n| {
            let a = t.graveyard(P0, "Bonesplitter");
            let x = t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Bonesplitter");
            t.answer_targets(P0, &[obj(a)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(x)));
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert!(in_hand_of(t, a, P0));
            let p = t.graveyard(P0, "Pacifism");
            t.answer_targets(P0, &[obj(p)]);
            kill(t, c);
            assert!(in_hand_of(t, p, P0), "dies");
        }),
        // "When this creature enters, you may return target creature or enchantment card
        // from your graveyard to your hand."
        ("Pharika's Mender", |t, n| {
            regrowth(t, n, "Glorious Anthem", &["Sol Ring", "Forest"], true);
            let mut t2 = TestGame::new(2);
            t2.answer_yes(P0, true);
            regrowth(&mut t2, n, "Grizzly Bears", &[], false);
        }),
        // "When this creature enters, return target noncreature, nonland card from your
        // graveyard to your hand."
        ("Warden of the Eye", |t, n| {
            regrowth(t, n, "Sol Ring", &["Grizzly Bears", "Forest"], false)
        }),
        // "When this creature enters, you may return target sorcery card from your
        // graveyard to your hand."
        ("Anarchist", |t, n| {
            regrowth(t, n, "Divination", &["Lightning Bolt"], true)
        }),
        // "When this creature enters, you may return target artifact creature card from
        // your graveyard to your hand."
        ("Moriok Scavenger", |t, n| {
            regrowth(t, n, "Ornithopter", &["Sol Ring", "Grizzly Bears"], true)
        }),
        // "When this creature enters, return target permanent card with mana value 3 or
        // less from your graveyard to your hand."
        ("Disciple of the Sun", |t, n| {
            regrowth(
                t,
                n,
                "Keepers of the Faith",
                &["Hill Giant", "Lightning Bolt"],
                false,
            );
        }),
        // "When Spider-Byte enters, return up to one target nonland permanent to its
        // owner's hand."
        ("Spider-Byte, Web Warden", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            t.answer_targets(P0, &[obj(r)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(f)), "nonland");
            assert!(in_hand_of(t, r, P1));
        }),
        // "When this creature enters, you may return a land you control to its owner's
        // hand."
        ("Tazeem Raptor", |t, n| {
            let f = t.battlefield(P0, "Forest");
            t.battlefield(P1, "Forest");
            t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(f)]);
            etb(t, P0, n);
            assert_eq!(last_offered(t), vec![obj(f)], "a land you control");
            assert!(in_hand_of(t, f, P0));
            let mut t2 = TestGame::new(2);
            let f = t2.battlefield(P0, "Forest");
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert!(t2.on_battlefield(f), "declined");
        }),
        // "When this creature enters, return a Zombie card at random from your graveyard
        // to your hand."
        ("Ghoulraiser", |t, n| {
            let z = t.graveyard(P0, "Walking Corpse");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Walking Corpse");
            etb(t, P0, n);
            assert!(
                in_hand_of(t, z, P0),
                "the only Zombie card in your graveyard"
            );
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "When this creature enters, each other player may return a creature card from
        // their graveyard to the battlefield."
        ("Enslaved Horror", |t, n| {
            let g = t.graveyard(P1, "Grizzly Bears");
            let mine = t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Forest");
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[obj(g)]);
            etb(t, P0, n);
            assert_eq!(
                last_offered(t),
                vec![obj(g)],
                "a creature card from their graveyard"
            );
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
            assert_eq!(
                t.obj_now(t.named_on_battlefield("Grizzly Bears")[0])
                    .controller,
                P1
            );
            assert_eq!(t.zone(mine), Zone::Graveyard(P0), "each other player");
            let mut t2 = TestGame::new(2);
            let g = t2.graveyard(P1, "Grizzly Bears");
            t2.answer_yes(P1, false);
            etb(&mut t2, P0, n);
            assert!(yes_no_asked(&t2));
            assert_eq!(t2.zone(g), Zone::Graveyard(P1), "declined");
        }),
        // "When Renet enters, return each other nonland permanent that entered this turn to
        // its owner's hand."
        ("Renet, Temporal Apprentice", |t, n| {
            let old = t.battlefield(P0, "Grizzly Bears");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let new = etb(t, P1, "Grizzly Bears");
            let land = etb(t, P0, "Forest");
            let c = etb(t, P0, n);
            assert!(in_hand_of(t, new, P1), "entered this turn");
            assert!(t.on_battlefield(old), "entered earlier");
            assert!(
                t.on_battlefield(land) && t.on_battlefield(c),
                "nonland; other"
            );
        }),
    ]);
}

#[test]
fn return_unless_lands() {
    cr!("603.2", "614.1d", "118.12a");
    cases(&[
        // "This land enters tapped. When this land enters, sacrifice it unless you return
        // an untapped Mountain you control to its owner's hand."
        ("Dormant Volcano", |t, n| bounce_land(t, n, "Mountain")),
        // "... unless you return an untapped Swamp you control to its owner's hand."
        ("Everglades", |t, n| bounce_land(t, n, "Swamp")),
        // "... unless you return an untapped Island you control to its owner's hand."
        ("Coral Atoll", |t, n| bounce_land(t, n, "Island")),
        // "... unless you return an untapped Forest you control to its owner's hand."
        ("Jungle Basin", |t, n| bounce_land(t, n, "Forest")),
        // "When this creature enters, sacrifice it unless you return two Forests you
        // control to their owner's hand."
        ("Bull Elephant", |t, n| {
            let a = t.battlefield(P0, "Forest");
            let b = t.battlefield(P0, "Forest");
            let p = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Forest");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(a), obj(b)]);
            let c = etb(t, P0, n);
            let o = last_offered(t);
            assert!(
                !o.contains(&obj(p)) && !o.contains(&obj(theirs)),
                "Forests you control"
            );
            assert!(t.on_battlefield(c));
            assert!(in_hand_of(t, a, P0) && in_hand_of(t, b, P0));
            let mut t3 = TestGame::new(2);
            let a = t3.battlefield(P0, "Forest");
            let b = t3.battlefield(P0, "Forest");
            t3.answer_yes(P0, false);
            let c = etb(&mut t3, P0, n);
            assert_eq!(t3.zone(c), Zone::Graveyard(P0), "declined: sacrificed");
            assert!(t3.on_battlefield(a) && t3.on_battlefield(b));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, "Forest");
            t2.battlefield(P1, "Forest");
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.zone(c), Zone::Graveyard(P0), "one Forest you control");
        }),
    ]);
}

/// A Karoo-style land: it enters tapped; returning an untapped `basic` keeps it, and
/// without one it's sacrificed.
fn bounce_land(t: &mut TestGame, n: &str, basic: &str) {
    let m = t.battlefield(P0, basic);
    let tm = t.battlefield(P0, basic);
    t.g.tap(tm);
    t.battlefield(P1, basic);
    t.battlefield(P0, "Wastes");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(m)]);
    let c = etb(t, P0, n);
    assert_eq!(
        last_offered(t),
        vec![obj(m)],
        "an untapped {basic} you control"
    );
    assert!(
        t.on_battlefield(c) && tapped(t, c),
        "enters tapped and stays"
    );
    assert!(in_hand_of(t, m, P0));
    assert!(t.on_battlefield(tm), "the untapped one");
    let mut t2 = TestGame::new(2);
    let tm = t2.battlefield(P0, basic);
    t2.g.tap(tm);
    t2.battlefield(P1, basic);
    t2.battlefield(P0, "Wastes");
    t2.answer_yes(P0, true);
    let c = etb(&mut t2, P0, n);
    assert_eq!(
        t2.zone(c),
        Zone::Graveyard(P0),
        "no untapped {basic} you control"
    );
    let mut t3 = TestGame::new(2);
    let m = t3.battlefield(P0, basic);
    t3.answer_yes(P0, false);
    let c = etb(&mut t3, P0, n);
    assert_eq!(t3.zone(c), Zone::Graveyard(P0), "declined: sacrificed");
    assert!(t3.on_battlefield(m));
}

#[test]
fn return_at_upkeep_end_step_and_events() {
    cr!("503.1a", "513.1a", "603.2", "603.4");
    cases(&[
        // "Enchant creature. When enchanted creature attacks, return it and this Aura to
        // their owners' hands at end of combat."
        ("Contempt", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let a = t.named_on_battlefield(n)[0];
            let other = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b, other]);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.life(P1), 16, "combat damage was dealt first");
            assert!(in_hand_of(t, b, P0) && in_hand_of(t, a, P0));
            assert!(t.on_battlefield(other));
        }),
        // "Whenever this creature deals combat damage to a player, return a land you
        // control to its owner's hand."
        ("Wayward Guide-Beast", |t, n| {
            let c = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Mountain");
            t.battlefield(P1, "Mountain");
            t.battlefield(P0, "Sol Ring");
            t.answer_choose(P0, &[obj(f)]);
            attack_p1(t, &[c]);
            assert_eq!(last_offered(t), vec![obj(f)], "a land you control");
            assert!(in_hand_of(t, f, P0));
        }),
        // "At the beginning of your upkeep, return enchanted creature and all Auras
        // attached to that creature to their owners' hands."
        ("Mark of Eviction", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let p = t.battlefield(P1, "Pacifism");
            assert!(t.g.attach(p, obj(b)));
            let m = t.named_on_battlefield(n)[0];
            p1_upkeep(t);
            assert!(t.on_battlefield(b), "an opponent's upkeep");
            p0_upkeep(t);
            assert!(in_hand_of(t, b, P1) && in_hand_of(t, p, P1) && in_hand_of(t, m, P0));
        }),
        // "At the beginning of your upkeep, if you control seven or more permanents,
        // return this creature to its owner's hand."
        ("Complex Automaton", |t, n| {
            let c = t.battlefield(P0, n);
            t.lands(P0, "Wastes", 5);
            t.lands(P1, "Wastes", 5);
            p0_upkeep(t);
            assert!(t.on_battlefield(c), "six permanents");
            t.battlefield(P0, "Wastes");
            next_turn(t);
            t.resolve_all();
            assert!(t.on_battlefield(c), "an opponent's upkeep");
            p0_upkeep(t);
            assert!(in_hand_of(t, c, P0));
        }),
        // "At the beginning of your upkeep, you may return target creature card from your
        // graveyard to the battlefield."
        ("Reya Dawnbringer", |t, n| {
            t.battlefield(P0, n);
            let g = t.graveyard(P0, "Craw Wurm");
            let f = t.graveyard(P0, "Forest");
            let theirs = t.graveyard(P1, "Craw Wurm");
            t.answer_targets(P0, &[obj(g)]);
            t.answer_yes(P0, true);
            p0_upkeep(t);
            assert!(!offered(t).contains(&obj(f)));
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert_eq!(t.zone(g), Zone::Battlefield);
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let g = t2.graveyard(P0, "Craw Wurm");
            t2.answer_targets(P0, &[obj(g)]);
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert_eq!(t2.zone(g), Zone::Graveyard(P0), "declined");
        }),
        // "At the beginning of your upkeep, return up to one other target enchantment you
        // control to its owner's hand."
        ("Shimmerwing Chimera", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(a)]);
            p0_upkeep(t);
            assert!(!offered(t).contains(&obj(c)) && !offered(t).contains(&obj(theirs)));
            assert!(!offered(t).contains(&obj(r)), "an enchantment");
            assert!(in_hand_of(t, a, P0));
            let a2 = t.battlefield(P0, "Glorious Anthem");
            p1_upkeep(t);
            assert_eq!(target_choices(t, P0).len(), 1, "an opponent's upkeep");
            assert!(t.on_battlefield(a2));
        }),
        // "At the beginning of your end step, if this creature didn't enter the battlefield
        // this turn, return it to its owner's hand."
        ("Cactuar", |t, n| {
            let c = etb(t, P0, n);
            p0_end(t);
            assert!(t.on_battlefield(c), "entered this turn");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(t.on_battlefield(c), "an opponent's end step");
            p0_end(t);
            assert!(in_hand_of(t, c, P0));
        }),
        // "At the beginning of your upkeep, return target land card from your graveyard to
        // the battlefield tapped."
        ("Undergrowth Recon", |t, n| {
            t.battlefield(P0, n);
            let f = t.graveyard(P0, "Forest");
            let b = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Forest");
            t.answer_targets(P0, &[obj(f)]);
            p0_upkeep(t);
            assert!(!offered(t).contains(&obj(b)));
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert_eq!(t.zone(f), Zone::Battlefield);
            assert!(tapped(t, f));
        }),
        // "Whenever you cast a spell during an opponent's turn, you may return target
        // creature you control to its owner's hand."
        ("Glen Elendra Pranksters", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(!yes_no_asked(t), "your own turn");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Ethereal Haze", &[]);
            assert!(!yes_no_asked(t), "an opponent's spell");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert!(in_hand_of(t, b, P0));
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(t.on_battlefield(b), "declined");
        }),
        // "Whenever a player cycles a card, return this creature to its owner's hand."
        ("Fleeting Aven", |t, n| {
            let c = t.battlefield(P0, n);
            let fox = t.hand(P1, "Flourishing Fox");
            t.set_step(P1, Step::PrecombatMain);
            t.battlefield(P1, "Plains");
            super::structure_activated_2::act(t, P1, fox, "cycling", &[]).unwrap();
            t.resolve_all();
            assert!(in_hand_of(t, c, P0), "any player cycling");
        }),
        // "Whenever you cast a spell, return target permanent to its owner's hand."
        ("Tidespout Tyrant", |t, n| {
            t.battlefield(P0, n);
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(r)]);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert!(in_hand_of(t, r, P1));
            let f = t.battlefield(P1, "Forest");
            t.answer_targets(P0, &[obj(f)]);
            p1_casts(t, "Grizzly Bears", &[]);
            assert!(t.on_battlefield(f), "an opponent's spell");
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, you may return
        // target enchantment to its owner's hand."
        ("Triton Cavalry", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Glorious Anthem");
            let r = t.battlefield(P1, "Sol Ring");
            let gg = pay(t, P0, "Giant Growth");
            t.answer_targets(P0, &[obj(c)]);
            t.answer_targets(P0, &[obj(a)]);
            t.answer_yes(P0, true);
            t.cast(P0, gg).go();
            t.resolve_all();
            assert!(!offered(t).contains(&obj(r)), "an enchantment");
            assert!(in_hand_of(t, a, P1));
            let b = t.battlefield(P0, "Grizzly Bears");
            let a2 = t.battlefield(P1, "Glorious Anthem");
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            assert!(t.on_battlefield(a2), "targets another creature");
            t.answer_targets(P0, &[obj(a2)]);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert!(yes_no_asked(t));
            assert!(t.on_battlefield(a2), "declined");
            let n_targets = target_choices(t, P0).len();
            p1_casts(t, "Giant Growth", &[obj(c)]);
            assert_eq!(
                target_choices(t, P0).len(),
                n_targets,
                "an opponent's spell"
            );
            assert!(t.on_battlefield(a2));
        }),
        // "Whenever enchanted creature deals damage to a player, return target creature
        // that player controls to its owner's hand."
        ("Sigil of Sleep", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[obj(theirs)]);
            attack_p1(t, &[b]);
            assert!(!offered(t).contains(&obj(mine)), "that player controls");
            assert!(in_hand_of(t, theirs, P1));
        }),
        // "Whenever this creature attacks, you may return target creature defending player
        // controls with toughness 2 or less to its owner's hand."
        ("Skymark Roc", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            attack_p1(t, &[c]);
            assert!(!offered(t).contains(&obj(g)), "toughness 2 or less");
            assert!(
                !offered(t).contains(&obj(mine)),
                "defending player controls"
            );
            assert!(in_hand_of(t, b, P1));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            t2.answer_yes(P0, false);
            attack_p1(&mut t2, &[c]);
            assert!(t2.on_battlefield(b), "declined");
        }),
        // "Whenever this creature becomes tapped, you may pay {1}{U}. If you do, return
        // target permanent to its owner's hand."
        ("Surgespanner", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Island");
            t.battlefield(P0, "Wastes");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(r)]);
            t.answer_yes(P0, true);
            t.g.tap(c);
            t.resolve_all();
            assert!(in_hand_of(t, r, P1));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.lands(P0, "Island", 2);
            let r = t2.battlefield(P1, "Sol Ring");
            t2.answer_targets(P0, &[obj(r)]);
            t2.answer_yes(P0, false);
            t2.g.tap(c);
            t2.resolve_all();
            assert!(t2.on_battlefield(r), "declined");
        }),
        // "Whenever a creature becomes the target of a spell or ability, return that
        // creature to its owner's hand."
        ("Cowardice", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(b)]);
            assert!(in_hand_of(t, b, P1), "bounced before the Bolt resolved");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, "Shatter", &[obj(r)]);
            assert!(
                !t.on_battlefield(r) && t.zone(r) == Zone::Graveyard(P1),
                "not a creature"
            );
        }),
        // "Whenever another permanent you control becomes the target of a spell or ability
        // an opponent controls, you may return that permanent to its owner's hand."
        ("Cloud Cover", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, true);
            p1_casts(t, "Lightning Bolt", &[obj(b)]);
            assert!(in_hand_of(t, b, P0));
            t.set_step(P0, Step::PrecombatMain);
            let b2 = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Giant Growth", &[obj(b2)]);
            assert!(t.on_battlefield(b2), "your own spell");
            let b3 = t.battlefield(P0, "Craw Wurm");
            t.answer_yes(P0, false);
            p1_casts(t, "Lightning Bolt", &[obj(b3)]);
            assert!(t.on_battlefield(b3), "declined");
            let x = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            p1_casts(t, "Giant Growth", &[obj(x)]);
            assert!(t.on_battlefield(x), "a permanent an opponent controls");
            assert_eq!(t.pt(x), (5, 5));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.answer_yes(P0, true);
            t2.set_step(P1, Step::PrecombatMain);
            cast_resolve(&mut t2, P1, "Disenchant", &[obj(c)]);
            assert_eq!(
                t2.zone(c),
                Zone::Graveyard(P0),
                "another permanent: not itself"
            );
        }),
        // "Whenever a player casts a creature spell, each player returns all cards with the
        // same name as that spell from their graveyard to the battlefield."
        ("Bloodbond March", |t, n| {
            t.battlefield(P0, n);
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P1, "Grizzly Bears");
            let g = t.graveyard(P0, "Hill Giant");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(t.zone(a), Zone::Battlefield);
            assert_eq!(t.zone(b), Zone::Battlefield);
            assert_eq!(t.obj_now(b).controller, P1);
            assert_eq!(t.zone(g), Zone::Graveyard(P0), "another name");
            let r = t.graveyard(P0, "Sol Ring");
            cast_resolve(t, P0, "Sol Ring", &[]);
            assert_eq!(t.zone(r), Zone::Graveyard(P0), "not a creature spell");
        }),
    ]);
}

#[test]
fn return_rulings() {
    cr!("603.2", "603.4");
    cases(&[
        ("Dormant Volcano", |t, n| {
            ruling!(
                "Dormant Volcano",
                "This has a triggered ability when it enters, not a replacement effect"
            );
            let c = t.enter(P0, n);
            assert!(t.on_battlefield(c), "it enters first");
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Graveyard(P0), "then is sacrificed");
        }),
        ("Surgespanner", |t, n| {
            ruling!("Surgespanner", "For the ability to trigger, the creature has to actually change from untapped to tapped.");
            let c = t.battlefield(P0, n);
            t.lands(P0, "Island", 2);
            t.answer_yes(P0, false);
            t.g.tap(c);
            t.resolve_all();
            assert!(yes_no_asked(t), "untapped to tapped: triggers");
            let asked = t.asked().len();
            t.g.tap(c);
            t.resolve_all();
            assert_eq!(t.asked().len(), asked, "already tapped: no trigger");
        }),
        ("Deadeye Rig-Hauler", |t, n| {
            ruling!(
                "Deadeye Rig-Hauler",
                "That creature doesn't have to still be on the battlefield."
            );
            let a = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[a]);
            kill(t, a);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            assert!(in_hand_of(t, b, P1));
        }),
    ]);
}
