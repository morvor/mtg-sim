//! Scratch (reviewer): situations of my own.
#![allow(dead_code, unused_imports)]
use mtg_engine::ability::*;
use mtg_engine::card::{card, CardDef};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[path = "cr/r614_audit_common.rs"]
mod r614_audit_common;
#[path = "cr/r612_recompiled_text.rs"]
mod r612;
use r614_audit_common::{cast_resolve, plus_counters, replacement_choices};

fn yesno(t: &TestGame, p: PlayerId) -> usize {
    t.asked().iter().filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. })).count()
}
fn mana(t: &mut TestGame, p: PlayerId, ty: ManaType, n: u32) {
    t.g.players[p.idx()].mana_pool.add_type(ty, n);
}
fn become_copy(t: &mut TestGame, what: ObjectId, of: ObjectId) {
    let copy = Effect::BecomeCopy { what: Sel::Target(0), of: Sel::Target(1), duration: Duration::EndOfTurn };
    let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
    ctx.targets = vec![vec![what.into()], vec![of.into()]];
    t.g.exec(&copy, &mut ctx);
    t.g.recompute();
}
fn attach(t: &mut TestGame, a: ObjectId, to: ObjectId) {
    t.g.attach(a, Entity::Object(to));
    t.g.recompute();
}

#[test]
fn a01_prison_term_only_what_it_can_enchant() {
    for (name, can) in [("Grizzly Bears", true), ("Black Knight", false)] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        let aura = t.battlefield(P0, "Prison Term");
        attach(&mut t, aura, giant);
        t.answer_yes(P0, true);
        let new = t.enter(P1, name);
        t.resolve_all();
        assert_eq!(yesno(&t, P0), can as usize, "{name}");
        let to = if can { new } else { giant };
        assert_eq!(t.obj_now(aura).attached_to, Some(Entity::Object(to)), "{name}");
    }
}

#[test]
fn a02_assault_suit() {
    for on in [true, false] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        let suit = t.battlefield(P0, "Assault Suit");
        if on { attach(&mut t, suit, giant); }
        t.answer_yes(P0, true);
        t.advance_to(P1, Step::Draw);
        assert_eq!(yesno(&t, P0), on as usize, "{on}");
        assert_eq!(t.obj_now(giant).controller, if on { P1 } else { P0 });
    }
}

/// Wear // Tear: only Tear has a target.
#[test]
fn a03_chaos_wand_split() {
    for (perm, can) in [("Glorious Anthem", true), ("Hill Giant", false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let x = t.battlefield(P1, perm);
        // (The Wand itself is an artifact, a target for Wear.)
        let wand = t.battlefield(P1, "Chaos Wand");
        t.battlefield(P1, "Leonin Abunas");
        t.lands(P1, "Wastes", 4);
        t.set_step(P1, Step::PrecombatMain);
        t.library_top(P0, "Wear // Tear");
        t.answer_yes(P1, true);
        t.answer_targets(P1, &[Entity::Player(P0)]);
        t.activate(P1, wand, 0, &[Entity::Player(P0)]).unwrap();
        t.resolve_all();
        println!("{perm}: asked {} gone {}", yesno(&t, P1), !t.on_battlefield(x));
        println!("{:?}", t.asked().iter().map(|(p, d)| format!("{p:?} {d:?}").chars().take(200).collect::<String>()).collect::<Vec<_>>());
        let _ = can;
    }
}

fn zombies(t: &TestGame) -> usize { t.named_on_battlefield("Zombie Token").len() }

#[test]
fn b01_discards() {
    // Whole hands, chosen by nobody.
    let board = |players: usize| {
        let mut t = TestGame::new(players);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Waste Not");
        t.battlefield(P1, "Library of Leng");
        for _ in 0..4 { t.answer_yes(P1, true); }
        t
    };
    let mut t = board(2);
    let m = t.battlefield(P0, "Mindslicer");
    t.hand(P0, "Shock");
    t.hand(P1, "Grizzly Bears");
    t.g.destroy(m, None);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 0);
    let top = *t.g.player(P1).library.last().unwrap();
    assert_eq!(t.obj(top).chars.name, "Grizzly Bears");
    assert_eq!(zombies(&t), 0, "Mindslicer {}", t.dump_log());

    // Three cards each, with only two in either hand: all chosen, set aside and revealed.
    let mut t = board(2);
    t.hand(P0, "Shock"); t.hand(P0, "Shock");
    t.hand(P1, "Grizzly Bears"); t.hand(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Delirium Skeins", &[]);
    assert_eq!(t.hand_size(P1), 0);
    assert_eq!(t.graveyard_size(P1), 0);
    assert_eq!(zombies(&t), 2, "Skeins {}", t.dump_log());

    // At random.
    let mut t = board(2);
    for _ in 0..3 { t.library_top(P1, "Grizzly Bears"); t.library_top(P0, "Forest"); }
    cast_resolve(&mut t, P0, "Burning Inquiry", &[]);
    assert_eq!(t.hand_size(P1), 0);
    assert_eq!(t.graveyard_size(P1), 0, "{}", t.dump_log());
    assert_eq!(zombies(&t), 0, "Inquiry {}", t.dump_log());

    // Each player, one of whom has no card.
    let mut t = board(2);
    t.hand(P1, "Grizzly Bears");
    let lili = t.battlefield(P0, "Liliana of the Veil");
    t.g.obj_mut(lili).counters.insert("loyalty".into(), 3);
    t.g.recompute();
    t.activate(P0, lili, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.graveyard_size(P1), 0);
    assert_eq!(zombies(&t), 1, "Liliana {}", t.dump_log());

    // Kroxa with one opponent, and with two.
    for (n, life) in [(2, 17), (3, 20)] {
        let mut t = board(n);
        t.hand(P1, "Grizzly Bears");
        if n == 3 { t.hand(P2, "Shock"); }
        t.enter(P0, "Kroxa, Titan of Death's Hunger");
        t.resolve_all();
        assert_eq!(t.graveyard_size(P1), 0);
        assert_eq!(t.life(P1), life, "{n} {}", t.dump_log());
        assert_eq!(zombies(&t), n - 2, "{n}");
    }
}

#[test]
fn c01_copy_of_a_kicked_spell() {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let s = t.hand(P0, "Skizzik");
    t.lands(P0, "Mountain", 5);
    let spell = t.cast(P0, s).kicked(true).go();
    let dm = t.hand(P0, "Double Major");
    mana(&mut t, P0, ManaType::G, 1);
    mana(&mut t, P0, ManaType::U, 1);
    t.cast(P0, dm).target(spell).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Skizzik").len(), 2);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.named_on_battlefield("Skizzik").len(), 2, "{}", t.dump_log());
}

#[test]
fn c02_evoked_then_a_copy_in_response() {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let giant = t.battlefield(P1, "Hill Giant");
    let m = t.hand(P0, "Mulldrifter");
    t.lands(P0, "Island", 3);
    t.cast(P0, m).method(CastMethod::Keyword(KeywordKind::Evoke)).go();
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    become_copy(&mut t, m, giant);
    assert_eq!(t.obj_now(m).chars.name, "Hill Giant");
    t.resolve_all();
    assert!(!t.on_battlefield(m), "{}", t.dump_log());
}

#[test]
fn c03_kicked_then_merged() {
    for (kicked, top) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let s = t.hand(P0, "Skizzik");
        t.lands(P0, "Mountain", 5);
        t.cast(P0, s).kicked(kicked).go();
        t.resolve_all();
        let s = t.g.current(s);
        let h = t.hand(P0, "Dreamtail Heron");
        mana(&mut t, P0, ManaType::U, 4);
        t.g.turn.priority = Some(P0);
        t.cast(P0, h).method(CastMethod::Keyword(KeywordKind::Mutate)).target(s).go();
        t.answer(P0, DecisionKind::Option, Answer::Index(usize::from(!top)));
        t.resolve_all();
        assert!(merge::is_merged(&t.g, s), "{}", t.dump_log());
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.on_battlefield(s), kicked, "{kicked} {top} {}", t.dump_log());
    }
}

/// The copy of an imprinted card is cast, and can be kicked.
#[test]
fn c04_a_copy_of_a_card_that_is_cast_kicked() {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.hand(P0, "Burst Lightning");
    t.answer_yes(P0, true);
    let burst = *t.g.player(P0).hand.last().unwrap();
    t.answer_choose(P0, &[burst.into()]);
    let scepter = t.enter(P0, "Isochron Scepter");
    t.resolve_all();
    assert!(t.in_exile("Burst Lightning"), "{}", t.dump_log());
    t.lands(P0, "Mountain", 6);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.activate(P0, scepter, 0, &[]).unwrap();
    t.resolve_all();
    println!("{:?}", t.asked().iter().map(|(p, d)| format!("{p:?} {d:?}").chars().take(160).collect::<String>()).collect::<Vec<_>>());
    assert_eq!(t.life(P1), 16, "{}", t.dump_log());
}

/// Two Adaptive Automatons, one becomes a copy of the other (each chose a type).
#[test]
fn c05_a_choice_made_for_the_printed_ability() {
    let mut t = TestGame::new(2);
    let piker = t.battlefield(P0, "Goblin Piker");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.answer(P0, DecisionKind::Option, Answer::Text("Goblin".into()));
    let a = t.enter(P0, "Adaptive Automaton");
    t.answer(P0, DecisionKind::Option, Answer::Text("Elf".into()));
    let b = t.enter(P0, "Adaptive Automaton");
    assert_eq!((t.pt(piker), t.pt(elves)), ((3, 2), (2, 2)));
    become_copy(&mut t, a, b);
    assert_eq!((t.pt(piker), t.pt(elves)), ((2, 1), (2, 2)), "{}", t.dump_log());
    let giant = t.battlefield(P0, "Hill Giant");
    become_copy(&mut t, giant, b);
    assert_eq!((t.pt(piker), t.pt(elves)), ((2, 1), (2, 2)));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!((t.pt(piker), t.pt(elves)), ((3, 2), (2, 2)));
}

#[test]
fn d01_soul_tithe_moved() {
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let a = t.battlefield(P0, "Soul Tithe");
    attach(&mut t, a, giant);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    attach(&mut t, a, bears);
    t.lands(P1, "Plains", 3);
    t.answer_yes(P1, true);
    t.resolve_all();
    assert!(!t.on_battlefield(giant) && t.on_battlefield(bears), "{}", t.dump_log());
}

#[test]
fn d02_erosion_moved() {
    let mut t = TestGame::new(2);
    let one = t.battlefield(P1, "Forest");
    let two = t.battlefield(P1, "Island");
    let a = t.battlefield(P0, "Erosion");
    attach(&mut t, a, one);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    attach(&mut t, a, two);
    t.answer_yes(P1, false);
    t.answer_yes(P1, false);
    t.resolve_all();
    assert!(!t.on_battlefield(one) && t.on_battlefield(two), "{}", t.dump_log());
}

#[test]
fn d03_unnatural_hunger() {
    // (another creature there, the Aura moved to it in response, life lost)
    for (other, moved) in [(true, true), (true, false), (false, false)] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        let bears = other.then(|| t.battlefield(P1, "Grizzly Bears"));
        let a = t.battlefield(P0, "Unnatural Hunger");
        attach(&mut t, a, giant);
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if moved { attach(&mut t, a, bears.unwrap()); }
        t.answer_yes(P1, true);
        t.resolve_all();
        assert_eq!(t.life(P1), if other { 20 } else { 17 }, "{other} {moved} {}", t.dump_log());
        assert!(t.on_battlefield(giant));
        if let Some(b) = bears { assert!(!t.on_battlefield(b)); }
    }
}

#[test]
fn e01_a_channeled_artifact_source() {
    for (cop, prevented) in [("Circle of Protection: Artifacts", true), ("Circle of Protection: Red", true), ("Circle of Protection: Blue", false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let c = t.battlefield(P1, cop);
        t.lands(P1, "Plains", 2);
        t.lands(P0, "Mountain", 2);
        let sniper = t.hand(P0, "Twinshot Sniper");
        t.activate(P0, sniper, 0, &[Entity::Player(P1)]).unwrap();
        let card = t.g.current(sniper);
        t.answer_choose(P1, &[card.into()]);
        t.activate(P1, c, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.life(P1), if prevented { 20 } else { 18 }, "{cop} {}", t.dump_log());
    }
    // Torbran: a red source.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Torbran, Thane of Red Fell");
    t.lands(P0, "Mountain", 2);
    let sniper = t.hand(P0, "Twinshot Sniper");
    t.activate(P0, sniper, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
}

#[test]
fn f01_purphoros_enters() {
    // Devotion of 4 without him: he enters as no creature, and is one at once afterward.
    for (extra, tapped) in [(1, false), (2, true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Authority of the Consuls");
        t.battlefield(P0, "Goblin Chainwhirler");
        for _ in 0..extra { t.battlefield(P0, "Goblin Piker"); }
        let p = t.enter(P0, "Purphoros, God of the Forge");
        t.settle();
        assert!(t.obj_now(p).chars.is_creature());
        assert_eq!(t.obj_now(p).tapped, tapped, "{extra}");
    }
}

#[test]
fn g01_final_chapter_once() {
    for doubling in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        if doubling { t.battlefield(P0, "Doubling Season"); }
        t.battlefield(P0, "Narci, Fable Singer");
        let s = t.battlefield(P0, "Fall of the Thran");
        t.g.obj_mut(s).counters.insert("lore".into(), 1);
        for _ in 0..4 { t.graveyard(P0, "Forest"); t.graveyard(P1, "Forest"); }
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        let n = t.stack_len();
        t.resolve_all();
        println!("doubling {doubling}: {n} triggers, lore {}, life {} {}", t.counters(s, "lore"), t.life(P0), t.life(P1));
        assert_eq!(n, if doubling { 2 } else { 1 });
        assert_eq!(t.life(P1), if doubling { 14 } else { 20 }, "{}", t.dump_log());
        assert_eq!(t.life(P0), if doubling { 26 } else { 20 });
    }
}

#[test]
fn h01_savor_the_moment_alone() {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.tap(bears);
    cast_resolve(&mut t, P0, "Savor the Moment", &[]);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.g.turn.extra && t.obj(bears).tapped);
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj(bears).tapped);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj(bears).tapped);
}

/// Anje's ability has triggered this turn; with "Goblin" for "Vampire" it's still that ability.
#[test]
fn i01_once_each_turn_after_a_text_change() {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let anje = t.enter(P0, "Anje, Maid of Dishonor");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Blood Token").len(), 1);
    t.answer(P0, DecisionKind::Option, Answer::Text("Vampire".into()));
    t.answer(P0, DecisionKind::Option, Answer::Text("Goblin".into()));
    t.lands(P0, "Island", 1);
    let evo = t.hand(P0, "Artificial Evolution");
    t.cast(P0, evo).target(anje).go();
    t.resolve_all();
    assert!(t.obj_now(anje).chars.has_subtype("Goblin"), "{:?}", t.asked().last());
    t.enter(P0, "Goblin Piker");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Blood Token").len(), 1, "{}", t.dump_log());
    t.advance_to(P1, Step::PrecombatMain);
    t.enter(P0, "Goblin Piker");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Blood Token").len(), 2, "{}", t.dump_log());
}

#[test]
fn z01_other_words() {
    let mut bad = vec![];
    for (from, to) in [
        ("blue", "black"), ("red", "green"), ("white", "red"),
        ("Island", "Forest"), ("Mountain", "Swamp"),
        ("Human", "Bird"), ("Soldier", "Beast"), ("Dragon", "Goblin"), ("Vampire", "Wolf"),
        ("Merfolk", "Elf"), ("Sliver", "Cat"), ("Elemental", "Wizard"), ("Spirit", "Ape"), ("Wolf", "Elf"),
    ] {
        for (c, d) in r612::differences(from, to) {
            if !r612::is_expected(&c, &d) { bad.push(format!("{c} ({from} to {to}): {d}")); }
        }
    }
    println!("{} differences\n{}", bad.len(), bad.join("\n"));
}
