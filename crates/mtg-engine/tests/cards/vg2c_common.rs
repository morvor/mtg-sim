//! Helpers for the `vg2c_*` table-driven structure tests (work item verified-gap-2, chunk
//! C: activated structures that put, remove or move counters, or create tokens, and that
//! alone kept a round-trip card from being verified). Each row names a real card, sets up
//! a game, uses that card's ability and asserts the result its Oracle text and the CR
//! give: the exact counters on the exact objects (none on the decoys), every token's full
//! characteristics, and a decoy wherever a target restriction, a cost's filter or an
//! activation restriction could be wrong. The rows run with `vg1a_common::run_rows`, which
//! names each failing row's card.

#![allow(dead_code)]

pub use super::vg2b_common::*;
pub use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::testing::*;
pub use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// `p`'s tokens on the battlefield, in the order they were put there.
pub fn toks(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = t.obj_now(*id);
            o.is_token() && o.controller == p
        })
        .collect()
}

/// What a created token should be: its name, power and toughness (None for a noncreature),
/// colors, card types, subtypes and keywords (each exactly), and whether it's tapped.
#[derive(Clone, Copy)]
pub struct Tok {
    pub name: &'static str,
    pub pt: Option<(i32, i32)>,
    pub colors: &'static [Color],
    pub types: &'static [CardType],
    pub subs: &'static [&'static str],
    pub kws: &'static [K],
    pub tapped: bool,
}

/// A creature token: `name` with `pt`, `colors`, the subtypes `subs` (the name is the
/// subtypes' words, CR 111.4, unless the text names it) and `kws`; untapped.
pub fn creature(
    name: &'static str,
    pt: (i32, i32),
    colors: &'static [Color],
    subs: &'static [&'static str],
    kws: &'static [K],
) -> Tok {
    Tok {
        name,
        pt: Some(pt),
        colors,
        types: &[CardType::Creature],
        subs,
        kws,
        tapped: false,
    }
}

/// An artifact creature token (colorless unless `colors`).
pub fn art_creature(
    name: &'static str,
    pt: (i32, i32),
    subs: &'static [&'static str],
    kws: &'static [K],
) -> Tok {
    Tok {
        types: &[CardType::Artifact, CardType::Creature],
        ..creature(name, pt, &[], subs, kws)
    }
}

impl Tok {
    /// The same token, entering tapped.
    pub fn tapped(self) -> Tok {
        Tok {
            tapped: true,
            ..self
        }
    }
}

/// Asserts `id` is a token with exactly the characteristics of `want`, controlled by `p`.
pub fn is_tok(t: &TestGame, p: PlayerId, id: ObjectId, want: &Tok) {
    let o = t.obj_now(id);
    assert!(o.is_token(), "{} is a token", o.chars.name);
    assert_eq!(o.controller, p, "the token's controller");
    assert_eq!(o.chars.name.as_str(), want.name, "the token's name");
    if let Some(pt) = want.pt {
        assert_eq!(t.pt(id), pt, "{}'s power and toughness", want.name);
    } else {
        assert!(!o.chars.is_creature(), "{} isn't a creature", want.name);
    }
    let mut cs: Vec<Color> = o.chars.colors.iter().collect();
    cs.sort_by_key(|c| format!("{c:?}"));
    let mut want_cs = want.colors.to_vec();
    want_cs.sort_by_key(|c| format!("{c:?}"));
    assert_eq!(cs, want_cs, "{}'s colors", want.name);
    let ty: Vec<CardType> = o.chars.card_types.iter().collect();
    let mut want_ty = want.types.to_vec();
    want_ty.sort_by_key(|c| format!("{c:?}"));
    let mut ty_s = ty.clone();
    ty_s.sort_by_key(|c| format!("{c:?}"));
    assert_eq!(ty_s, want_ty, "{}'s card types", want.name);
    let mut subs: Vec<String> = o.chars.subtypes.iter().map(|s| s.to_string()).collect();
    subs.sort();
    let mut want_subs: Vec<String> = want.subs.iter().map(|s| s.to_string()).collect();
    want_subs.sort();
    assert_eq!(subs, want_subs, "{}'s subtypes", want.name);
    for k in want.kws {
        assert!(o.has_keyword(*k), "{} has {k:?}", want.name);
    }
    for k in [
        K::Flying,
        K::Haste,
        K::Trample,
        K::Vigilance,
        K::Lifelink,
        K::Deathtouch,
        K::Menace,
        K::Reach,
        K::Defender,
        K::FirstStrike,
        K::DoubleStrike,
        K::Infect,
    ] {
        if !want.kws.contains(&k) {
            assert!(!o.has_keyword(k), "{} has no {k:?}", want.name);
        }
    }
    assert_eq!(o.tapped, want.tapped, "{} tapped", want.name);
}

/// Asserts `p` has exactly `n` tokens, each like `want`, and every other player none;
/// returns them.
pub fn made(t: &TestGame, p: PlayerId, n: usize, want: &Tok) -> Vec<ObjectId> {
    let ts = toks(t, p);
    assert_eq!(ts.len(), n, "{p:?}'s tokens");
    for id in &ts {
        is_tok(t, p, *id, want);
    }
    for q in 0..t.g.players.len() {
        let q = PlayerId(q as u8);
        if q != p {
            assert!(toks(t, q).is_empty(), "{q:?} has no tokens");
        }
    }
    ts
}

/// `made` for a single token; returns it.
pub fn made1(t: &TestGame, p: PlayerId, want: &Tok) -> ObjectId {
    made(t, p, 1, want)[0]
}

/// Every kind of counter on `id` with its number, sorted by kind.
pub fn counters_on(t: &TestGame, id: ObjectId) -> Vec<(String, u32)> {
    t.obj_now(id)
        .counters
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(k, n)| (k.to_string(), *n))
        .collect()
}

/// Asserts the counters on `id` are exactly `want` (kind, number), nothing else.
pub fn has_counters(t: &TestGame, id: ObjectId, want: &[(&str, u32)]) {
    let mut w: Vec<(String, u32)> = want.iter().map(|(k, n)| (k.to_string(), *n)).collect();
    w.sort();
    assert_eq!(
        counters_on(t, id),
        w,
        "counters on {}",
        t.obj_now(id).chars.name
    );
}

/// Asserts none of `ids` has a counter.
pub fn no_counters(t: &TestGame, ids: &[ObjectId]) {
    for id in ids {
        has_counters(t, *id, &[]);
    }
}

/// The number of +1/+1 counters on `id`.
pub fn p1(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "+1/+1")
}

/// Puts `name` onto `p`'s battlefield with `n` counters of `kind`.
pub fn with_counters(t: &mut TestGame, p: PlayerId, name: &str, kind: &str, n: u32) -> ObjectId {
    let id = t.battlefield(p, name);
    if n > 0 {
        add_counters(t, id, kind, n);
    }
    id
}

/// Whether `id` is tapped.
pub fn is_tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// Taps each of `ids`.
pub fn tap_all(t: &mut TestGame, ids: &[ObjectId]) {
    for id in ids {
        t.g.tap(*id);
    }
    t.g.recompute();
}

/// Makes `id` an object that entered on an earlier turn (it didn't enter this turn).
pub fn old(t: &mut TestGame, id: ObjectId) {
    if t.g.turn.number < 3 {
        t.g.turn.number = 3;
    }
    t.g.objects[id.0 as usize].entered_turn = 1;
}

/// The number of untapped lands `p` controls.
pub fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(CardType::Land) && !o.tapped)
        .count()
}

/// Activates `src`'s ability containing `text` for `p` with `targets` and resolves it;
/// panics if it can't be activated.
pub fn run(t: &mut TestGame, p: PlayerId, src: ObjectId, text: &str, targets: &[Entity]) {
    act(t, p, src, text, targets).expect("activating");
    t.resolve_all();
}

/// Sacrifices a Treasure token `id` for mana through its ability, checking it works:
/// one mana of the chosen color (here red) and the Treasure gone.
pub fn treasure_works(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    use mtg_engine::mana::ManaType;
    color(t, p, ManaType::R);
    act(t, p, id, "add one mana", &[]).expect("the Treasure's mana ability");
    assert_eq!(pool(t, p, ManaType::R), 1, "the Treasure adds one mana");
    assert!(!t.on_battlefield(id), "the Treasure is sacrificed");
    t.g.player_mut(p).mana_pool.empty();
}

/// Moves on to P0's next turn's precombat main phase (its permanents untapped, "until end
/// of turn" effects over). (`advance_to` from P0's main phase would stay put.)
pub fn p0_next_main(t: &mut TestGame) {
    next_turn(t);
    t.advance_to(P0, mtg_engine::turn::Step::PrecombatMain);
}

/// A Treasure token (CR 111.10a).
pub const TREASURE: Tok = Tok {
    name: "Treasure Token",
    pt: None,
    colors: &[],
    types: &[CardType::Artifact],
    subs: &["Treasure"],
    kws: &[],
    tapped: false,
};

/// A Food token (CR 111.10b).
pub const FOOD: Tok = Tok {
    name: "Food Token",
    subs: &["Food"],
    ..TREASURE
};

/// Each target choice asked of `p` so far, in order: its candidates and how many targets
/// it lets be chosen, (min, max) ("up to two" is (0, 2)).
pub fn target_asks(t: &TestGame, p: PlayerId) -> Vec<(Vec<Entity>, u32, u32)> {
    use mtg_engine::decision::Decision;
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if q == p => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// The zone `id` was moved to from the battlefield this turn, if it was (CR 400.7: the
/// zone-change event of the object it was).
pub fn left_to(t: &TestGame, id: ObjectId) -> Option<mtg_engine::object::Zone> {
    use mtg_engine::events::Event;
    use mtg_engine::object::Zone;
    t.g.turn_events.iter().find_map(|e| match e {
        Event::ZoneChange { old, from, to, .. } if *old == id && *from == Zone::Battlefield => {
            Some(to.clone())
        }
        _ => None,
    })
}

/// Activates `vehicle`'s crew ability for `p`, choosing `crew` to tap for its cost, and
/// resolves it; whether it could be activated. (Its text is just "Crew N", which other
/// abilities' texts may contain.)
pub fn crew_with(t: &mut TestGame, p: PlayerId, vehicle: ObjectId, crew: &[ObjectId]) -> bool {
    use mtg_engine::ability::AbilityKind;
    t.g.recompute();
    let i = t
        .obj_now(vehicle)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .position(|a| a.text.to_lowercase().starts_with("crew"))
        .expect("a crew ability");
    choose(t, p, crew);
    let r = t.activate(p, vehicle, i, &[]);
    t.clear_answers();
    if r.is_ok() {
        t.resolve_all();
    }
    r.is_ok()
}
