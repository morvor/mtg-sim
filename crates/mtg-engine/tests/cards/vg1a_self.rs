//! verified-gap-1 (half A): activated abilities of a permanent that affect only itself
//! ("~ gets +N/+M until end of turn", "~ gains <keyword> until end of turn"), one row per
//! real card, over the many kinds of cost they're paid with (CR 602.2, 118.3): mana of
//! every kind (hybrid, Phyrexian, snow, CR 107.4), life, energy, the untap symbol,
//! discarding, sacrificing, tapping other permanents, removing counters and exiling
//! cards from a graveyard. Each row checks the cost was paid and the effect lasts until
//! end of turn (CR 514.2).

use super::structure_activated_2::{act, next_turn};
use super::vg1a_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Activates `src`'s ability containing `text` (its cost already payable) and checks it
/// gives `src` `d` until end of turn. Returns its P/T before the effect.
fn self_pump(t: &mut TestGame, src: ObjectId, text: &str, d: (i32, i32)) -> (i32, i32) {
    act(t, P0, src, text, &[]).expect("activating");
    let before = t.pt(src);
    t.resolve_all();
    assert_eq!(t.pt(src), (before.0 + d.0, before.1 + d.1), "the pump");
    next_turn(t);
    assert_eq!(t.pt(src), before, "until end of turn");
    before
}

/// Activates `src`'s ability containing `text` and checks it gives `src` the keywords
/// `kws` until end of turn.
fn self_gains(t: &mut TestGame, src: ObjectId, text: &str, kws: &[K]) {
    self_gains_and(t, src, text, kws, |_, _| {});
}

/// `self_gains`, running `check` on `src` while it has the keywords.
fn self_gains_and(
    t: &mut TestGame,
    src: ObjectId,
    text: &str,
    kws: &[K],
    check: fn(&mut TestGame, ObjectId),
) {
    for k in kws {
        assert!(!t.obj_now(src).has_keyword(*k), "{k:?} already");
    }
    act(t, P0, src, text, &[]).expect("activating");
    t.resolve_all();
    for k in kws {
        assert!(t.obj_now(src).has_keyword(*k), "gains {k:?}");
    }
    check(t, src);
    next_turn(t);
    for k in kws {
        assert!(!t.obj_now(src).has_keyword(*k), "{k:?} until end of turn");
    }
}

fn energy(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counters.get("energy").copied().unwrap_or(0)
}

fn set_energy(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.players[p.idx()].counters.insert("energy".into(), n);
}

#[test]
fn vg1a_self_pumps() {
    cr!("602.2", "118.3", "611.2a", "514.2");
    let rows: &[Row] = &[
        ("Parapet Watchers", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Parapet Watchers");
            let l = pay(&mut t, P0, "W");
            self_pump(&mut t, c, "+0/+1", (0, 1));
            assert!(all_tapped(&t, &l), "{{W/U}} paid with {{W}}");
        }),
        ("Krosan Archer", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Krosan Archer");
            pay(&mut t, P0, "G");
            t.hand(P0, "Grizzly Bears");
            act(&mut t, P0, c, "+0/+2", &[]).unwrap();
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "discarded");
            t.resolve_all();
            assert_eq!(t.pt(c), (2, 5));
        }),
        ("Trenching Steed", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Trenching Steed");
            let l = t.battlefield(P0, "Plains");
            self_pump(&mut t, c, "+0/+3", (0, 3));
            assert!(t.in_graveyard(P0, "Plains") && !t.on_battlefield(l));
        }),
        ("Abbey Matron", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Abbey Matron");
            let l = pay(&mut t, P0, "W");
            act(&mut t, P0, c, "+0/+3", &[]).unwrap();
            assert!(t.obj_now(c).tapped && all_tapped(&t, &l));
            t.resolve_all();
            assert_eq!(t.pt(c), (1, 6));
        }),
        ("Tireless Tribe", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Tireless Tribe");
            assert!(
                act(&mut t, P0, c, "+0/+4", &[]).is_err(),
                "no card to discard"
            );
            t.clear_answers();
            t.hand(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+0/+4", (0, 4));
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Llanowar Vanguard", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Llanowar Vanguard");
            act(&mut t, P0, c, "+0/+4", &[]).unwrap();
            assert!(t.obj_now(c).tapped);
            t.resolve_all();
            assert_eq!(t.pt(c), (1, 5));
        }),
        ("Prossh, Skyraider of Kher", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Prossh, Skyraider of Kher");
            assert!(
                act(&mut t, P0, c, "+1/+0", &[]).is_err(),
                "no other creature"
            );
            t.clear_answers();
            let b = t.battlefield(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+1/+0", (1, 0));
            assert!(!t.on_battlefield(b));
        }),
        ("Phyrexian Snowcrusher", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Phyrexian Snowcrusher");
            t.battlefield(P0, "Wastes");
            assert!(
                act(&mut t, P0, c, "+1/+0", &[]).is_err(),
                "{{S}} needs a snow source"
            );
            t.clear_answers();
            t.battlefield(P0, "Snow-Covered Island");
            self_pump(&mut t, c, "+1/+0", (1, 0));
        }),
        ("Moltensteel Dragon", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Moltensteel Dragon");
            self_pump(&mut t, c, "+1/+0", (1, 0));
            assert_eq!(t.life(P0), 18, "{{R/P}} paid with 2 life");
        }),
        ("Simian Brawler", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Simian Brawler");
            t.hand(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, c, "+1/+1", &[]).is_err(),
                "no land card in hand"
            );
            t.clear_answers();
            t.hand(P0, "Forest");
            self_pump(&mut t, c, "+1/+1", (1, 1));
            assert!(t.in_graveyard(P0, "Forest") && t.in_hand(P0, "Grizzly Bears"));
        }),
        ("Psychatog", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Psychatog");
            t.graveyard(P0, "Grizzly Bears");
            assert!(act(&mut t, P0, c, "exile two", &[]).is_err(), "one card");
            t.clear_answers();
            t.graveyard(P0, "Hill Giant");
            self_pump(&mut t, c, "exile two", (1, 1));
            assert_eq!(t.graveyard_size(P0), 0);
            assert!(t.in_exile("Grizzly Bears") && t.in_exile("Hill Giant"));
        }),
        ("Wall of Blood", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Wall of Blood");
            self_pump(&mut t, c, "+1/+1", (1, 1));
            assert_eq!(t.life(P0), 19);
        }),
        ("Osai Vultures", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Osai Vultures");
            add_counters(&mut t, c, "carrion", 1);
            assert!(
                act(&mut t, P0, c, "+1/+1", &[]).is_err(),
                "one carrion counter"
            );
            t.clear_answers();
            add_counters(&mut t, c, "carrion", 2);
            self_pump(&mut t, c, "+1/+1", (1, 1));
            assert_eq!(t.counters(c, "carrion"), 1);
        }),
        ("Lodestone Myr", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Lodestone Myr");
            let o = t.battlefield(P0, "Ornithopter");
            // It could tap itself (it's an artifact too); tap the Ornithopter.
            t.answer_choose(P0, &[Entity::Object(o)]);
            act(&mut t, P0, c, "+1/+1", &[]).unwrap();
            assert!(
                t.obj_now(o).tapped && !t.obj_now(c).tapped,
                "tapped an artifact"
            );
            t.resolve_all();
            assert_eq!(t.pt(c), (3, 3));
        }),
        ("Karplusan Giant", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Karplusan Giant");
            t.battlefield(P0, "Mountain");
            assert!(act(&mut t, P0, c, "+1/+1", &[]).is_err(), "not a snow land");
            t.clear_answers();
            let s = t.battlefield(P0, "Snow-Covered Mountain");
            act(&mut t, P0, c, "+1/+1", &[]).unwrap();
            assert!(t.obj_now(s).tapped);
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 4));
        }),
        ("Grimclaw Bats", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Grimclaw Bats");
            pay(&mut t, P0, "B");
            self_pump(&mut t, c, "+1/+1", (1, 1));
            assert_eq!(t.life(P0), 19);
        }),
        ("Chilling Shade", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Chilling Shade");
            t.battlefield(P0, "Swamp");
            assert!(act(&mut t, P0, c, "+1/+1", &[]).is_err(), "not snow");
            t.clear_answers();
            t.battlefield(P0, "Snow-Covered Swamp");
            self_pump(&mut t, c, "+1/+1", (1, 1));
        }),
        ("Gitaxian Raptor", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Gitaxian Raptor");
            add_counters(&mut t, c, "oil", 3);
            self_pump(&mut t, c, "+1/-1", (1, -1));
            assert_eq!(t.counters(c, "oil"), 2);
        }),
        ("Rust Monster", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Rust Monster");
            let o = t.battlefield(P0, "Ornithopter");
            self_pump(&mut t, c, "+2/+0", (2, 0));
            assert!(!t.on_battlefield(o));
        }),
        ("Ahn-Crop Invader", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Ahn-Crop Invader");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+2/+0", (2, 0));
            assert!(!t.on_battlefield(b));
        }),
        ("Burning-Fist Minotaur", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Burning-Fist Minotaur");
            pay(&mut t, P0, "1R");
            t.hand(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+2/+0", (2, 0));
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Scrapyard Steelbreaker", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Scrapyard Steelbreaker");
            pay(&mut t, P0, "1");
            assert!(
                act(&mut t, P0, c, "+2/+1", &[]).is_err(),
                "no other artifact"
            );
            t.clear_answers();
            let o = t.battlefield(P0, "Ornithopter");
            self_pump(&mut t, c, "+2/+1", (2, 1));
            assert!(!t.on_battlefield(o) && t.on_battlefield(c));
        }),
        ("Phyrexian Warhorse", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Phyrexian Warhorse");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+2/+1", (2, 1));
            assert!(!t.on_battlefield(b));
        }),
        ("Vampire Hounds", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Vampire Hounds");
            t.hand(P0, "Forest");
            assert!(
                act(&mut t, P0, c, "+2/+2", &[]).is_err(),
                "no creature card"
            );
            t.clear_answers();
            t.hand(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+2/+2", (2, 2));
            assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_hand(P0, "Forest"));
        }),
        ("Fleshgrafter", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Fleshgrafter");
            t.hand(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, c, "+2/+2", &[]).is_err(),
                "no artifact card"
            );
            t.clear_answers();
            t.hand(P0, "Ornithopter");
            self_pump(&mut t, c, "+2/+2", (2, 2));
            assert!(t.in_graveyard(P0, "Ornithopter"));
        }),
        ("Necratog", || {
            ruling!("Necratog", "is the card that was put there most recently");
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Necratog");
            t.graveyard(P0, "Doom Blade");
            assert!(
                act(&mut t, P0, c, "+2/+2", &[]).is_err(),
                "no creature card"
            );
            t.clear_answers();
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            self_pump(&mut t, c, "+2/+2", (2, 2));
            assert!(t.in_exile("Hill Giant"), "the top creature card");
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Glimmer Bairn", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Glimmer Bairn");
            t.battlefield(P0, "Grizzly Bears");
            assert!(act(&mut t, P0, c, "+2/+2", &[]).is_err(), "no token");
            t.clear_answers();
            let l = t.lands(P0, "Forest", 2);
            let _ = l;
            let s = t.hand(P0, "Saproling Migration");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
            t.cast(P0, s).go();
            t.resolve_all();
            self_pump(&mut t, c, "+2/+2", (2, 2));
            assert_eq!(
                super::structure_seed_common::count_subtype(&t, P0, "Saproling"),
                1
            );
        }),
        ("Blood Bairn", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Blood Bairn");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_pump(&mut t, c, "+2/+2", (2, 2));
            assert!(!t.on_battlefield(b));
        }),
        ("Old Flitterfang", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Old Flitterfang");
            pay(&mut t, P0, "2B");
            let o = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, c, "+2/+2", &[]).unwrap();
            assert!(!t.on_battlefield(o), "an artifact can be sacrificed");
            t.resolve_all();
            assert_eq!(t.pt(c), (5, 6));
        }),
        ("Facevaulter", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Facevaulter");
            pay(&mut t, P0, "B");
            let g = t.battlefield(P0, "Raging Goblin");
            // It's a Goblin itself; sacrifice the other one.
            t.answer_choose(P0, &[Entity::Object(g)]);
            act(&mut t, P0, c, "+2/+2", &[]).unwrap();
            assert!(!t.on_battlefield(g));
            t.resolve_all();
            assert_eq!(t.pt(c), (3, 3));
        }),
        ("Foratog", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Foratog");
            let f = pay(&mut t, P0, "G");
            let f2 = t.battlefield(P0, "Forest");
            act(&mut t, P0, c, "+2/+2", &[]).unwrap();
            assert_eq!(
                [f[0], f2].iter().filter(|x| t.on_battlefield(**x)).count(),
                1,
                "one Forest tapped for {{G}}, one sacrificed"
            );
            t.resolve_all();
            assert_eq!(t.pt(c), (3, 4));
        }),
        ("Carrion Howler", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Carrion Howler");
            self_pump(&mut t, c, "+2/-1", (2, -1));
            assert_eq!(t.life(P0), 19);
        }),
        ("Shipwreck Moray", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Shipwreck Moray");
            assert!(act(&mut t, P0, c, "+2/-2", &[]).is_err(), "no energy");
            t.clear_answers();
            set_energy(&mut t, P0, 2);
            self_pump(&mut t, c, "+2/-2", (2, -2));
            assert_eq!(energy(&t, P0), 1);
        }),
        ("Ferrovore", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Ferrovore");
            pay(&mut t, P0, "R");
            let o = t.battlefield(P0, "Ornithopter");
            self_pump(&mut t, c, "+3/+0", (3, 0));
            assert!(!t.on_battlefield(o));
        }),
        ("Quillspike", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Quillspike");
            pay(&mut t, P0, "G");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, c, "+3/+3", &[]).is_err(),
                "no -1/-1 counter"
            );
            t.clear_answers();
            add_counters(&mut t, b, "-1/-1", 1);
            act(&mut t, P0, c, "+3/+3", &[]).unwrap();
            assert_eq!(t.counters(b, "-1/-1"), 0);
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 4));
        }),
        ("Boa Constrictor", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Boa Constrictor");
            act(&mut t, P0, c, "+3/+3", &[]).unwrap();
            assert!(t.obj_now(c).tapped);
            t.resolve_all();
            assert_eq!(t.pt(c), (6, 6));
            next_turn(&mut t);
            assert_eq!(t.pt(c), (3, 3));
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg1a_self_keyword_grants() {
    cr!("602.2", "118.3", "611.2a", "514.2", "107.4e", "107.4f", "107.4h");
    let rows: &[Row] = &[
        ("Pitiless Pontiff", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Pitiless Pontiff");
            pay(&mut t, P0, "1");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_gains(&mut t, c, "deathtouch", &[K::Deathtouch, K::Indestructible]);
            assert!(!t.on_battlefield(b));
        }),
        ("Corpse Blockade", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Corpse Blockade");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_gains(&mut t, c, "deathtouch", &[K::Deathtouch]);
            assert!(!t.on_battlefield(b));
        }),
        ("Riveteers Initiate", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Riveteers Initiate");
            let l = pay(&mut t, P0, "1G");
            act(&mut t, P0, c, "deathtouch", &[]).unwrap();
            assert!(all_tapped(&t, &l), "{{B/G}} paid with {{G}}");
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(K::Deathtouch));
        }),
        ("Fallaji Chaindancer", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Fallaji Chaindancer");
            pay(&mut t, P0, "2");
            self_gains(&mut t, c, "double strike", &[K::DoubleStrike]);
        }),
        ("Cabaretti Initiate", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Cabaretti Initiate");
            pay(&mut t, P0, "2W");
            self_gains(&mut t, c, "double strike", &[K::DoubleStrike]);
        }),
        ("Scornful Aether-Lich", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Scornful Aether-Lich");
            pay(&mut t, P0, "WB");
            self_gains(&mut t, c, "fear", &[K::Fear, K::Vigilance]);
        }),
        ("Marsh Lurker", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Marsh Lurker");
            t.battlefield(P0, "Island");
            assert!(act(&mut t, P0, c, "fear", &[]).is_err(), "no Swamp");
            t.clear_answers();
            let s = t.battlefield(P0, "Swamp");
            self_gains(&mut t, c, "fear", &[K::Fear]);
            assert!(!t.on_battlefield(s));
        }),
        ("Face of Fear", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Face of Fear");
            pay(&mut t, P0, "2B");
            t.hand(P0, "Grizzly Bears");
            self_gains(&mut t, c, "fear", &[K::Fear]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Hooded Kavu", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hooded Kavu");
            pay(&mut t, P0, "B");
            self_gains(&mut t, c, "fear", &[K::Fear]);
        }),
        ("Dwarven Strike Force", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Dwarven Strike Force");
            assert!(
                act(&mut t, P0, c, "first strike", &[]).is_err(),
                "empty hand"
            );
            t.clear_answers();
            t.hand(P0, "Grizzly Bears");
            self_gains(&mut t, c, "first strike", &[K::FirstStrike, K::Haste]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "the random card");
        }),
        ("Patrol Hound", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Patrol Hound");
            t.hand(P0, "Grizzly Bears");
            self_gains(&mut t, c, "first strike", &[K::FirstStrike]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Boreal Griffin", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Boreal Griffin");
            t.battlefield(P0, "Plains");
            assert!(act(&mut t, P0, c, "first strike", &[]).is_err(), "not snow");
            t.clear_answers();
            t.battlefield(P0, "Snow-Covered Plains");
            self_gains(&mut t, c, "first strike", &[K::FirstStrike]);
        }),
        ("Grotesque Hybrid", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Grotesque Hybrid");
            t.hand(P0, "Grizzly Bears");
            act(&mut t, P0, c, "discard a card", &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(K::Flying));
            assert_eq!(
                t.obj_now(c).chars.keyword_count(K::Protection),
                2,
                "from green and white"
            );
            // Protection from green: a green spell can't target it.
            t.lands(P1, "Forest", 1);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let gg = t.hand(P1, "Giant Growth");
            t.cast(P1, gg).target(theirs).go();
            let ch = super::structure_activated_2::target_choices(&t, P1)
                .pop()
                .unwrap();
            assert!(!ch.contains(&Entity::Object(c)));
            t.resolve_all();
            protection(
                &mut t,
                c,
                &["Grizzly Bears", "Savannah Lions"],
                &["Raging Goblin"],
            );
            next_turn(&mut t);
            assert!(!t.obj_now(c).has_keyword(K::Flying));
            assert!(!t.obj_now(c).has_keyword(K::Protection));
        }),
        ("Shadowcloak Vampire", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Shadowcloak Vampire");
            self_gains(&mut t, c, "flying", &[K::Flying]);
            assert_eq!(t.life(P0), 18);
        }),
        ("Coastal Hornclaw", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Coastal Hornclaw");
            let l = t.battlefield(P0, "Island");
            self_gains(&mut t, c, "flying", &[K::Flying]);
            assert!(!t.on_battlefield(l));
        }),
        ("Thermal Navigator", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Thermal Navigator");
            let o = t.battlefield(P0, "Ornithopter");
            // It's an artifact itself; sacrifice the Ornithopter.
            t.answer_choose(P0, &[Entity::Object(o)]);
            act(&mut t, P0, c, "flying", &[]).unwrap();
            assert!(!t.on_battlefield(o) && t.on_battlefield(c));
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(K::Flying));
        }),
        ("Merrow Wavebreakers", || {
            ruling!(
                "Merrow Wavebreakers",
                "If the permanent is already untapped"
            );
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Merrow Wavebreakers");
            pay(&mut t, P0, "1U");
            assert!(
                act(&mut t, P0, c, "flying", &[]).is_err(),
                "{{Q}}: it's untapped"
            );
            t.clear_answers();
            t.g.tap(c);
            act(&mut t, P0, c, "flying", &[]).unwrap();
            assert!(!t.obj_now(c).tapped, "untapped as the cost");
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(K::Flying));
        }),
        ("Fledgling Imp", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Fledgling Imp");
            pay(&mut t, P0, "B");
            t.hand(P0, "Grizzly Bears");
            self_gains(&mut t, c, "flying", &[K::Flying]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Oxidda Daredevil", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Oxidda Daredevil");
            let o = t.battlefield(P0, "Ornithopter");
            self_gains(&mut t, c, "haste", &[K::Haste]);
            assert!(!t.on_battlefield(o));
        }),
        ("Barkhide Troll", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Barkhide Troll");
            pay(&mut t, P0, "1");
            add_counters(&mut t, c, "+1/+1", 1);
            self_gains(&mut t, c, "hexproof", &[K::Hexproof]);
            assert_eq!(t.counters(c, "+1/+1"), 0);
        }),
        ("Reaper of the Wilds", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Reaper of the Wilds");
            pay(&mut t, P0, "1G");
            self_gains(&mut t, c, "hexproof", &[K::Hexproof]);
        }),
        ("Elder Arthur Maxson", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Elder Arthur Maxson");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_gains(&mut t, c, "indestructible", &[K::Indestructible]);
            assert!(!t.on_battlefield(b));
        }),
        ("Bladed Ambassador", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Bladed Ambassador");
            pay(&mut t, P0, "1");
            assert!(
                act(&mut t, P0, c, "indestructible", &[]).is_err(),
                "no oil counter"
            );
            t.clear_answers();
            add_counters(&mut t, c, "oil", 1);
            self_gains(&mut t, c, "indestructible", &[K::Indestructible]);
            assert_eq!(t.counters(c, "oil"), 0);
        }),
        ("Pestilent Souleater", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Pestilent Souleater");
            self_gains(&mut t, c, "infect", &[K::Infect]);
            assert_eq!(t.life(P0), 18, "{{B/P}} paid with 2 life");
        }),
        ("Vector Asp", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Vector Asp");
            pay(&mut t, P0, "B");
            self_gains(&mut t, c, "infect", &[K::Infect]);
        }),
        ("Deeptread Merrow", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Deeptread Merrow");
            pay(&mut t, P0, "U");
            self_gains_and(&mut t, c, "islandwalk", &[K::Landwalk], |t, c| {
                assert_eq!(walks(t, c), vec!["islandwalk"]);
            });
        }),
        ("River Merfolk", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "River Merfolk");
            pay(&mut t, P0, "U");
            self_gains_and(&mut t, c, "mountainwalk", &[K::Landwalk], |t, c| {
                assert_eq!(walks(t, c), vec!["mountainwalk"]);
            });
        }),
        ("Cabal Initiate", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Cabal Initiate");
            t.hand(P0, "Grizzly Bears");
            self_gains(&mut t, c, "lifelink", &[K::Lifelink]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Aethersphere Harvester", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Aethersphere Harvester");
            set_energy(&mut t, P0, 2);
            self_gains(&mut t, c, "lifelink", &[K::Lifelink]);
            assert_eq!(energy(&t, P0), 1);
        }),
        ("Body Dropper", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Body Dropper");
            pay(&mut t, P0, "BR");
            let b = t.battlefield(P0, "Grizzly Bears");
            self_gains(&mut t, c, "menace", &[K::Menace]);
            assert!(!t.on_battlefield(b));
            assert_eq!(t.counters(c, "+1/+1"), 1, "its sacrifice trigger");
        }),
        ("Keeper of Kookus", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Keeper of Kookus");
            pay(&mut t, P0, "R");
            act(&mut t, P0, c, "protection", &[]).unwrap();
            t.resolve_all();
            assert!(t.obj_now(c).has_keyword(K::Protection));
            t.lands(P1, "Mountain", 1);
            let s = t.hand(P1, "Shock");
            t.cast(P1, s).target(P0).go();
            let ch = super::structure_activated_2::target_choices(&t, P1)
                .pop()
                .unwrap();
            assert!(!ch.contains(&Entity::Object(c)), "protection from red");
            t.resolve_all();
            protection(&mut t, c, &["Raging Goblin"], &["Grizzly Bears"]);
            next_turn(&mut t);
            assert!(!t.obj_now(c).has_keyword(K::Protection));
        }),
        ("Resilient Wanderer", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Resilient Wanderer");
            t.hand(P0, "Grizzly Bears");
            color(&mut t, P0, mtg_engine::mana::ManaType::R);
            self_gains_and(&mut t, c, "protection", &[K::Protection], |t, c| {
                protection(t, c, &["Raging Goblin"], &["Savannah Lions"]);
            });
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Radiant, Serra Archangel", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Radiant, Serra Archangel");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, c, "protection", &[]).is_err(),
                "no other flier"
            );
            t.clear_answers();
            let o = t.battlefield(P0, "Ornithopter");
            color(&mut t, P0, mtg_engine::mana::ManaType::G);
            act(&mut t, P0, c, "protection", &[]).unwrap();
            assert!(t.obj_now(o).tapped && !t.obj_now(c).tapped);
            t.resolve_all();
            protection(&mut t, c, &["Grizzly Bears"], &["Raging Goblin"]);
            next_turn(&mut t);
            assert!(
                !t.obj_now(c).has_keyword(K::Protection),
                "until end of turn"
            );
        }),
        ("Hell-Bent Raider", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hell-Bent Raider");
            t.hand(P0, "Grizzly Bears");
            self_gains_and(&mut t, c, "protection", &[K::Protection], |t, c| {
                protection(t, c, &["Savannah Lions"], &["Raging Goblin"]);
            });
            assert_eq!(t.hand_size(P0), 0);
        }),
        ("Soltari Emissary", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Soltari Emissary");
            pay(&mut t, P0, "W");
            self_gains(&mut t, c, "shadow", &[K::Shadow]);
        }),
        ("Sturdy Hatchling", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Sturdy Hatchling");
            pay(&mut t, P0, "U");
            self_gains(&mut t, c, "shroud", &[K::Shroud]);
        }),
        ("Frost Raptor", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Frost Raptor");
            t.battlefield(P0, "Snow-Covered Island");
            t.battlefield(P0, "Island");
            assert!(
                act(&mut t, P0, c, "shroud", &[]).is_err(),
                "one snow source"
            );
            t.clear_answers();
            t.battlefield(P0, "Snow-Covered Forest");
            self_gains(&mut t, c, "shroud", &[K::Shroud]);
        }),
        ("Gnathosaur", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Gnathosaur");
            let o = t.battlefield(P0, "Ornithopter");
            self_gains(&mut t, c, "trample", &[K::Trample]);
            assert!(!t.on_battlefield(o));
        }),
        ("Insatiable Souleater", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Insatiable Souleater");
            self_gains(&mut t, c, "trample", &[K::Trample]);
            assert_eq!(t.life(P0), 18);
        }),
        ("Assassin Initiate", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Assassin Initiate");
            pay(&mut t, P0, "1");
            option(&mut t, P0, 1);
            self_gains(&mut t, c, "your choice", &[K::Deathtouch]);
            assert!(!t.obj_now(c).has_keyword(K::Flying));
        }),
        ("Ezrim, Agency Chief", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Ezrim, Agency Chief");
            pay(&mut t, P0, "1");
            let o = t.battlefield(P0, "Ornithopter");
            option(&mut t, P0, 2);
            self_gains(&mut t, c, "your choice", &[K::Hexproof]);
            assert!(!t.on_battlefield(o));
            assert!(!t.obj_now(c).has_keyword(K::Lifelink));
        }),
    ];
    run_rows(rows);
}
