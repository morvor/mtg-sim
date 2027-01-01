//! Face-down spells and permanents (CR 708) and turning them face up.

use crate::ability::*;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::ManaCost;
use crate::object::*;
use crate::types::*;
use smol_str::SmolStr;

/// Characteristics of a face-down object (CR 708.2a): a 2/2 creature with no text, no
/// name, no subtypes, and no mana cost. Disguise and cloak also give it ward {2}
/// (CR 702.168a, 701.58a).
pub fn face_down_characteristics(g: &Game, id: ObjectId) -> Characteristics {
    let o = g.obj(id);
    // Only face-down spells and permanents are 2/2 creatures. A face-down card elsewhere
    // (exiled face down, a hidden agenda conspiracy or a card of a planar or scheme deck
    // in the command zone) has no characteristics (CR 406.3a, 315.5b).
    if !matches!(o.zone, Zone::Battlefield | Zone::Stack) {
        return Characteristics {
            rules_text: std::sync::Arc::from(""),
            ..Default::default()
        };
    }
    // A face-down spell has the characteristics the ability it was cast with lists.
    let cast_as = match o.stack.as_deref().map(|s| &s.cast.method) {
        Some(CastMethod::FaceDown(k)) => Some(k.name()),
        _ => None,
    };
    let kind = cast_as
        .or(o.choices.text.as_deref())
        .unwrap_or("")
        .to_string();
    kind_characteristics(&kind)
}

/// The characteristics of a spell cast face down with `kind` (CR 708.2, 708.4).
pub fn face_down_spell_characteristics(kind: KeywordKind) -> Characteristics {
    kind_characteristics(kind.name())
}

fn kind_characteristics(kind: &str) -> Characteristics {
    let mut c = Characteristics {
        name: SmolStr::default(),
        power: Some(2),
        toughness: Some(2),
        card_types: CardTypeSet::single(CardType::Creature),
        rules_text: std::sync::Arc::from(""),
        ..Default::default()
    };
    if kind == KeywordKind::Disguise.name() || kind == "Cloak" {
        c.abilities.push(AbilityDef::new(
            AbilityKind::Keyword(Keyword::with_cost(
                KeywordKind::Ward,
                Cost::mana(ManaCost::parse("{2}").unwrap()),
            )),
            "Ward {2}",
        ));
    }
    c
}

/// The kinds of face-down status recorded on a face-down object (in `choices.text`).
const FACE_DOWN_KINDS: [&str; 5] = ["Morph", "Megamorph", "Disguise", "Cloak", "Manifest"];

/// The kind of face-down status recorded on `o`.
fn recorded_kind(o: &GameObject) -> Option<&str> {
    let kind = o.choices.text.as_deref();
    kind.filter(|t| FACE_DOWN_KINDS.contains(t))
}

/// The abilities listed for the face-down component `o` of a merged permanent by what turned
/// it face down (CR 708.2): ward {2} for disguise and cloak.
pub(crate) fn listed_abilities(o: &GameObject) -> Vec<Ability> {
    kind_characteristics(recorded_kind(o).unwrap_or("")).abilities
}

/// `to`, a component representing the face-down permanent `from`, is face down the same way.
pub(crate) fn same_kind(from: &GameObject, to: &mut GameObject) {
    to.choices.text = recorded_kind(from).map(SmolStr::from);
}

/// `o` is turned face up, or turned face down by an effect that lists no characteristics: none
/// of those of an earlier face-down status (such as disguise's ward {2}) apply.
pub(crate) fn forget_kind(o: &mut GameObject) {
    if recorded_kind(o).is_some() {
        o.choices.text = None;
    }
}

/// Whether the permanent `id` can be turned face down ([`turn_face_down`]).
pub(crate) fn can_turn_face_down(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    // A phased-out permanent can't be affected (CR 702.26b).
    if o.face_down || o.zone != Zone::Battlefield || !g.is_live(id) || o.phased_out {
        return false;
    }
    // CR 712.13, 713.7: double-faced permanents and meld cards on the battlefield (melded
    // or not) can't be turned face down; nothing happens. CR 731.2j: nor can a face-up
    // merged permanent with a double-faced component, nor (register
    // `meld-component-of-a-merged-permanent-is-on-the-battlefield`) one with a meld card component.
    !crate::transform_rules::is_double_faced_permanent(g, id)
        && !crate::merge::cant_turn_face_down(g, id)
}

/// Turns a face-up permanent face down (e.g. "turn target creature face down"). It
/// becomes a 2/2 face-down creature with no text, no name, no subtypes, and no mana cost
/// (CR 708.2a), and gets a new timestamp (CR 613.7f). A face-down permanent can't be
/// turned face down: nothing happens (CR 708.2b). Returns true if it did.
pub fn turn_face_down(g: &mut Game, id: ObjectId) -> bool {
    if !can_turn_face_down(g, id) {
        return false;
    }
    let ts = g.new_timestamp();
    let ob = &mut g.objects[id.0 as usize];
    ob.face_down = true;
    ob.timestamp = ts;
    forget_kind(ob);
    g.dirty = true;
    // CR 731.2f: each face-up component of a merged permanent is turned face down.
    crate::merge::turned_face(g, id, true);
    g.emit(Event::TurnedFaceDown { obj: id });
    true
}

/// CR 708.5: a player may look at face-down spells and permanents they control (even
/// phased-out ones), but not at face-down objects in other zones or controlled by
/// another player. Face-up objects in public zones can be seen by everyone.
pub fn can_look_at(g: &Game, p: PlayerId, id: ObjectId) -> bool {
    let o = g.obj(id);
    if !o.face_down {
        // CR 400.2, 402.3: public zones and your own hand; in a library, only a revealed
        // top card or one you may look at (CR 401.2, 401.5).
        return o.zone.is_public()
            || o.zone == Zone::Hand(p)
            || crate::zones::can_see_in_library(g, p, id)
            // CR 808.5, 809.7, 810.5, 811.5: teammates reviewing each other's hands.
            || matches!(o.zone, Zone::Hand(q)
                if crate::multiplayer::setup::may_review_hand(g, p, q))
            // A card in a hand the player looked at (CR 701.20e).
            || (matches!(o.zone, Zone::Hand(_)) && crate::zones::may_look(g, p, id));
    }
    // CR 406.3: face-down cards in exile, once a player is allowed to look at them.
    if o.zone == Zone::Exile {
        return crate::zones::may_look(g, p, id);
    }
    // CR 315.7: a player may look at a face-down conspiracy card they control.
    if o.zone == Zone::Command
        && o.card
            .as_ref()
            .is_some_and(|c| c.front().chars.is(CardType::Conspiracy))
    {
        return o.controller == p;
    }
    // "Look at target face-down creature": once allowed, while it remains on the
    // battlefield.
    if o.zone == Zone::Battlefield && crate::zones::may_look(g, p, id) {
        return true;
    }
    // "You may look at face-down creatures your opponents control any time." (Found
    // Footage)
    if o.zone == Zone::Battlefield
        && o.chars.is(CardType::Creature)
        && g.opponents(p).contains(&o.controller)
        && may_look_at_opponents_face_down(g, p)
    {
        return true;
    }
    matches!(o.zone, Zone::Stack | Zone::Battlefield) && o.controller == p
}

/// `StaticEffect::Custom`: "You may look at face-down creatures your opponents control any
/// time." (Found Footage)
pub const LOOK_AT_OPPONENTS_FACE_DOWN: &str =
    "facedown: may look at opponents' face-down creatures";

/// Whether `p` controls a permanent with [`LOOK_AT_OPPONENTS_FACE_DOWN`].
fn may_look_at_opponents_face_down(g: &Game, p: PlayerId) -> bool {
    g.battlefield.iter().any(|id| {
        let o = g.obj(*id);
        o.controller == p
            && !o.phased_out
            && o.chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Static(s)
                    if matches!(&s.effect, StaticEffect::Custom(n)
                        if n.as_str() == LOOK_AT_OPPONENTS_FACE_DOWN))
            })
    })
}

/// `Event::Custom` name of a face-down object being revealed to all players (CR 708.9).
pub const REVEALED: &str = "face-down object revealed";

/// Reveals a face-down object (and the face-down components of a merged permanent) to all
/// players (CR 708.9).
pub fn reveal(g: &mut Game, id: ObjectId) {
    let mut objs = vec![id];
    objs.extend(g.obj(id).merged_with.iter().copied());
    for o in objs {
        if !g.obj(o).face_down {
            continue;
        }
        let owner = g.obj(o).owner;
        let name = g
            .obj(o)
            .card
            .as_ref()
            .map_or_else(|| "a token".to_string(), |c| c.name.to_string());
        g.log(|_| format!("{owner} reveals face-down {name}"));
        g.emit(Event::Custom {
            name: REVEALED.into(),
            player: Some(owner),
            obj: Some(o),
            amount: 0,
        });
    }
}

/// CR 708.9: a face-down permanent leaving the battlefield, or a face-down spell leaving
/// the stack for a zone other than the battlefield, is revealed as it moves.
pub fn moving(g: &mut Game, id: ObjectId, to: Zone) {
    let o = g.obj(id);
    let from = o.zone;
    let merged_face_down = o.merged_with.iter().any(|c| g.obj(*c).face_down);
    if !(o.face_down || merged_face_down) || to == from {
        return;
    }
    let reveals = match from {
        Zone::Battlefield => true,
        Zone::Stack => to != Zone::Battlefield,
        _ => false,
    };
    if reveals {
        reveal(g, id);
    }
}

/// `Effect::Custom`: "reveal [the face-down permanent in `vars::IT`]".
pub const REVEAL_IT: &str = "facedown:reveal it";
/// `Condition::Custom`: "if it's a creature card" about a revealed face-down permanent.
pub const REVEALED_CREATURE_CARD: &str = "facedown:revealed is a creature card";

/// CR 708.12: an effect that needs information about a revealed face-down permanent uses
/// the characteristics of the object itself, ignoring any continuous effects applying to
/// it: those of the card (its face that would be up), or a token's own.
pub fn revealed_characteristics(g: &Game, id: ObjectId) -> Characteristics {
    let o = g.obj(id);
    match &o.card {
        Some(card) => card.characteristics(FaceState::Front),
        None => o.base.clone(),
    }
}

fn it(ctx: &crate::eval::Ctx) -> Vec<ObjectId> {
    ctx.vars
        .get(&vars::IT)
        .map(|v| v.iter().filter_map(|e| e.object()).collect())
        .unwrap_or_default()
}

/// `Effect::Custom` effects of this module. Returns true if handled.
pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut crate::eval::Ctx) -> bool {
    if name != REVEAL_IT {
        return false;
    }
    for o in it(ctx) {
        reveal(g, o);
    }
    true
}

/// `Condition::Custom` conditions of this module.
pub fn custom_condition(g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<bool> {
    if name != REVEALED_CREATURE_CARD {
        return None;
    }
    let objs = it(ctx);
    Some(
        !objs.is_empty()
            && objs.iter().all(|o| {
                g.obj(*o).card.is_some() && revealed_characteristics(g, *o).is(CardType::Creature)
            }),
    )
}

/// CR 708.9: when a player leaves the game (`Some(p)`), their face-down permanents and
/// spells are revealed; at the end of the game (`None`), everyone's are. So are face-down
/// conspiracy cards (hidden agenda, CR 702.106e) and face-down foretold cards
/// (CR 702.143f).
pub fn reveal_all(g: &mut Game, owner: Option<PlayerId>) {
    let conspiracies = g
        .command
        .iter()
        .filter(|id| g.obj(**id).face_down && g.obj(**id).base.is(CardType::Conspiracy));
    let foretold = crate::kw::foretell::face_down_foretold(g, owner);
    let ids: Vec<ObjectId> = g
        .battlefield
        .iter()
        .chain(g.stack.iter())
        .chain(conspiracies)
        .chain(foretold.iter())
        .copied()
        .filter(|id| owner.is_none_or(|p| g.obj(*id).owner == p))
        .collect();
    for id in ids {
        reveal(g, id);
    }
}

/// Turns a card exiled face down face up ("turn the exiled card face up"): from then on
/// it's an ordinary exiled card that any player may examine (CR 406.3). Returns true if
/// it did.
pub fn turn_exiled_face_up(g: &mut Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    if !o.face_down || o.zone != Zone::Exile || !g.is_live(id) {
        return false;
    }
    g.objects[id.0 as usize].face_down = false;
    g.dirty = true;
    g.recompute();
    true
}

/// Turns a face-down permanent face up (CR 708.8). Returns true if it did. Its controller
/// turns it face up (the special action, CR 116.2b).
pub fn turn_face_up(g: &mut Game, id: ObjectId, _special_action: bool) -> bool {
    let by = g.obj(id).controller;
    turn_face_up_by(g, id, by)
}

/// Turns a face-down permanent face up, `by` the controller of the effect doing it.
pub fn turn_face_up_by(g: &mut Game, id: ObjectId, by: PlayerId) -> bool {
    let o = g.obj(id);
    if !o.face_down || o.zone != Zone::Battlefield {
        return false;
    }
    // CR 708.8: a face-down permanent that's not a card (e.g. a manifested token) can't be
    // turned face up unless it represents a card.
    if o.card.is_none() {
        return false;
    }
    // "[Permanents] can't be turned face up" (CR 708.7).
    if crate::rule_statics::face_up::cant_be_turned_face_up(g, id) {
        return false;
    }
    // CR 701.40g, 701.58g: one represented by an instant or sorcery card is revealed and
    // stays face down; "turned face up" abilities don't trigger. The same for any other
    // face-down permanent (CR 110.4; interpretation
    // `face-down-instant-or-sorcery-stays-face-down`).
    let front = revealed_characteristics(g, id);
    // CR 731.2g: so is a merged permanent that contains an instant or sorcery card.
    if front.is(CardType::Instant)
        || front.is(CardType::Sorcery)
        || crate::merge::cant_turn_face_up(g, id)
    {
        reveal(g, id);
        return false;
    }
    let ts = g.new_timestamp();
    let ob = &mut g.objects[id.0 as usize];
    ob.face_down = false;
    ob.timestamp = ts; // CR 613.7f
    g.dirty = true;
    // CR 731.2f: each face-down component of a merged permanent is turned face up.
    crate::merge::turned_face(g, id, false);
    g.recompute();
    // CR 614.1e: "As [this] is turned face up, ..." replacement effects apply as it turns
    // face up, before anything sees it face up. One that makes it a copy of another
    // creature as it's turned face up (Vesuvan Shapeshifter) gives it that creature's
    // "as [this] is turned face up" abilities, which apply too (as for entering, CR
    // 614.12; Vesuvan Shapeshifter's rulings): a second pass applies the ones it didn't
    // have before.
    let mut applied: Vec<u64> = Vec::new();
    for pass in 0..2 {
        if pass > 0 {
            g.recompute();
        }
        let effects: Vec<(u64, crate::eval::Ctx, Effect)> = g
            .obj(id)
            .chars
            .abilities
            .iter()
            .filter(|a| !applied.contains(&a.uid))
            .filter_map(|a| match &a.kind {
                AbilityKind::Static(s) => match &s.effect {
                    StaticEffect::Replacement(ReplacementDef {
                        event: ReplacementEvent::TurnedFaceUp,
                        action: ReplacementAction::AsEnters(e),
                        ..
                    }) => {
                        let mut ctx = crate::eval::Ctx::for_object(g, id);
                        ctx.link = a.link;
                        Some((a.uid, ctx, (**e).clone()))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        if effects.is_empty() || g.obj(id).face_down || !g.is_live(id) {
            break;
        }
        for (uid, mut ctx, e) in effects {
            applied.push(uid);
            // The structure log: this replacement applied (`mtg-tools verified`).
            crate::structure::record_replacement(g, id, uid);
            let before = g.effects.len();
            g.exec(&e, &mut ctx);
            crate::layers::as_enters_copiable(g, id, before);
        }
    }
    g.emit(Event::TurnedFaceUp {
        obj: id,
        by: Some(by),
    });
    true
}

/// The filter of a "whenever a [face-down] permanent ... is turned face up" trigger as
/// it's checked against the permanent just turned face up. Turning face up doesn't look
/// back in time (CR 603.10), so the filter is checked against the face-up permanent
/// ("another creature you control", "a Detective you control": the face-up
/// characteristics, CR 708.8). The one exception is "face-down" itself, which can only
/// describe the permanent as it was just before the event (Sumala Sentry): every
/// permanent turned face up was face down then, so `FaceDown` is satisfied by the event
/// wherever it occurs in the filter (`Not(FaceDown)` by none).
pub fn turned_face_up_filter(f: &Filter) -> std::borrow::Cow<'_, Filter> {
    use std::borrow::Cow;
    fn has(f: &Filter) -> bool {
        match f {
            Filter::FaceDown => true,
            Filter::And(fs) | Filter::Or(fs) => fs.iter().any(has),
            Filter::Not(f) => has(f),
            _ => false,
        }
    }
    fn map(f: &Filter) -> Filter {
        match f {
            Filter::FaceDown => Filter::Any,
            Filter::And(fs) => Filter::And(fs.iter().map(map).collect()),
            Filter::Or(fs) => Filter::Or(fs.iter().map(map).collect()),
            Filter::Not(f) => Filter::Not(Box::new(map(f))),
            f => f.clone(),
        }
    }
    if has(f) {
        Cow::Owned(map(f))
    } else {
        Cow::Borrowed(f)
    }
}
