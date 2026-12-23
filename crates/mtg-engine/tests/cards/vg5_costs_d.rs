//! verified-gap-5: statics that change what a spell costs to cast: "reveal a [type] card or
//! pay {N}", cost increases and reductions, and alternative costs with a condition. Each
//! case casts a spell with exactly the mana it should cost (refused with one mana less) and
//! shows the condition false, or a decoy the text doesn't cover, at the full cost.

#![allow(dead_code)]

use super::vg5_common::*;
use super::vg5_keywords_common::target_range;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::events::MoveCause;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::reveal::is_revealed;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Puts the lands that make the mana `m` spells ("UCC": one blue, two colorless) onto `p`'s
/// battlefield.
pub fn mana(t: &mut TestGame, p: PlayerId, m: &str) -> Vec<ObjectId> {
    m.chars()
        .map(|c| {
            let l = match c {
                'W' => "Plains",
                'U' => "Island",
                'B' => "Swamp",
                'R' => "Mountain",
                'G' => "Forest",
                'C' => "Wastes",
                _ => panic!("no mana {c:?}"),
            };
            t.battlefield(p, l)
        })
        .collect()
}

/// The ways `p` could cast `card` now, with the mana available.
pub fn ways(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    t.g.recompute();
    t.g.turn.priority = Some(p);
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

/// Taps every permanent `p` controls that could produce mana.
pub fn tap_out(t: &mut TestGame, p: PlayerId) {
    let ls: Vec<_> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|l| t.obj_now(*l).controller == p && t.obj_now(*l).is(CardType::Land))
            .collect();
    for l in ls {
        t.g.tap(l);
    }
    assert_eq!(t.g.max_mana_available(p), 0, "{p:?} has no mana");
}

/// `p` casts `card` with exactly the mana `m` available: refused with its last mana missing,
/// cast with all of it, every land tapped. Returns the spell, on the stack.
pub fn cast_for(
    t: &mut TestGame,
    p: PlayerId,
    card: ObjectId,
    m: &str,
    targets: &[Entity],
) -> ObjectId {
    let name = t.obj_now(card).chars.name.to_string();
    assert_eq!(t.g.max_mana_available(p), 0, "{name}: no other mana");
    if !m.is_empty() {
        mana(t, p, &m[..m.len() - 1]);
        assert!(
            t.cast(p, card).targets_each(targets).try_go().is_err(),
            "{name} isn't cast with one mana less than {m}"
        );
        t.clear_answers();
        mana(t, p, &m[m.len() - 1..]);
    }
    let s = t.cast(p, card).targets_each(targets).go();
    assert_eq!(
        t.g.max_mana_available(p),
        0,
        "{name} costs all of the mana {m}"
    );
    s
}

/// `p` casts `name` from hand for exactly the mana `m` (see [`cast_for`]) and it resolves.
pub fn costs(t: &mut TestGame, p: PlayerId, name: &str, m: &str, targets: &[Entity]) -> ObjectId {
    let c = t.hand(p, name);
    let s = cast_for(t, p, c, m, targets);
    t.resolve_all();
    s
}

/// `p`'s way of casting `card` other than normally, with exactly the mana `m`: no such way
/// with its last mana missing, just one with all of it.
pub fn other_way(t: &mut TestGame, p: PlayerId, card: ObjectId, m: &str) -> CastMethod {
    assert_eq!(t.g.max_mana_available(p), 0, "no other mana");
    if !m.is_empty() {
        mana(t, p, &m[..m.len() - 1]);
        assert_eq!(ways(t, p, card), vec![], "not with one mana less than {m}");
        mana(t, p, &m[m.len() - 1..]);
    }
    let w = ways(t, p, card);
    assert_eq!(w.len(), 1, "one way to cast it for {m}: {w:?}");
    assert_ne!(w[0], CastMethod::Normal, "not for its mana cost");
    w[0].clone()
}

/// `p` casts `card` for its alternative cost, exactly the mana `m` (see [`other_way`]).
/// Returns the spell, on the stack.
pub fn cast_other_way(
    t: &mut TestGame,
    p: PlayerId,
    card: ObjectId,
    m: &str,
    targets: &[Entity],
) -> ObjectId {
    let w = other_way(t, p, card, m);
    let s = t.cast(p, card).method(w).targets_each(targets).go();
    assert_eq!(t.g.max_mana_available(p), 0, "it costs all of the mana {m}");
    s
}

/// One target per slot.
trait TargetsEach {
    fn targets_each(self, es: &[Entity]) -> Self;
}
impl TargetsEach for CastBuilder<'_> {
    fn targets_each(mut self, es: &[Entity]) -> Self {
        for e in es {
            self = self.target(*e);
        }
        self
    }
}

/// `p` casts a Lightning Bolt (paid with a Mountain added for it) at `e`.
fn bolt(t: &mut TestGame, p: PlayerId, e: Entity) {
    t.lands(p, "Mountain", 1);
    let b = t.hand(p, "Lightning Bolt");
    t.cast(p, b).target(e).go();
    t.resolve_all();
}

/// `card` leaves the battlefield.
fn gone(t: &mut TestGame, card: ObjectId) {
    let c = t.g.current(card);
    t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
    t.g.recompute();
}

/// "As an additional cost to cast ~, reveal a [type] card from your hand or pay {N}": `n`
/// has the mana cost `base` and the cost to pay is as many colorless mana as `extra`; `kin`
/// is a card of the type, `permanent` another (a permanent) and `decoy` one that only
/// mentions it.
#[allow(clippy::too_many_arguments)]
fn reveal_or_pay(
    t: &mut TestGame,
    n: &str,
    base: &str,
    extra: &str,
    kin: &str,
    permanent: &str,
    decoy: &str,
) {
    let full = format!("{base}{extra}");
    // Nothing to reveal: the decoy isn't a card of the type, the spell being cast isn't in
    // hand, a permanent and an opponent's card aren't cards in P0's hand. So {N} is paid.
    let d = t.hand(P0, decoy);
    let foes = t.hand(P1, kin);
    t.battlefield(P0, permanent);
    let c = t.hand(P0, n);
    let s = cast_for(t, P0, c, &full, &[]);
    assert!(!is_revealed(&t.g, d), "{decoy} isn't revealed");
    assert!(!is_revealed(&t.g, foes), "P1's card isn't revealed");
    t.resolve_all();
    assert!(t.on_battlefield(s), "{n} resolved");

    // With a card of the type in hand, it's revealed and stays there.
    let mut t = TestGame::new(2);
    let k = t.hand(P0, kin);
    let c = t.hand(P0, n);
    let s = cast_for(&mut t, P0, c, base, &[]);
    assert!(is_revealed(&t.g, k), "{kin} is revealed");
    assert_eq!(t.zone(k), Zone::Hand(P0), "and stays in hand");
    t.resolve_all();
    assert!(t.on_battlefield(s), "{n} resolved");

    // The player may pay {N} instead, though they could reveal the card.
    let mut t = TestGame::new(2);
    let k = t.hand(P0, kin);
    let c = t.hand(P0, n);
    let lands = mana(&mut t, P0, &full);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.cast(P0, c).go();
    assert_eq!(last_options(&t).len(), 2, "reveal or pay");
    assert!(lands.iter().all(|l| tapped(&t, *l)), "{{N}} was paid");
    assert!(!is_revealed(&t.g, k), "nothing was revealed");
}

#[test]
fn vg5_reveal_a_card_of_the_type_or_pay() {
    cr!("118.8", "601.2b", "601.2f", "701.20a");
    cases(&[
        ("Daring Buccaneer", |t, n| {
            // {R} "As an additional cost to cast this spell, reveal a Pirate card from your
            // hand or pay {2}."
            ruling!(
                "Daring Buccaneer",
                "March of the Drowned is a card that benefits Pirates and features Pirates in its illustration, but it isn’t a Pirate card"
            );
            reveal_or_pay(
                t,
                n,
                "R",
                "CC",
                "Siren Lookout",
                "Siren Lookout",
                "March of the Drowned",
            );
        }),
        ("Sadistic Skymarcher", |t, n| {
            // {2}{B} "As an additional cost to cast this spell, reveal a Vampire card from
            // your hand or pay {1}."
            ruling!(
                "Sadistic Skymarcher",
                "it refers only to a spell or card that has that subtype"
            );
            reveal_or_pay(
                t,
                n,
                "BCC",
                "C",
                "Vampire Nighthawk",
                "Vampire Nighthawk",
                "Call to the Feast",
            );
        }),
        ("Flamekin Bladewhirl", |t, n| {
            // {R} "As an additional cost to cast this spell, reveal an Elemental card from
            // your hand or pay {3}." A kindred enchantment is an Elemental card.
            reveal_or_pay(
                t,
                n,
                "R",
                "CCC",
                "Rebellion of the Flamekin",
                "Air Elemental",
                "Elemental Appeal",
            );
        }),
        ("Wren's Run Vanquisher", |t, n| {
            // {1}{G} "As an additional cost to cast this spell, reveal an Elf card from your
            // hand or pay {3}." A kindred sorcery is an Elf card.
            reveal_or_pay(
                t,
                n,
                "GC",
                "CCC",
                "Elvish Promenade",
                "Elvish Warrior",
                "Elven Rite",
            );
        }),
    ]);
}

#[test]
fn vg5_costs_less_or_more() {
    cr!("118.7", "601.2f");
    cases(&[
        ("Centaur Omenreader", |t, n| {
            // "As long as this creature is tapped, creature spells you cast cost {2} less to
            // cast."
            let o = t.battlefield(P0, n);
            costs(t, P0, "Craw Wurm", "GGCCCC", &[]);
            t.g.tap(o);
            costs(t, P0, "Craw Wurm", "GGCC", &[]);
            costs(t, P0, "Divination", "UCC", &[]);
            // An opponent's creature spell costs its full cost.
            t.set_step(P1, Step::PrecombatMain);
            assert!(tapped(t, o));
            costs(t, P1, "Craw Wurm", "GGCCCC", &[]);
            // Untapped again, the reduction ends.
            t.set_step(P0, Step::PrecombatMain);
            t.g.untap(o);
            costs(t, P0, "Hill Giant", "RCCC", &[]);
        }),
        ("Temur Battlecrier", |t, n| {
            // "During your turn, spells you cast cost {1} less to cast for each creature you
            // control with power 4 or greater." Itself (4/3) and the Air Elemental (4/4)
            // count; Watchwolf (3/3), P1's Air Elemental and Heart of Kiran (a 4/4 Vehicle
            // that's no creature) don't.
            t.battlefield(P0, n);
            t.battlefield(P0, "Heart of Kiran");
            t.battlefield(P0, "Air Elemental");
            t.battlefield(P0, "Watchwolf");
            t.battlefield(P1, "Air Elemental");
            costs(t, P0, "Craw Wurm", "GGCC", &[]);
            // Three now, with the Craw Wurm (6/4); any spell is cheaper, but the reduction
            // is of generic mana only (CR 118.7a).
            costs(t, P0, "Air Elemental", "UU", &[]);
            costs(t, P0, "Divination", "U", &[]);
            // P1's spell on P0's turn, and P0's own on P1's turn, cost their full costs.
            costs(t, P1, "Steady Progress", "UCC", &[]);
            t.set_step(P1, Step::PrecombatMain);
            costs(t, P0, "Steady Progress", "UCC", &[]);
        }),
        ("Irini Sengir", |t, n| {
            // "Green enchantment spells and white enchantment spells cost {2} more to cast."
            // Whoever casts them.
            let i = t.battlefield(P0, n);
            costs(t, P0, "Rancor", "GCC", &[obj(i)]);
            costs(t, P0, "Pacifism", "WCCC", &[obj(i)]);
            costs(t, P1, "Shock", "R", &[pl(P0)]);
            // A blue enchantment, a green and a white spell that aren't enchantments.
            let land = t.battlefield(P1, "Forest");
            t.g.tap(land);
            costs(t, P0, "Spreading Seas", "UC", &[obj(land)]);
            costs(t, P0, "Alpine Grizzly", "GCC", &[]);
            costs(t, P0, "Rally the Peasants", "WCC", &[]);
            t.set_step(P1, Step::PrecombatMain);
            tap_out(t, P1);
            costs(t, P1, "Rancor", "GCC", &[obj(i)]);
            // One that is both green and white is covered once.
            t.set_step(P0, Step::PrecombatMain);
            let c = t.hand(P0, "Mirari's Wake");
            cast_for(t, P0, c, "GWCCCCC", &[]);
            // Without Irini Sengir they cost their mana costs.
            let mut t = TestGame::new(2);
            let i = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            gone(&mut t, i);
            costs(&mut t, P0, "Rancor", "G", &[obj(bears)]);
        }),
        ("Uncle Iroh", |t, n| {
            // "Lesson spells you cast cost {1} less to cast."
            ruling!(
                "Uncle Iroh",
                "The mana value of the spell remains unchanged, no matter what the total cost to cast it was"
            );
            let i = t.battlefield(P0, n);
            let c = t.hand(P0, "Introduction to Prophecy");
            let s = cast_for(t, P0, c, "CC", &[]);
            assert_eq!(t.g.mana_value_of(s), 3, "its mana value is still 3");
            t.resolve_all();
            costs(t, P0, "Divination", "UCC", &[]);
            t.set_step(P1, Step::PrecombatMain);
            costs(t, P1, "Introduction to Prophecy", "CCC", &[]);
            t.set_step(P0, Step::PrecombatMain);
            gone(t, i);
            costs(t, P0, "Introduction to Prophecy", "CCC", &[]);
        }),
        ("Racers' Scoreboard", |t, n| {
            // "Max speed — Spells you cast cost {1} less to cast." Max speed is 4.
            cr!("702.178a", "702.179e");
            t.battlefield(P0, n);
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            costs(t, P0, "Divination", "UCC", &[]);
            t.g.players[0].speed = Some(4);
            t.g.recompute();
            costs(t, P0, "Divination", "UC", &[]);
            costs(t, P0, "Hill Giant", "RCC", &[]);
            // An opponent's spells cost their full costs, though they have max speed too.
            t.set_step(P1, Step::PrecombatMain);
            costs(t, P1, "Divination", "UCC", &[]);
        }),
        ("Urza's Filter", |t, n| {
            // "Multicolored spells cost {2} less to cast." Whoever casts them.
            cr!("105.2b", "118.7a");
            t.battlefield(P0, n);
            costs(t, P0, "Rhox Brute", "RG", &[]);
            // Generic mana only: {1}{G}{W} and {G}{W} both cost {G}{W}.
            costs(t, P0, "Centaur Healer", "GW", &[]);
            costs(t, P0, "Watchwolf", "GW", &[]);
            // A monocolored and a colorless spell.
            costs(t, P0, "Hill Giant", "RCCC", &[]);
            costs(t, P0, "Introduction to Prophecy", "CCC", &[]);
            t.set_step(P1, Step::PrecombatMain);
            costs(t, P1, "Rhox Brute", "RG", &[]);
            // Exactly {2}: {3}{G}{W} costs {1}{G}{W}.
            t.set_step(P0, Step::PrecombatMain);
            let c = t.hand(P0, "Mirari's Wake");
            cast_for(t, P0, c, "GWC", &[]);
            let mut t = TestGame::new(2);
            let f = t.battlefield(P0, n);
            gone(&mut t, f);
            costs(&mut t, P0, "Rhox Brute", "RGCC", &[]);
        }),
        ("Gran-Gran", |t, n| {
            // "Noncreature spells you cast cost {1} less to cast as long as there are three
            // or more Lesson cards in your graveyard."
            t.battlefield(P0, n);
            t.graveyard(P0, "Introduction to Prophecy");
            t.graveyard(P0, "Introduction to Annihilation");
            // Two Lessons, a card that isn't one, and one in P1's graveyard: no reduction.
            t.graveyard(P0, "Opt");
            t.graveyard(P1, "Introduction to Prophecy");
            costs(t, P0, "Divination", "UCC", &[]);
            let third = t.graveyard(P0, "Introduction to Prophecy");
            costs(t, P0, "Divination", "UC", &[]);
            costs(t, P0, "Hill Giant", "RCCC", &[]);
            // Four Lessons: still {1} less.
            let fourth = t.graveyard(P0, "Introduction to Annihilation");
            costs(t, P0, "Divination", "UC", &[]);
            gone(t, fourth);
            t.set_step(P1, Step::PrecombatMain);
            costs(t, P1, "Divination", "UCC", &[]);
            t.set_step(P0, Step::PrecombatMain);
            gone(t, third);
            costs(t, P0, "Divination", "UCC", &[]);
        }),
        ("Thalia, the Survivor", |t, n| {
            // "Noncreature spells your opponents cast cost {1} more to cast." (Each opponent.)
            *t = TestGame::new(3);
            let th = t.battlefield(P0, n);
            costs(t, P0, "Divination", "UCC", &[]);
            t.set_step(P1, Step::PrecombatMain);
            costs(t, P1, "Divination", "UCCC", &[]);
            costs(t, P1, "Hill Giant", "RCCC", &[]);
            // An artifact creature spell is a creature spell; an artifact spell isn't.
            costs(t, P1, "Ornithopter", "", &[]);
            costs(t, P1, "Bonesplitter", "CC", &[]);
            t.set_step(P2, Step::PrecombatMain);
            costs(t, P2, "Divination", "UCCC", &[]);
            gone(t, th);
            costs(t, P2, "Divination", "UCC", &[]);
        }),
    ]);
}

/// "If an opponent controls a [`theirs`] and you control a [`mine`], you may cast ~ without
/// paying its mana cost." Checks each half of the condition false, and it true with an
/// opponent's basic land. Returns a three-player game in which it's true (with P2's
/// `theirs` and P0's `mine`, both nonbasic-named snow lands, and no mana available), the
/// card in P0's hand and the way of casting it; P0 and P1 each control a Siege Mastodon.
fn free_if(n: &str, theirs: &str, mine: &str) -> (TestGame, ObjectId, CastMethod) {
    let game = |lands: &[(PlayerId, &str)]| {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Siege Mastodon");
        t.battlefield(P1, "Siege Mastodon");
        for (p, l) in lands {
            t.battlefield(*p, l);
        }
        tap_out(&mut t, P0);
        let c = t.hand(P0, n);
        (t, c)
    };
    let refused: [&[(PlayerId, &str)]; 5] = [
        &[(P0, mine)],
        &[(P1, theirs)],
        // P0's own land isn't an opponent's, and an opponent's isn't P0's.
        &[(P0, mine), (P0, theirs)],
        &[(P1, mine), (P2, theirs)],
        &[(P0, theirs), (P1, mine)],
    ];
    for lands in refused {
        let (mut t, c) = game(lands);
        assert_eq!(ways(&mut t, P0, c), vec![], "{n} with {lands:?}");
    }
    let (mut t, c) = game(&[(P0, mine), (P1, theirs)]);
    other_way(&mut t, P0, c, "");
    // The lands' types count, not their names.
    let (m, th) = (
        format!("Snow-Covered {mine}"),
        format!("Snow-Covered {theirs}"),
    );
    let (mut t, c) = game(&[(P0, &m), (P2, &th)]);
    let w = other_way(&mut t, P0, c, "");
    (t, c, w)
}

/// [`free_if`], then the creature `n` is cast that way and resolves.
fn free_creature_if(n: &str, theirs: &str, mine: &str) {
    let (mut t, c, w) = free_if(n, theirs, mine);
    let s = t.cast(P0, c).method(w).go();
    assert_eq!(t.stack_len(), 1, "{n} is a spell on the stack");
    t.resolve_all();
    assert!(t.on_battlefield(s), "{n} resolved");
    // It may be cast for its mana cost too, whatever the players control.
    let mut t = TestGame::new(2);
    let c = pay(&mut t, P0, n);
    assert!(ways(&mut t, P0, c).contains(&CastMethod::Normal));
}

/// P1's or P0's Siege Mastodon in a [`free_if`] game.
fn mastodon(t: &TestGame, p: PlayerId) -> ObjectId {
    *t.named_on_battlefield("Siege Mastodon")
        .iter()
        .find(|m| t.obj_now(**m).controller == p)
        .unwrap()
}

#[test]
fn vg5_free_creatures_if_an_opponent_controls_a_land_of_a_type() {
    cr!("118.9", "118.9b", "305.6");
    cases(&[
        ("Deepwood Legate", |_, n| {
            // "If an opponent controls a Forest and you control a Swamp, you may cast this
            // spell without paying its mana cost."
            free_creature_if(n, "Forest", "Swamp");
        }),
        ("Saprazzan Legate", |_, n| {
            // "If an opponent controls a Mountain and you control an Island, you may cast
            // this spell without paying its mana cost."
            free_creature_if(n, "Mountain", "Island");
        }),
        ("Kyren Legate", |_, n| {
            // "If an opponent controls a Plains and you control a Mountain, you may cast this
            // spell without paying its mana cost."
            free_creature_if(n, "Plains", "Mountain");
        }),
        ("Cho-Arrim Legate", |_, n| {
            // "If an opponent controls a Swamp and you control a Plains, you may cast this
            // spell without paying its mana cost."
            free_creature_if(n, "Swamp", "Plains");
        }),
        ("Rushwood Legate", |_, n| {
            // "If an opponent controls an Island and you control a Forest, you may cast this
            // spell without paying its mana cost."
            free_creature_if(n, "Island", "Forest");
        }),
    ]);
}

#[test]
fn vg5_free_spells_if_an_opponent_controls_a_land_of_a_type() {
    cr!("118.9", "118.9b", "305.6");
    cases(&[
        ("Submerge", |_, n| {
            // "If an opponent controls a Forest and you control an Island, you may cast this
            // spell without paying its mana cost. / Put target creature on top of its owner's
            // library."
            let (mut t, c, w) = free_if(n, "Forest", "Island");
            let (mine, theirs) = (mastodon(&t, P0), mastodon(&t, P1));
            // P1 controls it, P2 owns it.
            t.g.objects[theirs.0 as usize].owner = P2;
            let land = t.named_on_battlefield("Snow-Covered Forest")[0];
            t.cast(P0, c).method(w).target(theirs).go();
            offers(&t, &[obj(mine), obj(theirs)], &[obj(land), pl(P1)]);
            t.resolve_all();
            assert_eq!(t.zone(theirs), Zone::Library(P2));
            assert_eq!(top(&t, P2), t.g.current(theirs), "on top");
            assert!(t.on_battlefield(mine));
        }),
        ("Sivvi's Ruse", |_, n| {
            // "If an opponent controls a Mountain and you control a Plains, you may cast this
            // spell without paying its mana cost. / Prevent all damage that would be dealt
            // this turn to creatures you control."
            cr!("615.1");
            let (mut t, c, w) = free_if(n, "Mountain", "Plains");
            t.cast(P0, c).method(w).go();
            t.resolve_all();
            let (mine, theirs) = (mastodon(&t, P0), mastodon(&t, P1));
            let late = t.battlefield(P0, "Siege Mastodon");
            for e in [obj(mine), obj(late), obj(theirs), pl(P0)] {
                bolt(&mut t, P2, e);
            }
            assert_eq!(damage(&t, mine), 0, "prevented");
            assert_eq!(damage(&t, late), 0, "a creature that came later too");
            assert_eq!(damage(&t, theirs), 3, "not P0's creature");
            assert_eq!(t.life(P0), 17, "not a creature");
            after_turn(&mut t);
            bolt(&mut t, P2, obj(mine));
            assert_eq!(damage(&t, mine), 3, "only that turn");
        }),
        ("Massacre", |_, n| {
            // "If an opponent controls a Plains and you control a Swamp, you may cast this
            // spell without paying its mana cost. / All creatures get -2/-2 until end of
            // turn."
            let (mut t, c, w) = free_if(n, "Plains", "Swamp");
            let (mine, theirs) = (mastodon(&t, P0), mastodon(&t, P1));
            let bears = [P0, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
            let skiff = t.battlefield(P1, "Sky Skiff");
            t.cast(P0, c).method(w).go();
            t.resolve_all();
            crewed_later(&mut t, skiff);
            assert_eq!((pt(&mut t, mine), pt(&mut t, theirs)), ((1, 3), (1, 3)));
            assert!(bears.iter().all(|b| !t.on_battlefield(*b)), "2/2s die");
            after_turn(&mut t);
            assert_eq!((pt(&mut t, mine), pt(&mut t, theirs)), ((3, 5), (3, 5)));
        }),
        ("Refreshing Rain", |_, n| {
            // "If an opponent controls a Swamp and you control a Forest, you may cast this
            // spell without paying its mana cost. / Target player gains 6 life."
            let (mut t, c, w) = free_if(n, "Swamp", "Forest");
            let m = mastodon(&t, P0);
            t.cast(P0, c).method(w).target(P1).go();
            offers(&t, &[pl(P0), pl(P1), pl(P2)], &[obj(m)]);
            t.resolve_all();
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 26, 20]);
        }),
    ]);
}

#[test]
fn vg5_alternative_costs_with_a_condition() {
    cr!("118.9", "118.9b", "601.2f");
    cases(&[
        ("Lavaball Trap", |t, n| {
            // {6}{R}{R} "If an opponent had two or more lands enter the battlefield under
            // their control this turn, you may pay {3}{R}{R} rather than pay this spell's
            // mana cost. / Destroy two target lands. Lavaball Trap deals 4 damage to each
            // creature."
            *t = TestGame::new(3);
            let own = t.battlefield(P0, "Island");
            tap_out(t, P0);
            let trap = t.hand(P0, n);
            // Two lands of P0's, one each of P1's and P2's, and a creature of P1's: no
            // opponent had two lands enter.
            for l in [t.enter(P0, "Swamp"), t.enter(P0, "Swamp")] {
                t.g.tap(l);
            }
            t.enter(P2, "Forest");
            let forest = t.enter(P1, "Forest");
            let foes = t.enter(P1, "Siege Mastodon");
            let mine = t.battlefield(P0, "Siege Mastodon");
            let ajani = t.battlefield(P1, "Ajani Goldmane");
            t.resolve_all();
            let first = mana(t, P0, "RRCCC");
            assert_eq!(ways(t, P0, trap), vec![], "one land each");
            first.iter().for_each(|l| {
                let _ = t.g.tap(*l);
            });
            t.enter(P1, "Forest");
            ruling!("Lavaball Trap", "not just ones that entered this turn");
            ruling!("Lavaball Trap", "All creatures are dealt damage");
            let w = other_way(t, P0, trap, "RRCCC");
            t.answer_targets(P0, &[obj(own), obj(forest)]);
            t.cast(P0, trap).method(w).go();
            assert_eq!(t.g.max_mana_available(P0), 0, "five mana");
            offers(t, &[obj(own), obj(forest)], &[obj(foes), pl(P1)]);
            assert_eq!(target_range(t), (2, 2));
            t.resolve_all();
            assert!(!t.on_battlefield(own) && !t.on_battlefield(forest));
            assert_eq!(t.named_on_battlefield("Forest").len(), 2, "the others stay");
            assert_eq!((damage(t, mine), damage(t, foes)), (4, 4));
            assert_eq!(t.counters(ajani, "loyalty"), 4, "creatures only");
            assert_eq!([P0, P1].map(|p| t.life(p)), [20, 20]);
            // It may still be cast for its mana cost; and in another turn only for that.
            ruling!(
                "Lavaball Trap",
                "You may ignore a Trap's alternative cost condition and simply cast it for its normal mana cost"
            );
            let again = t.hand(P0, n);
            mana(t, P0, "RRCCCCCC");
            assert_eq!(ways(t, P0, again).len(), 2, "either cost");
            after_turn(t);
            assert_eq!(ways(t, P0, again), vec![CastMethod::Normal]);
        }),
        ("Admiral's Order", |t, n| {
            // {1}{U}{U} "Raid — If you attacked this turn, you may pay {U} rather than pay
            // this spell's mana cost. / Counter target spell."
            ruling!(
                "Admiral's Order",
                "That creature doesn't have to still be on the battlefield"
            );
            let a = t.battlefield(P0, "Hill Giant");
            t.lands(P1, "Mountain", 2);
            let shock = t.hand(P1, "Shock");
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 17, "it attacked");
            kill(t, a);
            let shock = t.cast(P1, shock).target(P0).go();
            let order = t.hand(P0, n);
            cast_other_way(t, P0, order, "U", &[obj(shock)]);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Shock"));
            assert_eq!(t.life(P0), 20, "countered");
            // The next turn, P0 hasn't attacked.
            next_turn(t);
            tap_out(t, P0);
            let island = t.lands(P0, "Island", 1)[0];
            let shock = t.hand(P1, "Shock");
            let shock = t.cast(P1, shock).target(P0).go();
            let order = t.hand(P0, n);
            assert_eq!(ways(t, P0, order), vec![], "not that turn");
            assert!(!tapped(t, island));
            // It can be cast for its mana cost then.
            t.lands(P0, "Island", 2);
            t.cast(P0, order).target(shock).go();
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "countered");

            // An opponent having attacked doesn't count.
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Island");
            t.lands(P1, "Mountain", 1);
            t.attack(&[(a, pl(P0))], &[]);
            assert_eq!(t.life(P0), 17, "P1 attacked");
            let shock = t.hand(P1, "Shock");
            t.cast(P1, shock).target(P0).go();
            let order = t.hand(P0, n);
            assert_eq!(ways(&mut t, P0, order), vec![], "P0 didn't attack");
        }),
        ("Patrician's Scorn", |t, n| {
            // {3}{W} "If you've cast another white spell this turn, you may cast this spell
            // without paying its mana cost. / Destroy all enchantments."
            let scorn = t.hand(P0, n);
            // A blue spell of P0's and a white one of P1's don't count.
            costs(t, P0, "Divination", "UCC", &[]);
            costs(t, P1, "Rally the Peasants", "WCC", &[]);
            assert_eq!(ways(t, P0, scorn), vec![], "no white spell cast by P0");
            costs(t, P0, "Rally the Peasants", "WCC", &[]);
            let spells = [
                t.battlefield(P0, "Glorious Anthem"),
                t.battlefield(P1, "Glorious Anthem"),
            ];
            let filter = t.battlefield(P1, "Bonesplitter");
            let bears = t.battlefield(P1, "Grizzly Bears");
            cast_other_way(t, P0, scorn, "", &[]);
            t.resolve_all();
            assert!(spells.iter().all(|e| !t.on_battlefield(*e)), "destroyed");
            assert!(t.in_graveyard(P1, "Glorious Anthem"));
            assert!(t.on_battlefield(filter) && t.on_battlefield(bears));
            // In another turn it can be cast only for its mana cost.
            let scorn = t.hand(P0, n);
            other_way(t, P0, scorn, "");
            next_turn(t);
            tap_out(t, P0);
            assert_eq!(ways(t, P0, scorn), vec![], "not cast this turn");
            cast_for(t, P0, scorn, "WCCC", &[]);
        }),
        ("Blasphemous Edict", |t, n| {
            // {3}{B}{B} "You may pay {B} rather than pay this spell's mana cost if there are
            // thirteen or more creatures on the battlefield. / Each player sacrifices
            // thirteen creatures of their choice."
            ruling!(
                "Blasphemous Edict",
                "If a player controls fewer than thirteen creatures when Blasphemous Edict resolves, they will sacrifice all of their creatures"
            );
            cr!("701.21a");
            let edict = t.hand(P0, n);
            let mine = t.lands(P0, "Grizzly Bears", 5);
            t.lands(P1, "Hill Giant", 7);
            // Twelve creatures (artifacts don't count).
            let axe = t.battlefield(P1, "Bonesplitter");
            let swamp = t.battlefield(P0, "Swamp");
            assert_eq!(ways(t, P0, edict), vec![], "twelve creatures");
            t.g.tap(swamp);
            t.battlefield(P1, "Hill Giant");
            cast_other_way(t, P0, edict, "B", &[]);
            t.resolve_all();
            assert!(mine.iter().all(|c| !t.on_battlefield(*c)));
            assert_eq!(gy(t, P0).len(), 6, "five creatures and the Edict");
            assert_eq!(gy(t, P1).len(), 8, "eight creatures");
            assert!(t.on_battlefield(axe) && t.on_battlefield(swamp));

            // With fifteen, a player keeps two of their choice.
            let mut t = TestGame::new(2);
            let theirs = t.lands(P1, "Hill Giant", 15);
            let edict = t.hand(P0, n);
            let gone: Vec<Entity> = theirs[2..].iter().map(|c| obj(*c)).collect();
            t.answer_choose(P1, &gone);
            cast_other_way(&mut t, P0, edict, "B", &[]);
            t.resolve_all();
            assert_eq!(last_offered(&t).len(), 15, "any of the fifteen");
            assert_eq!(t.named_on_battlefield("Hill Giant"), theirs[..2].to_vec());
            assert_eq!(gy(&t, P1).len(), 13);
        }),
        ("Nissa, Worldsoul Speaker", |t, n| {
            // "You may pay eight {E} rather than pay the mana cost for permanent spells you
            // cast."
            cr!("107.14");
            t.battlefield(P0, n);
            let energy = |t: &mut TestGame, p: PlayerId, k: u32| {
                t.g.add_counters(pl(p), "energy", k, None);
            };
            let giant = t.hand(P0, "Hill Giant");
            let axe = t.hand(P0, "Bonesplitter");
            let anthem = t.hand(P0, "Glorious Anthem");
            let div = t.hand(P0, "Divination");
            energy(t, P0, 7);
            assert_eq!(ways(t, P0, giant), vec![], "seven {{E}} isn't enough");
            energy(t, P0, 3);
            assert_eq!(
                ways(t, P0, div),
                vec![],
                "a sorcery isn't a permanent spell"
            );
            other_way(t, P0, axe, "");
            other_way(t, P0, anthem, "");
            let s = cast_other_way(t, P0, giant, "", &[]);
            assert_eq!(t.g.player(P0).counter("energy"), 2, "paid eight {{E}}");
            t.resolve_all();
            assert!(t.on_battlefield(s));
            // It's a choice: with the mana, the energy is kept.
            energy(t, P0, 6);
            cast_for(t, P0, anthem, "WWC", &[]);
            assert_eq!(t.g.player(P0).counter("energy"), 8);
            t.resolve_all();
            // An opponent's permanent spells don't have the option.
            t.set_step(P1, Step::PrecombatMain);
            energy(t, P1, 8);
            let giant = t.hand(P1, "Hill Giant");
            assert_eq!(ways(t, P1, giant), vec![]);
        }),
    ]);
}

#[test]
fn vg5_cast_from_the_graveyard_or_for_free() {
    cr!("118.9", "601.3");
    cases(&[
        ("Raffine's Guidance", |t, n| {
            // {W} "Enchant creature / Enchanted creature gets +1/+1. / You may cast this card
            // from your graveyard by paying {2}{W} rather than paying its mana cost."
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foes = t.battlefield(P1, "Grizzly Bears");
            costs(t, P0, n, "W", &[obj(bears)]);
            assert_eq!(pt(t, bears), (3, 3), "cast from hand for {{W}}");
            let c = t.graveyard(P0, n);
            let theirs = t.graveyard(P1, n);
            let exiled = t.exile(P0, n);
            let s = cast_other_way(t, P0, c, "WCC", &[obj(foes)]);
            t.resolve_all();
            assert!(t.on_battlefield(s), "it resolved");
            assert_eq!(pt(t, foes), (3, 3));
            // Only from its owner's graveyard, and when a sorcery could be cast.
            let c = t.graveyard(P0, n);
            mana(t, P0, "WCC");
            assert_eq!(ways(t, P0, theirs), vec![], "P1's graveyard");
            assert_eq!(ways(t, P0, exiled), vec![], "from exile");
            assert_eq!(ways(t, P0, c).len(), 1);
            t.set_step(P1, Step::PrecombatMain);
            assert_eq!(ways(t, P0, c), vec![], "on P1's turn");
        }),
        ("Omnipresence", |t, n| {
            // "You may cast spells with mana value less than or equal to the number of
            // creatures you control from your hand without paying their mana costs."
            t.battlefield(P0, n);
            t.lands(P0, "Ornithopter", 2);
            t.lands(P1, "Ornithopter", 4);
            let two = t.hand(P0, "Grizzly Bears");
            let three = t.hand(P0, "Divination");
            assert_eq!(ways(t, P0, three), vec![], "mana value 3, two creatures");
            let s = cast_other_way(t, P0, two, "", &[]);
            assert_eq!(
                ways(t, P0, three),
                vec![],
                "a creature spell isn't a creature"
            );
            t.resolve_all();
            assert!(t.on_battlefield(s), "a third creature");
            // Now mana value 3 is allowed, also for a spell that isn't a creature spell.
            let four = t.hand(P0, "Hill Giant");
            assert_eq!(ways(t, P0, four), vec![], "mana value 4, three creatures");
            let before = t.hand_size(P0);
            cast_other_way(t, P0, three, "", &[]);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), before + 1, "Divination drew two cards");
            // From the hand only: a card P0 may cast from the library is paid for.
            let sight = t.battlefield(P0, "Future Sight");
            let c = t.library_top(P0, "Grizzly Bears");
            assert_eq!(ways(t, P0, c), vec![], "not from the library");
            t.lands(P0, "Forest", 2);
            assert_eq!(
                ways(t, P0, c),
                vec![CastMethod::Normal],
                "for its mana cost"
            );
            gone(t, sight);
            // The usual timing, and only P0's spells.
            let bears = t.hand(P0, "Grizzly Bears");
            assert_eq!(ways(t, P0, bears).len(), 2, "for free or for its mana cost");
            t.set_step(P1, Step::PrecombatMain);
            assert_eq!(ways(t, P0, bears), vec![], "on P1's turn");
            let theirs = t.hand(P1, "Grizzly Bears");
            assert_eq!(ways(t, P1, theirs), vec![], "P1's spell");
        }),
    ]);
}
