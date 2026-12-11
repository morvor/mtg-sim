//! Builders shared by the tests.
#![allow(dead_code)]

use mtg_costs_ref::*;

pub const P0: PlayerId = PlayerId(0);
pub const P1: PlayerId = PlayerId(1);

/// Asserts the card's current Oracle text (or mana cost) contains `needle`, so the hand-built
/// model follows today's wording. A multi-face card is searched face by face (`name` may be
/// a face's name).
pub fn oracle(name: &str, needle: &str) {
    let c = mtg_data::cards()
        .by_name(name)
        .unwrap_or_else(|| panic!("unknown card {name:?}"));
    let text = c
        .faces()
        .iter()
        .filter(|f| {
            c.faces().len() == 1
                || c.name.eq_ignore_ascii_case(name)
                || f.name.eq_ignore_ascii_case(name)
        })
        .map(|f| {
            format!(
                "{} {}",
                f.mana_cost,
                f.oracle_text.clone().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        mtg_data::normalize_text(&text).contains(&mtg_data::normalize_text(needle)),
        "{name}: Oracle text {text:?} lacks {needle:?}"
    );
}

/// A basic-land-like permanent: `{T}: Add <ty>.`
pub fn land(id: u32, owner: PlayerId, ty: ManaType) -> Permanent {
    let mut p = Permanent::new(id, owner, &format!("Land{id}"), &[CardType::Land]);
    p.mana_abilities.push(ManaAbility::tap_for(&[ty]));
    p
}

/// A snow land.
pub fn snow_land(id: u32, owner: PlayerId, ty: ManaType) -> Permanent {
    let mut p = land(id, owner, ty);
    p.snow = true;
    p
}

pub fn creature(id: u32, owner: PlayerId, name: &str, colors: &[Color], power: i64) -> Permanent {
    let mut p = Permanent::new(id, owner, name, &[CardType::Creature]);
    p.colors = colors.to_vec();
    p.power = power;
    p
}

pub fn artifact(id: u32, owner: PlayerId, name: &str) -> Permanent {
    Permanent::new(id, owner, name, &[CardType::Artifact])
}

/// A permanent with one static cost effect.
pub fn static_perm(
    id: u32,
    owner: PlayerId,
    name: &str,
    types: &[CardType],
    e: CostEffect,
) -> Permanent {
    let mut p = Permanent::new(id, owner, name, types);
    p.cost_effects.push(e);
    p
}

pub fn card(id: u32, name: &str, cost: &str, types: &[CardType]) -> Card {
    Card::new(id, P0, name, Some(mc(cost)), types)
}

/// Adds lands producing the given mana types for `owner`, ids from `first`.
pub fn lands(g: &mut Game, owner: PlayerId, first: u32, types: &[ManaType]) {
    for (i, t) in types.iter().enumerate() {
        g.add_permanent(land(first + i as u32, owner, *t));
    }
}

pub fn put_in_hand(g: &mut Game, c: Card) {
    let owner = c.owner;
    g.player_mut(owner).unwrap().hand.push(c);
}

pub fn put_in_graveyard(g: &mut Game, c: Card) {
    let owner = c.owner;
    g.player_mut(owner).unwrap().graveyard.push(c);
}

/// The total cost of casting `card` (not in any zone: as if on the stack) from `zone`.
pub fn total(g: &Game, card: &Card, zone: Zone, ann: &Announcement) -> CostOutcome {
    try_total(g, card, zone, ann).unwrap_or_else(|e| panic!("total cost of {}: {e:?}", card.name))
}

pub fn try_total(
    g: &Game,
    card: &Card,
    zone: Zone,
    ann: &Announcement,
) -> Result<CostOutcome, CostError> {
    let s = SpellCast {
        game: g,
        caster: card.owner,
        card,
        zone,
    };
    spell_total_cost(&s, ann, &mut Policy::First)
}

/// The total mana cost as text, e.g. "{2}{R}".
pub fn mana_str(g: &Game, card: &Card, zone: Zone, ann: &Announcement) -> String {
    total(g, card, zone, ann).total.mana.to_string()
}

/// Every legal payment shape (minimal ones).
pub fn shapes(g: &Game, tc: &TotalCost) -> Vec<PaymentShape> {
    payment_shapes(g, tc, ShapeOptions::default()).expect("payment search")
}

pub fn ann() -> Announcement {
    Announcement::default()
}

pub fn ann_x(x: u64) -> Announcement {
    Announcement {
        x,
        ..Announcement::default()
    }
}

/// Mana in a pool: plain units of these types.
pub fn pool(g: &mut Game, p: PlayerId, types: &[ManaType]) {
    let pl = g.player_mut(p).unwrap();
    for t in types {
        pl.pool.push(ManaUnit::plain(*t));
    }
}

/// "Spells you cast" scope.
pub fn yours() -> SpellScope {
    SpellScope {
        spell: Filter::any().yours(),
        ..SpellScope::default()
    }
}

/// Generic reduction of `n`, once.
pub fn less(n: u64) -> EffectKind {
    EffectKind::ReduceGeneric {
        amount: n,
        per: Count::One,
        max: None,
        floor_one: false,
    }
}

/// Generic increase of `n`, once.
pub fn more(n: u64) -> EffectKind {
    EffectKind::Increase {
        cost: CostSpec::mana(mc(&format!("{{{n}}}"))),
        per: Count::One,
    }
}
