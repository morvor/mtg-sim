//! Where an effect puts an object ([`Destination`]): the zone and library position, and
//! how a permanent enters — tapped, under whose control (CR 110.2), attacking (CR 508.4),
//! transformed, attached to something (CR 303.4f–i), with counters (CR 122.6) or with a
//! characteristic the effect gives it (CR 611.2e); a card exiled face down (CR 406.3).
//!
//! The same description is used by an effect that moves objects
//! ([`Game::move_to_destination`]) and by a replacement effect that has an object go
//! somewhere else "instead" (CR 614.1a, 614.6): the modified event moves the object to
//! the whole destination, not only to its zone ("exile it with three time counters on
//! it instead", Delay; "put that card onto the battlefield under your control instead",
//! Desertion; "on your choice of the top or bottom of its owner's library instead",
//! Hinder).
//!
//! Counters an object is given as it moves to a zone other than the battlefield ("exile it
//! with three time counters on it") are put on it as part of that move (see
//! `Game::perform_move`).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Zone;
use crate::replacement::{EntersAs, EtbInfo, MoveEv};
use crate::types::*;

/// A [`Destination`] evaluated for one effect: everything that doesn't depend on the
/// object moved.
pub(crate) struct PreparedDestination {
    zone: ZoneKind,
    pos: LibraryPosition,
    tapped: bool,
    /// "Under [player]'s control".
    controller: Option<PlayerId>,
    /// "Under its owner's control" / "under their owners' control".
    owners_control: bool,
    /// The player putting it onto the battlefield, who controls it by default (CR 110.2a).
    putter: PlayerId,
    counters: Vec<(CounterKind, u32)>,
    face_down: bool,
    transformed: bool,
    /// Enters flipped (CR 710.2).
    flipped: bool,
    /// Enters attacking: each object's controller chooses what it attacks (CR 508.4).
    attacking: bool,
    with_mods: Option<EntersAs>,
    /// `Some(None)`: attached to something undefined (CR 303.4i).
    attach_to: Option<Option<Entity>>,
    /// "In any order": who arranges the cards put into a library position together.
    arranged_by: Option<PlayerId>,
}

/// "Instead exile it and create a 2/2 black Zombie creature token" (Kalitas, Traitor of
/// Ghet): where the object whose zone change this replaces goes instead, with the counters
/// that are put on it there ("instead exile it and put a hit counter on it"), and what else
/// happens in the same event (CR 614.6). `None` for other instructions, or if they need the
/// card to have been exiled first. `own`: the effect is an ability of that object.
pub(crate) fn exiled_instead(effect: &Effect, own: bool) -> Option<(Destination, Option<Effect>)> {
    // Whether an instruction uses what the one before it did: the objects it moved, or
    // whether it did anything ("If you do, ...").
    fn uses_result(j: &serde_json::Value) -> bool {
        match j {
            serde_json::Value::String(s) => {
                matches!(s.as_str(), "PrevHappened" | "PrevAffectedAny")
            }
            serde_json::Value::Object(m) => m.iter().any(|(k, x)| {
                k == "Var" && x.as_u64() == Some(u64::from(vars::IT)) || uses_result(x)
            }),
            serde_json::Value::Array(a) => a.iter().any(uses_result),
            _ => false,
        }
    }
    let Effect::Seq(v) = effect else {
        return None;
    };
    let (first, rest) = v.split_first()?;
    let Effect::Exile {
        what,
        face_down: false,
        ..
    } = first
    else {
        return None;
    };
    if !(matches!(what, Sel::TriggerObject) || own && matches!(what, Sel::This)) {
        return None;
    }
    let mut to = Destination::zone(ZoneKind::Exile);
    let mut others = Vec::new();
    for e in rest {
        match e {
            Effect::AddCounters {
                what: Sel::Var(vars::IT),
                kind,
                n: n @ Value::Const(_),
            } => to.with_counters.push((kind.clone(), n.clone())),
            e if serde_json::to_value(e).map_or(true, |j| uses_result(&j)) => return None,
            e => others.push(e.clone()),
        }
    }
    Some((to, (!others.is_empty()).then_some(Effect::Seq(others))))
}

/// How a library position is offered.
fn position_label(pos: LibraryPosition) -> String {
    match pos {
        LibraryPosition::Top => "Top of library".into(),
        LibraryPosition::Bottom | LibraryPosition::BottomRandom => "Bottom of library".into(),
        LibraryPosition::FromTop(n) => format!("{} from the top of library", n + 1),
        LibraryPosition::Shuffled => "Shuffled into library".into(),
    }
}

impl Game {
    /// Evaluates `to` for an effect whose context is `ctx` (the controller of the effect
    /// makes its choices, such as "your choice of the top or bottom").
    pub(crate) fn prepare_destination(
        &mut self,
        to: &Destination,
        ctx: &mut Ctx,
    ) -> PreparedDestination {
        let controller = to
            .controller
            .as_ref()
            .and_then(|r| self.eval_player(r, ctx));
        let owners_control = matches!(to.controller, Some(PlayerRef::OwnerOf(_)));
        let mut counters: Vec<(CounterKind, u32)> = Vec::new();
        for (k, v) in &to.with_counters {
            counters.push((k.clone(), self.eval_value(v, ctx).max(0) as u32));
        }
        let battlefield = to.zone == ZoneKind::Battlefield;
        let with_mods = (battlefield && !to.with_mods.is_empty()).then(|| EntersAs {
            source: ctx.source,
            controller: ctx.controller,
            mods: self.fix_mods(&to.with_mods, ctx),
            only_if: to.with_mods_if.clone(),
        });
        let attach_to = match (&to.attached_to, battlefield) {
            (Some(sel), true) => {
                let found = self.resolve_sel(sel, ctx);
                Some(self.one_to_attach_to(found, ctx))
            }
            _ => None,
        };
        let pos = if to.position_choice.len() > 1 && to.zone == ZoneKind::Library {
            let labels = to
                .position_choice
                .iter()
                .map(|p| position_label(*p))
                .collect();
            let i = self.ask_option(ctx.controller, ctx.source, "Choose where to put it", labels);
            to.position_choice
                .get(i)
                .copied()
                .unwrap_or(to.position_choice[0])
        } else {
            to.position_choice.first().copied().unwrap_or(to.position)
        };
        let arranged_by = match (&to.arranged_by, to.zone) {
            (Some(r), ZoneKind::Library) => self.eval_player(r, ctx),
            _ => None,
        };
        PreparedDestination {
            arranged_by,
            zone: to.zone,
            pos,
            tapped: to.tapped,
            controller,
            owners_control,
            putter: ctx.controller,
            counters,
            face_down: to.face_down,
            transformed: to.transformed,
            flipped: to.flipped,
            attacking: to.attacking,
            with_mods,
            attach_to,
        }
    }
}

impl Game {
    /// Which of the objects an effect finds something is put onto the battlefield attached to:
    /// "that creature" is every card it was made of (CR 713.8c, 731.3c), and only one of them
    /// can be enchanted, or the effect's controller chooses (CR 608.2d).
    fn one_to_attach_to(&mut self, found: Vec<Entity>, ctx: &Ctx) -> Option<Entity> {
        if found.len() < 2 {
            return found.first().copied();
        }
        let source = ctx.source;
        let fits = |e: &&Entity| source.is_some_and(|s| crate::attach::can_attach(self, s, **e));
        let fit: Vec<Entity> = found.iter().filter(fits).copied().collect();
        match fit[..] {
            [one] => Some(one),
            _ => {
                let from = if fit.is_empty() { found } else { fit };
                let what = "Choose what to attach it to";
                let chosen = self.ask_entities(ctx.controller, source, what, from, 1, 1);
                chosen.first().copied()
            }
        }
    }

    /// How an object owned by `owner` moves to the prepared destination.
    pub(crate) fn destination_etb(
        &mut self,
        d: &PreparedDestination,
        owner: PlayerId,
        ctx: &Ctx,
    ) -> EtbInfo {
        let mut etb = EtbInfo::default();
        let attack = self.destination_attack(d, owner, ctx);
        d.apply_etb(&mut etb, owner, attack);
        etb.blocking = self.destination_block(d, ctx).or(etb.blocking);
        etb
    }

    /// Has a proposed zone change go to the prepared destination instead (CR 614.6): the
    /// modified event moves the object to that zone and position, entering the way the
    /// destination says. One that was to enter the battlefield and goes elsewhere takes
    /// nothing of how it was to enter there ([`EtbInfo::put_elsewhere_instead`]).
    pub(crate) fn redirect_move(
        &mut self,
        d: &PreparedDestination,
        m: &mut MoveEv,
        owner: PlayerId,
        ctx: &Ctx,
    ) {
        if m.to == Zone::Battlefield && d.zone != ZoneKind::Battlefield {
            m.etb = std::mem::take(&mut m.etb).put_elsewhere_instead();
        }
        let from = self.obj(m.obj).zone;
        if d.zone == ZoneKind::Battlefield && from == Zone::Stack && m.cause == MoveCause::Counter {
            self.countered_card_enters_as_a_new_object(m.obj);
        }
        m.to = d.zone(owner);
        m.pos = d.pos;
        let attack = self.destination_attack(d, owner, ctx);
        d.apply_etb(&mut m.etb, owner, attack);
        if let Some(a) = self.destination_block(d, ctx) {
            m.etb.blocking = Some(a);
        }
    }

    /// "Put [a creature card] onto the battlefield blocking that creature"
    /// (`Effect::TokensJoinCombat` around a move): the attacking creature it blocks as it
    /// enters (CR 509.4).
    fn destination_block(&self, d: &PreparedDestination, ctx: &Ctx) -> Option<ObjectId> {
        if d.zone != ZoneKind::Battlefield {
            return None;
        }
        ctx.vars
            .get(&crate::tokens::JOIN_BLOCKING)
            .and_then(|v| v.first())
            .and_then(|e| e.object())
    }

    /// What an object put onto the battlefield attacking attacks: the player who'll control
    /// it chooses (CR 508.4).
    fn destination_attack(
        &mut self,
        d: &PreparedDestination,
        owner: PlayerId,
        ctx: &Ctx,
    ) -> Option<Entity> {
        if !d.attacking {
            return None;
        }
        let who = d.controller_of(owner);
        // "Put it onto the battlefield tapped and attacking that player [or a planeswalker
        // they control]" (`Effect::TokensJoinCombat` around a move): only what the effect
        // names (CR 508.4).
        if let Some(ds) = ctx.vars.get(&crate::tokens::TOKEN_DEFENDER) {
            let preferred = ds.first().copied();
            let mut options = crate::combat::attack_target_options(self, preferred);
            options.retain(|t| ds.contains(t));
            if options.len() <= 1 {
                return options.first().copied();
            }
            return self
                .ask_entities(
                    who,
                    None,
                    "Choose what the creature is attacking",
                    options,
                    1,
                    1,
                )
                .first()
                .copied();
        }
        self.attack_target_for_new_attacker(who, ctx)
    }
}

impl PreparedDestination {
    /// Who controls an object owned by `owner` put onto the battlefield there (CR 110.2a).
    fn controller_of(&self, owner: PlayerId) -> PlayerId {
        if self.owners_control {
            owner
        } else {
            self.controller.unwrap_or(self.putter)
        }
    }

    fn apply_etb(&self, etb: &mut EtbInfo, owner: PlayerId, attack: Option<Entity>) {
        let battlefield = self.zone == ZoneKind::Battlefield;
        if battlefield {
            etb.tapped |= self.tapped;
            etb.controller = Some(self.controller_of(owner));
            if self.with_mods.is_some() {
                etb.with_mods = self.with_mods.clone();
            }
            if let Some(a) = self.attach_to {
                etb.attach_to = a;
                etb.attach_specified = true;
            }
        }
        if self.zone == ZoneKind::Library {
            etb.arranged_by = self.arranged_by;
        }
        etb.transformed |= self.transformed;
        if self.flipped && battlefield {
            etb.face = Some(crate::object::FaceState::Flipped);
        }
        if attack.is_some() {
            etb.attacking = attack;
        }
        etb.counters.extend(self.counters.iter().cloned());
        if self.face_down {
            etb.face_down = Some(KeywordKind::Morph);
        }
    }

    pub(crate) fn zone(&self, owner: PlayerId) -> Zone {
        Zone::of_kind(self.zone, owner)
    }

    pub(crate) fn position(&self) -> LibraryPosition {
        self.pos
    }
}
