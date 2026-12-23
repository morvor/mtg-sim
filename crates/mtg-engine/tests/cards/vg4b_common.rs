//! Helpers for the `vg4b_tokens_*` structure-coverage tests (item `verified-gap-4`:
//! triggered abilities that create tokens, second half).

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::vg3_common::*;
pub use mtg_engine::ability::AbilityKind;
pub use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
pub use mtg_engine::events::{Event, MoveCause};
pub use mtg_engine::keywords::KeywordKind as K;
pub use mtg_engine::mana::ManaType;
pub use mtg_engine::object::{CastMethod, Zone};
pub use mtg_engine::testing::*;
pub use mtg_engine::turn::Step;
pub use mtg_engine::types::{CardType, Color, Supertype};
pub use mtg_engine::*;

pub fn kw(t: &TestGame, id: ObjectId, k: K) -> bool {
    t.obj_now(id).has_keyword(k)
}

pub fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// The number of tokens `p` controls.
pub fn ntok(t: &TestGame, p: PlayerId) -> usize {
    all_tokens(t, p).len()
}

/// Asserts that the token `id` is exactly what `desc` says, worded as an Oracle text words
/// it: "2/2 red Human Knight creature", "colorless Treasure artifact", "legendary 3/3
/// black and green Frog creature". Its power and toughness, colors, supertypes, card types
/// and subtypes are exactly those, and its keyword abilities exactly `kws`.
pub fn check_token(t: &TestGame, id: ObjectId, desc: &str, kws: &[K]) {
    let o = t.obj_now(id);
    assert!(o.is_token(), "{desc}: a token");
    let mut pt = None;
    let mut colors: Vec<Color> = vec![];
    let mut subs: Vec<&str> = vec![];
    let mut types: Vec<CardType> = vec![];
    let mut legendary = false;
    for w in desc.split_whitespace() {
        match w {
            "and" | "colorless" => {}
            "legendary" => legendary = true,
            "white" => colors.push(Color::White),
            "blue" => colors.push(Color::Blue),
            "black" => colors.push(Color::Black),
            "red" => colors.push(Color::Red),
            "green" => colors.push(Color::Green),
            "artifact" => types.push(CardType::Artifact),
            "creature" => types.push(CardType::Creature),
            "enchantment" => types.push(CardType::Enchantment),
            _ if w.contains('/') => {
                let (a, b) = w.split_once('/').unwrap();
                pt = Some((a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap()));
            }
            _ => subs.push(w),
        }
    }
    let c = &o.chars;
    let mut is: Vec<Color> = c.colors.iter().collect();
    is.sort_by_key(|x| format!("{x:?}"));
    colors.sort_by_key(|x| format!("{x:?}"));
    assert_eq!(is, colors, "{desc}: its colors");
    let mut have: Vec<&str> = c.subtypes.iter().map(|s| s.as_str()).collect();
    have.sort_unstable();
    subs.sort_unstable();
    assert_eq!(have, subs, "{desc}: its subtypes");
    for ty in [
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Land,
    ] {
        assert_eq!(c.is(ty), types.contains(&ty), "{desc}: {ty:?}");
    }
    assert_eq!(c.is_legendary(), legendary, "{desc}: legendary");
    if let Some(pt) = pt {
        assert_eq!(t.pt(id), pt, "{desc}: its power and toughness");
    }
    let mut have: Vec<K> = c.keywords().map(|k| k.kind).collect();
    let mut want = kws.to_vec();
    have.sort();
    want.sort();
    assert_eq!(have, want, "{desc}: its keywords");
    assert!(kws.iter().all(|k| o.has_keyword(*k)));
}

/// Asserts that `p` controls exactly `n` tokens in all, each exactly as `desc` and `kws`
/// say (see [`check_token`]); returns them.
pub fn only(t: &TestGame, p: PlayerId, n: usize, desc: &str, kws: &[K]) -> Vec<ObjectId> {
    let ts = all_tokens(t, p);
    assert_eq!(ts.len(), n, "{p:?}'s tokens ({desc})");
    for id in &ts {
        check_token(t, *id, desc, kws);
    }
    ts
}

pub const TREASURE: &str = "colorless Treasure artifact";
pub const FOOD: &str = "colorless Food artifact";
pub const MAP: &str = "colorless Map artifact";
pub const JUNK: &str = "colorless Junk artifact";
pub const BLOOD: &str = "colorless Blood artifact";
pub const MUTAGEN: &str = "colorless Mutagen artifact";

/// `p` controls exactly `n` tokens, all Treasures.
pub fn treasures(t: &TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    only(t, p, n, TREASURE, &[])
}

/// P0 uses a Treasure's "{T}, Sacrifice this token: Add one mana of any color."
pub fn spend_treasure(t: &mut TestGame, id: ObjectId) {
    let before = t.g.player(P0).mana_pool.total();
    act(t, P0, id, "add one mana of any color", &[]).expect("a Treasure's ability");
    assert!(!t.on_battlefield(id), "the Treasure is sacrificed");
    assert_eq!(t.g.player(P0).mana_pool.total(), before + 1);
}

/// P0 uses a Food's "{2}, {T}, Sacrifice this token: You gain 3 life."
pub fn eat(t: &mut TestGame, id: ObjectId) {
    t.lands(P0, "Wastes", 2);
    let before = t.life(P0);
    act(t, P0, id, "you gain 3 life", &[]).expect("a Food's ability");
    t.resolve_all();
    assert!(!t.on_battlefield(id), "the Food is sacrificed");
    assert_eq!(t.life(P0), before + 3);
}

/// P0 uses a Map's "{1}, {T}, Sacrifice this token: Target creature you control explores"
/// with a nonland card on top of the library: a +1/+1 counter on `c`.
pub fn use_map(t: &mut TestGame, id: ObjectId, c: ObjectId) {
    t.lands(P0, "Wastes", 1);
    t.library_top(P0, "Craw Wurm");
    let before = t.counters(c, "+1/+1");
    act(t, P0, id, "explores", &[obj(c)]).expect("a Map's ability");
    t.resolve_all();
    assert!(!t.on_battlefield(id), "the Map is sacrificed");
    assert_eq!(t.counters(c, "+1/+1"), before + 1, "it explored");
}

/// P0 uses a Junk's "{T}, Sacrifice this token: Exile the top card of your library. You may
/// play that card this turn": a Forest, which P0 plays.
pub fn use_junk(t: &mut TestGame, id: ObjectId) {
    let f = t.library_top(P0, "Forest");
    act(t, P0, id, "exile the top card", &[]).expect("a Junk's ability");
    t.resolve_all();
    assert!(!t.on_battlefield(id), "the Junk is sacrificed");
    assert_eq!(t.zone(f), Zone::Exile);
    let f = t.g.current(f);
    t.play_land(P0, f).expect("you may play that card");
    assert!(t.on_battlefield(f));
}

/// P0 uses a Mutagen's "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target
/// creature."
pub fn use_mutagen(t: &mut TestGame, id: ObjectId, c: ObjectId) {
    t.lands(P0, "Wastes", 1);
    let before = t.counters(c, "+1/+1");
    act(t, P0, id, "+1/+1 counter", &[obj(c)]).expect("a Mutagen's ability");
    t.resolve_all();
    assert!(!t.on_battlefield(id), "the Mutagen is sacrificed");
    assert_eq!(t.counters(c, "+1/+1"), before + 1);
}

/// How many yes/no questions ("you may ...") have been asked.
pub fn yn(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Every mode choice asked so far: the modes that could be chosen.
pub fn mode_choices(t: &TestGame) -> Vec<Vec<usize>> {
    t.asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseModes { available, .. } => Some(available),
            _ => None,
        })
        .collect()
}

/// Queues P0's choice of mode `i` (from 0).
pub fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

/// The candidates of P0's most recent target choice.
pub fn last_targets(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target was chosen")
}

/// Whether `offered` holds exactly `want`, in any order.
pub fn exactly(offered: &[Entity], want: &[Entity]) -> bool {
    offered.len() == want.len() && want.iter().all(|e| offered.contains(e))
}

/// It becomes the first main phase of `p`'s next turn (each player just passes).
pub fn next_main(t: &mut TestGame, p: PlayerId) {
    let n = t.g.players.len() as u8;
    let after = PlayerId((t.g.turn.active.0 + 1) % n);
    t.advance_to(after, Step::Upkeep);
    t.resolve_all();
    t.advance_to(p, Step::PrecombatMain);
    t.resolve_all();
}

/// It becomes `p`'s first main phase now (a jump: "this turn" isn't over).
pub fn jump(t: &mut TestGame, p: PlayerId) {
    t.set_step(p, Step::PrecombatMain);
}

/// P0 casts `name` (paid with new lands) at `targets`; it and its triggers resolve.
pub fn p0_casts(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    cast_resolve(t, P0, name, targets)
}

/// P1 casts `name` during its own turn (a jump), then it's P0's main phase again.
pub fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    jump(t, P1);
    let s = cast_resolve(t, P1, name, targets);
    jump(t, P0);
    s
}

/// Returns `id` to its owner's hand and resolves what triggers.
pub fn bounce(t: &mut TestGame, id: ObjectId) {
    let owner = t.obj_now(id).owner;
    let cur = t.g.current(id);
    t.g.move_object(cur, Zone::Hand(owner), MoveCause::Effect, None);
    t.resolve_all();
}

/// Destroys all of `ids` at the same time and resolves what triggers.
pub fn wrath(t: &mut TestGame, ids: &[ObjectId]) {
    t.g.destroy_all(ids.to_vec(), None, false);
    t.resolve_all();
}

/// `p` attacks as told (without blocks); combat is over afterwards.
pub fn swing(t: &mut TestGame, attackers: &[(ObjectId, Entity)]) {
    t.attack(attackers, &[]);
    t.resolve_all();
}

/// P0's `attacker` attacks P1 and is blocked by `blocker`; combat ends.
pub fn blocked_attack(t: &mut TestGame, attacker: ObjectId, blocker: ObjectId) {
    let life = t.life(P1);
    t.attack(&[(attacker, pl(P1))], &[(blocker, attacker)]);
    t.resolve_all();
    assert_eq!(t.life(P1), life, "the attack was blocked");
}

/// Puts `n` damage from a new source `p` controls on `to` (not combat damage).
pub fn ping(t: &mut TestGame, p: PlayerId, to: Entity, n: u32) {
    let s = t.battlefield(p, "Sol Ring");
    t.g.deal_damage(s, to, n, false);
    t.resolve_all();
}

/// Activates `v`'s ability whose text starts with `word` ("Crew", "Saddle"), tapping `c`.
pub fn tap_for(
    t: &mut TestGame,
    p: PlayerId,
    v: ObjectId,
    word: &str,
    c: &[ObjectId],
) -> Result<(), String> {
    t.g.recompute();
    let i = t
        .obj_now(v)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .position(|a| a.text.starts_with(word))
        .expect("no such ability");
    let es: Vec<Entity> = c.iter().map(|x| obj(*x)).collect();
    t.answer_choose(p, &es);
    let r = t.activate(p, v, i, &[]);
    t.clear_answers();
    r.map_err(|e| format!("{e:?}"))?;
    t.resolve_all();
    Ok(())
}

/// P0 crews `v` with `c`.
pub fn crew(t: &mut TestGame, v: ObjectId, c: &[ObjectId]) {
    tap_for(t, P0, v, "Crew", c).expect("crewing");
    assert!(t.obj_now(v).is_creature(), "crewed");
}

/// P0 saddles `m` with `c`.
pub fn saddle(t: &mut TestGame, m: ObjectId, c: &[ObjectId]) {
    tap_for(t, P0, m, "Saddle", c).expect("saddling");
    assert!(mtg_engine::kw::saddle::is_saddled(&t.g, m), "saddled");
}

/// Attaches the Equipment or Aura `e` to `to` (without an equip ability).
pub fn attach(t: &mut TestGame, e: ObjectId, to: ObjectId) {
    assert!(t.g.attach(e, obj(to)));
    t.g.recompute();
}

/// Where the battlefield object `id` went this turn.
pub fn went_to(t: &TestGame, id: ObjectId) -> Option<Zone> {
    t.g.turn_events.iter().find_map(|e| match e {
        Event::ZoneChange { old, from, to, .. } if *old == id && *from == Zone::Battlefield => {
            Some(*to)
        }
        _ => None,
    })
}

/// `p`'s poison counters.
pub fn poison(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counters.get("poison").copied().unwrap_or(0)
}

/// P0 draws `n` cards, one after the other; what triggers resolves.
pub fn draws(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.draw_cards(p, n);
    t.resolve_all();
}

/// The creature-type option's index for a "choose a creature type".
pub fn creature_type(name: &str) -> usize {
    mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == name)
        .expect("a creature type")
}

/// `p` pays the mana cost of the locked half `half` of `room` to unlock that door.
pub fn unlock(t: &mut TestGame, p: PlayerId, room: ObjectId, half: usize) {
    t.lands(p, "Plains", 4);
    t.g.turn.priority = Some(p);
    let unlock = SpecialAction::Other {
        name: format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION),
        obj: Some(room),
    };
    t.g.perform_action(p, Action::Special(unlock))
        .expect("unlocking the door");
    assert!(mtg_engine::rooms::unlocked(&t.g, room)[half]);
    t.resolve_all();
}

/// P0 casts Eerie Ultimatum ("Return any number of permanent cards with different names
/// from your graveyard to the battlefield") for `names`, which enter at the same time.
pub fn enter_together(t: &mut TestGame, names: &[&str]) {
    let cs: Vec<Entity> = names.iter().map(|n| obj(t.graveyard(P0, n))).collect();
    t.answer_choose(P0, &cs);
    p0_casts(t, "Eerie Ultimatum", &[]);
    for n in names {
        assert_eq!(count_named(t, P0, n), 1, "{n} entered");
    }
}

/// It becomes the upkeep of `p`'s next turn.
pub fn next_turn_of(t: &mut TestGame, p: PlayerId) {
    let n = t.g.players.len() as u8;
    let after = PlayerId((t.g.turn.active.0 + 1) % n);
    t.advance_to(after, Step::Upkeep);
    t.resolve_all();
    t.advance_to(p, Step::Upkeep);
    t.resolve_all();
}

/// How many permanents have left the battlefield this turn.
pub fn departures(t: &TestGame) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| matches!(e, Event::ZoneChange { from, .. } if *from == Zone::Battlefield))
        .count()
}

/// The Mercenary token `m`'s "{T}: Target creature you control gets +1/+0 until end of
/// turn. Activate only as a sorcery": P0 uses it in their next turn.
pub fn use_mercenary(t: &mut TestGame, m: ObjectId) {
    let mine = t.battlefield(P0, "Pillarfield Ox");
    let theirs = t.battlefield(P1, "Pillarfield Ox");
    next_main(t, P0);
    jump(t, P1);
    let r = act(t, P0, m, "target creature you control", &[obj(mine)]);
    assert!(r.is_err(), "only as a sorcery");
    t.clear_answers();
    jump(t, P0);
    act(t, P0, m, "target creature you control", &[obj(mine)]).expect("the Mercenary's ability");
    let o = last_targets(t);
    assert!(o.contains(&obj(mine)) && o.contains(&obj(m)) && !o.contains(&obj(theirs)));
    t.resolve_all();
    assert!(tapped(t, m));
    assert_eq!((t.pt(mine), t.pt(theirs)), ((3, 4), (2, 4)));
    next_turn(t);
    assert_eq!(t.pt(mine), (2, 4), "until end of turn");
}

/// `p` rolls dice with `sides` sides at the same time, with the given results; what
/// triggers resolves.
pub fn roll(t: &mut TestGame, p: PlayerId, sides: u32, results: &[u32]) {
    let src = t.battlefield(p, "Sol Ring");
    let mut spec = mtg_engine::dice::DieRoll::new(sides);
    spec.count = mtg_engine::ability::Value::c(results.len() as i32);
    let mut ctx = mtg_engine::eval::Ctx::new(Some(src), p);
    t.g.dice.loaded.extend(results.iter().copied());
    mtg_engine::dice::roll(&mut t.g, &spec, &mut ctx);
    t.resolve_all();
    assert!(t.g.dice.loaded.is_empty(), "every die was rolled");
}

/// P0 casts `name` for its mutate cost (paid with `n` new `land`s) onto `target`, on top
/// or under it; what triggers resolves.
pub fn mutate(t: &mut TestGame, name: &str, land: &str, n: usize, target: ObjectId, top: bool) {
    t.lands(P0, land, n);
    let c = t.hand(P0, name);
    t.answer(
        P0,
        DecisionKind::Option,
        Answer::Index(if top { 0 } else { 1 }),
    );
    t.cast(P0, c)
        .method(CastMethod::Keyword(K::Mutate))
        .target(target)
        .go();
    t.resolve_all();
    assert_eq!(
        mtg_engine::merge::physical_components(&t.g, target).len(),
        2
    );
}

/// `p` cycles a new `name` in their hand (paid with `n` new `land`s); the ability and
/// what triggers resolve.
pub fn cycle(t: &mut TestGame, p: PlayerId, name: &str, land: &str, n: usize) {
    t.lands(p, land, n);
    let c = t.hand(p, name);
    act(t, p, c, "cycling", &[]).expect("cycling");
    t.resolve_all();
    assert!(t.in_graveyard(p, name));
}

/// `p` discards the given cards from their hand at the same time; what triggers resolves.
pub fn discards(t: &mut TestGame, p: PlayerId, names: &[&str]) {
    let cs: Vec<_> = names.iter().map(|n| (p, t.hand(p, n))).collect();
    t.g.discard_together(&cs, None);
    t.resolve_all();
}

/// Puts damage from new sources P0 controls on several recipients at the same time.
pub fn damage_together(t: &mut TestGame, to: &[(Entity, u32)]) {
    let s = t.battlefield(P0, "Sol Ring");
    t.g.deal_damage_batch(to.iter().map(|(e, n)| (s, *e, *n)).collect(), false);
    t.resolve_all();
}

/// Puts the double-faced card `name` onto the battlefield with its back face up.
pub fn back_face(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.face = mtg_engine::object::FaceState::Back;
    let back = o.card.clone().expect("a card");
    o.base = back.characteristics(mtg_engine::object::FaceState::Back);
    t.g.recompute();
    id
}

/// P1 attacks P0 with a new Hill Giant during its next turn, and P0's `blocker` blocks it;
/// combat ends.
pub fn block_p1(t: &mut TestGame, blocker: ObjectId) {
    next_main(t, P1);
    let a = t.battlefield(P1, "Hill Giant");
    let life = t.life(P0);
    t.attack(&[(a, pl(P0))], &[(blocker, a)]);
    t.resolve_all();
    assert_eq!(t.life(P0), life, "the attack was blocked");
}

/// It becomes P0's first main phase, of their next turn.
pub fn my_turn(t: &mut TestGame) {
    next_main(t, P0);
}

/// Whether P0 can crew or saddle (`text`) `v` tapping `c`, with every other creature P0
/// controls tapped (they're untapped again afterwards).
pub fn alone_can(t: &mut TestGame, v: ObjectId, text: &str, c: ObjectId) -> bool {
    let others: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|x| {
                let o = t.obj_now(*x);
                *x != c && *x != v && o.controller == P0 && o.is_creature() && !tapped(t, *x)
            })
            .collect();
    for x in &others {
        t.g.tap(*x);
    }
    let ok = tap_for(t, P0, v, text, &[c]).is_ok();
    t.clear_answers();
    if !ok {
        assert!(!tapped(t, c));
    }
    for x in &others {
        t.g.untap(*x);
    }
    ok
}
