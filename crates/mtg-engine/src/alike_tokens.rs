//! Tokens that are alike in every way entering the battlefield in one event ("create ten 1/1
//! white Soldier creature tokens"; the 3^N tokens N Academy Manufactors make of one Treasure).
//!
//! How each permanent enters is worked out from the game with it on the battlefield (CR
//! 614.12), so for each the characteristics of the whole board are computed several times: for
//! thousands of tokens at once that is nearly all the time there is. None of it can differ
//! between tokens that are alike as long as nothing happens in between, since each is judged
//! without the others entering with it. So once the first of them turns out to enter as it was
//! to, with no effect that modifies how, no choice and nothing to do, the others do too, and
//! only the first is worked out. An effect that applies to the first is applied to each of them
//! as to any permanent, as it may ask for a choice, be used up or depend on what was chosen
//! before.
//!
//! And permanents with nothing to do as they enter are put onto the battlefield one after the
//! other without computing characteristics in between: the states in between don't exist (all of
//! them enter at the same time), and nothing looks at one.
//!
//! With the log of the replacement pipeline on (`replace_log.rs`) each token is worked out on
//! its own, as the log records each: that's also how the tests compare the two
//! (`tests/cr/r111_tokens_created_at_once.rs`).

use crate::ability::{Ability, AbilityKind, Modification, StaticEffect};
use crate::game::Game;
use crate::object::{Characteristics, ObjKind, Zone};
use crate::replacement::{EtbInfo, MoveEv, ReplEvent};
use crate::types::*;

/// For one `Game::move_objects`: which of its moves are of tokens alike, and how those worked
/// out so far enter.
#[derive(Default)]
pub(crate) struct AlikeTokens {
    /// For each move, the first one like it (itself, if none before it is).
    first: Vec<usize>,
    /// For each move that is the first of its kind, once it's been worked out to enter
    /// unchanged: how the game was then, and whether nothing is done as it enters.
    unchanged: Vec<Option<(Moment, bool)>>,
}

/// What changes in the game if anything happens as one permanent's entering is worked out: a
/// decision, an event, something to be done or paid as it enters, an effect used up.
type Moment = [usize; 8];

/// The most kinds of tokens told apart in one event: those of any more are worked out each on
/// its own.
const KINDS: usize = 16;

impl AlikeTokens {
    pub(crate) fn new(g: &Game, moves: &[MoveEv]) -> AlikeTokens {
        if moves.len() < 2 || crate::replace_log::enabled() {
            return AlikeTokens::default();
        }
        let mut kinds: Vec<usize> = Vec::new();
        let mut first = Vec::with_capacity(moves.len());
        for (i, m) in moves.iter().enumerate() {
            if !is_new_token(g, m) {
                first.push(i);
                continue;
            }
            let like = kinds.iter().find(|k| alike(g, &moves[**k], m)).copied();
            if like.is_none() && kinds.len() < KINDS {
                kinds.push(i);
            }
            first.push(like.unwrap_or(i));
        }
        AlikeTokens {
            first,
            unchanged: vec![None; moves.len()],
        }
    }

    /// The move before `i` of a token like the one it moves.
    pub(crate) fn like(&self, i: usize) -> Option<usize> {
        self.first.get(i).copied().filter(|f| *f != i)
    }

    /// Notes that move `i`, which nothing was found to modify, was worked out to become
    /// `finals`, if it is as it was.
    pub(crate) fn note(&mut self, g: &Game, i: usize, m: &MoveEv, finals: &[(usize, ReplEvent)]) {
        let [(_, ReplEvent::Move(out))] = finals else {
            return;
        };
        if self.first.get(i) != Some(&i) || !is_new_token(g, m) {
            return;
        }
        let settled = |m: &MoveEv| {
            let mut m = m.clone();
            m.etb.counters_settled = true;
            format!("{m:?}")
        };
        if out.etb.counters_settled && settled(m) == settled(out) {
            self.unchanged[i] = Some((moment(g), nothing_to_do(g, m)));
        }
    }

    /// Move `i` with the effects on it applied, if a token like the one it moves was worked out
    /// to enter unchanged and nothing has happened since.
    pub(crate) fn as_the_first(&self, g: &Game, i: usize, m: &MoveEv) -> Option<MoveEv> {
        let (then, _) = self.unchanged[self.like(i)?].as_ref()?;
        (*then == moment(g)).then(|| {
            let mut m = m.clone();
            m.etb.counters_settled = true;
            m
        })
    }

    /// Whether `e`, a final event of move `i`, puts a token onto the battlefield with nothing
    /// to be done as it enters.
    pub(crate) fn just_enters(&self, i: usize, e: &ReplEvent) -> bool {
        let Some(first) = self.first.get(i) else {
            return false;
        };
        matches!(e, ReplEvent::Move(m) if m.to == Zone::Battlefield && m.etb.counters_settled)
            && matches!(self.unchanged[*first], Some((_, true)))
    }
}

fn moment(g: &Game) -> Moment {
    [
        g.actions_taken as usize,
        g.events.len(),
        g.effects.len(),
        g.replacements.len(),
        g.zones.entry_actions.len(),
        g.zones.entry_payments.len(),
        g.zones.entry_batch_uses.as_ref().map_or(0, Vec::len),
        g.zones.instead_waiting.as_ref().map_or(0, Vec::len),
    ]
}

/// Whether the move puts a token just made onto the battlefield, with nothing but what an
/// effect that creates tokens gives them (`Game::token_entry`). (All that a permanent can enter
/// with is named, for anything new to be thought of here and in [`alike`].)
fn is_new_token(g: &Game, m: &MoveEv) -> bool {
    let EtbInfo {
        // What nothing gives a token as it's made.
        exiled_as_it_entered,
        counters_by,
        own_copy_exceptions,
        copy_extras,
        own_copy_extras,
        copy_counters,
        face_down,
        face_down_way: _,
        transformed,
        blocking,
        as_enters,
        as_enters_effects,
        cast,
        with_mods,
        // Compared by `alike`.
        tapped: _,
        counters: _,
        controller: _,
        copy_of: _,
        copy_exceptions: _,
        copy_values: _,
        before_copy: _,
        copiable_mods: _,
        attacking: _,
        attach_to: _,
        attach_specified: _,
        attach_options: _,
        face: _,
        // The copy effect's id, and what is noted once its counters are worked out.
        copy_effect: _,
        counters_settled: _,
        // Of cards put into a library, exiled or moved with others.
        arranged_by: _,
        then_shuffled: _,
        exiled_with: _,
        shuffled_by: _,
        owners_shuffle: _,
        shuffled_along: _,
        still_shuffled: _,
        link: _,
    } = &m.etb;
    m.to == Zone::Battlefield
        && g.obj(m.obj).kind == ObjKind::Token
        && g.is_new_object(m.obj)
        && exiled_as_it_entered.is_empty()
        && counters_by.is_empty()
        && own_copy_exceptions.is_empty()
        && copy_extras.is_empty()
        && own_copy_extras.is_empty()
        && copy_counters.is_empty()
        && face_down.is_none()
        && !transformed
        && blocking.is_none()
        && as_enters.is_empty()
        && as_enters_effects.is_empty()
        && cast.is_none()
        && with_mods.is_none()
}

/// Whether two moves of new tokens differ in nothing but the token (and the id of the copy
/// effect it enters with).
fn alike(g: &Game, a: &MoveEv, b: &MoveEv) -> bool {
    let (x, y) = (g.obj(a.obj), g.obj(b.obj));
    let card = |o: &crate::object::GameObject| o.card.as_ref().map(std::sync::Arc::as_ptr);
    let said = |m: &MoveEv| {
        let EtbInfo {
            copy_exceptions,
            copiable_mods,
            before_copy,
            ..
        } = &m.etb;
        // (The changes to both faces of a double-faced copy: each token's own effects.)
        let faces: Vec<_> = before_copy
            .iter()
            .map(|e| (e.controller, &e.layer1))
            .collect();
        let plain = copy_exceptions.is_empty() && copiable_mods.is_empty() && faces.is_empty();
        (!plain).then(|| format!("{:?}", (copy_exceptions, copiable_mods, faces)))
    };
    let copied = |m: &MoveEv| m.etb.copy_values.as_ref().map(|(from, _)| *from);
    x.owner == y.owner
        && card(x) == card(y)
        && a.by == b.by
        && a.cause == b.cause
        && a.source == b.source
        && a.etb.tapped == b.etb.tapped
        && a.etb.controller == b.etb.controller
        && a.etb.attach_to == b.etb.attach_to
        && a.etb.attach_specified == b.etb.attach_specified
        && a.etb.attach_options == b.etb.attach_options
        && a.etb.attacking == b.etb.attacking
        && a.etb.counters == b.etb.counters
        && a.etb.face == b.etb.face
        && a.etb.copy_of == b.etb.copy_of
        && copied(a) == copied(b)
        && said(a) == said(b)
        && same(&x.base, &y.base)
        && match (&a.etb.copy_values, &b.etb.copy_values) {
            (Some((_, v)), Some((_, w))) => same(v, w),
            (None, None) => true,
            _ => false,
        }
}

/// Whether the characteristics are the same, abilities included (the same ones, by their uid).
fn same(a: &Characteristics, b: &Characteristics) -> bool {
    let Characteristics {
        name,
        mana_cost,
        color_indicator,
        colors,
        supertypes,
        card_types,
        subtypes,
        abilities,
        power,
        toughness,
        loyalty,
        loyalty_is_x,
        defense,
        hand_modifier,
        life_modifier,
        rules_text,
        all_creature_names,
        interchangeable_names,
        all_creature_types,
        printed,
        room_beneath,
        lost_abilities,
    } = a;
    let from = |p: &Option<crate::card::PrintedCard>| p.as_ref().map(|p| format!("{p:?}"));
    let uids = |v: &[Ability]| v.iter().map(|a| a.uid).collect::<Vec<_>>();
    *name == b.name
        && *mana_cost == b.mana_cost
        && *color_indicator == b.color_indicator
        && *colors == b.colors
        && *supertypes == b.supertypes
        && *card_types == b.card_types
        && *subtypes == b.subtypes
        && uids(abilities) == uids(&b.abilities)
        && *power == b.power
        && *toughness == b.toughness
        && *loyalty == b.loyalty
        && *loyalty_is_x == b.loyalty_is_x
        && *defense == b.defense
        && *hand_modifier == b.hand_modifier
        && *life_modifier == b.life_modifier
        && *rules_text == b.rules_text
        && *all_creature_names == b.all_creature_names
        && *interchangeable_names == b.interchangeable_names
        && *all_creature_types == b.all_creature_types
        && from(printed) == from(&b.printed)
        && from(room_beneath) == from(&b.room_beneath)
        && *lost_abilities == b.lost_abilities
}

/// Whether nothing is done as the token enters but putting it there: no counters, nothing it's
/// attached to or attacking, no protector to choose (a battle), and nothing that depends on what
/// is there at that moment (how long a world permanent has been one, who controls what).
fn nothing_to_do(g: &Game, m: &MoveEv) -> bool {
    let changes_control = |c: &Characteristics| {
        c.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if matches!(&s.effect, StaticEffect::Continuous { mods, .. }
                    if mods.iter().any(|m| matches!(m, Modification::SetController(_)))))
        })
    };
    let plain = |c: &Characteristics| {
        !c.is(CardType::Battle) && !c.has_supertype(Supertype::World) && !changes_control(c)
    };
    m.etb.counters.is_empty()
        && m.etb.attach_to.is_none()
        && !m.etb.attach_specified
        && m.etb.attacking.is_none()
        && m.etb.face.is_none()
        && m.etb.copy_exceptions.is_empty()
        && m.etb.copiable_mods.is_empty()
        && m.etb.before_copy.is_empty()
        && plain(&g.obj(m.obj).base)
        && (m.etb.copy_values.as_ref()).is_none_or(|(_, v)| plain(v))
        && (m.etb.copy_of.is_none() || m.etb.copy_values.is_some())
}
