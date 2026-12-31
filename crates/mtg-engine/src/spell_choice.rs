//! Which cards an effect lets a player cast, or play, as it resolves (CR 608.2g), and as what.
//!
//! A card could become several spells ([`crate::casting::ways_to_cast`]): each half of a split
//! card (CR 709.3), an adventurer card or its Adventure (CR 716.3), an omen card or its Omen
//! (CR 721.3), each face of a modal double-faced card (CR 712.8b), a prototype card or its
//! prototype (CR 719.3). An effect that asks for "a spell with certain characteristics" ("you
//! may cast an instant or sorcery spell with mana value 2 or less from your graveyard", Sword
//! of Once and Future), or lets a card be cast "if the spell's mana value is 8 or less"
//! (Breaching Dragonstorm), asks it of each of those spells alone, with the characteristics it
//! would have on the stack (CR 601.3e, 709.3a, 712.8c, 716.3a, 719.3a, 721.3a). So the card may
//! be cast as exactly those: also when the card itself doesn't have the characteristics, and
//! not as another even if the card does.
//!
//! Words about the card ask the same: "cast any number of red instant and/or sorcery cards"
//! (Chandra Ablaze) is as if it said "spells" (register
//! `cast-a-card-with-a-quality-judges-each-spell`). What's asked before the card may be cast ("If
//! it's red, you may cast it this turn", Chandra, Dressed to Kill), or of a target ("cast target
//! instant card"), is a condition on the card or a target like any other.

use crate::ability::{Effect, Filter, PlayerRef, Sel, TargetGroup, TotalStat, Value, ZoneKind};
use crate::casting::{
    cast_in_one_of, castable_ways, mana_value_as, resolution_ways, CastOption, NamedWay,
};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Zone;
use crate::spell_preview::{characteristics_as_begun, characteristics_as_proposed};
use crate::types::*;

/// A card an effect lets a player cast or play as it resolves.
#[derive(Clone, Debug)]
pub struct Playable {
    pub card: ObjectId,
    /// The spells it may be cast as.
    pub ways: Vec<CastOption>,
    /// Whether it may be played as a land.
    pub land: bool,
}

/// Those of `ways` in which `p` would cast `card` as a spell that matches `f`. Each is judged
/// twice, as by any permission to cast spells with certain qualities (`permissions.rs`; register
/// `permission-judges-defined-power-on-the-stack`): as `p` begins to cast it, by the card where
/// it is, with the characteristics it would be cast with (CR 601.3, 601.3e), and by the spell it
/// would be on the stack (CR 601.2e, 601.6).
pub fn matching_ways(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    mut ways: Vec<CastOption>,
    f: &Filter,
    ctx: &Ctx,
) -> Vec<CastOption> {
    // "Spells from your hand": the card isn't a spell yet, so the "is on the stack" part
    // of the filter doesn't apply.
    let f = crate::casting::as_spell_filter(f);
    let twice = [characteristics_as_begun, characteristics_as_proposed];
    ways.retain(|way| {
        twice.iter().all(|characteristics| {
            let chars = characteristics(g, p, card, way);
            crate::casting::matches_with_chars(g, card, &chars, &f, ctx)
        })
    });
    ways
}

/// The parts of `f` that are about the card itself, whatever it's played as: where it is,
/// whose it is, and that it's one of certain cards.
fn about_the_card(f: &Filter) -> bool {
    matches!(
        f,
        Filter::In(_) | Filter::InZone(_) | Filter::OwnedBy(_) | Filter::Any
    )
}

fn parts(f: &Filter) -> &[Filter] {
    match f {
        Filter::And(v) => v,
        f => std::slice::from_ref(f),
    }
}

/// Whether the selection asks something of the spell each of its cards would be cast as ("if
/// it's an instant spell", "if that spell's mana value is 8 or less"), rather than naming the
/// cards alone.
pub fn asks_of_the_spell(what: &Sel) -> bool {
    let nonland =
        |f: &Filter| matches!(f, Filter::Not(x) if matches!(**x, Filter::Type(CardType::Land)));
    match what {
        Sel::All(f) => parts(f).iter().any(|x| !about_the_card(x) && !nonland(x)),
        _ => false,
    }
}

/// The cards a selection with the filter `f` is made among, so far as that's about the cards
/// themselves: those in the zones it names or, if it names none, those it's "from among",
/// wherever they are (cards milled, exiled instead by Rest in Peace). `None` if it names
/// neither, or permanents.
fn among(g: &Game, f: &Filter, ctx: &Ctx) -> Option<Vec<ObjectId>> {
    let of_the_card = || parts(f).iter().filter(|x| about_the_card(x));
    let groups = of_the_card().filter_map(|x| match x {
        Filter::In(sel) => Some(g.eval_sel_objects(sel, ctx)),
        _ => None,
    });
    let groups: Vec<Vec<ObjectId>> = groups.collect();
    let zones = choice_zones(f);
    let mut cards: Vec<ObjectId> = if !zones.is_empty() {
        let each = zones.into_iter().flat_map(|z| g.objects_in_zone_kind(z));
        each.collect()
    } else if f.zone().is_none() {
        groups.first()?.clone()
    } else {
        return None;
    };
    cards.retain(|c| groups.iter().all(|v| v.contains(c)) && castable_zone(g, *c));
    // (`Any`: within the range of influence.)
    let rest = of_the_card().filter(|x| !matches!(x, Filter::In(_)));
    let asked: Vec<&Filter> = rest.chain(std::iter::once(&Filter::Any)).collect();
    cards.retain(|c| asked.iter().all(|x| g.matches(*c, x, ctx)));
    Some(cards)
}

/// Whether the card is somewhere a card can be played from.
fn castable_zone(g: &Game, card: ObjectId) -> bool {
    g.is_live(card) && !matches!(g.obj(card).zone, Zone::Battlefield | Zone::Stack)
}

/// The cards the selection `what` lets `p` cast, or play (`lands`: as lands too), with what
/// each may be played as: those a choice is made among, if it's one. `None` if it asks nothing
/// of them ("that card"): they may be played as anything.
fn playable(
    g: &Game,
    p: PlayerId,
    what: &Sel,
    lands: bool,
    free: bool,
    ctx: &Ctx,
) -> Option<Vec<Playable>> {
    let (filter, mut cards) = match what {
        // "You may cast the exiled card ... if it's an instant spell": each of the cards that
        // would be such a spell (judged as the spell, also for a face-down card).
        Sel::All(filter) | Sel::Choose { filter, .. } => (filter, among(g, filter, ctx)?),
        Sel::Matching(cards, filter) => (filter, g.eval_sel_objects(cards, ctx)),
        _ => return None,
    };
    cards.retain(|c| castable_zone(g, *c));
    // CR 406.3b: a spell with certain qualities may be cast from among face-down cards in
    // exile only by a player allowed to look at the card.
    let looks = matches!(what, Sel::Choose { .. })
        && (!lands || parts(filter).iter().any(|x| !about_the_card(x)));
    let mut found = Vec::new();
    for card in cards {
        let unseen = |o: &crate::object::GameObject| {
            o.face_down && o.zone == Zone::Exile && !crate::zones::may_look(g, p, card)
        };
        if looks && unseen(g.obj(card)) {
            continue;
        }
        let land = lands && g.matches_as_a_land(card, filter, ctx);
        let ways = resolution_ways(g, p, card, free);
        let ways = matching_ways(g, p, card, ways, filter, ctx);
        if land || !ways.is_empty() {
            found.push(Playable { card, ways, land });
        }
    }
    // "Any number of spells with total mana value 10 or less" (Primeval Spawn): no spell
    // with a greater mana value can be among them.
    if let Some(limit) = total_mana_value_limit(g, what, ctx) {
        for c in &mut found {
            c.ways = ways_within_total(g, limit, 0, c, &[]);
        }
        found.retain(|c| !c.ways.is_empty());
    }
    Some(found)
}

impl Playable {
    /// What `p` could begin to play the card as now, while an effect lets them (see
    /// [`castable_ways`]).
    fn now(mut self, g: &Game, p: PlayerId, targets: bool) -> Option<Playable> {
        self.ways = castable_ways(g, p, self.card, self.ways, targets);
        self.land &= g.check_land_play_during_resolution(p, self.card).is_ok();
        (self.land || !self.ways.is_empty()).then_some(self)
    }
}

/// How "you may [cast that card]" (`e`), said to the player `may`, is carried out: they're asked
/// of each card whether to cast it, or which of the cards a choice is among, if any, and only of
/// what they can cast (CR 608.2d), so not first whether they want to. The terms a card is cast
/// with count for whether it can be ("cast the copy by paying {3} rather than paying its mana
/// cost", Blue Mage's Cane; "..., and mana of any type can be spent to cast that spell",
/// Tinybones, the Pickpocket). `None` if `e` isn't such an instruction.
pub fn offered(g: &Game, may: &PlayerRef, e: &Effect, ctx: &Ctx) -> Option<Effect> {
    let mut e = e.clone();
    let by = match &mut e {
        Effect::WithPlayTerms { effect, .. } => {
            **effect = offered(g, may, effect, ctx)?;
            return Some(e);
        }
        Effect::Seq(v) => {
            let [Effect::SpendAnyTypeMana { .. }, cast] = &mut v[..] else {
                return None;
            };
            *cast = offered(g, may, cast, ctx)?;
            return Some(e);
        }
        Effect::CastCard {
            who,
            what,
            optional,
            ..
        }
        | Effect::PlayCard {
            who,
            what,
            optional,
            ..
        } => match what {
            Sel::Choose {
                chooser,
                count,
                up_to,
                ..
            } => {
                if !*up_to && !matches!(count, Value::Const(1)) {
                    return None;
                }
                *up_to = true;
                chooser
            }
            _ => {
                *optional = true;
                who
            }
        },
        _ => return None,
    };
    (g.eval_player(by, ctx) == g.eval_player(may, ctx)).then_some(e)
}

/// Resolves the selection `what` of the cards an effect lets `p` cast, or play (`lands`: as
/// lands too), with what each may be played as; for a choice among cards ("an instant or
/// sorcery spell ... from your graveyard"), the chosen ones. `None` if it asks nothing of
/// them ("that card"): they may be played as anything.
pub fn cards_to_play(
    g: &mut Game,
    p: PlayerId,
    what: &Sel,
    lands: bool,
    free: bool,
    ctx: &mut Ctx,
) -> Option<Vec<Playable>> {
    let mut found = playable(g, p, what, lands, free, ctx)?;
    let Sel::Choose {
        chooser,
        count,
        up_to,
        store,
        ..
    } = what
    else {
        return Some(found);
    };
    let chooser = g.eval_player(chooser, ctx).unwrap_or(ctx.controller);
    let n = g.eval_value(count, ctx).max(0) as u32;
    // CR 601.3: only what the player could begin to play now is a choice; the spell's own
    // timing restrictions ("Cast this spell only during combat") still apply while the effect
    // resolves (CR 608.2g), as do its costs (a mandatory additional cost that can't be paid,
    // Bankrupt in Blood with one creature) and its targets (CR 601.2c). Those of one of several
    // spells are judged as it's cast: it may target one cast earlier (Twincast after Lightning
    // Strike).
    let now = found.into_iter().filter_map(|c| c.now(g, p, n == 1));
    found = now.collect();
    let mut cands: Vec<ObjectId> = found.iter().map(|c| c.card).collect();
    // CR 724.4: a controlled player can't be made to choose cards from outside the game.
    crate::player_control::visible_choices(g, chooser, &mut cands);
    let min = if *up_to { 0 } else { n.min(cands.len() as u32) };
    let prompt = if cands.is_empty() || n == 0 {
        String::new()
    } else {
        crate::prompts::choose(g, chooser, what, ctx)
    };
    let picked = crate::zones::choose_objects(g, chooser, ctx.source, &prompt, cands, min, n);
    if let Some(v) = store {
        ctx.vars
            .insert(*v, picked.iter().map(|o| Entity::Object(*o)).collect());
    }
    // The spells are cast one after another in the order the player chose them (CR
    // 608.2g; interpretation casting.cast-order-as-chosen).
    found.retain(|c| picked.contains(&c.card));
    found.sort_by_key(|c| picked.iter().position(|x| *x == c.card));
    // "Any number of spells with total mana value 10 or less" (Primeval Spawn): the cards
    // chosen must fit within the total as the spells they'd be cast as, the cheapest of
    // each (CR 601.3e); those that don't, in choice order, aren't cast.
    if let Some(limit) = total_mana_value_limit(g, what, ctx) {
        let mut total = 0;
        found.retain(|c| {
            let m = cheapest(g, c);
            (total + m <= limit).then(|| total += m).is_some()
        });
    }
    Some(found)
}

/// The limit of a choice of "spells with total mana value N or less" (`what`), if it is
/// one.
pub fn total_mana_value_limit(g: &Game, what: &Sel, ctx: &Ctx) -> Option<i64> {
    let Sel::Choose { filter, .. } = what else {
        return None;
    };
    crate::relational::groups_of(filter)
        .iter()
        .find_map(|grp| match grp {
            TargetGroup::TotalAtMost(TotalStat::ManaValue, v) => Some(g.eval_value(v, ctx)),
            _ => None,
        })
}

/// The smallest mana value of the spells a card could be cast as (X is 0: these spells are
/// cast without paying their mana costs, CR 107.3b).
fn cheapest(g: &Game, c: &Playable) -> i64 {
    let each = c.ways.iter().map(|way| mana_value_as(g, c.card, way));
    each.min().unwrap_or(0).into()
}

/// The ways `c` may be cast in within a total mana value `limit` of which `spent` is used by
/// the spells cast so far, leaving room for the cheapest spells of the cards still to be cast
/// (`later`): "you may cast the back face of a modal double-faced card or either face of a
/// split card as long as the spells you are casting together have a total mana value of 10 or
/// less" (Primeval Spawn rulings, CR 601.3e).
pub fn ways_within_total(
    g: &Game,
    limit: i64,
    spent: i64,
    c: &Playable,
    later: &[Playable],
) -> Vec<CastOption> {
    let rest: i64 = later.iter().map(|c| cheapest(g, c)).sum();
    let mut ways = c.ways.clone();
    ways.retain(|way| spent + i64::from(mana_value_as(g, c.card, way)) + rest <= limit);
    ways
}

/// The zones (other than the battlefield) a choice of cards to cast is made from: one
/// zone, or several ("from your hand, from your graveyard, or from among cards you own in
/// exile"). Empty when the filter names none, or names the battlefield.
fn choice_zones(f: &Filter) -> Vec<ZoneKind> {
    fn zones(f: &Filter) -> Vec<ZoneKind> {
        match f {
            Filter::Or(v) => {
                let each: Vec<Vec<ZoneKind>> = v.iter().map(zones).collect();
                if each.iter().any(|z| z.is_empty()) {
                    return vec![];
                }
                let mut out: Vec<ZoneKind> = Vec::new();
                for z in each.into_iter().flatten() {
                    if !out.contains(&z) {
                        out.push(z);
                    }
                }
                out
            }
            Filter::And(v) => v
                .iter()
                .map(zones)
                .find(|z| !z.is_empty())
                .unwrap_or_default(),
            _ => f.zone().into_iter().collect(),
        }
    }
    let z = zones(f);
    if z.contains(&ZoneKind::Battlefield) {
        return vec![];
    }
    z
}

/// Asks `p` for one of the cards of `offers` that can be cast, or none ("you may"), and casts
/// it in one of its ways, the one `p` chooses if it has several. Returns the spell.
pub fn cast_one_of(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    prompt: &str,
    mut offers: Vec<(ObjectId, Vec<NamedWay>)>,
) -> Option<ObjectId> {
    offers.retain(|(_, ways)| !ways.is_empty());
    let cards = offers.iter().map(|(card, _)| *card).collect();
    let card = *g.ask_objects(p, source, prompt, cards, 0, 1).first()?;
    let (_, ways) = offers.into_iter().find(|(c, _)| *c == card)?;
    cast_in_one_of(g, p, card, ways, "Choose which spell to cast").ok()
}
