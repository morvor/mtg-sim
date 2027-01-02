//! Check (a): the mana paid for a spell against what our engine can charge for it.
//!
//! A half-turn tells what a player spent, and which spells they cast. Where they cast one and
//! did nothing else that could take mana ([`sample`]), that is what the spell cost. Our side
//! is the engine's own: the card is put in a game, every way of casting it the engine offers
//! is taken with every announcement ([`super::explore`]), and the mana the engine took is
//! what it cost. That is done on a few boards with a bit of everything ([`SETUPS`]), and,
//! for an amount those don't give, on the boards it was seen on.

use super::board::{self, place, Card, World, FACE_DOWN};
use super::explore::explore;
use super::{combat, names, Seen, Spot};
use mtg_engine::card::{card, CardDb, CardDef, Layout};
use mtg_engine::casting::Illegal;
use mtg_engine::decision::{Action, SpecialAction};
use mtg_engine::events::Event;
use mtg_engine::game::Game;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How often a card was cast for each amount of mana, with the first places each was seen.
pub type Paid = BTreeMap<u32, BTreeMap<u32, Seen>>;

/// The amounts of mana a card can cost, each with a way of casting it.
pub type Amounts = BTreeMap<u32, String>;

/// How many ways of announcing a spell are tried on a standard board, and on one seen.
const WAYS: usize = 150;
const WAYS_THERE: usize = 60;

/// The mana one spell cost, if the half-turn tells: the player cast one spell, and nothing
/// else they did or had could have taken mana.
pub fn sample(world: &World, s: &Spot, p: usize) -> Option<(u32, u32)> {
    let t = s.now;
    let cast = t.cast(p);
    let [id] = cast[..] else { return None };
    let mana = t.mana[p];
    if mana < 0.0 || mana.fract() != 0.0 {
        return None;
    }
    if t.abilities[p].iter().any(|a| world.takes_mana(*a)) {
        return None;
    }
    // A door to unlock or a card to turn face up takes mana without an ability or a spell.
    let hidden = |x: &u32| {
        let c = world.card(*x);
        *x == FACE_DOWN || c.chars().is_some_and(|c| c.has_subtype("Room"))
    };
    if s.before.board(p).any(|x| hidden(&x)) {
        return None;
    }
    if s.before
        .board(p)
        .chain([id])
        .any(|x| takes_mana_later(&world.card(x)))
    {
        return None;
    }
    // A card the columns don't say was cast: a creature with flash, or one put there.
    let had = board::counts(s.before.board(p));
    for (x, n) in board::counts(t.creatures[p].iter().chain(&t.noncreatures[p]).copied()) {
        let known = had.get(&x).copied().unwrap_or(0) + usize::from(x == id);
        if n > known && !world.card(x).token && x != FACE_DOWN {
            let whole = world.card(x);
            // The card the spell is a half or face of.
            if whole.full_name() != world.card(id).full_name() {
                return None;
            }
        }
    }
    Some((id, mana as u32))
}

/// Whether a card has something to pay for that the columns may not tell: a triggered ability
/// with a payment (older files leave out triggers that go on the stack together), or turning
/// it face up (a player's own face-down permanents are listed as the cards they are).
fn takes_mana_later(c: &Card) -> bool {
    use mtg_engine::ability::AbilityKind;
    use mtg_engine::keywords::KeywordKind as K;
    let Some(ch) = c.chars() else { return false };
    ch.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Triggered(_) => a.text.contains("pay {"),
        _ => (a.keyword()).is_some_and(|k| matches!(k.kind, K::Extort | K::Morph | K::Disguise)),
    })
}

fn bear(name: &str, types: &[CardType], pt: Option<(i32, i32)>, colors: &[Color]) -> Arc<CardDef> {
    let mut ch = Characteristics {
        name: name.into(),
        rules_text: Arc::from(""),
        power: pt.map(|x| x.0),
        toughness: pt.map(|x| x.1),
        ..Default::default()
    };
    types.iter().for_each(|t| ch.card_types.insert(*t));
    colors.iter().for_each(|c| ch.colors.insert(*c));
    Arc::new(CardDef::custom(ch))
}

/// The mana the caster has: enough for what was seen paid, whatever the colors.
fn fill_pool(g: &mut Game, p: PlayerId) {
    let pool = &mut g.players[p.idx()].mana_pool;
    for t in ManaType::ALL {
        pool.add_type(t, if t == ManaType::C { 10 } else { 5 });
    }
}

/// What a standard board is like, besides the permanents all but the last have.
#[derive(Clone, Copy)]
struct Setup {
    /// The card is in the graveyard, not the hand.
    graveyard: bool,
    /// Spells and abilities of the opponent's are on the stack.
    stack: bool,
    /// Life was gained and lost, cards were drawn, creatures were sacrificed and destroyed.
    eventful: bool,
    /// Blockers are declared: some creatures of the active player's attack, and one is
    /// blocked.
    combat: bool,
    /// It's the opponent's turn.
    theirs: bool,
    /// Nothing but the card.
    bare: bool,
    /// Nothing but the card and this many of what reductions count: see [`so_many`].
    many: Option<u32>,
    /// With `many`: that many kinds of cards in the graveyard too, for what counts those.
    kinds: bool,
    /// The card was airbent: exiled, castable for {2} (CR 701.65a).
    airbent: bool,
}

const PLAIN: Setup = Setup {
    graveyard: false,
    stack: false,
    eventful: false,
    combat: false,
    theirs: false,
    bare: false,
    many: None,
    kinds: false,
    airbent: false,
};

/// The standard boards.
const SETUPS: [Setup; 8] = [
    PLAIN,
    Setup {
        bare: true,
        ..PLAIN
    },
    Setup {
        combat: true,
        ..PLAIN
    },
    Setup {
        combat: true,
        theirs: true,
        ..PLAIN
    },
    Setup {
        stack: true,
        theirs: true,
        ..PLAIN
    },
    Setup {
        eventful: true,
        ..PLAIN
    },
    Setup {
        eventful: true,
        combat: true,
        ..PLAIN
    },
    Setup {
        graveyard: true,
        ..PLAIN
    },
];

/// Up to how many things a reduction counts there are on the boards of [`so_many`].
const MANY: u32 = 12;

/// Cards each of a type of its own, besides the creatures and instants of [`so_many`].
const KINDS: [&str; 4] = ["Divination", "Forest", "Sol Ring", "Pacifism"];

/// Gives a player `n` of what reductions count: artifacts and Caves, creature cards and
/// instants in the graveyard, and the power of a creature.
fn so_many(g: &mut Game, p: PlayerId, n: u32) {
    use CardType::*;
    let size = Some((n as i32, n as i32));
    place(
        g,
        p,
        bear("a creature", &[Creature], size, &[]),
        Zone::Battlefield,
    );
    for _ in 0..n {
        for name in ["Ornithopter", "Captivating Cave"] {
            place(g, p, card(name), Zone::Battlefield);
        }
        for name in ["Grizzly Bears", "Shock"] {
            place(g, p, card(name), Zone::Graveyard(p));
        }
    }
}

/// The card with flash: what puts it on the stack at any time.
fn with_flash(name: &str) -> Option<Arc<CardDef>> {
    use mtg_engine::ability::{AbilityDef, AbilityKind};
    use mtg_engine::keywords::{Keyword, KeywordKind};
    let mut d = (*CardDb::global().get(name)?).clone();
    let flash = AbilityKind::Keyword(Keyword::new(KeywordKind::Flash));
    d.faces[0]
        .chars
        .abilities
        .push(AbilityDef::new(flash, "Flash"));
    Some(Arc::new(d))
}

/// Puts a player's spells on the stack.
fn on_the_stack(g: &mut Game, p: PlayerId, names: &[impl AsRef<str>]) {
    let was = (g.turn.active, g.turn.priority);
    for name in names {
        // (A face-down card has no name.)
        let Some(def) = with_flash(name.as_ref()) else {
            continue;
        };
        let c = place(g, p, def, Zone::Hand(p));
        fill_pool(g, p);
        g.turn.priority = Some(p);
        g.recompute();
        let _ = g.cast_spell(p, c, mtg_engine::object::CastMethod::Normal);
    }
    g.players[p.idx()].mana_pool.empty();
    (g.turn.active, g.turn.priority) = was;
}

/// A board with something of everything a cost or a target may ask for or count, with the
/// card to cast in the caster's hand or graveyard, and the card's object there.
fn board_of(def: &Arc<CardDef>, s: &Setup) -> (Game, ObjectId) {
    let (me, you) = (PlayerId(0), PlayerId(1));
    let (active, other) = if s.theirs { (you, me) } else { (me, you) };
    let mut b = super::board::empty();
    let bare = s.bare || s.many.is_some();
    if let Some(n) = s.many {
        so_many(&mut b.t.g, me, n);
        for name in KINDS.iter().take(if s.kinds { n as usize } else { 0 }) {
            place(&mut b.t.g, me, card(name), Zone::Graveyard(me));
        }
    }
    if !bare {
        [me, you].into_iter().for_each(|p| furnish(&mut b.t.g, p));
        // (A changeling is of each creature type.)
        for name in ["Grizzly Bears", "Shock", "Forest", "Woodland Changeling"] {
            place(&mut b.t.g, me, card(name), Zone::Hand(me));
        }
    }
    let g = &mut b.t.g;
    for _ in 0..MANY {
        place(g, me, card("Forest"), Zone::Library(me));
    }
    let mut x = place(g, me, def.clone(), Zone::Hand(me));
    g.recompute();
    let creatures = |g: &Game, p: PlayerId| -> Vec<ObjectId> {
        let of = g.battlefield.iter().copied();
        of.filter(|x| g.obj(*x).controller == p && g.obj(*x).is_creature())
            .collect()
    };
    if s.stack {
        g.turn.active = you;
        let spells = ["Grizzly Bears", "Shock", "Divination", "Serra Angel"];
        on_the_stack(g, you, &spells);
        on_the_stack(g, you, &["Ornithopter", "Glorious Anthem"]);
    }
    let step = match s.combat {
        true => Step::DeclareBlockers,
        false => Step::PrecombatMain,
    };
    b.to_step(active.idx(), step);
    // What happened this turn, in the turn.
    let g = &mut b.t.g;
    if s.graveyard {
        // Discarded this turn (mayhem, CR 702.187b).
        x = g.discard(me, x, None).unwrap_or(x);
        g.flush_events();
    }
    if s.airbent {
        x = place(g, me, def.clone(), Zone::Exile);
        g.kwa.airbent.push(x);
    }
    if let Some(n) = s.many {
        g.draw_cards(me, n);
        g.lose_life(you, n);
    }
    if s.eventful {
        g.gain_life(me, 3);
        g.lose_life(you, 3);
        g.lose_life(me, 3);
        g.draw_cards(me, 2);
        let (mine, theirs) = (creatures(g, me), creatures(g, you));
        g.sacrifice(mine[0], me);
        g.destroy(theirs[0], None);
        g.deal_damage(mine[6], Entity::Object(theirs[6]), 1, false);
        g.deal_damage(theirs[7], Entity::Object(mine[7]), 1, false);
        g.emit(Event::CrimeCommitted { player: me });
        g.settle();
    }
    if !bare {
        for p in [me, you] {
            let of = creatures(g, p);
            g.objects[of[1].0 as usize].tapped = true;
            g.objects[of[2].0 as usize].damage = 1;
            let o = &mut g.objects[of[3].0 as usize];
            o.counters.insert(counters::PLUS1.into(), 1);
        }
        g.dirty = true;
    }
    if s.combat {
        let (attackers, blockers) = (creatures(g, active), creatures(g, other));
        super::combat::set_attack(g, &attackers[4..8]);
        let blocks = [
            (blockers[4], attackers[4]),
            (blockers[blockers.len() - 1], attackers[5]),
        ];
        super::combat::set_blocks(g, &blocks);
        g.emit(Event::BlockersDeclared {
            blocks: blocks.to_vec(),
        });
        g.flush_events();
    }
    g.turn.priority = Some(me);
    fill_pool(g, me);
    g.recompute();
    (std::mem::replace(&mut b.t.g, super::board::empty_game()), x)
}

/// Gives a player permanents and cards in the graveyard of each kind.
fn furnish(g: &mut Game, p: PlayerId) {
    use CardType::*;
    for c in Color::ALL {
        let d = bear(&format!("{c:?} creature"), &[Creature], Some((2, 2)), &[c]);
        place(g, p, d, Zone::Battlefield);
    }
    let golem = bear("a golem", &[Artifact, Creature], Some((5, 5)), &[]);
    place(g, p, golem.clone(), Zone::Battlefield);
    let token = place(g, p, golem, Zone::Battlefield);
    g.objects[token.0 as usize].kind = mtg_engine::object::ObjKind::Token;
    for d in [
        bear("an artifact", &[Artifact], None, &[]),
        bear("another artifact", &[Artifact], None, &[]),
        bear("an enchantment", &[Enchantment], None, &[]),
    ] {
        place(g, p, d, Zone::Battlefield);
    }
    for name in [
        "Serra Angel",
        "Woodland Changeling",
        "Isamaru, Hound of Konda",
        "Smuggler's Copter",
        "Plains",
        "Island",
        "Swamp",
        "Mountain",
        "Forest",
        "Evolving Wilds",
    ] {
        place(g, p, card(name), Zone::Battlefield);
    }
    for name in [
        "Grizzly Bears",
        "Shock",
        "Divination",
        "Forest",
        "Ornithopter",
        "Pacifism",
    ] {
        for _ in 0..2 {
            place(g, p, card(name), Zone::Graveyard(p));
        }
    }
}

/// Adds what casting the card `x` can cost on a game where `p` has priority: each amount of
/// mana, with the way of casting it that first gave it. Stops once every amount `wanted` is
/// there, or `ways` of announcing it have been tried for each way of casting it.
fn amounts(
    (g, p, x): (&Game, PlayerId, ObjectId),
    c: &Card,
    wanted: &[u32],
    ways: usize,
    out: &mut Amounts,
) {
    let done = |out: &Amounts| !wanted.is_empty() && wanted.iter().all(|n| out.contains_key(n));
    let several = c.def.as_ref().is_some_and(|d| d.faces.len() > 1);
    let mut g = g.clone();
    let before = g.players[p.idx()].mana_spent_this_turn;
    for action in g.legal_actions(p) {
        if done(out) {
            return;
        }
        match &action {
            Action::Cast { card, method } if *card == x => {
                let method = format!("{method:?}");
                let cast = |g: &mut Game| -> Result<ObjectId, Illegal> {
                    let Action::Cast { card, method } = action.clone() else {
                        unreachable!("matched above")
                    };
                    g.cast_spell(p, card, method)
                };
                explore(&g, ways, cast, |g, spell| {
                    if let Ok(spell) = spell {
                        // Another half or face has an id of its own.
                        let o = g.obj(spell);
                        if !several || o.chars.name == c.name || o.face_down {
                            let n = g.players[p.idx()].mana_spent_this_turn - before;
                            out.entry(n).or_insert_with(|| method.clone());
                        }
                    }
                    !done(out)
                });
            }
            // Foretold or plotted now, cast on a later turn.
            Action::Special(
                sa @ (SpecialAction::Foretell { card } | SpecialAction::Plot { card }),
            ) if *card == x => {
                let mut later = g.clone();
                if later.perform_action(p, Action::Special(sa.clone())).is_ok() {
                    later.turn.number += 2;
                    let moved = later.current(x);
                    amounts((&later, p, moved), c, wanted, ways, out);
                }
            }
            _ => {}
        }
    }
}

/// What the card can cost on the standard boards; all of it, or until every amount `wanted`
/// is there.
pub fn standard_amounts(c: &Card, wanted: &[u32]) -> Amounts {
    let mut out = Amounts::new();
    if c.id == FACE_DOWN {
        // Whatever it is, it costs the same.
        let any = card("Abomination of Gudul");
        let (g, x) = board_of(&any, &PLAIN);
        amounts((&g, PlayerId(0), x), c, &[], WAYS, &mut out);
        out.retain(|_, how| how.starts_with("FaceDown"));
        return out;
    }
    let Some(def) = &c.def else { return out };
    let done = |out: &Amounts| !wanted.is_empty() && wanted.iter().all(|n| out.contains_key(n));
    if c.face == 1 && def.layout == Layout::Prepare {
        let (mut g, _) = board_of(def, &PLAIN);
        let x = place(&mut g, PlayerId(0), def.clone(), Zone::Battlefield);
        g.recompute();
        mtg_engine::designations::become_prepared(&mut g, x);
        g.recompute();
        for copy in mtg_engine::designations::castable_prepared_copies(&g, PlayerId(0)) {
            amounts((&g, PlayerId(0), copy), c, wanted, WAYS, &mut out);
        }
        return out;
    }
    if c.face == 1 && def.faces[0].chars.card_types.contains(CardType::Battle) {
        // A Siege defeated (CR 310.12b): its other face is cast for nothing. One defeated
        // the turn it was cast is listed as cast with its back's id.
        let front = Card {
            face: 0,
            name: def.faces[0].chars.name.to_string(),
            ..c.clone()
        };
        out = standard_amounts(&front, wanted);
        out.insert(0, "the Siege was defeated".into());
        return out;
    }
    // (Reductions' boards are only needed for cards that have one.)
    let says = |what: &str| (def.faces.iter()).any(|f| f.chars.rules_text.contains(what));
    let reduced = says("less to cast");
    let kinds = says("card type among");
    let many = (1..=MANY).filter(|_| reduced).map(|n| Setup {
        many: Some(n),
        kinds,
        ..PLAIN
    });
    for s in SETUPS.into_iter().chain(many) {
        let (g, x) = board_of(def, &s);
        amounts((&g, PlayerId(0), x), c, wanted, WAYS, &mut out);
        if done(&out) {
            break;
        }
    }
    out
}

/// Adds what no column tells of the mana of a turn: to what a Room's door costs, the mana to
/// unlock the other one later in the turn (CR 709.5e), and to what a card cast face down
/// costs, the mana to turn it face up (CR 702.37e, 702.168d).
pub fn with_special_actions(c: &Card, ours: &mut Amounts) {
    use mtg_engine::keywords::KeywordKind;
    for k in c.chars().iter().flat_map(|ch| &ch.abilities) {
        let Some(k) = k.keyword() else { continue };
        let up = k.cost.as_ref().and_then(|c| c.mana.as_ref());
        if let (KeywordKind::Morph | KeywordKind::Disguise, Some(m)) = (k.kind, up) {
            ours.entry(3 + m.mana_value() as u32)
                .or_insert_with(|| "face down, and turned face up".into());
        }
    }
    let Some(def) = c.def.as_ref().filter(|d| d.faces.len() == 2) else {
        return;
    };
    if !def.faces[0].chars.has_subtype("Room") {
        return;
    }
    let other = def.faces[1 - c.face].chars.mana_cost.as_ref();
    let more = other.map_or(0, |m| m.mana_value());
    for n in ours.keys().copied().collect::<Vec<_>>() {
        ours.entry(n + more)
            .or_insert_with(|| "and unlocking the other door".into());
    }
}

/// What the card could cost on the board it was seen cast on, until an amount `wanted` is
/// there: as it was when the turn began,
/// and as it was at its end; from the hand or the graveyard.
pub fn amounts_there(world: &World, s: &Spot, p: usize, c: &Card, wanted: &[u32]) -> Amounts {
    let mut out = Amounts::new();
    let Some(def) = &c.def else { return out };
    if AIRBENDING.iter().any(|set| s.at.starts_with(set)) {
        let airbent = Setup {
            airbent: true,
            ..PLAIN
        };
        let (g, x) = board_of(def, &airbent);
        amounts((&g, PlayerId(0), x), c, wanted, WAYS_THERE, &mut out);
        if wanted.iter().any(|n| out.contains_key(n)) {
            return out;
        }
    }
    for turn in [s.before, s.now] {
        for step in [Step::PrecombatMain, Step::DeclareBlockers] {
            let (a, b): (Vec<u32>, Vec<u32>) = (turn.board(0).collect(), turn.board(1).collect());
            let mut b = board::build(world, [&a, &b], turn.life, s.now.active, step);
            let (me, g) = (PlayerId(p as u8), &mut b.t.g);
            for q in 0..2 {
                for x in &s.graveyards[q] {
                    if let Some(d) = world.card(*x).def.clone() {
                        place(g, PlayerId(q as u8), d, Zone::Graveyard(PlayerId(q as u8)));
                    }
                }
            }
            if p == 0 {
                for x in &s.before.hand {
                    if let Some(d) = world.card(*x).def.clone() {
                        place(g, me, d, Zone::Hand(me));
                    }
                }
            }
            // Something to discard or reveal: the opponent's hand isn't told.
            if p == 1 {
                for name in ["Grizzly Bears", "Shock"] {
                    place(g, me, card(name), Zone::Hand(me));
                }
            }
            let hand = place(g, me, def.clone(), Zone::Hand(me));
            let yard = place(g, me, def.clone(), Zone::Graveyard(me));
            fill_pool(g, me);
            g.turn.priority = Some(me);
            g.recompute();
            if c.face == 1 && def.layout == Layout::Prepare {
                let those = (b.placed.iter())
                    .filter(|(q, x, _)| *q == p && world.card(*x).full_name() == c.full_name());
                for (.., o) in those {
                    mtg_engine::designations::become_prepared(&mut b.t.g, *o);
                }
                b.t.g.recompute();
            }
            if step == Step::DeclareBlockers {
                let t = s.now;
                let attacking = PlayerId(t.active as u8);
                let token = |g: &mut Game| {
                    let token = bear("an attacker", &[CardType::Creature], Some((1, 1)), &[]);
                    place(g, attacking, token, Zone::Battlefield)
                };
                // (A token made this turn, or one whose card isn't known, is a creature.)
                for (id, n) in board::counts(t.blocked.iter().chain(&t.unblocked).copied()) {
                    let those = b
                        .placed
                        .iter()
                        .filter(|(q, x, _)| *q == t.active && *x == id);
                    for _ in those.count()..n {
                        let o = token(&mut b.t.g);
                        b.placed.push((t.active, id, o));
                    }
                }
                let more: usize = (t.abilities[t.active].iter())
                    .filter_map(|a| mobilized(world.map.abilities.get(a)?))
                    .sum();
                let more: Vec<ObjectId> = (0..more).map(|_| token(&mut b.t.g)).collect();
                b.t.g.recompute();
                let find = |p: usize, ids: &[u32]| -> Vec<ObjectId> {
                    (combat::find(&b, p, ids).into_iter().flatten()).collect()
                };
                let (free, blocked) = (find(t.active, &t.unblocked), find(t.active, &t.blocked));
                let blocking = find(1 - t.active, &t.blocking);
                let g = &mut b.t.g;
                combat::set_attack(g, &[free, more, blocked.clone()].concat());
                // Who blocked whom isn't told.
                let with = (0..blocking.len()).filter_map(|i| blocked.get(i).or(blocked.first()));
                let pairs: Vec<_> = blocking.iter().copied().zip(with.copied()).collect();
                combat::set_blocks(g, &pairs);
            }
            let theirs = s.now.cast(1 - p);
            let theirs: Vec<String> = (theirs.iter().map(|x| world.card(*x)))
                .filter(|c| c.def.is_some())
                .map(|c| c.full_name().to_string())
                .collect();
            // With nothing on the stack, and in answer to what the other player cast.
            for answers in [false, true] {
                let g = &mut b.t.g;
                if answers && theirs.is_empty() {
                    continue;
                }
                if answers {
                    on_the_stack(g, PlayerId(1 - p as u8), &theirs);
                }
                let copies = mtg_engine::designations::castable_prepared_copies(g, me);
                for x in [hand, yard].into_iter().chain(copies) {
                    amounts((&*g, me, x), c, wanted, WAYS_THERE, &mut out);
                    if wanted.iter().any(|n| out.contains_key(n)) {
                        return out;
                    }
                }
            }
        }
    }
    out
}

/// The tokens that "Mobilize N" puts onto the battlefield attacking (CR 702.181a): the
/// attackers told are those declared.
fn mobilized(text: &str) -> Option<usize> {
    text.strip_prefix("Mobilize ")?.parse().ok()
}

/// The sets whose face-down cards have ward {2} (disguise, CR 702.168a, and cloak, 701.58a).
const DISGUISED: [&str; 1] = ["MKM."];

/// The sets with airbend (CR 701.65a): no column tells which exiled cards were airbent.
const AIRBENDING: [&str; 1] = ["TLA."];

/// The mana wards on the other player's board ask for.
pub fn wards(world: &World, s: &Spot, p: usize) -> BTreeSet<u32> {
    use mtg_engine::keywords::KeywordKind;
    let mut out = BTreeSet::new();
    // (One may have been face down only for a while, and a player's own are listed face up.)
    if DISGUISED.iter().any(|set| s.at.starts_with(set)) {
        out.insert(2);
    }
    // A ward that triggered: "Ward {2}", "Ward—Discard a card or pay {2}".
    for x in s.now.abilities.iter().flatten() {
        let Some(text) = world.map.abilities.get(x) else {
            continue;
        };
        let n: Option<u32> = (text.strip_prefix("Ward"))
            .and_then(|t| t.rsplit_once('{'))
            .and_then(|(_, t)| t.split_once('}')?.0.trim_start_matches('o').parse().ok());
        out.extend(n);
    }
    for turn in [s.before, s.now] {
        for x in turn.board(1 - p) {
            let c = world.card(x);
            let Some(ch) = c.chars() else { continue };
            for k in ch.abilities.iter().filter_map(|a| a.keyword()) {
                let cost = k.cost.as_ref().and_then(|c| c.mana.as_ref());
                if let (KeywordKind::Ward, Some(m)) = (k.kind, cost) {
                    out.insert(m.mana_value() as u32);
                }
            }
        }
    }
    out
}

/// What a place looked like, for a report: the two boards by name.
pub fn describe(world: &World, s: &Spot) -> String {
    let side = |t: &super::rows::HalfTurn, p: usize| names(world, t.board(p));
    format!(
        "{} {}'s turn {}: before [{}] vs [{}]; cast {:?}; attacks [{}]; killed [{}]; abilities \
         {:?}; mana {:?}; after [{}] vs [{}]",
        s.at,
        ["user", "opponent"][s.now.active],
        s.now.number,
        side(s.before, 0),
        side(s.before, 1),
        [names(world, s.now.cast(0)), names(world, s.now.cast(1))],
        names(world, s.now.attacked.iter().copied()),
        names(
            world,
            (s.now
                .killed_combat
                .iter()
                .chain(&s.now.killed_other)
                .flatten())
            .copied(),
        ),
        s.now.abilities.each_ref().map(|v| {
            let text = |x: &u32| match world.map.abilities.get(x) {
                Some(t) => t.chars().take(60).collect(),
                None => x.to_string(),
            };
            v.iter().map(text).collect::<Vec<String>>()
        }),
        s.now.mana,
        side(s.now, 0),
        side(s.now, 1),
    )
}
