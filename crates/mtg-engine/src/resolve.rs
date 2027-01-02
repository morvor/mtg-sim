//! The effect interpreter: performs [`Effect`]s as spells and abilities resolve
//! (CR 608.2c–h, 609, 610, 611).

use crate::ability::*;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::mana::ManaType;
use crate::object::*;
use crate::replacement::*;
use crate::types::*;

/// Resolution context saved with delayed triggers / stack objects.
pub type SavedCtx = Ctx;

impl Game {
    /// Executes an effect.
    pub fn exec(&mut self, e: &Effect, ctx: &mut Ctx) {
        if self.result.is_some() || self.end.restart.is_some() {
            return;
        }
        // Each instruction is a separate action: events it causes form their own batch for
        // "one or more" triggers (CR 603.2c, 608.2c), and those of the instructions before
        // it are checked for triggers before it happens (CR 603.2, 603.10).
        self.action_boundary();
        if self.dirty {
            self.recompute();
        }
        if ctx.entering.is_some()
            && (self.effect_on_entering_object(e, ctx)
                || crate::entry_actions::instruct(self, e, ctx))
        {
            return;
        }
        // CR 611.2b: the "for as long as" duration of the continuous effect this
        // instruction of a resolving ability would create ended while the ability waited
        // (whatever kind of effect it is).
        if crate::duration_windows::effect_does_nothing(self, e, ctx) {
            return;
        }
        // Cards an instruction exiles are exiled with the source of the ability performing
        // it, for the abilities linked to it (CR 607.2a): by its link, however they're
        // exiled ("search your library for seven cards, exile them", a dig).
        let prev_link = std::mem::replace(&mut self.current_link, ctx.link);
        // Tokens the payment of a cost creates aren't created by an effect (CR 614.16), unless
        // the cost is part of one (`Ctx::cost_is_part_of_an_effect`).
        let as_cost = std::mem::replace(&mut self.tokens_as_cost, ctx.paying_cost);
        // (What an instruction stores for later ones isn't an instruction of its own; "Put the
        // rest on the bottom of your library" comes between putting a card into your hand and
        // "If you didn't put a card into your hand this way".)
        let puts_the_rest = matches!(e, Effect::DigStep(s) if matches!(**s, DigStep::Rest { .. }));
        if !puts_the_rest
            && !matches!(
                e,
                Effect::Seq(_)
                    | Effect::If { .. }
                    | Effect::Reflexive { .. }
                    | Effect::Noop
                    | Effect::Store { .. }
                    | Effect::StoreValue { .. }
                    | Effect::Note { .. }
            )
        {
            ctx.reflexive_times = None;
            ctx.only_started = false;
        }
        let asking = crate::prompts::begin(self, e, ctx);
        if crate::trigger_timing::is_sequencing(e) {
            self.exec_effect(e, ctx);
        } else {
            self.atomically(|g| g.exec_effect(e, ctx));
        }
        self.asking = asking;
        self.current_link = prev_link;
        self.tokens_as_cost = as_cost;
    }

    /// Performs step `i` of the sequence `v` (`outer`: `shortcuts::mark_unless`). Whether
    /// the steps after it are performed.
    pub(crate) fn exec_step(
        &mut self,
        v: &[Effect],
        i: usize,
        ctx: &mut Ctx,
        outer: Option<i64>,
    ) -> bool {
        crate::shortcuts::mark_unless(ctx, v.get(i + 1), outer);
        let cost_mark = crate::draw_rules::mark_offered_cost(ctx, v.get(i + 1));
        let asked =
            both_answers(&v[i], v.get(i + 1)).then_some((ctx.prev_happened, ctx.only_started));
        let asking = crate::prompts::follow(self, &v[i], v[i + 1..].iter(), ctx);
        self.exec(&v[i], ctx);
        self.asking = asking;
        crate::draw_rules::restore_cost_mark(ctx, cost_mark);
        if let Some((done, only_started)) = asked {
            ctx.prev_happened = done;
            ctx.only_started = only_started;
        }
        if !crate::trigger_timing::is_bookkeeping(&v[i]) {
            ctx.any_done |= ctx.prev_happened;
        }
        // CR 728.4: the rest of an effect that restarted the game happens as the new game
        // begins.
        if let Some(r) = self.end.restart.as_mut() {
            r.then.extend(v[i + 1..].iter().cloned());
            return false;
        }
        // CR 701.3d: what was attached to an object this instruction moved became
        // unattached as it left, before the next instruction.
        crate::attach::detach_orphans(self);
        // CR 603.8: state triggers trigger as soon as the game state matches, even
        // momentarily during a resolution.
        self.check_state_triggers();
        true
    }

    /// Performs one effect (see [`Game::exec`]): one made up of others here, any other by
    /// [`Game::exec_instruction`].
    fn exec_effect(&mut self, e: &Effect, ctx: &mut Ctx) {
        match e {
            Effect::Noop | Effect::ResolvesDespiteIllegalTargets => {}
            Effect::Seq(v) => {
                // "Create a [token] and a [token]" is one instruction that the compiler
                // splits into one creation per kind: the tokens enter at the same time, as
                // one batch of events (CR 603.2c, 608.2c). Separate instructions, sentences
                // ("Create A. Create B.") or two "create"s in one ("create A and create B"),
                // are kept apart by the compiler (`trigger_timing::join_instructions`,
                // `oracle::effects::parse_clause`).
                // Being one event, it's also checked for triggers as a whole (`exec` runs
                // it atomically, see `trigger_timing`). The same goes for "~ deals 3 damage
                // to A and 3 damage to B" (`deals_damage_together`) and "put a +1/+1 counter
                // and a flying counter on it" (`puts_counters_together`).
                let together = crate::trigger_timing::happens_together(v);
                if together {
                    self.end_event_batch();
                    self.batch_hold += 1;
                }
                // Several kinds of tokens are one creation, counters on several objects are
                // put at once (`for_each_events`), and one sentence's damage is dealt at once
                // (`deal_together`).
                let done = crate::for_each_events::create_kinds_together(self, v, ctx)
                    || crate::for_each_events::put_counters_together(self, v, ctx)
                    || self.deal_together(v, ctx);
                // CR 733.6: whether declining a payment an instruction offers is declining
                // the [B] of "[A] unless [B]" can depend on the instruction after it ("You
                // may pay {3}. If you don't, ...": `shortcuts::unless_follows`).
                let outer = ctx.nums.get(&crate::shortcuts::UNLESS_FOLLOWS).copied();
                if !done {
                    for i in 0..v.len() {
                        if !self.exec_step(v, i, ctx, outer) {
                            break;
                        }
                    }
                }
                crate::shortcuts::restore_unless_mark(ctx, outer);
                if together {
                    self.batch_hold -= 1;
                    // What replacement effects left for after the event (CR 615.5).
                    self.run_post_replacement_effects();
                }
            }
            Effect::If {
                cond,
                then,
                otherwise,
            } => {
                if crate::merge::if_for_each(self, cond, then, otherwise, ctx) {
                    // (About several cards that were one permanent: asked of each.)
                } else if self.if_holds(cond, then, ctx) {
                    self.exec(then, ctx);
                } else {
                    // "If it's a permanent card, you may put it onto the battlefield. If
                    // you do, ...", "Then if there are three or more collection counters
                    // on it, sacrifice it. If you do, ...": an instruction whose condition
                    // didn't hold wasn't done (also "... sacrifice ~. When you do, ...").
                    if matches!(**otherwise, Effect::Noop) {
                        ctx.prev_happened = false;
                    }
                    self.exec(otherwise, ctx);
                }
            }
            // "[You may] cast any number of the copies without paying their mana costs" (Eye
            // of the Storm): choosing whether to cast each of them is the choice.
            Effect::May { effect, .. }
                if matches!(
                    &**effect,
                    Effect::CastCard { optional: true, .. }
                        | Effect::PlayCard { optional: true, .. }
                ) =>
            {
                self.exec(effect, ctx);
                ctx.prev_chosen = ctx.prev_happened;
            }
            // "You may cast the copies", "you may cast up to one target instant card and/or up
            // to one target sorcery card": the player chooses for each whether to cast it
            // (none, one, or all of them; Starfield Vocalist ruling), but not for one that has
            // left or can't be cast (CR 608.2d), nor for a copy that wasn't made (Garth One-Eye).
            Effect::May { effect, .. }
                if matches!(&**effect, Effect::CastCard { what, optional: false, .. }
                    if matches!(what, Sel::Var(_))
                        || crate::draw_rules::settled_objects(what, ctx)) =>
            {
                if let Effect::CastCard {
                    who, what, free, ..
                } = &**effect
                {
                    let each = Effect::CastCard {
                        who: who.clone(),
                        what: what.clone(),
                        free: *free,
                        optional: true,
                    };
                    self.exec(&each, ctx);
                    ctx.prev_chosen = ctx.prev_happened;
                }
            }
            // "You may cast the copy by paying {3} rather than paying its mana cost" (Blue Mage's
            // Cane): whether it can be cast is judged on those terms.
            Effect::May { who, effect }
                if matches!(&**effect, Effect::WithPlayTerms { effect, .. }
                    if matches!(**effect, Effect::CastCard { .. })) =>
            {
                if let Effect::WithPlayTerms { terms, effect } = &**effect {
                    let (who, effect) = (who.clone(), effect.clone());
                    let effect = Box::new(Effect::May { who, effect });
                    let terms = terms.clone();
                    self.exec(&Effect::WithPlayTerms { terms, effect }, ctx);
                }
            }
            Effect::May { who, effect } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                // CR 121.2b, 121.3: a player can't choose to draw more cards than they may.
                let yes = crate::draw_rules::can_offer(self, effect, ctx) && {
                    let prompt = crate::prompts::may(self, p, effect, ctx);
                    self.ask_yes_no(p, ctx.source, &prompt, true)
                };
                ctx.prev_happened = yes;
                let mut taken = yes;
                let offer = match yes {
                    true => crate::once_each_turn::chosen(self, ctx),
                    false => ctx.offer_taken,
                };
                if yes {
                    let done_before = std::mem::replace(&mut ctx.any_done, false);
                    let it_before = ctx.vars.get(&vars::IT).cloned();
                    // "You may untap target tapped creature an opponent controls. If you
                    // do, untap this creature" (Soldevi Golem): the untapping is a cost
                    // paid as the ability resolves, and "if you do" checks whether the
                    // player chose to pay it (CR 118.12). A player can't pay it for a
                    // permanent that can't become untapped (CR 118.3; Blossombind ruling)
                    // or isn't tapped (CR 701.26b); one whose untapping a stun counter
                    // replaces still pays it (CR 122.1d; Stall for Time ruling). Only
                    // selections that involve no choice are looked at.
                    let could_untap = match &**effect {
                        Effect::Untap {
                            what:
                                what @ (Sel::Target(_)
                                | Sel::This
                                | Sel::AttachedTo
                                | Sel::TriggerObject
                                | Sel::Var(_)),
                        } => {
                            let mut able = self.resolve_objects(what, ctx);
                            able.retain(|&o| crate::draw_rules::could_untap(self, o));
                            Some(able)
                        }
                        _ => None,
                    };
                    // Effects that can fail to do what they say (sacrificing, paying,
                    // countering) record whether they did it ("if you do", "when you do").
                    let narrowed = crate::draw_rules::possible_first_choice(self, effect, ctx);
                    self.exec(narrowed.as_ref().unwrap_or(effect), ctx);
                    if let Some(able) = could_untap {
                        let untapped = able.iter().any(|&o| !self.obj(o).tapped);
                        ctx.set_done(untapped, !able.is_empty());
                    }
                    // "You may put that card onto the battlefield. If you don't, put it
                    // into your hand": an Aura that couldn't enter stayed where it was (CR
                    // 303.4g) and is still the same object (CR 400.7), so "it" still means
                    // that card, as when the player declines (Songbirds' Blessing ruling).
                    if let (
                        Effect::Move {
                            what: Sel::Var(v), ..
                        },
                        Some(before),
                    ) = (&**effect, it_before)
                    {
                        if *v == vars::IT
                            && !ctx.prev_happened
                            && before.iter().all(|e| match e {
                                Entity::Object(o) => self.is_live(*o),
                                Entity::Player(_) => false,
                            })
                        {
                            ctx.set_var(vars::IT, before);
                        }
                    }
                    // "You may draw cards equal to its power. If you do, discard two cards":
                    // a player may choose to draw even with too few cards in their library
                    // (CR 121.3), and "if you do" follows that choice, however many cards
                    // were drawn (Champion of Wits rulings).
                    // So does it for "you may transform ~": the instruction is ignored if it
                    // transformed since the ability was put onto the stack (CR 701.27g), but the
                    // player has chosen to (Aang, Master of Elements, triggered twice; Matt Tabak of
                    // Wizards, Nov 19, 2025).
                    if matches!(
                        **effect,
                        Effect::Draw { .. }
                            | Effect::Transform { .. }
                            | Effect::KeywordAction {
                                action: KeywordAction::Convert,
                                ..
                            }
                    ) {
                        ctx.set_done(ctx.prev_happened && !ctx.only_started, true);
                    }
                    // "You may exile your hand. If you do, ...": exiling a whole set of
                    // cards is a choice the player can make even when the set is empty,
                    // and "if you do" follows that choice (CR 118.12; Herigast ruling).
                    fn exiles_whole_set(e: &Effect) -> bool {
                        match e {
                            Effect::Exile {
                                what: Sel::All(_) | Sel::Union(_),
                                ..
                            } => true,
                            Effect::Seq(v) => v.first().is_some_and(exiles_whole_set),
                            _ => false,
                        }
                    }
                    if exiles_whole_set(effect) {
                        ctx.prev_happened = true;
                    }
                    // "You may gain control of target permanent ... If you do, untap it"
                    // (also "you may have that player gain control of equipped creature"):
                    // choosing to apply the effect to a permanent the player already
                    // controls still counts (Dominus of Fealty ruling); one that's gone (an
                    // illegal target, a permanent that left) doesn't (Iroh, Tea Master
                    // ruling). Only selections that involve no choice are looked at again.
                    if let Effect::GainControl { what, who, .. } = &**effect {
                        if matches!(
                            what,
                            Sel::Target(_)
                                | Sel::This
                                | Sel::AttachedTo
                                | Sel::TriggerObject
                                | Sel::Var(_)
                        ) {
                            let gainer = self.eval_player(who, ctx);
                            let objs = self.resolve_objects(what, ctx);
                            if !objs.is_empty()
                                && objs.iter().all(|o| {
                                    self.is_live(*o)
                                        && !crate::kw::phasing::is_phased_out(self, *o)
                                        && Some(self.obj(*o).controller) == gainer
                                })
                            {
                                ctx.prev_happened = true;
                            }
                        }
                    }
                    // "You may create a token, then put a number of counters on it": taken once
                    // one of its instructions was done, though the last one put none.
                    taken = ctx.prev_happened || ctx.any_done;
                    ctx.any_done |= done_before;
                }
                // Set after the offered instruction ran, so a "you may" inside it doesn't
                // stand in for this one (`Condition::PrevChosen`).
                ctx.prev_chosen = yes;
                crate::once_each_turn::performed(self, ctx, offer, taken);
            }
            Effect::PayOptional {
                who,
                cost,
                then,
                otherwise,
            } => {
                let paid = self.offer_payment(who, cost, then, otherwise, ctx);
                if paid {
                    self.exec(then, ctx);
                } else {
                    self.exec(otherwise, ctx);
                }
                ctx.set_done(paid, false);
            }
            Effect::ForEach { sel, var, effect } => {
                let mut items = self.resolve_sel(sel, ctx);
                // "For each Aura and Equipment attached to ~" (Stangg, Echo Warrior) once ~
                // has left the battlefield: what was attached to it as it last existed there
                // (CR 608.2h), an Aura that has gone to the graveyard since included.
                if let Sel::All(f) = sel {
                    for a in self.left_attachments_matching(f, ctx) {
                        if !items.contains(&Entity::Object(a)) {
                            items.push(Entity::Object(a));
                        }
                    }
                }
                let stack_before = self.stack.len();
                // "For each of those creatures, copy that spell" (Feather, Radiant
                // Arbiter): one copy event, so the copies an effect adds (Twinning Staff)
                // are made once for it, not for each creature (`copy::begin_copy_event`);
                // and the copies are put on the stack at once, in the order their
                // controller chooses (CR 405.3), all of them together, which the copy
                // instruction leaves to this.
                let copies_together = matches!(**effect, Effect::CopySpellRetargeted { .. });
                let marker = crate::copy::ORDERED_BY_ENCLOSING;
                let outer = copies_together.then(|| ctx.vars.insert(marker, vec![]));
                let event = copies_together && crate::copy::begin_copy_event(self);
                // CR 608.2f: an action on several objects happens to all of them at once.
                crate::simultaneous::for_each_object(self, items, *var, effect, ctx);
                crate::copy::end_copy_event(self, event);
                if let Some(outer) = outer {
                    match outer {
                        Some(v) => {
                            ctx.vars.insert(marker, v);
                        }
                        None => {
                            ctx.vars.remove(&marker);
                        }
                    }
                    let copies: Vec<ObjectId> = self.stack[stack_before.min(self.stack.len())..]
                        .iter()
                        .copied()
                        .filter(|c| {
                            self.obj(*c).kind == ObjKind::SpellCopy
                                && self.obj(*c).controller == ctx.controller
                        })
                        .collect();
                    crate::copy::order_copies(self, ctx.controller, &copies);
                }
            }
            Effect::ForEachPlayer { who, effect } => {
                let players = self.eval_players(who, ctx);
                // CR 101.4, 608.2e–f: what several players do at the same time.
                crate::simultaneous::for_each_player(self, players, effect, ctx);
            }
            Effect::InTurnOrder {
                first,
                who,
                effect,
                direction,
            } => crate::turn_order_choices::run(self, *first, *direction, who, effect, ctx),
            Effect::ChooseForEachPlayer {
                first,
                who,
                chooser,
                filter,
                act,
                done,
                each,
            } => crate::turn_order_choices::choose_for_each_player(
                self, *first, who, chooser, filter, act, *done, each, ctx,
            ),
            Effect::AddToPlayerTally { var, who, value } => {
                let n = self.eval_value(value, ctx);
                for p in self.eval_players(who, ctx) {
                    ctx.add_tally(*var, p, n);
                }
            }
            Effect::AsPlayer { who, effect } => {
                if let Some(p) = self.eval_player(who, ctx) {
                    let saved = ctx.controller;
                    let saved_resolving = ctx.resolving_controller;
                    ctx.resolving_controller.get_or_insert(saved);
                    ctx.controller = p;
                    self.exec(effect, ctx);
                    ctx.controller = saved;
                    ctx.resolving_controller = saved_resolving;
                }
            }
            Effect::OneMove(inner) => crate::one_move::run(self, inner, ctx),
            Effect::Repeat { times, effect } => {
                let n = self.eval_value(times, ctx).max(0);
                // "For each opponent, you create a ... token": one creation (one instruction,
                // one event; `for_each_events`).
                if let Some(once) = crate::for_each_events::repeat_as_one(effect, n)
                    .or_else(|| crate::for_each_events::each_action_once(times, effect, n))
                {
                    self.exec(&once, ctx);
                } else {
                    for _ in 0..n {
                        self.exec(effect, ctx);
                    }
                }
            }
            Effect::RepeatProcess { body } => crate::repeat_process::run(self, body, ctx),
            Effect::RepeatThisProcess => crate::repeat_process::request(ctx),
            Effect::ChooseOne { who, options } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                // A mana ability that chooses what to add ("Add {W}{W}, {W}{U}, or {U}{U}")
                // activated for a pending payment (CR 601.2g, 605.3a): the option that
                // makes the mana the payment planned is chosen for the player.
                let hinted = self.mana_hint.clone().and_then(|hint| {
                    crate::mana_abilities::option_making(self, options, &hint, ctx)
                });
                let i = match hinted {
                    Some(i) => i,
                    None => {
                        // Not an impossible option while another can be done (CR 608.2d).
                        let ok = crate::impossible_options::choosable(self, options, ctx);
                        let labels = ok.iter().map(|i| options[*i].0.clone()).collect();
                        let k = crate::prompts::ask_option_of(self, p, options, labels, ctx);
                        ok.get(k).copied().unwrap_or(usize::MAX)
                    }
                };
                if let Some((_, eff)) = options.get(i) {
                    self.exec(eff, ctx);
                }
            }
            _ => self.exec_instruction(e, ctx),
        }
    }

    /// Performs an instruction that isn't made up of others in one of the ways
    /// [`Game::exec_effect`] performs itself. Apart from it because this function's stack frame
    /// has room for the locals of every instruction (over 100 KB in a dev build), which
    /// instructions nested in one another needn't each take.
    #[inline(never)]
    fn exec_instruction(&mut self, e: &Effect, ctx: &mut Ctx) {
        match e {
            // `exec_effect`'s.
            Effect::Noop
            | Effect::ResolvesDespiteIllegalTargets
            | Effect::Seq(_)
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::PayOptional { .. }
            | Effect::ForEach { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::InTurnOrder { .. }
            | Effect::ChooseForEachPlayer { .. }
            | Effect::AddToPlayerTally { .. }
            | Effect::AsPlayer { .. }
            | Effect::OneMove(_)
            | Effect::Repeat { .. }
            | Effect::RepeatProcess { .. }
            | Effect::RepeatThisProcess
            | Effect::ChooseOne { .. } => {}
            Effect::Store { var, sel } => {
                // Cards chosen only to be revealed don't change zones: a card entering the
                // battlefield at the same time as the permanent whose "as enters" effect
                // asks for them can be chosen (CR 614.13a excludes only objects that would
                // change zones; Arsenal Thresher's and Game Trail's rulings). Amplify says
                // otherwise for its own reveal (CR 702.38a, `kw/amplify.rs`).
                let entering = if *var == crate::kw::reveal_from_hand::REVEALED {
                    Some((
                        std::mem::take(&mut self.entering),
                        std::mem::take(&mut self.zones.leaving_together),
                    ))
                } else {
                    None
                };
                let narrowed = crate::kw::each_player_collect::narrow_pick(self, *var, sel, ctx);
                let mut v = self.resolve_sel(narrowed.as_ref().unwrap_or(sel), ctx);
                if let Some((e, l)) = entering {
                    self.entering = e;
                    self.zones.leaving_together = l;
                }
                // "~" after its cost moved it (CR 400.7j).
                if matches!(sel, Sel::This) {
                    v = self.found_after_moves(v, ctx);
                }
                ctx.vars.insert(*var, v);
            }
            Effect::StoreValue { var, value } => {
                // A value about one object picked from several has the controller choose
                // it now, as the effect resolves (CR 608.2d; "where X is ...").
                crate::chosen_object_value::choose(self, value, ctx);
                let n = self.eval_value(value, ctx);
                ctx.nums.insert(*var, n);
            }
            Effect::Note { value } => {
                let n = self.eval_value(value, ctx) as i32;
                if let Some(src) = ctx.source {
                    self.objects[src.0 as usize]
                        .linked_choices
                        .entry(ctx.link)
                        .or_default()
                        .number = Some(n);
                }
                crate::choices::own_choice(ctx, |then| then.number = Some(n));
            }
            Effect::PayAnyNumberOfTimes { cost } => crate::pay_times::run(self, cost, ctx),
            Effect::NoteManaSpent { amount } => crate::noted_mana::note(self, *amount, ctx),
            Effect::SetX { value } => {
                // A value about one object picked from several has the controller choose
                // it now, as the effect resolves (CR 608.2d).
                crate::chosen_object_value::choose(self, value, ctx);
                ctx.x = self.eval_value(value, ctx) as i32;
                ctx.x_defined = true;
            }

            // --- Objects -------------------------------------------------------
            Effect::Destroy { what, no_regen } => {
                // A permanent chosen as it's destroyed must be one that can be (CR 702.12b).
                let what = crate::impossible_options::destroyable_choice(what);
                // What has left the battlefield isn't destroyed (CR 400.7), nor what it
                // became.
                let objs = self.resolve_objects(&what, ctx);
                let objs = self.all_present(objs);
                let barred: Vec<ObjectId> = match ctx.vars.remove(&vars::NOT_REGENERATED) {
                    Some(some) => some.iter().filter_map(|e| e.object()).collect(),
                    None if *no_regen => objs.clone(),
                    None => vec![],
                };
                let res = self.destroy_all_barring(
                    objs.clone(),
                    crate::event_causes::Cause::of(ctx),
                    &barred,
                );
                ctx.prev_affected = res.iter().map(|o| Entity::Object(*o)).collect();
                // "The creatures you controlled that were destroyed this way": the
                // destroyed permanents as they last existed on the battlefield.
                let lki = res
                    .iter()
                    .filter_map(|o| self.obj(*o).prev)
                    .map(Entity::Object);
                ctx.set_var(crate::kw::value_results::DESTROYED, lki.collect());
                let found = crate::merge::found_moved(self, res, ctx);
                ctx.set_var(vars::IT, found.into_iter().map(Entity::Object).collect());
            }
            Effect::Exile {
                what,
                face_down,
                link,
            } => {
                // As for moving it: what an earlier part of the effect or the cost moved
                // (CR 400.7j).
                let objs: Vec<ObjectId> = self
                    .resolve_objects(what, ctx)
                    .into_iter()
                    .flat_map(|o| self.found_to_move(what, o, ctx))
                    .collect();
                let prev_link = self.current_link;
                self.current_link = ctx.link;
                // "... can't cause you to sacrifice or exile [permanents]" (CR 701.21).
                let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
                let moves: Vec<MoveEv> = objs
                    .iter()
                    .filter(|o| self.is_live(**o))
                    .filter(|o| {
                        cause.as_ref().is_none_or(|c| {
                            !crate::rule_statics::sacrifice_causes::forbidden(self, **o, c, true)
                        })
                    })
                    .map(|o| MoveEv {
                        obj: *o,
                        to: Zone::Exile,
                        pos: LibraryPosition::Top,
                        cause: MoveCause::Exile,
                        by: Some(ctx.controller),
                        etb: EtbInfo {
                            face_down: if *face_down {
                                Some(KeywordKind::Morph)
                            } else {
                                None
                            },
                            ..Default::default()
                        },
                        // CR 607.2a: cards an ability exiles are exiled with its source,
                        // for the abilities linked to it.
                        source: ctx.source,
                    })
                    .collect();
                let _ = link;
                let res: Vec<ObjectId> = self.move_objects(moves).into_iter().flatten().collect();
                // CR 713.8c, 731.3c: a melded or merged permanent became several cards.
                let res = crate::merge::found_moved(self, res, ctx);
                // "Look at the top two cards of target opponent's library and exile those
                // cards face down": the player who looked at them may go on looking at them
                // (CR 406.3).
                if *face_down {
                    let looked = ctx.vars.get(&vars::DUG).cloned().unwrap_or_default();
                    let seen: Vec<ObjectId> = res
                        .iter()
                        .copied()
                        .filter(|n| {
                            self.obj(*n)
                                .prev
                                .is_some_and(|p| looked.contains(&Entity::Object(p)))
                        })
                        .collect();
                    crate::zones::looked_then_exiled(self, ctx.controller, &seen);
                }
                self.current_link = prev_link;
                crate::zones::note_source_moved(ctx, what, &res);
                ctx.prev_affected = res.iter().map(|o| Entity::Object(*o)).collect();
                // "Exile a creature card from your graveyard. If you do, ...": whether
                // anything was exiled (as for moving it, CR 608.2c).
                ctx.prev_happened = !res.is_empty();
                // "Exile the top N cards of your library. ... from among them"
                // (`dig_steps.rs`).
                if matches!(what, Sel::TopOfLibrary(..)) {
                    crate::dig_steps::set_dug(
                        ctx,
                        res.iter().map(|o| Entity::Object(*o)).collect(),
                    );
                }
                ctx.set_var(vars::IT, res.into_iter().map(Entity::Object).collect());
            }
            Effect::Sacrifice { who, filter, count } => {
                let players = self.eval_players(who, ctx);
                let n = self.eval_value(count, ctx).max(0) as u32;
                let mut all = Vec::new();
                // CR 101.4 / 608.2e: choices in APNAP order, then performed simultaneously.
                let mut chosen: Vec<(PlayerId, ObjectId)> = Vec::new();
                let round = self.apnap_choices.len();
                let requests = players.into_iter().map(|p| (p, ())).collect();
                let rctx: &Ctx = ctx;
                // What makes them sacrifice (CR 701.21; see `rule_statics::sacrifice_causes`).
                let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
                self.apnap_round(requests, |g, p, ()| {
                    let mut pctx = rctx.clone();
                    pctx.iter_player = Some(p);
                    let cands: Vec<ObjectId> = g
                        .objects_matching(filter, &pctx)
                        .into_iter()
                        .filter(|o| {
                            g.obj(*o).controller == p && !g.sacrifice_forbidden(*o, cause.as_ref())
                        })
                        // CR 614.13a: as a permanent enters (Lotus Vale), nothing entering or
                        // leaving a zone at the same time.
                        .filter(|o| !crate::zones::changing_zones_with_entering(g, *o))
                        .collect();
                    let k = n.min(cands.len() as u32);
                    let pick = g.ask_objects(
                        p,
                        rctx.source,
                        "Choose permanents to sacrifice",
                        cands,
                        k,
                        k,
                    );
                    g.record_apnap_choice(p, pick.clone());
                    for o in pick {
                        chosen.push((p, o));
                    }
                    vec![]
                });
                let sac: Vec<(ObjectId, PlayerId)> = chosen.iter().map(|(p, o)| (*o, *p)).collect();
                let mut sacrificed = Vec::new();
                for (old, new) in self.sacrifice_simultaneously(&sac) {
                    all.push(new);
                    sacrificed.push(Entity::Object(old));
                }
                self.end_apnap_choices(round);
                for (_, o) in chosen {
                    ctx.prev_affected.push(Entity::Object(o));
                }
                ctx.set_prev_value(all.len() as i64);
                ctx.prev_happened = !all.is_empty();
                let found = crate::merge::found_moved(self, all, ctx);
                ctx.set_var(vars::IT, found.into_iter().map(Entity::Object).collect());
                // "The sacrificed creature" (its last known information).
                if !sacrificed.is_empty() {
                    ctx.set_var(vars::SACRIFICED, sacrificed);
                }
            }
            Effect::SacrificeObjects { what } => {
                // "Sacrifice ~": the ability's controller sacrifices its source, which they
                // can't do if another player controls it now (CR 701.21a). The same for
                // "sacrifice Spare Dagger" in an ability it grants (`granted_by`).
                // A delayed ability's "sacrifice ~" checks it explicitly, as its source is
                // a captured variable there (`triggers_delayed::guard_own_sacrifices`).
                let own_source =
                    matches!(what, Sel::This) || crate::granted_by::is_bound_granter(what);
                let objs = self.resolve_objects(what, ctx);
                let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
                // Sacrificed at the same time (CR 101.4).
                let what: Vec<(ObjectId, PlayerId)> = objs
                    .into_iter()
                    .filter(|o| self.is_live(*o))
                    .filter(|o| !self.sacrifice_forbidden(*o, cause.as_ref()))
                    .filter(|o| !own_source || self.obj(*o).controller == ctx.controller)
                    .map(|o| (o, self.obj(o).controller))
                    .collect();
                let mut res = Vec::new();
                let mut sacrificed = Vec::new();
                for (old, new) in self.sacrifice_simultaneously(&what) {
                    res.push(new);
                    sacrificed.push(Entity::Object(old));
                }
                ctx.prev_happened = !res.is_empty();
                let found = crate::merge::found_moved(self, res, ctx);
                ctx.set_var(vars::IT, found.into_iter().map(Entity::Object).collect());
                if !sacrificed.is_empty() {
                    ctx.set_var(vars::SACRIFICED, sacrificed);
                }
            }
            Effect::Move { what, to } => {
                let what = &crate::attach::only_enterable(self, what, to, ctx);
                let mut objs: Vec<ObjectId> = self
                    .resolve_objects(what, ctx)
                    .into_iter()
                    .flat_map(|o| self.found_to_move(what, o, ctx))
                    .collect();
                // What's on the battlefield already can't be put onto it (CR 101.3): it stays
                // the same object (only exile and the command zone make a new one of an object
                // put into the zone it's in, CR 400.8, 400.10). "Return enchanted creature card
                // to the battlefield" a second time (Animate Dead with Yarok).
                if to.zone == ZoneKind::Battlefield {
                    objs.retain(|o| self.obj(*o).zone != Zone::Battlefield);
                }
                // Cards put in a position of the library they're in are rearranged there,
                // not moved (CR 400.7, 701.20d: `library::rearranged`). (Shuffled into it:
                // see `move_objects`.)
                let (stayed, objs) = if matches!(to.position, LibraryPosition::Shuffled) {
                    (Vec::new(), objs)
                } else {
                    // Arranged by the player the text names, or else their owner (CR 401.4).
                    let by = to
                        .arranged_by
                        .as_ref()
                        .and_then(|r| self.eval_player(r, ctx));
                    crate::dig_steps::rearrange_in_libraries(self, objs, to, by)
                };
                // Put somewhere: not among "the rest" of the cards looked at
                // (`DigStep::Rest`), though they stay in the library.
                crate::dig_steps::note_taken(ctx, &stayed);
                let mut moves = self.destination_moves(objs, to, ctx);
                self.put_by_chooser(what, to, ctx, &mut moves);
                let (moved, started) = self.move_objects_started(moves);
                let mut res: Vec<ObjectId> = moved.into_iter().flatten().collect();
                res.extend(stayed);
                crate::zones::note_source_moved(ctx, what, &res);
                // CR 713.8c, 731.3c: a melded or merged permanent became several cards.
                let mut res = crate::merge::found_moved(self, res, ctx);
                if to.zone == ZoneKind::Battlefield && !crate::one_move::note_entering(self, &res) {
                    // A card put somewhere else instead (Containment Priest, CR 614.6)
                    // didn't enter: "it" refers only to what's on the battlefield.
                    res.retain(|o| self.obj(*o).zone == Zone::Battlefield);
                    self.link_to_creator(ctx, &res);
                }
                let to_hidden = matches!(to.zone, ZoneKind::Hand | ZoneKind::Library);
                crate::zones::note_moved_to_hidden(self, ctx, &res, to_hidden);
                ctx.prev_affected = res.iter().map(|o| Entity::Object(*o)).collect();
                // "... return it to the battlefield. If you do, ...": whether it began to
                // move (it may not, CR 400.7, 712.11a), even if a replacement effect then
                // put it somewhere else (CR 118.12). "When you do" and "this way" ask whether
                // it got there (CR 603.12, 614.6): not a commander put into the command
                // zone instead of its owner's hand (CR 903.9b).
                let event = crate::one_move::got_there(self, &res, to.zone);
                ctx.set_done(event, !res.is_empty() || started.contains(&true));
                ctx.set_var(vars::IT, res.into_iter().map(Entity::Object).collect());
            }
            Effect::Tap { what } => {
                let mut tapped = Vec::new();
                // The player performing the instruction taps them (CR 701.26a): the
                // controller of the spell or ability, or the player it has do it ("that
                // player taps an untapped creature they control"; Solitary Sanctuary's
                // rulings). "That player taps an untapped artifact, creature, or land they
                // control" (Tangle Wire) chooses and taps as that player: the chooser
                // performs it (Sharae of Numbing Depths's ruling). A `Tap` of another
                // player's `Choose` is compiled only from "[that player] taps ..."
                // (`followups_4::taps_untapped`); "tap ... of [a player]'s choice" would
                // need its own form.
                let by = match what {
                    Sel::Choose { chooser, .. } if !matches!(chooser, PlayerRef::You) => {
                        self.eval_player(chooser, ctx).or(Some(ctx.controller))
                    }
                    _ => Some(ctx.controller),
                };
                // A permanent chosen as it's tapped must be one that can be (CR 701.26a).
                let what = crate::impossible_options::turnable_choice(self, what, true, ctx);
                // What has left the battlefield isn't tapped (CR 400.7).
                let objs = self.resolve_objects(&what, ctx);
                for o in self.all_present(objs) {
                    if self.tap_with(o, false, by, false) {
                        tapped.push(Entity::Object(o));
                    }
                }
                // "Tap any number of ... When you do, ...": whether anything was tapped.
                ctx.prev_happened = !tapped.is_empty();
                ctx.set_var(vars::TAPPED, tapped);
            }
            Effect::Untap { what } => {
                // A permanent chosen as it's untapped must be one that can be (CR 701.26b).
                let what = crate::impossible_options::turnable_choice(self, what, false, ctx);
                let objs = self.resolve_objects(&what, ctx);
                for o in self.all_present(objs) {
                    self.untap(o);
                }
            }
            Effect::DealDamage { source, amount, to } => {
                let (srcs, evs) = self.damage_events(source, amount, to, ctx);
                self.deal_and_record(&srcs, evs, ctx);
            }
            Effect::DealDamageExcess {
                source,
                amount,
                to,
                excess_to,
            } => {
                // CR 120.4a: the excess is split off before replacement and prevention
                // effects apply to the damage.
                let src = self.damage_source(source, ctx);
                let n = self.eval_value(amount, ctx).max(0) as u32;
                let recipients = self.resolve_sel(to, ctx);
                let other = self.resolve_sel(excess_to, ctx).into_iter().next();
                if let Some(src) = src {
                    let mut evs = Vec::new();
                    let mut excess_total = 0;
                    for r in recipients {
                        let (main, excess) = crate::excess_damage::split_excess(self, src, r, n);
                        evs.push((src, r, main));
                        if let (Some(o), true) = (other, excess > 0) {
                            evs.push((src, o, excess));
                        }
                        excess_total += excess;
                    }
                    self.deal_damage_batch(evs, false);
                    ctx.set_prev_value(excess_total as i64);
                }
            }
            Effect::DealDividedDamage { source, slot } => {
                if let Some(src) = self.damage_source(source, ctx) {
                    let targets = ctx.targets.get(*slot as usize).cloned().unwrap_or_default();
                    let div = ctx.divided.get(*slot as usize).cloned().unwrap_or_default();
                    // Divisions are kept aligned with the targets that are still legal
                    // (CR 608.2b; see `recheck_targets`).
                    let evs: Vec<(ObjectId, Entity, u32)> = targets
                        .iter()
                        .enumerate()
                        .map(|(i, t)| (src, *t, div.get(i).copied().unwrap_or(0)))
                        .collect();
                    let before = self.events.len();
                    self.deal_damage_batch(evs, false);
                    self.record_damaged(&[src], before, ctx);
                }
            }
            Effect::Fight { a, b } => {
                // CR 701.14. A phased-out creature is treated as though it's not on the
                // battlefield (CR 702.26d): it doesn't fight (701.14b).
                let fighters = |g: &mut Game, s: &Sel, ctx: &mut Ctx| -> Vec<ObjectId> {
                    let v = g.resolve_objects(s, ctx);
                    v.into_iter()
                        .filter(|o| {
                            g.is_live(*o)
                                && g.obj(*o).is_creature()
                                && !crate::kw::phasing::is_phased_out(g, *o)
                        })
                        .collect()
                };
                let (a, b) = match (a, b) {
                    // "Choose two target creatures ... Those creatures fight each other."
                    // (one instance of the word "target"): the two fight each other; if
                    // either is an illegal target, no damage is dealt (CR 701.14b).
                    (Sel::Target(x), Sel::Target(y)) if x == y => {
                        match fighters(self, a, ctx).as_slice() {
                            [a, b] => (Some(*a), Some(*b)),
                            _ => (None, None),
                        }
                    }
                    _ => (
                        fighters(self, a, ctx).first().copied(),
                        fighters(self, b, ctx).first().copied(),
                    ),
                };
                if let (Some(a), Some(b)) = (a, b) {
                    let pa = self.obj(a).power().max(0) as u32;
                    let pb = self.obj(b).power().max(0) as u32;
                    let before = self.events.len();
                    if a == b {
                        // CR 701.14c: a creature that fights itself deals damage to itself
                        // equal to twice its power.
                        self.deal_damage_batch(vec![(a, Entity::Object(a), 2 * pa)], false);
                    } else {
                        self.deal_damage_batch(
                            vec![(a, Entity::Object(b), pa), (b, Entity::Object(a), pb)],
                            false,
                        );
                    }
                    // "When excess damage is dealt to the creature an opponent controls this
                    // way" (CR 120.10): the excess damage the second creature was dealt.
                    let excess_to_b: i64 = self.events[before.min(self.events.len())..]
                        .iter()
                        .map(|e| match e {
                            Event::ExcessDamage { obj, amount, .. } if *obj == b => *amount as i64,
                            _ => 0,
                        })
                        .sum();
                    ctx.nums
                        .insert(crate::excess_damage::FIGHT_EXCESS_TO_SECOND, excess_to_b);
                    // "Whenever a creature you control fights" (each creature that fought).
                    let mut fought = vec![a, b];
                    fought.dedup();
                    self.emit_fought(&fought);
                    crate::procedures::note_fought(ctx, fought);
                }
            }
            Effect::AddCounters { .. } => {
                crate::for_each_events::put_counters(self, std::slice::from_ref(e), ctx);
            }
            Effect::RemoveCounters { what, kind, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                let mut total = 0;
                // Counters can't be removed from an object that has left its zone, nor
                // from its last known information (CR 400.7).
                let what = &*crate::counter_rules::removable_choice(self, what, kind.as_ref(), 1);
                let targets = self.resolve_sel(what, ctx);
                for t in self.all_present_entities(targets) {
                    match kind {
                        Some(kind) => {
                            total += self.remove_counters_by(t, kind, k, Some(ctx.controller))
                        }
                        // N counters of the kinds the controller chooses.
                        None => {
                            total += crate::counter_rules::remove_chosen_counters(
                                self,
                                t,
                                None,
                                k,
                                ctx.controller,
                                ctx.source,
                            )
                        }
                    }
                }
                ctx.set_prev_value(total as i64);
                // "Remove a counter from it. If you do, …" (CR 608.2c).
                ctx.prev_happened = total > 0;
            }
            Effect::ForEachCounterKind { from, then } => {
                // "For each kind of counter on target permanent or player, give that permanent
                // or player another counter of that kind": one instruction, one event for
                // every kind, as proliferating is (interpretation
                // `counters-of-several-kinds-put-at-once`).
                self.end_event_batch();
                self.batch_hold += 1;
                for e in crate::counter_rules::for_each_counter_kind(self, from, then, ctx) {
                    self.exec(&e, ctx);
                }
                self.batch_hold -= 1;
                // What replacement effects left for after the event (CR 615.5).
                self.run_post_replacement_effects();
            }
            Effect::ChooseCounterKind { from, then } => {
                if let Some(e) =
                    crate::counter_rules::with_chosen_counter_kind(self, from, then, ctx)
                {
                    self.exec(&e, ctx);
                }
            }
            Effect::RemoveCountersUpTo { what, kind, max } => {
                let max = max.as_ref().map(|v| self.eval_value(v, ctx).max(0) as u32);
                let mut total = 0;
                let from = self.resolve_sel(what, ctx);
                let present = from.iter().any(|t| self.present_entity(*t).is_some());
                for t in from {
                    total += crate::counter_rules::remove_up_to_counters(
                        self,
                        t,
                        kind.as_ref(),
                        max,
                        ctx.controller,
                        ctx.source,
                    );
                }
                ctx.set_prev_value(total as i64);
                // "You may remove any number of counters. If you do, ...": choosing zero is
                // doing it (register `if-you-do-any-number-removed`).
                ctx.prev_happened = present;
            }
            Effect::MoveCounters { from, to, kind, n } => {
                let from = self.resolve_objects(from, ctx).into_iter().next();
                let to = self.resolve_sel(to, ctx).into_iter().next();
                let mut total = 0;
                if let (Some(from), Some(to)) = (from, to) {
                    let present: Vec<CounterKind> =
                        self.obj(from).counters.keys().cloned().collect();
                    let kinds: Vec<CounterKind> = match (kind, n) {
                        (Some(k), _) => vec![k.clone()],
                        // "Move all counters": each kind.
                        (None, None) => present,
                        // "Move a counter": of a kind the player chooses, among those that can
                        // be moved there (CR 122.5, 608.2d).
                        (None, Some(_)) => {
                            let mut able = present;
                            able.retain(|k| {
                                crate::counter_rules::can_move_counter(self, from, to, k)
                            });
                            let labels = able.iter().map(|k| k.to_string()).collect();
                            let i = self.ask_option(
                                ctx.controller,
                                ctx.source,
                                "Choose a kind of counter",
                                labels,
                            );
                            able.get(i).cloned().into_iter().collect()
                        }
                    };
                    for k in kinds {
                        let count = match n {
                            Some(v) => self.eval_value(v, ctx).max(0) as u32,
                            None => self.obj(from).counter(&k),
                        };
                        total += crate::counter_rules::move_counters_by(
                            self, from, to, &k, count, ctx.source,
                        );
                    }
                }
                ctx.set_prev_value(total as i64);
            }
            Effect::CountersFromAmong {
                from,
                to,
                kind,
                min,
                max,
                each_missing_kind,
            } => {
                let n = crate::kw::counter_groups::counters_from_among(
                    self,
                    from,
                    to.as_ref(),
                    kind.as_ref(),
                    min,
                    max.as_ref(),
                    *each_missing_kind,
                    ctx,
                );
                ctx.set_prev_value(n as i64);
                // ("Any number": zero can be chosen, as for `RemoveCountersUpTo`.)
                ctx.prev_happened = n > 0 || matches!(min, Value::Const(0));
            }
            Effect::DistributeCounters {
                n,
                kind,
                among,
                min_objects,
                max_objects,
                up_to,
            } => {
                let n = crate::kw::counter_groups::distribute(
                    self,
                    n,
                    kind,
                    among,
                    *min_objects,
                    *max_objects,
                    *up_to,
                    ctx,
                );
                ctx.set_prev_value(n as i64);
                ctx.prev_happened = n > 0;
            }
            Effect::PutEventCounters { to, one_each } => {
                let n = crate::kw::counter_groups::put_event_counters(self, to, *one_each, ctx);
                ctx.set_prev_value(n as i64);
                ctx.prev_happened = n > 0;
            }
            Effect::PutCountersOf { from, to, kind } => {
                // "Its counters": the counters the object had as it last existed (CR 122.8),
                // not the new object it became.
                let from = self
                    .eval_sel(from, ctx)
                    .into_iter()
                    .find_map(|e| e.object());
                let mut total = 0;
                if let Some(from) = from {
                    // Nothing is put on an object that has left (CR 400.7): "double the
                    // number of +1/+1 counters on that creature" once it died (Sword of
                    // Hours).
                    let to = self.resolve_sel(to, ctx);
                    for t in self.all_present_entities(to) {
                        total += crate::counter_rules::put_counters_of(
                            self,
                            from,
                            t,
                            kind.as_deref(),
                            ctx.source,
                        );
                    }
                }
                ctx.set_prev_value(total as i64);
            }
            // (Apart: what these build would take room on the stack for every instruction
            // performed within another, in builds that aren't optimized.)
            Effect::Modify { .. }
            | Effect::AddRestriction { .. }
            | Effect::AddPlayerEffect { .. }
            | Effect::AddReplacement { .. }
            | Effect::EnterCopyExtra { .. }
            | Effect::PreventDamage { .. }
            | Effect::PreventDividedDamage { .. } => self.create_effect(e, ctx),
            Effect::GainControl {
                what,
                who,
                duration,
            } => crate::control_change::gain_control(self, what, who, duration, ctx),
            Effect::ExchangeControl { a, b } => crate::control_change::exchange(self, a, b, ctx),
            Effect::CreateToken {
                spec,
                count,
                controller,
                tapped,
                attacking,
            } => {
                let n = crate::token_limit::amount_created(self, count, ctx);
                let players = self.eval_players(controller, ctx);
                let one_controller = players.len() == 1;
                let creates = !players.is_empty();
                let mut created = Vec::new();
                let specified = crate::tokens::token_characteristics_in(self, spec, ctx);
                let tc = TokenCreate {
                    chars: specified.clone(),
                    card: crate::tokens::predefined_card(spec),
                    tapped: *tapped,
                    attacking: None,
                    copy_of: None,
                    copy_exceptions: vec![],
                };
                match players.as_slice() {
                    [] => {}
                    [p] => {
                        created = self.create_tokens_maybe_attacking(*p, tc, n, *attacking, ctx);
                    }
                    // "Each player creates a 1/1 green Plant creature token" (Grismold, the
                    // Dreadsower): at the same time (CR 101.4).
                    several => {
                        let options = self.token_attack_targets(*attacking, ctx);
                        let together = (several.iter())
                            .map(|p| {
                                let mut tc = tc.clone();
                                tc.attacking = options.first().copied();
                                (*p, tc, n, ctx.source)
                            })
                            .collect();
                        created = self.create_tokens_together_attacking(together, options);
                    }
                }
                self.link_to_creator(ctx, &created);
                ctx.set_prev_value(created.len() as i64);
                // "Create a ... token. When you do, ...": whether one was created — one of
                // the tokens the instruction specifies: tokens a replacement effect creates
                // instead (Divine Visitation's Angels) aren't (Ajani, Nacatl Avenger
                // ruling). Twice as many (Doubling Season) is creating them twice, so the
                // reflexive ability triggers twice (CR 603.12a, the same ruling).
                let (any, times) = crate::tokens::times_created(self, &created, &[&specified], n);
                // "If you do" asks only whether the player created tokens at all, whatever a
                // replacement effect made of them (CR 118.12; Turntimber Ranger).
                ctx.set_done(any, n > 0 && creates);
                ctx.reflexive_times = times.filter(|_| one_controller);
                ctx.set_var(
                    vars::CREATED,
                    created.into_iter().map(Entity::Object).collect(),
                );
            }
            Effect::CreateTokenWithPT {
                spec,
                power,
                toughness,
                count,
                controller,
                tapped,
                attacking,
            } => {
                // CR 107.3c: the numbers are determined as the tokens are created.
                let mut spec = spec.clone();
                spec.power = Some(self.eval_value(power, ctx) as i32);
                spec.toughness = Some(self.eval_value(toughness, ctx) as i32);
                let create = Effect::CreateToken {
                    spec,
                    count: count.clone(),
                    controller: controller.clone(),
                    tapped: *tapped,
                    attacking: *attacking,
                };
                self.exec(&create, ctx);
            }
            Effect::CreateTokenAttached {
                spec,
                count,
                controller,
                to,
            } => {
                let n = crate::token_limit::amount_created(self, count, ctx);
                // What they enter attached to: each of the objects "it" is (a melded
                // permanent returned as two cards, Not Dead After All's ruling); `None` if
                // it's undefined (CR 303.4i).
                let mut attach: Vec<Option<Entity>> =
                    self.resolve_sel(to, ctx).into_iter().map(Some).collect();
                if attach.is_empty() {
                    attach.push(None);
                }
                let players = self.eval_players(controller, ctx);
                let specified = crate::tokens::token_characteristics_in(self, spec, ctx);
                let asked_for = n.saturating_mul((players.len() * attach.len()) as u32);
                let mut created = Vec::new();
                for p in players {
                    for a in &attach {
                        let tc = TokenCreate {
                            chars: specified.clone(),
                            card: crate::tokens::predefined_card(spec),
                            tapped: false,
                            attacking: None,
                            copy_of: None,
                            copy_exceptions: vec![],
                        };
                        created.extend(self.create_tokens_attached(p, tc, n, ctx.source, *a));
                    }
                }
                self.link_to_creator(ctx, &created);
                ctx.set_prev_value(created.len() as i64);
                // "Create a ... token. When you do, ...": whether one was created, and how many
                // times (as `Effect::CreateToken`).
                ctx.prev_happened = !created.is_empty();
                ctx.reflexive_times =
                    crate::tokens::times_created(self, &created, &[&specified], asked_for).1;
                // "Create a Monster Role token attached to target creature you control.
                // When you do, that creature fights ..." (Curse of the Werefox): "it" /
                // "that creature" is what the tokens were created attached to.
                let hosts: Vec<Entity> = attach.into_iter().flatten().collect();
                if !hosts.is_empty() {
                    ctx.set_var(vars::IT, hosts);
                }
                ctx.set_var(
                    vars::CREATED,
                    created.into_iter().map(Entity::Object).collect(),
                );
            }
            Effect::CreateTokenCopy {
                of,
                count,
                controller,
                tapped,
                attacking,
                mods,
            } => {
                let n = crate::token_limit::amount_created(self, count, ctx);
                let sources = crate::copy_rules::token_copy_sources(self, of, ctx);
                let players = self.eval_players(controller, ctx);
                let fixed = self.fix_mods(&crate::granted_captures::confine_to_created(mods), ctx);
                // What each attacks is chosen as it's created (CR 508.4).
                let options = self.token_attack_targets(*attacking, ctx);
                let mut together = Vec::new();
                for p in players {
                    for s in &sources {
                        let tc = TokenCreate {
                            chars: self.obj(*s).copiable.clone(),
                            card: self.obj(*s).card.clone(),
                            tapped: *tapped,
                            attacking: options.first().copied(),
                            copy_of: Some(*s),
                            copy_exceptions: fixed.clone(),
                        };
                        together.push((p, tc, n, ctx.source));
                    }
                }
                // "For each creature target player controls, create a token that's a copy
                // of that creature" (Clone Legion; Mirror-Style Master, tapped and attacking):
                // the tokens all enter at the same time (CR 608.2f, 614.12), so none of them
                // sees another enter.
                let mut created = Vec::new();
                if !together.is_empty() {
                    created = self.create_tokens_together_attacking(together, options);
                }
                // "tokens created with ~" (CR 607.1d), as for other created tokens.
                self.link_to_creator(ctx, &created);
                // "the exiled card" of an ability the exceptions gave them.
                crate::granted_captures::keep_created_exiled(self, ctx, &created);
                ctx.set_var(
                    vars::CREATED,
                    created.into_iter().map(Entity::Object).collect(),
                );
            }
            Effect::CounterSpell { what } => {
                let mut countered = Vec::new();
                let mut moved = Vec::new();
                for o in self.resolve_objects(what, ctx) {
                    if self.counter_by(o, crate::event_causes::Cause::of(ctx)) {
                        // "Each spell and ability countered this way": all of them, as
                        // they last existed on the stack, wherever they went.
                        countered.push(Entity::Object(o));
                        // CR 400.7j: other parts of the effect can find the countered card
                        // in the public zone it moved to ("exile it instead ... You may
                        // cast that card ...").
                        let now = self.current(o);
                        if now != o
                            && matches!(self.obj(now).zone, Zone::Graveyard(_) | Zone::Exile)
                        {
                            moved.push(Entity::Object(now));
                        }
                    }
                }
                ctx.prev_happened = !countered.is_empty();
                ctx.set_var(crate::kw::value_results::COUNTERED, countered);
                if !moved.is_empty() {
                    ctx.set_var(vars::IT, moved);
                }
            }
            Effect::CopySpell {
                what,
                count,
                new_targets,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let mut copies = vec![];
                for o in self.resolve_objects(what, ctx) {
                    for _ in 0..n {
                        copies.extend(crate::copy::copy_spell(
                            self,
                            o,
                            ctx.controller,
                            *new_targets,
                        ));
                    }
                    if n > 0 {
                        copies.extend(crate::copy::additional_copies(self, o, ctx.controller));
                    }
                }
                // CR 405.3: the copies are put on the stack at once, in the order
                // their controller chooses.
                crate::copy::order_copies(self, ctx.controller, &copies);
                // "The copy gains haste" (Choreographed Sparks).
                ctx.set_var(
                    vars::CREATED,
                    copies.iter().map(|c| Entity::Object(*c)).collect(),
                );
            }
            Effect::TokensJoinCombat {
                effect,
                attacking,
                blocking,
            } => {
                let saved = ctx.vars.get(&crate::tokens::TOKEN_DEFENDER).cloned();
                if let Some(p) = attacking {
                    let d: Vec<Entity> = self
                        .eval_player(p, ctx)
                        .map(Entity::Player)
                        .into_iter()
                        .collect();
                    ctx.set_var(crate::tokens::TOKEN_DEFENDER, d);
                }
                // A creature card moved onto the battlefield blocking enters blocking (see
                // `destinations.rs`); tokens are put into the block once created.
                let blocked = blocking
                    .as_ref()
                    .and_then(|a| self.resolve_objects(a, ctx).first().copied());
                let saved_block = ctx.vars.get(&crate::tokens::JOIN_BLOCKING).cloned();
                if let Some(a) = blocked {
                    ctx.set_var(crate::tokens::JOIN_BLOCKING, vec![Entity::Object(a)]);
                }
                let created_before = ctx.vars.get(&vars::CREATED).cloned();
                self.exec(effect, ctx);
                match saved {
                    Some(v) => ctx.set_var(crate::tokens::TOKEN_DEFENDER, v),
                    None => {
                        ctx.vars.remove(&crate::tokens::TOKEN_DEFENDER);
                    }
                }
                match saved_block {
                    Some(v) => ctx.set_var(crate::tokens::JOIN_BLOCKING, v),
                    None => {
                        ctx.vars.remove(&crate::tokens::JOIN_BLOCKING);
                    }
                }
                if let Some(attacker) = blocked {
                    {
                        let now = ctx.vars.get(&vars::CREATED).cloned();
                        let created: Vec<ObjectId> = if now == created_before {
                            vec![]
                        } else {
                            now.map(|v| v.iter().filter_map(|e| e.object()).collect())
                                .unwrap_or_default()
                        };
                        for t in created {
                            if self.is_live(t) {
                                crate::combat::put_onto_battlefield_blocking(self, t, attacker);
                            }
                        }
                    }
                }
            }
            Effect::CopySpellExcept {
                what,
                count,
                new_targets,
                mods,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let fixed = self.fix_mods(mods, ctx);
                let mut copies = vec![];
                for o in self.resolve_objects(what, ctx) {
                    for _ in 0..n {
                        // The exceptions are made as the copy is created, before its new
                        // targets are chosen (CR 707.9b, 707.10c).
                        copies.extend(crate::copy::copy_spell_except(
                            self,
                            o,
                            ctx.controller,
                            *new_targets,
                            &fixed,
                        ));
                    }
                    if n > 0 {
                        // The copies an effect adds (Twinning Staff) are this effect's
                        // copies, with its exceptions, made before their new targets too.
                        copies.extend(crate::copy::additional_copies_except(
                            self,
                            o,
                            ctx.controller,
                            &fixed,
                        ));
                    }
                }
                crate::copy::order_copies(self, ctx.controller, &copies);
                ctx.set_var(
                    vars::CREATED,
                    copies.iter().map(|c| Entity::Object(*c)).collect(),
                );
            }
            Effect::OfferSpecialAction {
                def,
                duration,
                repeatable,
            } => {
                crate::special_actions::offer(
                    self,
                    (**def).clone(),
                    ctx,
                    duration.clone(),
                    *repeatable,
                );
            }
            Effect::PutSticker {
                who,
                what,
                kind,
                max_ticket,
                free,
            } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                let max = max_ticket
                    .as_ref()
                    .map(|v| self.eval_value(v, ctx).max(0) as u32);
                let mut placed = false;
                for o in self.resolve_objects(what, ctx) {
                    placed |= crate::stickers::put_from_sheets(self, p, o, *kind, max, *free);
                }
                ctx.prev_happened = placed;
            }
            Effect::SpendAnyTypeMana {
                who,
                what,
                duration,
            } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                let turn = self.turn.number;
                for o in self.resolve_objects(what, ctx) {
                    self.special
                        .any_type_mana
                        .push((p, o, duration.clone(), ctx.source, turn));
                }
            }
            Effect::ChangeTargets { what, who, how, to } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                // The new target(s) must be among these ("to this creature", "to another
                // creature", "the new target must be a player").
                let forced = match to {
                    Some(sel) => {
                        let v = self.resolve_sel(sel, ctx);
                        if v.is_empty() {
                            return;
                        }
                        Some(v)
                    }
                    None => None,
                };
                let mut changed = false;
                let quiet = ctx
                    .nums
                    .get(&crate::kw::put_onto_stack::QUIET_TARGET_CHANGES)
                    .is_some_and(|n| *n != 0);
                for o in self.resolve_objects(what, ctx) {
                    let this = crate::target_rules::change_targets_among(
                        self,
                        p,
                        o,
                        *how,
                        forced.as_deref(),
                    );
                    // A player chose new targets for it (CR 115.7): "whenever a player
                    // chooses one or more targets" (`kw/put_onto_stack.rs`). Also when the
                    // effect names the new target ("change a target of target spell or
                    // ability to this creature"): to change a target is to choose a new one
                    // (glossary; register changing-a-target-to-a-named-one-is-choosing-it).
                    if this && !quiet {
                        crate::kw::put_onto_stack::report_new_targets(self, p, o);
                    }
                    changed |= this;
                }
                ctx.prev_happened = changed;
            }
            Effect::ReselectTargetsAtRandom { what, except } => {
                let except = except
                    .as_ref()
                    .map(|sel| self.resolve_sel(sel, ctx))
                    .unwrap_or_default();
                let (mut changed, mut selected) = (false, 0);
                for o in self.resolve_objects(what, ctx) {
                    changed |=
                        crate::target_rules::reselect_at_random(self, o, &except, &mut selected);
                }
                // Whoever performs the instruction selects them, all at once.
                let act = crate::random_acts::TARGETS_AT_RANDOM;
                crate::random_acts::acted(self, ctx.controller, act, ctx.source, selected);
                ctx.prev_happened = changed;
            }
            Effect::BecomeCopy { what, of, duration } => {
                crate::copy::become_copy(self, what, of, duration, &[], ctx);
            }
            Effect::BecomeCopyExcept {
                what,
                of,
                duration,
                exceptions,
            } => {
                crate::copy::become_copy(self, what, of, duration, exceptions, ctx);
            }
            Effect::Transform { what } => {
                let mut done = Vec::new();
                for o in self.resolve_objects(what, ctx) {
                    // CR 701.27g: not if it transformed since its ability was put onto the
                    // stack (or, for a delayed triggered ability, created).
                    if crate::transform_rules::ability_may_transform(self, o, ctx)
                        && crate::dfc::transform(self, o)
                    {
                        done.push(Entity::Object(o));
                    }
                }
                // "You may transform it. If you do, attach it ..." (Soul Seizer).
                ctx.prev_happened = !done.is_empty();
                ctx.set_var(crate::transform_rules::TRANSFORMED_THIS_WAY, done);
            }
            Effect::Regenerate { what } => self.regenerate(what, None, ctx),
            Effect::RegenerateWith { what, then } => self.regenerate(what, Some(then), ctx),
            Effect::Attach { what, to } => {
                let objs = self.resolve_objects(what, ctx);
                // "Attach ~ to a creature you control. If you do, ...": whether anything
                // became attached.
                let to = &crate::attach::recipient_for_all(self, to, &objs, ctx);
                let named = self.resolve_sel(to, ctx);
                let pairs = crate::attach::choose_recipients(self, named, &objs, ctx);
                let pairs = crate::attach::present_pairs(self, &pairs);
                ctx.prev_happened = !self.attach_together(pairs).is_empty();
            }
            Effect::AttachAsCreature { what, to } => {
                let objs = self.resolve_objects(what, ctx);
                // As for attaching (CR 400.7, 701.3b).
                if let Some(t) = self.resolve_sel(to, ctx).into_iter().next() {
                    if self.present_entity(t).is_some() {
                        for o in self.all_present(objs) {
                            self.attach_as_creature(o, t);
                        }
                    }
                }
            }
            Effect::Unattach { what } => {
                let mut done = Vec::new();
                let mut from = Vec::new();
                // An object that has left keeps what it was attached to as last known
                // information; it isn't unattached (CR 400.7).
                let objs = self.resolve_objects(what, ctx);
                for o in self.all_present(objs) {
                    if let Some(h) = self.obj(o).attached_to {
                        self.unattach(o);
                        done.push(Entity::Object(o));
                        from.push(h);
                    }
                }
                // What a cost unattached, and from what (`zones::COST_UNATTACHED`).
                ctx.set_var(crate::zones::UNATTACHED, done);
                ctx.set_var(crate::zones::UNATTACHED_FROM, from);
            }
            Effect::PhaseIn { what } => {
                // A phased-out permanent is still the same object (CR 702.26d).
                for o in self.resolve_objects(what, ctx) {
                    crate::keyword_impls::phase_in(self, o);
                }
            }
            Effect::PhaseOut { what } => {
                let objs = self.resolve_objects(what, ctx);
                let before = self.phased_in_permanents();
                crate::keyword_impls::phase_out(self, objs);
                self.record_phased_out(before, ctx);
            }
            Effect::TurnFaceUp { what } => {
                // "Turn ~ face up. If you can't, ..." (CR 609.3).
                let mut turned = false;
                for o in self.resolve_objects(what, ctx) {
                    turned |= if self.obj(o).zone == Zone::Exile {
                        crate::facedown::turn_exiled_face_up(self, o)
                    } else {
                        crate::facedown::turn_face_up_by(self, o, ctx.controller)
                    };
                }
                ctx.prev_happened = turned;
            }
            Effect::TurnFaceDown { what } => {
                let mut turned = Vec::new();
                for o in self.resolve_objects(what, ctx) {
                    if crate::facedown::turn_face_down(self, o) {
                        turned.push(Entity::Object(o));
                    }
                }
                ctx.prev_happened = !turned.is_empty();
                ctx.set_var(vars::TURNED_FACE_DOWN, turned);
            }
            Effect::RemoveFromCombat { what } => {
                for o in self.resolve_objects(what, ctx) {
                    crate::combat::remove_from_combat(self, o);
                }
            }
            Effect::BecomeUnblocked { what } => {
                let mut any = false;
                for o in self.resolve_objects(what, ctx) {
                    any |= crate::combat::become_unblocked(self, o);
                }
                ctx.prev_happened = any;
            }
            Effect::BlockAttackerOfChoice { blocker } => {
                let mut any = false;
                for b in self.resolve_objects(blocker, ctx) {
                    any |= crate::combat::block_attacker_of_choice(self, b, ctx.controller);
                }
                ctx.prev_happened = any;
            }
            Effect::DealDamageDividedAmong {
                source,
                amount,
                among,
                chooser,
            } => {
                if self.dirty {
                    self.recompute();
                }
                let src = self.resolve_objects(source, ctx).into_iter().next();
                let n = self.eval_value(amount, ctx).max(0) as u32;
                let recipients = self.resolve_objects(among, ctx);
                let p = self.eval_player(chooser, ctx).unwrap_or(ctx.controller);
                ctx.prev_happened = match src {
                    Some(s) => crate::combat::deal_damage_divided_among(self, s, n, &recipients, p),
                    None => false,
                };
            }
            Effect::LeftRightPiles => crate::combat::left_right_piles(self, ctx),
            Effect::SwapBlocks { what, attackers } => {
                let two = self.resolve_objects(what, ctx);
                ctx.prev_happened = crate::combat::swap_blocks(self, &two, *attackers);
            }
            Effect::ChooseAttackedBy { attacker, store } => {
                let p = self.eval_player(attacker, ctx);
                let chosen = p
                    .map(|p| crate::combat::choose_attacked_by(self, p, ctx.controller, ctx.source))
                    .unwrap_or_default();
                ctx.prev_happened = !chosen.is_empty();
                ctx.set_var(*store, chosen);
            }
            Effect::BecomeAttacking { what, target } => {
                let t = ctx.vars.get(target).and_then(|v| v.first().copied());
                let mut any = false;
                if let Some(t) = t {
                    for o in self.resolve_objects(what, ctx) {
                        any |= crate::combat::make_attacking(self, o, t);
                    }
                }
                ctx.prev_happened = any;
            }
            // A choice made with the targets (CR 601.2c) isn't made again.
            Effect::Choose { .. }
                if crate::kw::choice_with_targets::take_chosen_with_targets(self, ctx) => {}
            Effect::Choose { who, kind } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                crate::choices::make_choice(self, p, kind, ctx);
            }
            // CR 614.1c: modify how the permanent enters (only while applying an "as this
            // enters" replacement effect).
            Effect::EnterTapped => {
                if let Some(e) = ctx.entering.as_mut() {
                    e.tapped = true;
                }
            }
            Effect::EnterPrepared => {
                if let Some(e) = ctx.entering.as_mut() {
                    e.prepared = true;
                }
            }
            Effect::EnterCopyExceptions(mods) => {
                // A power and toughness given by a value ("equal to ~'s power and
                // toughness") is fixed as the replacement applies, from the entering
                // object as it is now (CR 707.9b). "except it doesn't copy that creature's
                // color" stays as it is: the color is worked out in layer 1a (CR 707.9c).
                let mods: Vec<Modification> = mods
                    .iter()
                    .map(|m| match m {
                        Modification::SetPT(..) => self
                            .fix_mods(std::slice::from_ref(m), ctx)
                            .into_iter()
                            .next()
                            .unwrap_or_else(|| m.clone()),
                        m => m.clone(),
                    })
                    .collect();
                if let Some(e) = ctx.entering.as_mut() {
                    e.copy_exceptions.extend(mods);
                }
            }
            Effect::CopySpellRetargeted {
                what,
                target,
                among,
            } => {
                let targets = target.as_ref().map(|t| self.resolve_sel(t, ctx));
                for o in self.resolve_objects(what, ctx) {
                    let mut made: Vec<ObjectId> = match &targets {
                        Some(ts) => {
                            crate::copy_rules::copy_with_target(self, o, ctx.controller, ts.clone())
                                .into_iter()
                                .collect()
                        }
                        None => crate::copy_rules::copy_for_each_target(
                            self,
                            o,
                            ctx.controller,
                            among.as_ref(),
                            ctx,
                        ),
                    };
                    if !made.is_empty() {
                        // Copies an effect adds are put onto the stack with these at the
                        // same time, all in the order their controller chooses (CR 405.3,
                        // 707.10d): asked once, here, unless an enclosing "for each"
                        // orders them with its other copies (and makes the added copies
                        // once, for all of them: one copy event).
                        made.extend(crate::copy::additional_copies(self, o, ctx.controller));
                        if !ctx.vars.contains_key(&crate::copy::ORDERED_BY_ENCLOSING) {
                            crate::copy::order_copies(self, ctx.controller, &made);
                        }
                    }
                }
            }
            Effect::CopyCard { what, named } => {
                crate::copy_rules::copy_cards(self, what, named, ctx);
            }
            Effect::OnEntry(effect) => {
                if let Some(e) = ctx.entering.as_mut() {
                    e.on_entry.push((**effect).clone());
                }
            }
            Effect::EnterAs(mods) => {
                // "Its base power becomes the first result" (Vedalken Squirrel-Whacker): a
                // value is determined as it enters (CR 608.2h).
                let lock = |g: &Self, v: &Option<Value>| match v {
                    Some(v) if v.as_const().is_none() => Some(Value::c(
                        g.eval_value(v, ctx).clamp(i32::MIN as i64, i32::MAX as i64) as i32,
                    )),
                    v => v.clone(),
                };
                let mods: Vec<Modification> = mods
                    .iter()
                    .map(|m| match m {
                        Modification::SetPT(p, t) => {
                            Modification::SetPT(lock(self, p), lock(self, t))
                        }
                        m => m.clone(),
                    })
                    .collect();
                if let Some(e) = ctx.entering.as_mut() {
                    e.copiable.extend(mods);
                }
            }
            Effect::SetDayNight { day } => self.set_day(*day),
            Effect::SetPrepared { what, prepared } => {
                for o in self.resolve_objects(what, ctx) {
                    if *prepared {
                        crate::designations::become_prepared(self, o);
                    } else {
                        crate::designations::become_unprepared(self, o);
                    }
                }
            }
            Effect::EnterWithCounters { kind, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                if let Some(e) = ctx.entering.as_mut() {
                    if k > 0 {
                        e.counters.push((kind.clone(), k));
                    }
                }
            }

            // --- Players -----------------------------------------------------------
            Effect::Draw { who, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                let mut drawn = Vec::new();
                // CR 121.2c: the active player draws first, then the others in turn order.
                let players = crate::draw_rules::draw_order(self, self.eval_players(who, ctx));
                let drew =
                    |g: &Game, p: PlayerId| g.history.cards_drawn.get(&p).copied().unwrap_or(0);
                let start = self.history.drawn.len();
                // A player named twice ("you and that player each draw that many cards" when
                // that player is you) is given one instruction to draw twice that many
                // (interpretation `player-named-twice-draws-twice`).
                let times = crate::draw_rules::times_named(self, who, ctx);
                // Whether each of them drew at least as many cards as they were told to.
                let mut event = k > 0 && !players.is_empty();
                // A player who can't draw can't start to (CR 101.2, 121.3), nor can one with
                // no cards to draw (CR 101.3), unless they chose to (`Effect::May`).
                let mut started = false;
                for p in players {
                    started |= k > 0
                        && crate::draw_rules::draws_left(self, p) != Some(0)
                        && !self.player(p).library.is_empty();
                    let t = crate::draw_rules::times_of(&times, p);
                    let before = drew(self, p);
                    drawn.extend(self.draw_cards(p, k * t));
                    event &= drew(self, p).saturating_sub(before) >= k * t;
                }
                let all = self.history.drawn.get(start..).unwrap_or_default().to_vec();
                ctx.set_var(
                    crate::draw_rules::DRAWN_THIS_WAY,
                    all.into_iter().map(Entity::Object).collect(),
                );
                // "Draw four cards. When you do, ...": done only if the player drew at least
                // that many cards (a draw from an empty library or a draw replaced by
                // something else, another player's draw included, isn't one, CR 614.6,
                // 603.12), counting cards drawn by replacement effects ("draw two cards
                // instead"). See The Royal Scions rulings. "If you do" asks whether the player
                // started to draw (CR 118.12), or chose to ("you may draw": see `Effect::May`).
                ctx.set_done(event, started);
                ctx.set_prev_value(drawn.len() as i64);
                ctx.set_var(
                    vars::REVEALED,
                    drawn.into_iter().map(Entity::Object).collect(),
                );
            }
            Effect::Discard {
                who,
                n,
                random,
                filter,
            } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                let mut discarded = Vec::new();
                // CR 101.4: each player chooses in APNAP order — cards chosen in a hand stay
                // face down (CR 101.4a) — then the cards are discarded.
                let round = self.apnap_choices.len();
                let mut picks: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
                let requests = self
                    .eval_players(who, ctx)
                    .into_iter()
                    .map(|p| (p, ()))
                    .collect();
                let rctx: &Ctx = ctx;
                self.apnap_round(requests, |g, p, ()| {
                    // Only cards can be discarded (CR 701.9a, 108.2): a token returned to a
                    // hand isn't a card (CR 111.6) and can't leave it (CR 111.8).
                    let hand: Vec<ObjectId> = g
                        .player(p)
                        .hand
                        .clone()
                        .into_iter()
                        .filter(|c| g.obj(*c).is_card() && g.matches(*c, filter, rctx))
                        .filter(|c| !crate::zones::changing_zones_with_entering(g, *c))
                        .collect();
                    let k = k.min(hand.len() as u32);
                    let pick = if *random {
                        use rand::seq::SliceRandom;
                        let mut h = hand.clone();
                        h.shuffle(g.rng_for(p));
                        h.into_iter().take(k as usize).collect()
                    } else if crate::discard_rules::no_choice(filter, n, k, &hand) {
                        hand
                    } else {
                        g.ask_objects(p, rctx.source, "Choose cards to discard", hand, k, k)
                    };
                    g.record_apnap_choice(p, pick.clone());
                    picks.push((p, pick));
                    vec![]
                });
                // Discarded at the same time (CR 701.9a, 404.3).
                let cards: Vec<(PlayerId, ObjectId)> = picks
                    .into_iter()
                    .flat_map(|(p, pick)| pick.into_iter().map(move |c| (p, c)))
                    .collect();
                let done = self.discard_together(&cards, ctx.source);
                if *random {
                    crate::random_acts::discarded(self, &cards, &done, ctx.source);
                }
                for n in done.into_iter().flatten() {
                    discarded.push(Entity::Object(n));
                }
                self.end_apnap_choices(round);
                ctx.set_prev_value(discarded.len() as i64);
                ctx.prev_happened = !discarded.is_empty();
                ctx.prev_affected = discarded.clone();
                ctx.set_var(crate::discard_rules::DISCARDED, discarded.clone());
                ctx.set_var(vars::IT, discarded);
            }
            Effect::DiscardHand { who } => {
                // The hands are discarded at the same time (CR 701.9a, 404.3).
                let cards: Vec<(PlayerId, ObjectId)> = self
                    .eval_players(who, ctx)
                    .into_iter()
                    .flat_map(|p| self.player(p).hand.iter().map(move |c| (p, *c)))
                    // Not a card that's entering the battlefield from the hand: "As this
                    // enchantment enters, discard your hand" (register
                    // `entering-cards-arent-discarded-with-the-hand`).
                    .filter(|(_, c)| !crate::zones::changing_zones_with_entering(self, *c))
                    .collect();
                let discarded: Vec<Entity> = self
                    .discard_together(&cards, ctx.source)
                    .into_iter()
                    .flatten()
                    .map(Entity::Object)
                    .collect();
                // "for each card discarded this way". A hand of no cards is discarded too
                // ("you may discard your hand. If you do, ..."): it still happened.
                ctx.set_prev_value(discarded.len() as i64);
                ctx.set_var(crate::discard_rules::DISCARDED, discarded.clone());
                ctx.set_var(vars::IT, discarded);
            }
            Effect::Mill { who, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                let players = self.eval_players(who, ctx).into_iter();
                let mills: Vec<(PlayerId, u32)> = players.map(|p| (p, k)).collect();
                let milled = self.mill_together(&mills);
                crate::mill_rules::note(ctx, k, milled);
            }
            Effect::GainLife { who, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                // A player named twice ("you and that player each gain that much life" when
                // that player is you) gains twice that much as one event (Angel of Destiny
                // ruling; interpretation `player-named-twice-draws-twice`).
                let times = crate::draw_rules::times_named(self, who, ctx);
                let gains: Vec<(PlayerId, i64)> = (self.eval_players(who, ctx).into_iter())
                    .map(|p| {
                        let n = k * crate::draw_rules::times_of(&times, p);
                        (p, i64::from(n))
                    })
                    .collect();
                self.change_life_together(&gains);
            }
            Effect::LoseLife { who, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                let losses: Vec<(PlayerId, i64)> = (self.eval_players(who, ctx).into_iter())
                    .map(|p| (p, -i64::from(k)))
                    .collect();
                let lost = self.change_life_together(&losses);
                ctx.set_prev_value(lost.into_iter().map(i64::from).sum());
            }
            Effect::SetLife { who, n } => {
                // CR 119.5: gaining or losing the difference.
                let k = self.eval_value(n, ctx) as i32;
                // CR 810.9d: on a team sharing a life total, only one member is affected.
                let players = self.eval_players(who, ctx);
                let changes: Vec<(PlayerId, i64)> =
                    (crate::multiplayer::two_headed::life_setters(self, players).into_iter())
                        .map(|p| (p, i64::from(k) - i64::from(self.player(p).life)))
                        .collect();
                self.change_life_together(&changes);
            }
            Effect::ExchangeLifeTotals { a, b } => {
                let a = self.eval_player(a, ctx);
                let b = self.eval_player(b, ctx);
                let me = ctx.controller;
                let before = self.player(me).life;
                ctx.prev_happened = match (a, b) {
                    (Some(a), Some(b)) => crate::life_totals::exchange_life_totals(self, a, b),
                    _ => false,
                };
                // "If you lost life this way, draw that many cards." (CR 119.5: exchanging
                // life totals is gaining or losing the difference).
                ctx.set_prev_value((before - self.player(me).life).max(0) as i64);
            }
            Effect::AddMana {
                who,
                mana,
                restriction,
            } => {
                let added =
                    crate::mana_abilities::resolve_add_mana(self, who, mana, restriction, ctx);
                // "~ becomes that color" (Foraging Wickermaw): the colors of the mana added.
                crate::kw::mana_ability_added::record_added(ctx, &added);
                // "Add {R}. When you do, ..." (Rubble Rouser): adding mana is done, unless
                // it's no mana ("you may add X mana", with X 0, Carpet of Flowers).
                ctx.prev_happened = !added.is_empty();
            }
            Effect::AddManaWithSpentTrigger {
                add,
                spell_filter,
                body,
                abilities,
                additional,
            } => {
                crate::mana_abilities::resolve_add_mana_with_rider(
                    self,
                    add,
                    spell_filter,
                    (*abilities, *additional),
                    body,
                    ctx,
                );
            }
            Effect::PersistentMana(inner) => {
                crate::mana_abilities::resolve_persistent_mana(self, inner, ctx);
            }
            Effect::CombatMana(inner) => {
                crate::mana_abilities::resolve_combat_mana(self, inner, ctx);
            }
            Effect::SetClassLevel { level } => {
                if let Some(s) = ctx.source.filter(|s| self.is_live(*s)) {
                    crate::classes::set_level(self, s, *level);
                }
            }
            Effect::ActivateManaAbilities { who, filter } => {
                crate::mana_abilities::activate_mana_abilities_of_each(self, who, filter, ctx);
            }
            Effect::LoseUnspentMana { who, to } => {
                let lost = crate::mana_abilities::lose_unspent_mana(self, who, to.as_ref(), ctx);
                // "the amount of mana that player lost this way".
                ctx.nums.insert(vars::MANA_LOST, lost as i64);
            }
            Effect::AddPlayerCounters { who, kind, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                for p in self.eval_players(who, ctx) {
                    self.put_counters(
                        Entity::Player(p),
                        kind,
                        k,
                        crate::event_causes::CounterPut::of(ctx),
                    );
                }
            }
            Effect::Scry { who, n } => {
                // CR 701.22c: players scrying at once do so at the same time.
                let k = self.eval_value(n, ctx).max(0) as u32;
                let players = self.eval_players(who, ctx);
                let look = crate::scry_rules::Look::Scry;
                let looked = crate::scry_rules::perform(self, &players, k, look, ctx.source);
                ctx.set_var(
                    crate::scry_rules::LOOKED_ON_TOP,
                    looked.on_top.into_iter().map(Entity::Object).collect(),
                );
                // CR 701.22b, 701.22d: scrying N > 0 always happens ("When you do, ...").
                ctx.prev_happened = k > 0 && !players.is_empty();
            }
            Effect::Surveil { who, n } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                let players = self.eval_players(who, ctx);
                let look = crate::scry_rules::Look::Surveil;
                let looked = crate::scry_rules::perform(self, &players, k, look, ctx.source);
                // "If you put a ... card into your graveyard this way" (CR 701.25a).
                ctx.set_var(
                    crate::scry_rules::SURVEILED_TO_GRAVEYARD,
                    looked
                        .to_graveyard
                        .into_iter()
                        .map(Entity::Object)
                        .collect(),
                );
                ctx.set_var(
                    crate::scry_rules::LOOKED_ON_TOP,
                    looked.on_top.into_iter().map(Entity::Object).collect(),
                );
                // CR 701.25c-d: surveilling N > 0 always happens, even with fewer cards in
                // the library ("When you do, ...").
                ctx.prev_happened = k > 0 && !players.is_empty();
            }
            Effect::Search {
                who,
                whose,
                filter,
                count,
                to,
                reveal,
                shuffle,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let mut searchers = self.eval_players(who, ctx);
                // The players who chose to search ("each player may search", a variable)
                // can be no one.
                if searchers.is_empty() && !matches!(who, PlayerRef::Var(_)) {
                    searchers.push(ctx.controller);
                }
                // CR 118.12b: "If you do" after a search checks whether the player
                // searched (one who can't search the library doesn't), not whether they
                // found anything or took the additional actions.
                let mut searched = false;
                // CR 701.23i: several players searching at once look at the cards at the
                // same time and choose in APNAP order; then the found cards move.
                let mut founds: Vec<(PlayerId, PlayerId, Vec<ObjectId>)> = Vec::new();
                for p in searchers {
                    let mut c = ctx.clone();
                    c.iter_player = Some(p);
                    let owner = self.eval_player(whose, &c).unwrap_or(p);
                    searched |= crate::search_rules::can_search(self, p, owner, &c);
                    let found = crate::library::search(self, p, owner, filter, n, &c);
                    founds.push((p, owner, found));
                }
                let mut all = Vec::new();
                // The cards found by all the searchers move at the same time (CR 701.23i,
                // 614.12): (player, owner, the range of their moves in `moves`).
                let mut moves: Vec<crate::replacement::MoveEv> = Vec::new();
                let mut movers: Vec<(PlayerId, PlayerId, std::ops::Range<usize>)> = Vec::new();
                for (p, owner, found) in founds {
                    let mut c = ctx.clone();
                    c.iter_player = Some(p);
                    // A rule that deals with the found cards instead ("they exile each
                    // card they find"): the rest of the effect still applies.
                    if !found.is_empty() && crate::cast_rules::search_found(self, p, owner, &found)
                    {
                        if *shuffle {
                            self.shuffle_library(owner);
                        }
                        continue;
                    }
                    if *shuffle
                        && to.zone == ZoneKind::Library
                        && matches!(to.position, LibraryPosition::Top)
                    {
                        // "Then shuffle and put that card on top" (CR 701.24b): the found
                        // cards stay in the library but aren't shuffled, then go on top
                        // (no zone change).
                        self.shuffle_library(owner);
                        crate::library::put_on_top(self, owner, &found);
                        // CR 701.23e: revealed only if the effect says so.
                        if *reveal {
                            crate::reveal::reveal_in(self, p, &found, Some(&c));
                        }
                        all.extend(found);
                    } else {
                        // CR 701.23e: revealed only if the effect says so.
                        if *reveal {
                            crate::reveal::reveal_in(self, p, &found, Some(&c));
                        }
                        let start = moves.len();
                        moves.extend(self.found_card_moves(p, found, to, &mut c));
                        movers.push((p, owner, start..moves.len()));
                    }
                }
                if !movers.is_empty() {
                    let res = if moves.is_empty() {
                        vec![]
                    } else {
                        self.move_objects(moves)
                    };
                    for (p, owner, r) in movers {
                        let mine: Vec<ObjectId> = res
                            .get(r)
                            .unwrap_or_default()
                            .iter()
                            .flatten()
                            .copied()
                            .collect();
                        // "Search your library for a card, exile it face down".
                        crate::zones::looked_then_exiled(self, p, &mine);
                        if *shuffle {
                            self.shuffle_library(owner);
                        }
                        all.extend(mine);
                    }
                }
                ctx.prev_affected = all.iter().map(|o| Entity::Object(*o)).collect();
                ctx.prev_happened = searched;
                ctx.set_var(vars::IT, all.into_iter().map(Entity::Object).collect());
            }
            Effect::SearchCards(spec) => crate::search_rules::perform(self, spec, ctx),
            Effect::Shuffle { who } => {
                for p in self.eval_players(who, ctx) {
                    crate::one_move::arrange(self, crate::library::Arrangement::shuffled(p));
                }
            }
            e @ (Effect::ShuffleInto { what } | Effect::ShuffleIntoLibrary { what, .. }) => {
                let (part, _) = crate::shuffle_rules::plan(self, e, what, ctx);
                let (moved, started) = crate::shuffle_rules::perform(self, &[part]).remove(0);
                crate::shuffle_rules::record(self, moved, started, ctx);
            }
            Effect::Dig {
                who,
                n,
                reveal,
                filter,
                take,
                take_up_to,
                take_to,
                rest_to,
            } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                let k = self.eval_value(n, ctx).max(0) as u32;
                let t = self.eval_value(take, ctx).max(0) as u32;
                crate::library::dig(
                    self,
                    p,
                    k,
                    *reveal,
                    filter,
                    t,
                    *take_up_to,
                    take_to,
                    rest_to,
                    ctx,
                );
            }
            Effect::DigStep(step) => crate::dig_steps::resolve(self, step, ctx),
            // CR 701.20a: the cards are revealed while the rest of the effect needs them.
            Effect::RevealHand { who } => {
                let mut revealed = Vec::new();
                for p in self.eval_players(who, ctx) {
                    let hand = self.player(p).hand.clone();
                    crate::reveal::reveal_in(self, p, &hand, Some(ctx));
                    revealed.extend(hand.into_iter().map(Entity::Object));
                }
                // "If a card with the chosen name is revealed this way" (CR 701.20a).
                ctx.set_var(vars::REVEALED, revealed);
            }
            Effect::LookAtHand { who } => {
                // Looking gives the controller information only; the cards aren't
                // revealed and nothing else happens.
                let viewer = ctx.controller;
                for p in self.eval_players(who, ctx) {
                    let hand = self.player(p).hand.clone();
                    self.log(|g| {
                        let cards: Vec<String> = hand.iter().map(|c| g.describe(*c)).collect();
                        format!("{viewer} looks at {p}'s hand: {}", cards.join(", "))
                    });
                }
            }
            Effect::RevealUntil {
                who,
                filter,
                found_to,
                rest_to,
            } => {
                let players = self.eval_players(who, ctx);
                if let [p] = players[..] {
                    crate::library::reveal_until(self, p, filter, found_to, rest_to, ctx);
                } else {
                    // "Each opponent exiles cards from the top of their library until they
                    // exile a nonland card.": the cards found, and the others, of all of
                    // them. With no player (an illegal target player isn't affected, CR
                    // 608.2b; no opponent left), nothing happens.
                    let (mut found, mut rest, mut dug) = (Vec::new(), Vec::new(), Vec::new());
                    for p in players {
                        ctx.set_var(vars::IT, vec![]);
                        ctx.set_var(vars::REVEALED, vec![]);
                        crate::library::reveal_until(self, p, filter, found_to, rest_to, ctx);
                        found.extend(ctx.vars.get(&vars::IT).cloned().unwrap_or_default());
                        rest.extend(ctx.vars.get(&vars::REVEALED).cloned().unwrap_or_default());
                        dug.extend(ctx.vars.get(&vars::DUG).cloned().unwrap_or_default());
                    }
                    ctx.set_var(vars::DUG_FOUND, found.clone());
                    ctx.set_var(vars::IT, found);
                    ctx.set_var(vars::REVEALED, rest);
                    crate::dig_steps::set_dug(ctx, dug);
                }
            }
            Effect::ExtraTurn { who } => {
                // CR 500.7: most recently created extra turn is taken first. With shared
                // team turns, the team takes it, once per team (CR 805.8).
                let who = self.eval_players(who, ctx);
                for p in crate::skip::once_per_team(self, who) {
                    self.extra_turns.push(p);
                }
            }
            Effect::ExtraTurnWith { who, at_start } => {
                let who = self.eval_players(who, ctx);
                for p in crate::skip::once_per_team(self, who) {
                    crate::skip::queue_extra_turn(self, p, ctx, at_start);
                }
            }
            Effect::ExtraCombat { after_this } => {
                let _ = after_this;
                self.add_extra_combat(true);
            }
            Effect::AddTurnParts {
                parts,
                after_phase,
                n,
                who,
            } => {
                // CR 500.10a: "you get" adds nothing to another player's turn.
                let gets = who.as_ref().map(|w| self.eval_players(w, ctx));
                ctx.nums
                    .remove(&crate::kw::added_combat_phases::ADDED_COMBAT);
                if gets.is_none_or(|ps| ps.iter().any(|p| self.is_active_player(*p))) {
                    let n = self.eval_value(n, ctx).max(0) as usize;
                    // "That combat": the one combat phase added (CR 500.8).
                    if n == 1 && parts.first() == Some(&TurnPart::CombatPhase) {
                        let k =
                            crate::kw::added_combat_phases::added_after_current(self, *after_phase);
                        ctx.nums
                            .insert(crate::kw::added_combat_phases::ADDED_COMBAT, k as i64);
                    }
                    for _ in 0..n {
                        self.add_turn_parts(parts, *after_phase);
                    }
                }
            }
            Effect::Skip { who, step } => {
                let who = self.eval_players(who, ctx);
                for p in crate::skip::once_per_team(self, who) {
                    self.players[p.idx()].skips.push(*step);
                }
            }
            Effect::DelayedTrigger {
                trigger,
                body,
                once,
            } => {
                // CR 603.7a: it won't trigger on events that happened before it was created.
                self.flush_events();
                let id = self.new_effect_id();
                let (controller, performer) = delayed_controller(ctx);
                let mut saved = crate::transform_rules::delayed_ctx(self, ctx);
                saved.resolving_controller = None;
                saved.arrived_meanwhile = None;
                crate::choices::keep_for_later(self, &mut saved);
                // "... for the rest of the game" (CR 603.7b).
                let (trigger, for_rest_of_game) = match trigger {
                    TriggerCond::ForRestOfGame(t) => (&**t, true),
                    t => (t, false),
                };
                self.delayed_triggers.push(DelayedTrigger {
                    id,
                    source: ctx.source,
                    controller,
                    trigger: trigger.clone(),
                    body: (**body).clone(),
                    once: *once && !for_rest_of_game,
                    ctx: saved,
                    created_turn: self.turn.number,
                    created_step: Some(self.turn.step),
                    created_steps: self.turn.step_log.len(),
                    for_rest_of_game,
                    performer,
                });
                // Which one it is, for a special action that stops it (Glass Asp).
                ctx.nums
                    .insert(crate::special_actions::LAST_DELAYED, i64::from(id));
            }
            Effect::NoteLinked { what, replace } => {
                crate::linked_notes::exec(self, what, *replace, ctx);
            }
            // "When you do, if you control a red permanent other than Ajani, ..." (Ajani,
            // Nacatl Avenger's ruling): an intervening "if" (CR 603.4) — the reflexive
            // ability triggers only if the condition holds, and its body checks it again
            // as it resolves (`reflexive_intervening_if`). Its count is used up all the same.
            Effect::Reflexive { body }
                if crate::oracle::patterns::reflexive_intervening_if::fails_to_trigger(
                    self, body, ctx,
                ) =>
            {
                ctx.reflexive_times = None;
            }
            Effect::Reflexive { body } => {
                // CR 603.12: a reflexive triggered ability is checked immediately after it's
                // created; it triggers now and waits to be put on the stack (with its own
                // targets) until a player would receive priority. It's controlled by the
                // controller of the resolving spell or ability (CR 603.7d–e).
                self.trigger_order += 1;
                // With the link of the ability that created it (CR 603.12, 607.2; see
                // `delayed_pending`).
                let ability = AbilityDef::with_link(
                    AbilityKind::Triggered(TriggeredAbility::new(
                        TriggerCond::Custom("reflexive".into()),
                        (**body).clone(),
                    )),
                    "reflexive trigger",
                    ctx.link,
                );
                let src = ctx
                    .stack_obj
                    .filter(|s| self.obj(*s).is_spell())
                    .or(ctx.source);
                // It triggers once for each time its event happened (CR 603.12a); the
                // count is used up here, not carried into the ability's own resolution.
                // Fewer than N of N counters put is no time at all
                // (`reflexive-per-counters-put`).
                let done = ctx.reflexive_times.take();
                let times = done.as_ref().map_or(1, |d| d.times);
                let tokens = done.map(|d| d.tokens).unwrap_or_default();
                let mut saved = ctx.clone();
                saved.resolving_controller = None;
                saved.arrived_meanwhile = None;
                crate::choices::keep_for_later(self, &mut saved);
                if saved.reflexive_parent.is_none() {
                    saved.reflexive_parent = self.resolving_ability(ctx).map(Box::new);
                }
                let (controller, performer) = delayed_controller(ctx);
                let mut body = (**body).clone();
                if let Some(p) = performer {
                    body = performed_by(body, p);
                }
                // It triggers on the action its resolving ability took, not on the event
                // that made that ability trigger: an enters ability's "When you do" isn't
                // an ability a permanent entering caused to trigger (Strict Proctor).
                // Stamped with this moment, its trigger time (GI22).
                let event = self.stamped_now(EventInfo {
                    triggered_by: None,
                    ..ctx.event.clone().unwrap_or_default()
                });
                for i in 0..times {
                    if i > 0 {
                        self.trigger_order += 1;
                    }
                    let mut saved = saved.clone();
                    if let Some(created) = tokens.get(i as usize) {
                        saved.set_var(vars::CREATED, created.clone());
                    }
                    self.pending_triggers.push(PendingTrigger {
                        source: src.unwrap_or(ObjectId(0)),
                        controller,
                        ability: ability.clone(),
                        event: event.clone(),
                        source_lki: src.map(|s| Box::new(self.obj(s).chars.clone())),
                        saved: Some(saved),
                        body: Some(body.clone()),
                        order: self.trigger_order,
                    });
                }
            }
            Effect::DuringNext { who, part, effect } => {
                crate::next_turn::schedule(self, who, *part, effect, ctx);
            }
            Effect::AtNext { step, effect } => {
                self.flush_events();
                let id = self.new_effect_id();
                let (controller, performer) = delayed_controller(ctx);
                let mut saved = ctx.clone();
                saved.resolving_controller = None;
                saved.arrived_meanwhile = None;
                crate::choices::keep_for_later(self, &mut saved);
                self.delayed_triggers.push(DelayedTrigger {
                    id,
                    source: ctx.source,
                    controller,
                    trigger: TriggerCond::BeginningOf {
                        step: *step,
                        whose: PlayerRel::Any,
                    },
                    body: Body::effect((**effect).clone()),
                    once: true,
                    ctx: saved,
                    created_turn: self.turn.number,
                    created_step: Some(self.turn.step),
                    created_steps: self.turn.step_log.len(),
                    for_rest_of_game: false,
                    performer,
                });
            }
            Effect::CreateEmblem { who, abilities } => {
                // "Choose a creature type. You get an emblem with "Creatures you control of
                // the chosen type ..."" (Oko, Shadowmoor Scion): the emblem keeps what was
                // chosen, whatever is chosen for the object creating it later.
                let chosen = self.linked_choice(ctx).cloned().unwrap_or_default();
                for p in self.eval_players(who, ctx) {
                    let e = crate::tokens::create_emblem(self, p, abilities.clone(), ctx.source);
                    // "You may play cards exiled with ~" on an emblem: the cards exiled
                    // with the object that created it (see `Sel::Linked`).
                    let emblem = &mut self.objects[e.0 as usize];
                    emblem.created_by = ctx.source.map(|s| (s, ctx.link));
                    emblem.choices = chosen.clone();
                }
            }
            Effect::RestartGame { keep } => {
                crate::restart::request_restart(self, keep.as_ref(), ctx);
            }
            Effect::KeepAndSacrificeRest {
                who,
                among,
                keep,
                up_to,
                counter,
            } => {
                crate::apnap::keep_and_sacrifice_rest(
                    self,
                    who,
                    among,
                    keep,
                    *up_to,
                    counter.as_deref(),
                    ctx,
                );
            }
            Effect::WinGame { who } => {
                // CR 104.2b, 104.3f: players named together win simultaneously.
                let ps = self.eval_players(who, ctx);
                self.players_win(&ps);
            }
            Effect::LoseGame { who } => {
                // CR 104.3e; "can't lose" effects win (CR 101.2).
                let ps = self.eval_players(who, ctx);
                self.lose_game_simultaneously(&ps);
            }
            Effect::CastCard {
                who,
                what,
                free,
                optional,
            } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                let mut cast: Vec<Entity> = Vec::new();
                // CR 601.3e: a choice of "a spell with [characteristics]" considers the
                // spell each card could become, and it's cast as such.
                let chosen = crate::spell_choice::choose_cards_to_cast(self, what, *free, ctx);
                let mut objs: Vec<ObjectId> = match &chosen {
                    Some(v) => v.iter().map(|(o, _)| *o).collect(),
                    None => self.resolve_objects(what, ctx),
                };
                objs = self.found_to_play(what, objs, ctx);
                // Casting several of them: the player chooses the order in which they're
                // cast (rulings of Dance with Calamity, Mizzix's Mastery, ...), then
                // whether to cast each in turn.
                if objs.len() > 1 {
                    let names = objs
                        .iter()
                        .map(|o| self.obj(*o).chars.name.to_string())
                        .collect();
                    let order =
                        self.ask_order(p, "Order the spells to cast (first cast first)", names);
                    objs = order.into_iter().map(|i| objs[i]).collect();
                }
                // "Spells with total mana value N or less": each is cast as a spell that
                // keeps the total within it (CR 601.3e).
                let limit = crate::spell_choice::total_mana_value_limit(self, what, ctx);
                let mut spent = 0i64;
                let offer = ctx.offer_taken;
                for (k, o) in objs.clone().into_iter().enumerate() {
                    // One that casting another of them moved (exiled as part of its cost).
                    if !self.is_live(o) {
                        continue;
                    }
                    // A card that can't be cast now (its own "cast only during combat",
                    // a prohibition, no legal target) isn't offered (CR 608.2g, 601.3).
                    if *optional && !crate::casting::could_cast_during_resolution(self, p, o, *free)
                    {
                        continue;
                    }
                    let prompt = || crate::prompts::whether_to(self, p, "Cast", o, *free);
                    if let Some(prompt) = optional.then(prompt) {
                        if !self.ask_yes_no(p, Some(o), &prompt, true) {
                            continue;
                        }
                        // (Taken from now on: what happens as its costs are paid is no reason
                        // to cast another.)
                        crate::once_each_turn::chosen(self, ctx);
                    }
                    // CR 118.8c: casting "if able" isn't required when the spell has a
                    // mandatory additional cost involving hidden cards with a quality.
                    if !*optional && crate::cost_rules::may_decline_cast_if_able(self, p, o) {
                        continue;
                    }
                    let method = if *free {
                        CastMethod::Free
                    } else {
                        CastMethod::Normal
                    };
                    let faces_of = |x: ObjectId| {
                        chosen
                            .as_ref()
                            .and_then(|v| v.iter().find(|(y, _)| *y == x))
                            .map(|(_, f)| f.clone())
                    };
                    let mut only = faces_of(o);
                    if let (Some(limit), Some(f)) = (limit, only.as_ref()) {
                        let later: Vec<_> = objs[k + 1..]
                            .iter()
                            .filter_map(|x| faces_of(*x).map(|f| (*x, f)))
                            .collect();
                        let f = crate::spell_choice::faces_within_total(
                            self,
                            limit,
                            spent,
                            o,
                            f.clone(),
                            &later,
                        );
                        if f.is_empty() {
                            continue;
                        }
                        only = Some(f);
                    }
                    let prev = std::mem::replace(
                        &mut self.special.casting_if_able,
                        (!*optional).then_some(p),
                    );
                    let mut r = crate::casting::cast_during_resolution_as(
                        self,
                        p,
                        o,
                        method.clone(),
                        only.as_deref(),
                    );
                    // The player chose to activate no mana abilities for it: the casting was
                    // reversed (CR 734.1), and they cast it again, as they must if able,
                    // with the mana in their pool alone (CR 734.2), choosing only costs it
                    // pays (an unkicked spell rather than a kicked one).
                    if r.as_ref()
                        .is_err_and(|e| e.0 == crate::cost_rules::DECLINED_MANA_ABILITIES)
                    {
                        let prev_pool = std::mem::replace(&mut self.special.pool_only, Some(p));
                        r = crate::casting::cast_during_resolution_as(
                            self,
                            p,
                            o,
                            method,
                            only.as_deref(),
                        );
                        self.special.pool_only = prev_pool;
                    }
                    self.special.casting_if_able = prev;
                    if let Ok(spell) = r {
                        spent += self.mana_value_of(spell) as i64;
                        cast.push(Entity::Object(spell));
                    }
                }
                // "You may cast ... If you do, ...": whether a spell was cast.
                ctx.prev_happened = !cast.is_empty();
                if *optional {
                    crate::once_each_turn::performed(self, ctx, offer, !cast.is_empty());
                }
                // CR 400.7h: other parts of the effect can find the spells cast this way.
                // When none was, "it" still means the cards ("You may cast it without
                // paying its mana cost. If you don't, put it into your hand.").
                if !cast.is_empty() {
                    ctx.set_var(vars::IT, cast);
                }
            }
            Effect::PlayCard {
                who,
                what,
                free,
                optional,
            } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                let mut played = false;
                let offer = ctx.offer_taken;
                let mut cards = self.resolve_objects(what, ctx);
                cards = self.found_to_play(what, cards, ctx);
                // Several cards ("the exiled card" of a hideaway ability that triggered
                // twice, CR 607.3): the player plays them one after another, in an order
                // they choose.
                if cards.len() > 1 {
                    let names = cards
                        .iter()
                        .map(|o| crate::prompts::playable_card(self, p, *o))
                        .collect();
                    let order = self.ask_order(p, "Order to play the cards", names);
                    cards = order.into_iter().map(|i| cards[i]).collect();
                }
                for o in cards {
                    // Gone, or not to be played now (CR 608.2d): a land in another player's
                    // turn, a spell without a target.
                    if !self.is_live(o)
                        || *optional
                            && !crate::casting::could_play_during_resolution(self, p, o, *free)
                    {
                        continue;
                    }
                    let prompt = || crate::prompts::whether_to(self, p, "Play", o, *free);
                    if let Some(prompt) = optional.then(prompt) {
                        if !self.ask_yes_no(p, Some(o), &prompt, true) {
                            continue;
                        }
                        crate::once_each_turn::chosen(self, ctx);
                    }
                    played |= crate::casting::play_during_resolution(self, p, o, *free).is_ok();
                }
                // "You may play that card without paying its mana cost. If you don't, ...":
                // whether a card was played.
                ctx.prev_happened = played;
                if *optional {
                    crate::once_each_turn::performed(self, ctx, offer, played);
                }
            }
            Effect::GrantPlayPermission {
                who,
                what,
                duration,
                free,
            } => {
                let p = self.eval_player(who, ctx).unwrap_or(ctx.controller);
                let objs = self.resolve_objects(what, ctx);
                let before = self.play_grants.len();
                crate::casting::grant_play_permission(
                    self,
                    p,
                    objs,
                    duration.clone(),
                    *free,
                    ctx.source,
                );
                // "When you play a card this way" (see `permissions::PermissionUse`).
                crate::permissions::note_way(self, before, ctx);
            }
            Effect::WithPlayTerms { terms, effect } => {
                // The permissions the effect gives come with the terms.
                let before = self.play_grants.len();
                // Spells cast as the effect resolves are cast with the terms too.
                crate::permissions::with_resolution_terms(self, terms, |g| g.exec(effect, ctx));
                for g in self.play_grants.iter_mut().skip(before) {
                    g.terms.merge(terms);
                    if terms.controller_duration {
                        g.terms.duration_player = Some(ctx.controller);
                    }
                    if terms.until_another {
                        g.terms.given_by_link = Some(ctx.link);
                    }
                }
                crate::permissions::given(self, before);
            }
            Effect::BecomeMonarch { who } => {
                if let Some(p) = self.eval_player(who, ctx) {
                    crate::designations::become_monarch(self, p);
                }
            }
            Effect::TakeInitiative { who } => {
                if let Some(p) = self.eval_player(who, ctx) {
                    crate::designations::take_initiative(self, p);
                }
            }
            Effect::KeywordAction {
                action,
                who,
                what,
                n,
            } => {
                crate::keyword_actions::perform(self, *action, who, what, n, ctx);
            }
            Effect::KeywordActionEx(spec) => crate::kwa::perform_spec(self, spec, ctx),
            Effect::ChangeText {
                what,
                words,
                exclude,
                duration,
            } => {
                let objs = self.resolve_objects(what, ctx);
                crate::text_change::exec_change_text(self, objs, *words, exclude, duration, ctx);
            }
            Effect::ExileUntil { what, until } => {
                let objs = self.resolve_objects(what, ctx);
                crate::until::exec_exile_until(self, objs, until, ctx);
            }
            Effect::PhaseOutUntil {
                what,
                until,
                tapped,
            } => {
                let objs = self.resolve_objects(what, ctx);
                let before = self.phased_in_permanents();
                crate::until::exec_phase_out_until(self, objs, until, *tapped, ctx);
                self.record_phased_out(before, ctx);
            }
            Effect::SelfReplace {
                replacement,
                effect,
            } => {
                // CR 614.15: a self-replacement effect applies to this effect's own events,
                // before other replacement effects (CR 616.1a).
                let mut def = crate::prevention::lock_def(self, replacement, ctx);
                def.self_replacement = true;
                let id = self.new_effect_id();
                let ts = self.new_timestamp();
                self.replacements.push(ReplacementInstance {
                    id,
                    source: ctx.source,
                    controller: ctx.controller,
                    timestamp: ts,
                    duration: Duration::Permanent,
                    def,
                    uses: None,
                    objects: None,
                    remaining: None,
                });
                self.exec(effect, ctx);
                self.replacements.retain(|r| r.id != id);
            }
            Effect::ChooseSource { who, filter, var } => {
                crate::prevention::exec_choose_source(self, who, filter, *var, ctx);
            }
            Effect::NextSpell {
                filter,
                mods,
                expires,
            } => {
                crate::next_spell::exec_next_spell(self, filter, mods, expires, ctx);
            }
            Effect::RollDice(spec) => crate::dice::roll(self, spec, ctx),
            Effect::Piles(action) => crate::piles::perform(self, action, ctx),
            Effect::Exchange(spec) => crate::exchange::perform(self, spec, ctx),
            Effect::Procedure(p) => crate::procedures::perform(self, p, ctx),
            Effect::FlipCoins(spec) => crate::dice::flip(self, spec, ctx),
            Effect::Custom(name) => crate::custom::custom_effect(self, name, ctx),
            Effect::TokensEnterWithCounters { counters, effect } => {
                crate::tokens::enter_with_counters(self, counters, effect, ctx)
            }
            Effect::TokensEnterAttached { to, effect } => {
                let to = self.resolve_sel(to, ctx).into_iter().next();
                let prev = self.token_attach.replace(to);
                self.exec(effect, ctx);
                self.token_attach = prev;
            }
        }
    }

    /// The instructions that create a continuous, replacement or prevention effect, and those
    /// about a permanent that enters as a copy with something more to do (a part of
    /// [`Self::exec_effect`]).
    fn create_effect(&mut self, e: &Effect, ctx: &mut Ctx) {
        match e {
            Effect::Modify {
                what,
                mods,
                duration,
            } => {
                // CR 611.2b: a "for as long as" duration that already ended means the
                // effect does nothing (one that ended while the ability waited: see
                // `exec`). One about the affected objects, "for as long as that creature
                // has a bounty counter on it", is checked for them below.
                let about_affected = matches!(duration, Duration::WhileCondition(_));
                if !about_affected && self.effect_expired(duration, ctx.source, ctx.controller) {
                    return;
                }
                // CR 702.26e: a phased-out permanent isn't among the objects it affects,
                // even one it names specifically.
                let objs: Vec<ObjectId> = self
                    .resolve_objects(what, ctx)
                    .into_iter()
                    .flat_map(|o| self.all_found_after_move(o, ctx))
                    .filter(|o| self.is_live(*o) && !crate::kw::phasing::is_phased_out(self, *o))
                    .collect();
                ctx.set_var(
                    vars::MODIFIED,
                    objs.iter().map(|o| Entity::Object(*o)).collect(),
                );
                if objs.is_empty() {
                    return;
                }
                if let Duration::WhileCondition(c) = duration {
                    let mut c2 = ctx.clone();
                    c2.set_var(
                        vars::AFFECTED,
                        objs.iter().map(|o| Entity::Object(*o)).collect(),
                    );
                    if !self.eval_cond(c, &c2) {
                        return;
                    }
                }
                // CR 608.2h: P/T values are determined once, as the effect is created. One
                // that depends on each affected object ("becomes an artifact creature with
                // power and toughness each equal to its mana value") is determined for each
                // of them (`vars::AFFECTED`, as for static abilities).
                let per_object = mods.iter().any(|m| {
                    let computed = |v: &Value| !matches!(v, Value::Const(_));
                    match m {
                        Modification::ModifyPT(p, t) => computed(p) || computed(t),
                        Modification::SetPT(p, t) => {
                            p.as_ref().is_some_and(computed) || t.as_ref().is_some_and(computed)
                        }
                        _ => false,
                    }
                });
                let ts = self.new_timestamp();
                let parts: Vec<(Option<ObjectId>, Vec<Modification>)> = if per_object {
                    let mut parts = Vec::with_capacity(objs.len());
                    for o in &objs {
                        let mut c = ctx.clone();
                        c.set_var(vars::AFFECTED, vec![Entity::Object(*o)]);
                        parts.push((Some(*o), self.fix_mods(mods, &c)));
                    }
                    parts
                } else {
                    let fixed = self.fix_mods(mods, ctx);
                    // CR 612.5: an exchange of text boxes gives each object the other's
                    // text.
                    match crate::text_change::exchange_mods(self, &objs, &fixed) {
                        Some(v) => {
                            let mut parts = Vec::with_capacity(v.len());
                            for (o, mut m) in v {
                                crate::ability_grants::in_exchanged_text(self, &mut m);
                                parts.push((Some(o), m));
                            }
                            parts
                        }
                        None => vec![(None, fixed)],
                    }
                };
                let first = self.effects.len();
                let duration = crate::duration_refs::bind_duration_objects(self, duration, ctx);
                for (o, part) in parts {
                    let id = self.new_effect_id();
                    self.effects.push(ContinuousEffect {
                        id,
                        source: ctx.source,
                        controller: ctx.controller,
                        timestamp: ts,
                        duration: duration.clone(),
                        affected: Affected::Objects(match o {
                            Some(o) => vec![o],
                            None => objs.clone(),
                        }),
                        mods: part,
                        layer1: None,
                        created_turn: self.turn.number,
                    });
                }
                self.dirty = true;
                // CR 113.11: not for an object that can't have an ability it adds.
                crate::kw::cant_have::drop_ungrantable_keywords(self, first);
                // CR 205.3d: nor a subtype it can't have as the effect begins.
                let created: Vec<u32> = self.effects[first..].iter().map(|e| e.id).collect();
                crate::subtype_gain::lock_ungainable_parts(self, |e| created.contains(&e.id));
            }
            Effect::AddRestriction {
                restriction,
                duration,
            } => {
                let objects = self.lock_restriction_objects(restriction, ctx);
                // "For as long as they control it": the players a condition about the
                // affected objects names are those as the effect begins.
                let duration = &match duration {
                    Duration::WhileCondition(Condition::SelMatches(s, f)) if matches!(s, Sel::Var(v) if *v == vars::AFFECTED) => {
                        Duration::WhileCondition(Condition::SelMatches(
                            s.clone(),
                            self.bind_target_players(f, ctx),
                        ))
                    }
                    // "For as long as that creature has a duty counter on it, ..."
                    // (Immortal Obligation): the object named as the effect begins.
                    Duration::WhileCondition(Condition::SelMatches(
                        s @ (Sel::Var(_) | Sel::Target(_) | Sel::TriggerObject),
                        f,
                    )) => Duration::WhileCondition(Condition::SelMatches(
                        Sel::All(Filter::Objects(self.resolve_objects(s, ctx))),
                        f.clone(),
                    )),
                    d => d.clone(),
                };
                // CR 611.2b: a "for as long as" duration that already ended (one about the
                // objects it applies to, "for as long as it remains tapped", is checked
                // for them; one that ended while the ability waited: see `exec`).
                if self.rule_effect_expired(duration, ctx.source, ctx.controller, &objects) {
                    return;
                }
                let id = self.new_effect_id();
                let ts = self.new_timestamp();
                self.rule_effects.push(RuleEffect {
                    id,
                    source: ctx.source,
                    controller: ctx.controller,
                    timestamp: ts,
                    duration: duration.clone(),
                    restriction: self.fix_restriction(restriction, ctx),
                    objects,
                });
                self.dirty = true;
            }
            Effect::AddPlayerEffect {
                who,
                effect,
                duration,
            } => {
                let players = self.eval_players(who, ctx);
                let id = self.new_effect_id();
                let ts = self.new_timestamp();
                let mut effect = effect.clone();
                // "protection from that player", "protection from the color of your choice":
                // the player or color as the effect begins.
                if let PlayerModification::ProtectionFrom(f) | PlayerModification::HexproofFrom(f) =
                    &mut effect
                {
                    *f = self.bind_target_players(f, ctx);
                    crate::choices::lock_filter(self, f, ctx);
                }
                // CR 608.2h: amounts are determined as the effect begins.
                crate::kw::spell_cost_grammar::lock_player_effect(self, &mut effect, ctx);
                // "from that player's graveyard": that player, as the effect begins.
                crate::permissions::lock_permission_players(self, &mut effect, ctx);
                // "The next time target creature adapts this turn": that creature.
                crate::game_rules::lock(self, &mut effect, ctx);
                self.player_effects.push(PlayerEffect {
                    id,
                    players,
                    controller: ctx.controller,
                    timestamp: ts,
                    duration: duration.clone(),
                    source: ctx.source,
                    effect,
                });
                self.dirty = true;
            }
            Effect::AddReplacement {
                def,
                duration,
                uses,
            } => {
                let id = self.new_effect_id();
                let ts = self.new_timestamp();
                let objects = self.lock_replacement_objects(def, ctx);
                // Once locked onto specific objects, references to the resolving
                // ability's targets/variables can't be evaluated later (the instance is
                // matched without them), so they're dropped from the stored filter.
                let def = &match objects {
                    Some(_) => unlock_replacement_def(def),
                    None => def.clone(),
                };
                let remaining = match &def.action {
                    ReplacementAction::PreventAmount(v)
                    | ReplacementAction::PreventAndThen(Some(v), _)
                    | ReplacementAction::RedirectNext(_, v) => {
                        Some(self.eval_value(v, ctx).max(0) as u32)
                    }
                    _ => None,
                };
                // Chosen objects the effect refers to are locked in (CR 609.7b, 611.2c).
                let def = &crate::prevention::lock_def(self, def, ctx);
                // "instead look at the top X cards of your library" (Aladdin's Lamp): the
                // value of X of the ability that created it (CR 107.3).
                let def = &crate::prevention::lock_x(def, ctx);
                self.replacements.push(ReplacementInstance {
                    id,
                    source: ctx.source,
                    controller: ctx.controller,
                    timestamp: ts,
                    duration: duration.clone(),
                    def: def.clone(),
                    uses: *uses,
                    objects,
                    remaining,
                });
            }
            Effect::EnterCopyExtra {
                only_if,
                mods,
                effect,
            } => {
                let saved = ctx.clone();
                if let Some(e) = ctx.entering.as_mut() {
                    e.copy_extras.push(crate::copy_rules::CopyExtra {
                        ctx: {
                            let mut c = saved;
                            c.entering = None;
                            c
                        },
                        only_if: only_if.clone(),
                        mods: mods.clone(),
                        effect: (**effect).clone(),
                    });
                }
            }
            Effect::PreventDamage {
                to,
                amount,
                duration,
                combat_only,
                then,
            } => {
                let targets = self.resolve_sel(to, ctx);
                for t in targets {
                    let id = self.new_effect_id();
                    let ts = self.new_timestamp();
                    let (to_players, to_objects, objects) = match t {
                        Entity::Player(p) => (Some(player_filter_const(p)), None, None),
                        Entity::Object(o) => (None, Some(Filter::Any), Some(vec![o])),
                    };
                    let action = match (amount, then) {
                        (Some(v), None) => ReplacementAction::PreventAmount(Value::Const(
                            self.eval_value(v, ctx) as i32,
                        )),
                        (None, None) => ReplacementAction::Prevent,
                        (v, Some(e)) => ReplacementAction::PreventAndThen(
                            v.as_ref()
                                .map(|v| Value::Const(self.eval_value(v, ctx) as i32)),
                            e.clone(),
                        ),
                    };
                    let remaining = match amount {
                        Some(v) => Some(self.eval_value(v, ctx).max(0) as u32),
                        None => None,
                    };
                    self.replacements.push(ReplacementInstance {
                        id,
                        source: ctx.source,
                        controller: ctx.controller,
                        timestamp: ts,
                        duration: duration.clone(),
                        def: ReplacementDef {
                            event: ReplacementEvent::Damage {
                                source: Filter::Any,
                                to_players,
                                to_objects,
                                combat_only: *combat_only,
                            },
                            action,
                            self_replacement: false,
                            optional: false,
                        },
                        uses: None,
                        objects,
                        remaining,
                    });
                }
            }
            Effect::PreventDividedDamage { slot, duration } => {
                // Divisions are kept aligned with the targets that are still legal
                // (CR 608.2b; see `recheck_targets`).
                let targets = ctx.targets.get(*slot as usize).cloned().unwrap_or_default();
                let div = ctx.divided.get(*slot as usize).cloned().unwrap_or_default();
                for (i, t) in targets.into_iter().enumerate() {
                    let n = div.get(i).copied().unwrap_or(0);
                    if n == 0 {
                        continue;
                    }
                    let to = match t {
                        Entity::Player(p) => Sel::Players(PlayerRef::Player(p)),
                        Entity::Object(o) => Sel::All(Filter::Objects(vec![o])),
                    };
                    let shield = Effect::PreventDamage {
                        to,
                        amount: Some(Value::c(n as i32)),
                        duration: duration.clone(),
                        combat_only: false,
                        then: None,
                    };
                    self.exec(&shield, ctx);
                }
            }
            _ => {}
        }
    }

    /// Resolves a selection, making any choices it requires (Sel::Choose).
    pub fn resolve_sel(&mut self, sel: &Sel, ctx: &mut Ctx) -> Vec<Entity> {
        match sel {
            Sel::Choose {
                chooser,
                filter,
                count,
                up_to,
                store,
            } => {
                // CR 601.2b: a choice that defines X was made as X was announced.
                if let Some(chosen) = crate::kw::choice_defining_x::announced(*store, ctx) {
                    return chosen;
                }
                let p = self.eval_player(chooser, ctx).unwrap_or(ctx.controller);
                let n = self.eval_value(count, ctx).max(0) as u32;
                // CR 614.13a: objects entering the battlefield right now, or leaving a zone
                // as they do, can't be chosen.
                let event_cards = crate::merge::choosing_event_cards(self, filter, ctx);
                let mut cands: Vec<ObjectId> = self
                    .objects_matching(filter, event_cards.as_ref().unwrap_or(ctx))
                    .into_iter()
                    // (Not a card put into a hidden zone, CR 400.7j.)
                    .filter(|o| self.obj(*o).stand_in.is_none())
                    .filter(|o| !crate::zones::changing_zones_with_entering(self, *o))
                    // "Return a creature card and a land card from your graveyard to your
                    // hand": two cards.
                    .filter(|o| !crate::one_move::already_put(self, *o))
                    .collect();
                // CR 724.4: a controlled player can't be made to choose cards from
                // outside the game.
                crate::player_control::visible_choices(self, p, &mut cands);
                crate::target_groups::order_together_candidates(self, filter, &mut cands);
                let least = if *up_to { 0 } else { n };
                crate::target_groups::retain_together(
                    self,
                    filter,
                    &mut cands,
                    least as usize,
                    n as usize,
                    ctx,
                );
                // As many as can be chosen together ("with different names").
                let most =
                    crate::target_groups::most_together(self, filter, &cands, n as usize, ctx)
                        as u32;
                let min = least.min(most);
                let prompt = match most {
                    0 => String::new(),
                    _ => crate::prompts::choose(self, p, sel, ctx),
                };
                // CR 406.4: face-down exiled cards the player can't look at are chosen by
                // pile.
                let chosen = crate::zones::choose_objects_together(
                    self,
                    p,
                    ctx.source,
                    &prompt,
                    cands.clone(),
                    min,
                    (most, n),
                );
                // "Choose any number of ... tokens you control with different names": the
                // objects chosen must have the relationship (the player chooses again what
                // completes a choice that doesn't).
                let source = ctx.source;
                let picked: Vec<Entity> = crate::target_groups::fit_together(
                    self,
                    filter,
                    chosen,
                    &cands,
                    min as usize,
                    ctx,
                    &mut |g, c, lo, hi| {
                        crate::zones::choose_objects(g, p, source, &prompt, c, lo, hi)
                    },
                )
                .into_iter()
                .map(Entity::Object)
                .collect();
                crate::copy_rules::note_chosen_cards(filter, &picked, ctx);
                let picked = crate::merge::found_chosen(self, filter, picked);
                if let Some(v) = store {
                    ctx.vars.insert(*v, picked.clone());
                }
                // "you and target opponent each secretly choose a creature": not shown to
                // the other players until revealed.
                crate::choices::record_secret_objects(self, p, &picked, ctx);
                picked
            }
            Sel::AtRandom {
                filter,
                count,
                store,
            } => {
                let picked: Vec<Entity> = crate::choices::pick_at_random(self, filter, count, ctx)
                    .into_iter()
                    .map(Entity::Object)
                    .collect();
                if let Some(v) = store {
                    ctx.vars.insert(*v, picked.clone());
                }
                picked
            }
            Sel::Union(v) => {
                let mut out = Vec::new();
                for s in v {
                    for e in self.resolve_sel(s, ctx) {
                        if !out.contains(&e) {
                            out.push(e);
                        }
                    }
                }
                out
            }
            Sel::This | Sel::TriggerLki => {
                let v = self.eval_sel(sel, ctx);
                let mut out = Vec::new();
                for e in v {
                    let followed = self.follow_zone_change_trigger_object(e, ctx);
                    // CR 713.8c, 731.3c: the new object a melded or merged permanent
                    // became as it left the battlefield is each of its cards.
                    let found = match followed {
                        Entity::Object(o) if followed != e => crate::merge::found_objects(self, o)
                            .into_iter()
                            .map(Entity::Object)
                            .collect(),
                        _ => vec![followed],
                    };
                    for f in found {
                        if !out.contains(&f) && crate::merge::is_meant(&f, ctx) {
                            out.push(f);
                        }
                    }
                }
                out
            }
            other => self.eval_sel(other, ctx),
        }
    }

    /// While an "as this enters" replacement effect is being applied (CR 614.12a), the
    /// entering object isn't on the battlefield yet. Tapping it or putting counters on it
    /// modifies how it enters (CR 614.1c, 122.6); other effects on it happen as it's put
    /// onto the battlefield. Returns true if `e` was handled that way.
    fn effect_on_entering_object(&mut self, e: &Effect, ctx: &mut Ctx) -> bool {
        match e {
            Effect::Tap { what: Sel::This } => {
                if let Some(em) = ctx.entering.as_mut() {
                    em.tapped = true;
                }
                true
            }
            Effect::AddCounters {
                what: Sel::This,
                kind,
                n,
            } => {
                let k = self.eval_value(n, ctx).max(0) as u32;
                if let Some(em) = ctx.entering.as_mut() {
                    if k > 0 {
                        em.counters.push((kind.clone(), k));
                    }
                }
                true
            }
            Effect::Untap { what: Sel::This }
            | Effect::Modify {
                what: Sel::This, ..
            } => {
                if let Some(em) = ctx.entering.as_mut() {
                    em.on_entry.push(e.clone());
                }
                true
            }
            _ => false,
        }
    }

    /// CR 400.7e: an ability that triggers when an object moves from one zone to another
    /// can find the new object it became in the zone it moved to, if that zone is public
    /// ("When ~ dies, return it to its owner's hand"). Information about the object (its
    /// power, etc.) still uses last known information, via `eval_sel`. A merged permanent that
    /// was a token is found though that has ceased to exist: the cards it had are there still
    /// (CR 731.3c, [`crate::merge::found_objects`]).
    pub(crate) fn follow_zone_change_trigger_object(&self, e: Entity, ctx: &Ctx) -> Entity {
        let Entity::Object(id) = e else {
            return e;
        };
        if self.is_live(id) {
            return e;
        }
        let Some(ev) = ctx.event.as_ref() else {
            return e;
        };
        match (ev.lki, ev.object) {
            (Some(old), Some(new)) if old == id && new != id => {
                let o = self.obj(new);
                let merged = self.merges.left_together.contains_key(&new);
                let ceased = o.ceased_in.filter(|_| merged);
                let zone = ceased.map_or(o.zone, |z| Zone::of_kind(z, o.owner));
                if zone.is_public() && zone != Zone::Nowhere {
                    Entity::Object(new)
                } else {
                    e
                }
            }
            _ => e,
        }
    }

    /// The objects an instruction to move `what` moves for `o`, one of the objects `what`
    /// selects: `o`, or what it became when an earlier part of the effect or the cost moved
    /// it ([`Self::all_found_after_move`]).
    pub(crate) fn found_to_move(&self, what: &Sel, o: ObjectId, ctx: &Ctx) -> Vec<ObjectId> {
        let e = Entity::Object(o);
        let found = self.found_after_move(e, ctx);
        match crate::zones::target_not_source_moved(ctx, what, e, found) {
            Entity::Object(n) if n != o => crate::merge::found_objects(self, n),
            Entity::Object(n) => vec![n],
            Entity::Player(_) => vec![],
        }
    }

    /// The cards among `objs`, those `what` selects, that an instruction to cast or play them
    /// finds: not what has left the zone it was in, which is another object now (CR 400.7),
    /// unless an earlier part of the effect or the cost moved it ([`Self::found_to_move`]), nor
    /// what was put into a hidden zone (CR 400.7j).
    fn found_to_play(&self, what: &Sel, objs: Vec<ObjectId>, ctx: &Ctx) -> Vec<ObjectId> {
        let mut found: Vec<ObjectId> = Vec::with_capacity(objs.len());
        for o in (objs.into_iter()).flat_map(|o| self.found_to_move(what, o, ctx)) {
            if self.is_live(o) && self.obj(o).stand_in.is_none() && !found.contains(&o) {
                found.push(o);
            }
        }
        found
    }

    /// [`Self::found_after_move`], each of the cards and tokens a melded or merged permanent
    /// became if an earlier part of the effect or the cost moved it (CR 713.8c, 731.3c:
    /// "exile target creature ... and put a hit counter on that card").
    pub(crate) fn all_found_after_move(&self, o: ObjectId, ctx: &Ctx) -> Vec<ObjectId> {
        match self.found_after_move(Entity::Object(o), ctx) {
            Entity::Object(n) if n != o => crate::merge::found_objects(self, n),
            _ => vec![o],
        }
    }

    /// [`Self::all_found_after_move`] for each object of `es`; players stay.
    pub(crate) fn found_after_moves(&self, es: Vec<Entity>, ctx: &Ctx) -> Vec<Entity> {
        let mut out = Vec::with_capacity(es.len());
        for e in es {
            match e {
                Entity::Object(o) => {
                    for n in self.all_found_after_move(o, ctx) {
                        // (Found through more than one of the cards of one permanent.)
                        if n == o || !out.contains(&Entity::Object(n)) {
                            out.push(Entity::Object(n));
                        }
                    }
                }
                p => out.push(p),
            }
        }
        out
    }

    /// CR 400.7j: an object an earlier part of the same effect moved to a public zone can
    /// be found by later parts of it ("Exile target creature and put two time counters on
    /// it"): the object it became, when that instruction recorded it. So can an object the
    /// cost moved; the ability's source only when a cost part about the source itself
    /// moved it ([`crate::zones::COST_MOVED_SELF`]): "Exile ~" after ~ was sacrificed to
    /// pay "Sacrifice a creature" leaves it in the graveyard (Ghost Council of Orzhova's
    /// ruling).
    pub(crate) fn found_after_move(&self, e: Entity, ctx: &Ctx) -> Entity {
        let Entity::Object(o) = e else {
            return e;
        };
        if self.is_live(o) {
            return e;
        }
        let now = self.current(o);
        let recorded = |v: &Var| {
            ctx.vars
                .get(v)
                .is_some_and(|v| v.contains(&Entity::Object(now)))
        };
        // What the cost of the spell or ability moved to a public zone ("Sacrifice ~: ...
        // Return ~ to the battlefield ...", CR 400.7j), and "~" after an earlier
        // instruction about ~ itself moved it, even if later instructions acted on other
        // objects ("Return this card from your graveyard to the battlefield. You may put an
        // Aura card ... onto the battlefield attached to it. If you don't, exile this
        // creature.").
        let by_cost = if ctx.source == Some(o) {
            recorded(&crate::zones::COST_MOVED_SELF)
        } else {
            recorded(&crate::zones::COST_MOVED)
        };
        let moved = recorded(&vars::IT)
            || by_cost
            || (ctx.source == Some(o) && recorded(&crate::zones::SOURCE_MOVED));
        if moved && !matches!(self.obj(now).zone, Zone::Hand(_) | Zone::Library(_)) {
            Entity::Object(now)
        } else {
            e
        }
    }

    pub fn resolve_objects(&mut self, sel: &Sel, ctx: &mut Ctx) -> Vec<ObjectId> {
        self.resolve_sel(sel, ctx)
            .into_iter()
            .filter_map(|e| e.object())
            .collect()
    }

    /// The permanents that are phased in.
    fn phased_in_permanents(&self) -> Vec<ObjectId> {
        self.battlefield
            .iter()
            .copied()
            .filter(|o| !self.obj(*o).phased_out)
            .collect()
    }

    /// Records the permanents of `before` that are now phased out as "phased out this
    /// way" ([`vars::PHASED_OUT`]).
    fn record_phased_out(&mut self, before: Vec<ObjectId>, ctx: &mut Ctx) {
        let now: Vec<Entity> = before
            .into_iter()
            .filter(|o| self.is_live(*o) && self.obj(*o).phased_out)
            .map(Entity::Object)
            .collect();
        ctx.set_var(vars::PHASED_OUT, now);
    }

    /// "~ deals 4 damage to any target and 2 damage to you": one instruction, whose damage is
    /// dealt at the same time (`trigger_timing::deals_damage_together`), so a player it's
    /// dealt to twice loses life once (register `damage-life-loss-per-source`). Whether `v`
    /// is one.
    fn deal_together(&mut self, v: &[Effect], ctx: &mut Ctx) -> bool {
        if !crate::trigger_timing::deals_damage_together(v) {
            return false;
        }
        let mut srcs: Vec<ObjectId> = Vec::new();
        let mut evs = Vec::new();
        for e in v {
            if let Effect::DealDamage { source, amount, to } = e {
                let (s, d) = self.damage_events(source, amount, to, ctx);
                srcs.extend(
                    s.into_iter()
                        .filter(|x| !srcs.contains(x))
                        .collect::<Vec<_>>(),
                );
                evs.extend(d);
            } else {
                // What the sentence's later parts are worked out from.
                self.exec(e, ctx);
            }
        }
        ctx.reflexive_times = None;
        ctx.only_started = false;
        self.deal_and_record(&srcs, evs, ctx);
        true
    }

    /// Whether the condition of "If [cond], [then]" holds. "When you do" (compiled as this
    /// condition on a reflexive trigger) asks whether the action's event happened, not only
    /// whether it was started (CR 603.12; Ajani, Nacatl Avenger's ruling).
    pub(crate) fn if_holds(&self, cond: &Condition, then: &Effect, ctx: &mut Ctx) -> bool {
        let done = ctx.prev_happened;
        if ctx.only_started && is_reflexive(then) {
            ctx.prev_happened = false;
        }
        let holds = self.eval_cond(cond, ctx);
        ctx.prev_happened = done;
        holds
    }

    /// The sources of a "[source] deals [amount] damage to [recipients]" instruction, and the
    /// damage each would deal to each recipient.
    fn damage_events(
        &mut self,
        source: &Sel,
        amount: &Value,
        to: &Sel,
        ctx: &mut Ctx,
    ) -> (Vec<ObjectId>, Vec<(ObjectId, Entity, u32)>) {
        // "Each creature you control deals damage equal to its power to ...": every
        // one of those objects deals its own damage, all at the same time (CR
        // 120.2); the amount is evaluated for each of them (`vars::AFFECTED`).
        let multi = matches!(source, Sel::All(_) | Sel::Union(_));
        let srcs: Vec<ObjectId> = if multi {
            let v = self.resolve_objects(source, ctx);
            match source {
                // "Equipped creature has '..., Unattach ~: It deals 1 damage ...'"
                // (Razor Boomerang): the granter deals the damage even if it has
                // left the battlefield, as it last existed there (CR 608.2h).
                Sel::All(Filter::Objects(ids))
                    if v.is_empty() && crate::granted_by::is_bound_granter(source) =>
                {
                    ids.clone()
                }
                _ => v,
            }
        } else if matches!(source, Sel::Var(_)) {
            // "Create an X/X ... token. It deals X damage to you." with several
            // tokens created (Anointed Procession): each of them deals the damage
            // (Chainer's Torment's rulings).
            self.resolve_objects(source, ctx)
        } else {
            self.damage_source(source, ctx).into_iter().collect()
        };
        // An object that has left isn't dealt damage (CR 400.7).
        //
        // "Each of those creatures deals damage ... to the other" (Grim Contest): each source
        // has a recipient of its own, found as the amount is.
        let own_recipients = matches!(source, Sel::Union(_))
            && format!("{to:?}").contains(&format!("{:?}", Sel::Var(vars::AFFECTED)));
        let mut recipients = Vec::new();
        if !own_recipients {
            let r = self.resolve_sel(to, ctx);
            recipients = self.all_present_entities(r);
        }
        let mut evs = Vec::new();
        for &src in &srcs {
            // Only the several-sources form binds "its" (the compiler reads it
            // as `vars::AFFECTED` there); a single source leaves the variables
            // as they are.
            let saved = multi.then(|| ctx.vars.insert(vars::AFFECTED, vec![Entity::Object(src)]));
            if own_recipients {
                let r = self.resolve_sel(to, ctx);
                recipients = self.all_present_entities(r);
            }
            let n = self.eval_value(amount, ctx).max(0) as u32;
            match saved {
                Some(Some(v)) => {
                    ctx.vars.insert(vars::AFFECTED, v);
                }
                Some(None) => {
                    ctx.vars.remove(&vars::AFFECTED);
                }
                None => {}
            }
            evs.extend(recipients.iter().map(|r| (src, *r, n)));
        }
        (srcs, evs)
    }

    /// Deals the damage `evs` from `srcs` at the same time, as one event (CR 120.4), and
    /// records what was dealt for the instructions that follow.
    fn deal_and_record(
        &mut self,
        srcs: &[ObjectId],
        evs: Vec<(ObjectId, Entity, u32)>,
        ctx: &mut Ctx,
    ) {
        if srcs.is_empty() {
            return;
        }
        let before = self.events.len();
        let last = std::mem::take(&mut self.end.followups.damage_is_last);
        self.deal_damage_events(evs, false, !last);
        self.record_damaged(srcs, before, ctx);
        // "The damage dealt this way": the total actually dealt to all the
        // recipients, as modified by replacement and prevention (CR 120.4b).
        ctx.set_prev_value(
            self.events[before.min(self.events.len())..]
                .iter()
                .map(|e| match e {
                    Event::Damage { source, amount, .. } if srcs.contains(source) => *amount as i64,
                    _ => 0,
                })
                .sum(),
        );
        // "The excess damage dealt this way" (CR 120.10).
        let from = before.min(self.events.len());
        let excess = crate::excess_damage::excess_in(&self.events[from..]);
        ctx.nums.insert(vars::EXCESS, excess);
    }

    /// Records the objects that were actually dealt damage by `src` since event index
    /// `before` (after replacement and prevention) as "dealt damage this way"
    /// ([`vars::DAMAGED`]) and as the previous effect's affected objects.
    fn record_damaged(&mut self, srcs: &[ObjectId], before: usize, ctx: &mut Ctx) {
        let mut damaged: Vec<Entity> = Vec::new();
        let mut players: Vec<Entity> = Vec::new();
        for ev in &self.events[before.min(self.events.len())..] {
            if let Event::Damage {
                source,
                target,
                amount,
                ..
            } = ev
            {
                if !srcs.contains(source) || *amount == 0 {
                    continue;
                }
                let list = match target {
                    Entity::Object(_) => &mut damaged,
                    Entity::Player(_) => &mut players,
                };
                if !list.contains(target) {
                    list.push(*target);
                }
            }
        }
        ctx.prev_affected = damaged.clone();
        ctx.set_var(vars::DAMAGED, damaged);
        ctx.set_var(vars::DAMAGED_PLAYERS, players);
    }

    /// The source of damage for an effect: the named object, or the resolving object's
    /// source (CR 120.2, 609.7). Uses last known information if it has left.
    pub(crate) fn damage_source(&mut self, sel: &Sel, ctx: &mut Ctx) -> Option<ObjectId> {
        match sel {
            Sel::None | Sel::This => ctx
                .stack_obj
                .filter(|s| self.obj(*s).is_spell())
                .or_else(|| crate::zones::aura_as_it_was(ctx))
                .or(ctx.source),
            other => self.resolve_objects(other, ctx).into_iter().next(),
        }
    }

    /// Evaluates dynamic values in modifications once, at resolution (CR 608.2h, 611.2c).
    pub fn fix_mods(&mut self, mods: &[Modification], ctx: &Ctx) -> Vec<Modification> {
        // "gain [keywords] until end of turn if [objects] have them" (CR 702.1c): which
        // keywords is determined as the effect is created.
        let mut fixed: Vec<Modification> = Vec::with_capacity(mods.len());
        // The fresh links handed out for this effect (CR 607.5).
        let mut links = Vec::new();
        for m in mods {
            match m {
                // "If there are seven or more cards in your graveyard, choose a color.
                // Creatures you control also gain protection from the chosen color" (Aven
                // Warcraft) with no color chosen: an ability that refers to an undefined
                // choice isn't gained at all (CR 607.5a; Sanctuary Blade's ruling).
                Modification::AddKeyword(k)
                    if k.filter.as_ref().is_some_and(|f| {
                        let chosen = self.chosen_by_now(ctx);
                        crate::choices::filter_refers_to_undefined_choice(f, chosen)
                    }) => {}
                // "It ... gains \"enchant creature put onto the battlefield with this Aura.\""
                // of a copy of Animate Dead: linked to the ability that gives it (CR 607.5).
                Modification::AddKeyword(k)
                    if ctx.link != 0
                        && k.kind == KeywordKind::Enchant
                        && k.filter.as_ref().is_some_and(refers_to_linked) =>
                {
                    let kind = AbilityKind::Keyword(k.clone());
                    fixed.push(Modification::AddAbility(AbilityDef::with_link(
                        kind,
                        k.kind.name(),
                        ctx.link,
                    )))
                }
                Modification::AddKeywordsOf { kinds, from } => fixed.extend(
                    crate::layers::keywords_of(self, kinds, from, ctx)
                        .into_iter()
                        .map(Modification::AddKeyword),
                ),
                // "landwalk of each of the land types of the sacrificed land" (Excavator):
                // one landwalk per land type it had as it last existed (CR 702.14a, 608.2h).
                Modification::AddKeyword(k)
                    if k.kind == KeywordKind::Landwalk
                        && matches!(&k.filter, Some(Filter::Custom(n))
                            if n.as_str() == crate::oracle::patterns::statics_4::LAND_TYPES_OF_SACRIFICED) =>
                {
                    let mut types: Vec<smol_str::SmolStr> = Vec::new();
                    for e in ctx.vars.get(&vars::SACRIFICED).into_iter().flatten() {
                        if let Some(o) = e.object() {
                            for t in &self.obj(o).chars.subtypes {
                                if crate::types::is_land_type(t) && !types.contains(t) {
                                    types.push(t.clone());
                                }
                            }
                        }
                    }
                    fixed.extend(types.into_iter().map(|t| {
                        let mut k = k.clone();
                        k.text = Some(format!("{}walk", t.to_lowercase()).into());
                        k.filter = Some(Filter::Subtype(t));
                        Modification::AddKeyword(k)
                    }));
                }
                // "gains all activated abilities of target creature until end of turn":
                // the abilities it has as the effect is created (CR 608.2h).
                Modification::AddAbilitiesOf { from, which, terms } => fixed.extend(
                    crate::ability_grants::snapshot(self, from, which, terms, ctx, &mut links),
                ),
                // Referents of the granted ability fixed as the effect is created
                // (`granted_captures.rs`).
                Modification::AddAbility(a) if crate::granted_captures::mentions(a) => fixed.push(
                    Modification::AddAbility(crate::granted_captures::bind(self, a, ctx)),
                ),
                other => fixed.push(other.clone()),
            }
        }
        let mods = fixed;
        mods.iter()
            .map(|m| match m {
                Modification::ModifyPT(p, t) => Modification::ModifyPT(
                    Value::Const(self.eval_value(p, ctx) as i32),
                    Value::Const(self.eval_value(t, ctx) as i32),
                ),
                Modification::SetPT(p, t) => Modification::SetPT(
                    p.as_ref()
                        .map(|v| Value::Const(self.eval_value(v, ctx) as i32)),
                    t.as_ref()
                        .map(|v| Value::Const(self.eval_value(v, ctx) as i32)),
                ),
                Modification::SetController(r) => match self.eval_player(r, ctx) {
                    Some(p) => Modification::SetController(player_const(p)),
                    None => m.clone(),
                },
                // "Protection from each of your opponents" (CR 702.16k): protection from
                // players, who are determined as the effect is created; it doesn't follow
                // the permanent's controller.
                Modification::AddKeyword(k)
                    if k.kind == KeywordKind::Protection
                        && matches!(k.filter, Some(Filter::ControlledBy(PlayerRel::Opponent))) =>
                {
                    let opponents = self
                        .player_ids()
                        .into_iter()
                        .filter(|q| self.are_opponents(ctx.controller, *q))
                        .map(PlayerFilter::Is)
                        .collect();
                    let mut k = k.clone();
                    k.filter = Some(Filter::ControllerMatches(Box::new(PlayerFilter::Or(
                        opponents,
                    ))));
                    Modification::AddKeyword(k)
                }
                // "gain protection from that player": the player as the effect begins.
                Modification::AddKeyword(k)
                    if matches!(&k.filter, Some(Filter::ControlledByPlayer(_))) =>
                {
                    let mut k = k.clone();
                    k.filter = k.filter.as_ref().map(|f| self.bind_target_players(f, ctx));
                    Modification::AddKeyword(k)
                }
                // "Protection from each of that permanent's colors": the colors it has as
                // the effect is created (CR 608.2h), one quality per color (CR 702.16g).
                Modification::AddKeyword(k)
                    if matches!(&k.filter, Some(Filter::SharesColor(sel))
                        if !matches!(**sel, Sel::This)) =>
                {
                    let mut k = k.clone();
                    if let Some(Filter::SharesColor(sel)) = &k.filter {
                        let colors = self
                            .eval_sel(sel, ctx)
                            .iter()
                            .filter_map(|e| e.object())
                            .fold(ColorSet::NONE, |acc, o| acc.union(self.obj(o).chars.colors));
                        k.filter = Some(Filter::Or(
                            Color::ALL
                                .iter()
                                .filter(|c| colors.contains(**c))
                                .map(|c| Filter::Color(*c))
                                .collect(),
                        ));
                    }
                    Modification::AddKeyword(k)
                }
                // Values chosen for the source are locked in as the effect is created
                // (CR 608.2h, 607.2d).
                Modification::AddKeyword(k)
                    if k.filter
                        .as_ref()
                        .is_some_and(crate::choices::filter_mentions_choice) =>
                {
                    let mut k = k.clone();
                    if let (Some(f), Some(chosen)) = (k.filter.as_ref(), self.chosen_by_now(ctx)) {
                        k.filter = Some(crate::choices::bind_choices(f, chosen));
                    }
                    Modification::AddKeyword(k)
                }
                // "~ becomes that color" after "Add one mana of any color": the color of
                // the mana just added (locked in now).
                Modification::Custom { name, .. }
                    if name == crate::kw::mana_ability_added::BECOMES_COLOR_ADDED =>
                {
                    match crate::kw::mana_ability_added::added_colors(ctx) {
                        Some(cs) => Modification::SetColors(cs),
                        None => m.clone(),
                    }
                }
                Modification::SetChosenColor => {
                    match self.chosen_by_now(ctx).and_then(|ch| ch.color) {
                        Some(c) => Modification::SetColors(ColorSet::single(c)),
                        None => m.clone(),
                    }
                }
                Modification::AddChosenColor => {
                    match self.chosen_by_now(ctx).and_then(|ch| ch.color) {
                        Some(c) => Modification::AddColors(ColorSet::single(c)),
                        None => m.clone(),
                    }
                }
                Modification::SetChosenColors => {
                    match self.chosen_by_now(ctx).and_then(|ch| ch.colors) {
                        Some(cs) => Modification::SetColors(cs),
                        None => m.clone(),
                    }
                }
                Modification::AddChosenType => {
                    match self
                        .chosen_by_now(ctx)
                        .and_then(|ch| ch.creature_type.clone().or(ch.basic_land_type.clone()))
                    {
                        Some(t) => Modification::AddSubtypes(vec![t]),
                        None => m.clone(),
                    }
                }
                Modification::SetChosenBasicLandType => {
                    match self
                        .chosen_by_now(ctx)
                        .and_then(|ch| ch.basic_land_type.clone())
                    {
                        Some(t) => Modification::SetBasicLandType(vec![t]),
                        None => m.clone(),
                    }
                }
                // "becomes the second chosen type" (`choices.rs`): locked in likewise.
                Modification::Custom { name, .. } if name == crate::choices::SECOND_CHOSEN_TYPE => {
                    match self
                        .chosen_by_now(ctx)
                        .and_then(|ch| ch.list.get(1).cloned())
                        .filter(|t| crate::types::is_basic_land_type(t))
                    {
                        Some(t) => Modification::SetBasicLandType(vec![t]),
                        None => m.clone(),
                    }
                }
                // "except it has this ability" (CR 707.9a): the resolving ability.
                // For a reflexive trigger, the ability that created it (CR 603.12).
                Modification::AddThisAbility => {
                    let ability = ctx
                        .reflexive_parent
                        .as_deref()
                        .cloned()
                        .or_else(|| self.resolving_ability(ctx));
                    match ability {
                        Some(a) => Modification::AddAbility(a),
                        None => m.clone(),
                    }
                }
                other => other.clone(),
            })
            .collect()
    }

    /// What has been chosen for the source of `ctx` by now, by any of its abilities, or (a
    /// delayed ability) what had been when that was created ([`Ctx::choices_then`]).
    fn chosen_by_now<'a>(&'a self, ctx: &'a Ctx) -> Option<&'a crate::object::Choices> {
        ctx.choices_then
            .as_deref()
            .or_else(|| ctx.source.map(|s| &self.obj(s).choices))
    }

    /// The activated or triggered ability on the stack that's resolving with `ctx`.
    fn resolving_ability(&self, ctx: &Ctx) -> Option<Ability> {
        let id = ctx.stack_obj?;
        match self.obj(id).stack.as_deref().map(|si| &si.kind) {
            Some(StackKind::Activated { ability, .. } | StackKind::Triggered { ability, .. }) => {
                Some(ability.clone())
            }
            _ => None,
        }
    }

    /// A restriction locked onto specific objects (see [`Self::lock_restriction_objects`])
    /// applies to exactly those objects: its filter named them through this resolution's
    /// targets or event ("target creature", "that creature"), which aren't available when
    /// the restriction is checked later, so it becomes "any object" (of the locked ones).
    fn fix_restriction(&self, r: &Restriction, ctx: &Ctx) -> Restriction {
        let mut r = r.clone();
        if let Some(f) = restriction_object_filter(&mut r) {
            self.fix_excluded_objects(f, ctx);
            if filter_references_specific(f) {
                *f = Filter::Any;
            } else {
                // "Creatures with power less than or equal to that number can't block this
                // turn": the amount is fixed as the effect begins (CR 608.2h), the class
                // isn't (CR 611.2c).
                self.lock_filter_amounts(f, ctx);
                // "Creatures target player controls don't untap ...": the objects that
                // player controls, whichever they are later.
                *f = self.bind_target_players(f, ctx);
                // "the creature dealt damage [by the targeted creature] can't be
                // regenerated this turn": that creature, as the effect begins.
                *f = crate::prevention::lock_damage_history(self, f, ctx);
                // "Creatures of the creature type of your choice attack this turn if
                // able", "Creatures with mana value of that quality can't block this turn":
                // what was chosen as the effect began (CR 608.2h).
                crate::choices::lock_filter(self, f, ctx);
            }
        }
        // "Target creature blocks this creature this combat if able": both creatures are
        // the objects named as the effect began.
        // Likewise "target creature can't block this creature this turn".
        if let Restriction::MustBlockAttacker { attacker, .. } = &mut r {
            // The creature to be blocked is only named, not affected: the requirement
            // still refers to it if it has become an illegal target (CR 608.2b; Feral
            // Contest: "the second targeted creature is still affected by the blocking
            // restriction").
            if filter_references_specific(attacker) {
                let c2 = self.with_original_targets(ctx);
                *attacker = Filter::Objects(self.named_objects(attacker, &c2));
            }
        }
        if let Restriction::MustBlockAttacker { blocker, attacker }
        | Restriction::CantBeBlockedBy { attacker, blocker } = &mut r
        {
            for f in [blocker, attacker] {
                if filter_references_specific(f) {
                    *f = Filter::Objects(self.named_objects(f, ctx));
                } else {
                    self.lock_filter_amounts(f, ctx);
                    // "creatures that player controls": the players as the effect begins.
                    *f = self.bind_target_players(f, ctx);
                    // "It can't be blocked by creatures of that color this turn": the color
                    // chosen as the effect began (CR 608.2h).
                    crate::choices::lock_filter(self, f, ctx);
                }
            }
        }
        // "That permanent's activated abilities can't be activated this turn": the
        // permanent named as the effect began.
        // "That creature can block up to two additional creatures this turn."
        if let Restriction::CantActivate { sources: f, .. }
        | Restriction::ExtraBlocks { blocker: f, .. } = &mut r
        {
            if filter_references_specific(f) {
                *f = Filter::Objects(self.named_objects(f, ctx));
            }
        }
        // "Spells with the same mana value as that spell": amounts naming the resolving
        // ability's objects are determined as the effect begins (CR 608.2h), as they
        // can't be evaluated later.
        // "Until your next turn, spells with the chosen name can't be cast and lands with the
        // chosen name can't be played": the name chosen as the effect began.
        if let Restriction::CantCast { what, .. } | Restriction::CantPlayLandCards { what, .. } =
            &mut r
        {
            self.lock_filter_amounts(what, ctx);
            self.lock_same_names(what, ctx);
            crate::choices::lock_filter(self, what, ctx);
        }
        // "This turn, creatures can't attack unless their controller pays {X} for each
        // attacking creature they control": X is fixed as the effect begins (CR 608.2h).
        if let Restriction::AttackCost { cost, .. }
        | Restriction::BlockCost { cost, .. }
        | Restriction::BlockCostAgainst { cost, .. } = &mut r
        {
            // The cost still contains {X} (CR 106.6), its X now defined (`defined_x_costs`;
            // X = 0 is a cost of {0}, still a cost, CR 118.5 and War Tax's rulings).
            if let Some(m) = cost.mana.clone().filter(|m| m.has_x()) {
                let rest = m.with_x(0);
                cost.mana = (!rest.symbols.is_empty()).then_some(rest);
                cost.parts.push(CostPart::DefinedX(Value::c(
                    m.x_count() as i32 * ctx.x.max(0),
                )));
            }
        }
        // A restriction on a referenced player ("target player can't play lands this
        // turn") locks onto that player.
        if let Some(pf) = restriction_player_filter(&mut r) {
            self.bind_player_refs(pf, ctx);
        }
        r
    }

    /// Locks the referenced players of a restriction's player filter ("target player",
    /// "the other chosen player"), except those about the affected object ("its
    /// controller" for each creature the requirement applies to).
    fn bind_player_refs(&self, pf: &mut PlayerFilter, ctx: &Ctx) {
        match pf {
            PlayerFilter::Ref(who) => {
                let about_affected = serde_json::to_string(&**who)
                    .is_ok_and(|s| s.contains(&format!("{{\"Var\":{}}}", vars::AFFECTED)));
                if !about_affected {
                    let ps = self.eval_players(who, ctx);
                    *pf = PlayerFilter::Or(ps.into_iter().map(PlayerFilter::Is).collect());
                }
            }
            PlayerFilter::And(v) | PlayerFilter::Or(v) => {
                for x in v {
                    self.bind_player_refs(x, ctx);
                }
            }
            PlayerFilter::Not(x) => self.bind_player_refs(x, ctx),
            _ => {}
        }
    }

    /// "Creatures other than [specific objects]" (Intimidation Bolt: "other creatures
    /// can't attack this turn", other than its target) is a class of objects that can
    /// include objects arriving later (CR 611.2c); the excluded objects are those named as
    /// the effect begins.
    fn fix_excluded_objects(&self, f: &mut Filter, ctx: &Ctx) {
        match f {
            Filter::And(v) => {
                for x in v.iter_mut() {
                    if let Filter::Not(inner) = x {
                        if matches!(**inner, Filter::In(_)) {
                            **inner = Filter::Objects(self.named_objects(inner, ctx));
                        }
                    }
                }
            }
            Filter::Not(inner) if matches!(**inner, Filter::In(_)) => {
                **inner = Filter::Objects(self.named_objects(inner, ctx));
            }
            _ => {}
        }
    }

    /// Replaces "controlled by the target player" in a filter kept beyond this resolution
    /// with the player chosen as that target.
    fn bind_target_players(&self, f: &Filter, ctx: &Ctx) -> Filter {
        match f {
            Filter::ControlledBy(PlayerRel::Target(k)) => {
                let ps = ctx
                    .targets
                    .get(*k as usize)
                    .into_iter()
                    .flatten()
                    .filter_map(|e| match e {
                        Entity::Player(p) => Some(PlayerFilter::Is(*p)),
                        _ => None,
                    })
                    .collect();
                Filter::ControllerMatches(Box::new(PlayerFilter::Or(ps)))
            }
            // "creatures controlled by that player or by that planeswalker's controller":
            // the target player, or the controller of the target permanent, as the effect
            // begins.
            Filter::ControlledBy(PlayerRel::TargetOrController(k)) => {
                let ps = ctx
                    .targets
                    .get(*k as usize)
                    .into_iter()
                    .flatten()
                    .filter_map(|e| match e {
                        Entity::Player(p) => Some(PlayerFilter::Is(*p)),
                        Entity::Object(o) => Some(PlayerFilter::Is(self.obj(*o).controller)),
                    })
                    .collect();
                Filter::ControllerMatches(Box::new(PlayerFilter::Or(ps)))
            }
            // "creatures defending player controls without flying can't block this turn"
            // (The Motherlode, Excavator): the defending player as the effect begins; the
            // creatures are a class (CR 611.2c).
            Filter::ControlledBy(rel @ PlayerRel::Defending) => {
                let ps = self
                    .player_ids()
                    .into_iter()
                    .filter(|p| self.player_rel_matches(*rel, *p, ctx))
                    .map(PlayerFilter::Is)
                    .collect();
                Filter::ControllerMatches(Box::new(PlayerFilter::Or(ps)))
            }
            // "creatures that player controls", "creatures the active player controls":
            // the players as the effect begins.
            Filter::ControlledByPlayer(r) => {
                let ps = self.eval_players(r, ctx);
                Filter::ControllerMatches(Box::new(PlayerFilter::Or(
                    ps.into_iter().map(PlayerFilter::Is).collect(),
                )))
            }
            Filter::And(v) => {
                Filter::And(v.iter().map(|x| self.bind_target_players(x, ctx)).collect())
            }
            Filter::Or(v) => {
                Filter::Or(v.iter().map(|x| self.bind_target_players(x, ctx)).collect())
            }
            other => other.clone(),
        }
    }

    /// Replaces the amounts of a filter's comparisons that refer to the resolving spell's
    /// or ability's objects ("the same mana value as that spell", "X") with their values
    /// now (CR 608.2h).
    fn lock_filter_amounts(&self, f: &mut Filter, ctx: &Ctx) {
        fn refers_to_ctx(v: &Value) -> bool {
            match v {
                Value::X | Value::Var(_) | Value::EventAmount | Value::Chosen => true,
                // The object the restriction is checked for (an attacker for "can't be
                // blocked by creatures with greater power") is compared when checked.
                Value::ManaValueOf(s) | Value::PowerOf(s) | Value::ToughnessOf(s) if matches!(**s, Sel::Var(v) if v == vars::AFFECTED) => {
                    false
                }
                Value::ManaValueOf(s) | Value::PowerOf(s) | Value::ToughnessOf(s) => matches!(
                    **s,
                    Sel::Target(_)
                        | Sel::Var(_)
                        | Sel::TriggerObject
                        | Sel::TriggerLki
                        | Sel::TriggerOtherObject
                        | Sel::TriggerSpell
                ),
                _ => false,
            }
        }
        match f {
            Filter::And(v) | Filter::Or(v) => {
                for x in v {
                    self.lock_filter_amounts(x, ctx);
                }
            }
            Filter::Not(x) => self.lock_filter_amounts(x, ctx),
            Filter::ManaValue(_, v) | Filter::Power(_, v) | Filter::Toughness(_, v)
                if refers_to_ctx(v) =>
            {
                **v = Value::c(self.eval_value(v, ctx) as i32);
            }
            _ => {}
        }
    }

    /// "Spells with the same name as that creature" (Reflector Mage): the names the named
    /// objects had as the effect began, as they last existed if they've left (CR 608.2h),
    /// not the names of what they have become (a returned Clone is "Clone" in its owner's
    /// hand). An object with no name (face down) shares a name with nothing (CR 201.2a).
    fn lock_same_names(&self, f: &mut Filter, ctx: &Ctx) {
        match f {
            Filter::And(v) | Filter::Or(v) => {
                for x in v {
                    self.lock_same_names(x, ctx);
                }
            }
            Filter::Not(x) => self.lock_same_names(x, ctx),
            Filter::SameNameAs(sel)
                if matches!(
                    **sel,
                    Sel::Target(_) | Sel::Var(_) | Sel::TriggerObject | Sel::TriggerLki
                ) =>
            {
                let objs = self.eval_sel_objects(sel, ctx);
                if objs.is_empty() || objs.iter().any(|o| self.obj(*o).chars.all_creature_names) {
                    return;
                }
                let mut names: Vec<Filter> = Vec::new();
                for o in objs {
                    for n in self.obj(o).chars.names() {
                        names.push(Filter::Named(smol_str::SmolStr::new(n)));
                    }
                }
                *f = Filter::Or(names);
            }
            _ => {}
        }
    }

    /// Restrictions naming specific objects ("target creature can't block this turn")
    /// lock onto those objects.
    fn lock_restriction_objects(&self, r: &Restriction, ctx: &Ctx) -> Option<Vec<ObjectId>> {
        let mut r = r.clone();
        let f = restriction_object_filter(&mut r)?;
        self.fix_excluded_objects(f, ctx);
        if filter_references_specific(f) {
            Some(self.named_objects(f, ctx))
        } else {
            None
        }
    }

    /// `ctx` with each target slot left empty by illegal targets (CR 608.2b) refilled with
    /// the targets chosen for it, for wording that only names an illegal target.
    fn with_original_targets(&self, ctx: &Ctx) -> Ctx {
        let mut c = ctx.clone();
        let chosen = ctx
            .stack_obj
            .and_then(|s| self.obj(s).stack.as_deref())
            .map(|si| si.chosen.clone())
            .unwrap_or_default();
        if let [cm] = chosen.as_slice() {
            for (k, slot) in cm.targets.iter().enumerate() {
                if c.targets.len() == k {
                    c.targets.push(slot.clone());
                } else if let Some(t) = c.targets.get_mut(k).filter(|t| t.is_empty()) {
                    *t = slot.clone();
                }
            }
        }
        c
    }

    /// The objects a filter naming specific objects matches as an effect begins.
    fn named_objects(&self, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
        let mut v = self.objects_matching(f, ctx);
        // Targets outside the battlefield ("target spell can't be countered"), and the
        // resolving spell itself ("the damage [this spell deals] can't be prevented").
        let extra = ctx
            .targets
            .iter()
            .flatten()
            .filter_map(|e| e.object())
            .chain(ctx.source);
        for o in extra {
            if !v.contains(&o) && self.matches(o, f, ctx) {
                v.push(o);
            }
        }
        v
    }

    fn lock_replacement_objects(&self, d: &ReplacementDef, ctx: &Ctx) -> Option<Vec<ObjectId>> {
        if let ReplacementEvent::Where { event, .. } = &d.event {
            let inner = ReplacementDef {
                event: (**event).clone(),
                ..d.clone()
            };
            return self.lock_replacement_objects(&inner, ctx);
        }
        let f = match &d.event {
            ReplacementEvent::Destroy(f)
            | ReplacementEvent::Dies(f)
            | ReplacementEvent::EntersBattlefield(f)
            | ReplacementEvent::ProduceMana { filter: f, .. } => f,
            ReplacementEvent::ZoneChange { filter, .. } => filter,
            _ => return None,
        };
        if filter_references_specific(f) {
            // CR 400.7j: an object an earlier part of the effect moved to a public zone
            // ("return target creature card ... If that creature would leave the
            // battlefield, ...") is found as the object it became.
            Some(
                self.eval_filter_specific(f, ctx)
                    .into_iter()
                    .flat_map(|o| self.all_found_after_move(o, ctx))
                    .collect(),
            )
        } else {
            None
        }
    }

    fn eval_filter_specific(&self, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
        match f {
            Filter::In(sel) => self.eval_sel_objects(sel, ctx),
            Filter::Source => ctx.source.into_iter().collect(),
            Filter::And(v) => v
                .iter()
                .flat_map(|x| self.eval_filter_specific(x, ctx))
                .collect(),
            _ => vec![],
        }
    }

    /// Moves objects to a destination (hand, library, battlefield, exile, graveyard).
    pub fn move_to_destination(
        &mut self,
        objs: Vec<ObjectId>,
        to: &Destination,
        ctx: &mut Ctx,
    ) -> Vec<ObjectId> {
        let moves = self.destination_moves(objs, to, ctx);
        self.move_objects(moves).into_iter().flatten().collect()
    }

    /// The moves that put `objs` into `to` (see [`Self::move_to_destination`]), for
    /// moving them together with others at the same time.
    pub fn destination_moves(
        &mut self,
        objs: Vec<ObjectId>,
        to: &Destination,
        ctx: &mut Ctx,
    ) -> Vec<MoveEv> {
        let objs: Vec<ObjectId> = objs
            .into_iter()
            .filter(|o| self.is_live(*o) || self.entry_being_replaced(*o))
            .collect();
        if objs.is_empty() {
            return vec![];
        }
        // "Under its owner's control", "tapped", "with N counters", "your choice of the top
        // or bottom" ...: see `destinations.rs`.
        let dest = self.prepare_destination(to, ctx);
        let mut moves: Vec<MoveEv> = Vec::with_capacity(objs.len());
        for o in &objs {
            let owner = self.obj(*o).owner;
            let mut etb = self.destination_etb(&dest, owner, ctx);
            // "With the noted number and kind of counters on it" (CR 607.2e).
            if to.noted_counters {
                etb.counters
                    .extend(crate::kw::noted_counters::noted_for(self, ctx, *o));
            }
            // "Each player may put a card from their hand onto the battlefield": each card
            // is put there by the player who chose it (CR 101.4, 110.2a).
            let by = crate::kw::each_player_collect::putter(ctx, *o).unwrap_or(ctx.controller);
            moves.push(MoveEv {
                obj: *o,
                to: dest.zone(owner),
                pos: dest.position(),
                cause: MoveCause::Effect,
                by: Some(by),
                etb,
                source: ctx.source,
            });
        }
        moves
    }

    /// The moves that put the cards `searcher` found in a search into `to` (see
    /// [`Self::destination_moves`]): the player who searches is the one the effect
    /// instructs to put them there, so they put them there (CR 110.2a, 701.23a) even
    /// when the search is part of another player's spell or ability ("Its controller may
    /// search their library for a basic land card, put that card onto the battlefield",
    /// Path to Exile; "each player searches their library for a basic land card, puts it
    /// onto the battlefield").
    pub fn found_card_moves(
        &mut self,
        searcher: PlayerId,
        found: Vec<ObjectId>,
        to: &Destination,
        ctx: &mut Ctx,
    ) -> Vec<MoveEv> {
        let mut moves = self.destination_moves(found, to, ctx);
        for m in &mut moves {
            m.by = Some(searcher);
        }
        moves
    }

    /// Who performs `moves`, an effect's moves of `what` onto the battlefield, when `what`
    /// is a player's own choice put under that same player's control: in "[player] puts a
    /// [card] of their choice onto the battlefield" ("each player puts a creature card from
    /// their graveyard onto the battlefield", Exhume; "that player may put an artifact,
    /// creature, or land card from their hand onto the battlefield", Braids, Conjurer
    /// Adept) that player, not the effect's controller, is the one the effect instructs to
    /// put it there (CR 110.2a), so the moves are theirs.
    pub(crate) fn put_by_chooser(
        &self,
        what: &Sel,
        to: &Destination,
        ctx: &Ctx,
        moves: &mut [MoveEv],
    ) {
        let Sel::Choose { chooser, .. } = what else {
            return;
        };
        if to.zone != ZoneKind::Battlefield || matches!(chooser, PlayerRef::You) {
            return;
        }
        let Some(p) = self.eval_player(chooser, ctx) else {
            return;
        };
        let controller = to
            .controller
            .as_ref()
            .and_then(|c| self.eval_player(c, ctx));
        if controller == Some(p) {
            for m in moves.iter_mut() {
                m.by = Some(p);
            }
        }
    }

    /// Creates `n` tokens for `p` (`spec`), "tapped and attacking" if `attacking`: as each
    /// token is created (including any more an effect such as Parallel Lives adds), its
    /// controller chooses what it's attacking (CR 508.4), by default what the source is
    /// attacking (see [`Self::attack_target_for_new_attacker`]).
    pub(crate) fn create_tokens_maybe_attacking(
        &mut self,
        p: PlayerId,
        mut spec: TokenCreate,
        n: u32,
        attacking: bool,
        ctx: &Ctx,
    ) -> Vec<ObjectId> {
        if !attacking {
            return self.create_tokens(p, spec, n, ctx.source);
        }
        let options = self.token_attack_targets(attacking, ctx);
        spec.attacking = options.first().copied();
        let prev = std::mem::replace(&mut self.token_attack_options, vec![options]);
        let out = self.create_tokens(p, spec, n, ctx.source);
        self.token_attack_options = prev;
        out
    }

    /// Creates the tokens of `batch` at the same time ([`Game::create_tokens_together`]), those
    /// that enter attacking attacking one of `options`, their controller's choice for each (CR
    /// 508.4).
    fn create_tokens_together_attacking(
        &mut self,
        batch: Vec<(PlayerId, TokenCreate, u32, Option<ObjectId>)>,
        options: Vec<Entity>,
    ) -> Vec<ObjectId> {
        let outer = std::mem::replace(&mut self.token_attack_options, vec![options]);
        let created = self.create_tokens_together(batch).concat();
        self.token_attack_options = outer;
        created
    }

    /// What tokens created attacking may attack (none unless `attacking`), the default first
    /// (see [`Self::create_tokens_maybe_attacking`]).
    pub(crate) fn token_attack_targets(&self, attacking: bool, ctx: &Ctx) -> Vec<Entity> {
        if !attacking {
            return vec![];
        }
        let preferred = self
            .combat
            .as_ref()
            .and_then(|c| ctx.source.and_then(|src| c.attack_target(src)));
        let mut options = crate::combat::attack_target_options(self, preferred);
        // "... that's tapped and attacking that player" (`Effect::TokensJoinCombat`).
        // "... attacking that player or a planeswalker they control": any of those.
        if let Some(ds) = ctx.vars.get(&crate::tokens::TOKEN_DEFENDER) {
            options.retain(|t| ds.contains(t));
        }
        options
    }

    /// What a creature put onto the battlefield attacking attacks when the effect doesn't
    /// say: its controller (`controller`) chooses (CR 508.4), by default what the source is attacking if
    /// it's attacking (Geist of Saint Traft's Angel needn't attack what Geist attacks).
    pub(crate) fn attack_target_for_new_attacker(
        &mut self,
        controller: PlayerId,
        ctx: &Ctx,
    ) -> Option<Entity> {
        let combat = self.combat.as_ref()?;
        let preferred = ctx.source.and_then(|src| combat.attack_target(src));
        crate::combat::choose_attack_target_preferring(self, controller, preferred)
    }

    /// Determines the mana types produced by an AddMana effect (CR 106).
    pub fn produce_mana(&mut self, p: PlayerId, mana: &ManaProduction, ctx: &Ctx) -> Vec<ManaType> {
        use crate::mana_abilities::{amount_made, MAX_MADE};
        match mana {
            ManaProduction::Fixed(v) => v.clone(),
            ManaProduction::Amount(t, n) => vec![*t; amount_made(self, n, ctx)],
            ManaProduction::AnyOneColor(n) => {
                let k = amount_made(self, n, ctx);
                let c = self.choose_mana_color(
                    p,
                    ctx,
                    &[
                        ManaType::W,
                        ManaType::U,
                        ManaType::B,
                        ManaType::R,
                        ManaType::G,
                    ],
                );
                vec![c; k]
            }
            ManaProduction::AnyCombination(n) => {
                let k = amount_made(self, n, ctx);
                self.choose_mana_combination(
                    p,
                    ctx,
                    &[
                        ManaType::W,
                        ManaType::U,
                        ManaType::B,
                        ManaType::R,
                        ManaType::G,
                    ],
                    k,
                )
            }
            ManaProduction::CombinationOf(opts, n) => {
                let k = amount_made(self, n, ctx);
                self.choose_mana_combination(p, ctx, opts, k)
            }
            ManaProduction::CombinationOfColorsOf(sel, n) => {
                let k = amount_made(self, n, ctx);
                let opts = crate::mana_abilities::colors_of_sel(self, sel, ctx);
                if opts.is_empty() {
                    vec![]
                } else {
                    self.choose_mana_combination(p, ctx, &opts, k)
                }
            }
            ManaProduction::OneOf(opts) => vec![self.choose_mana_color(p, ctx, opts)],
            ManaProduction::DistinctColors(colors, each) => {
                // Each color chosen is different from those chosen before it.
                let mut left = vec![
                    ManaType::W,
                    ManaType::U,
                    ManaType::B,
                    ManaType::R,
                    ManaType::G,
                ];
                let mut out = Vec::new();
                for _ in 0..*colors {
                    if left.is_empty() {
                        break;
                    }
                    let c = self.choose_mana_color(p, ctx, &left);
                    left.retain(|t| *t != c);
                    out.extend(std::iter::repeat_n(c, *each as usize));
                }
                out
            }
            ManaProduction::OneOfOrChosenColor(opts) => {
                let mut u = opts.clone();
                if let Some(c) = self
                    .source_choices(ctx)
                    .and_then(|c| c.color)
                    .map(ManaType::from_color)
                {
                    if !u.contains(&c) {
                        u.push(c);
                    }
                }
                vec![self.choose_mana_color(p, ctx, &u)]
            }
            ManaProduction::ChosenColor(n) => {
                // CR 607.5a: an undefined choice produces nothing.
                let k = amount_made(self, n, ctx);
                match self.source_choices(ctx).and_then(|c| c.color) {
                    Some(c) => vec![ManaType::from_color(c); k],
                    None => vec![],
                }
            }
            ManaProduction::CouldProduce(f) => {
                let types = crate::mana_abilities::types_could_produce(self, f, ctx);
                if types.is_empty() {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types)]
                }
            }
            ManaProduction::CouldProduceAmount(f, n) => {
                let k = amount_made(self, n, ctx);
                let types = crate::mana_abilities::types_could_produce(self, f, ctx);
                if types.is_empty() || k == 0 {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types); k]
                }
            }
            ManaProduction::Noted { amount } => crate::noted_mana::produced(self, *amount, ctx),
            ManaProduction::CouldProduceColor(f) => {
                // CR 106.7: colorless isn't a color.
                let types: Vec<ManaType> = crate::mana_abilities::types_could_produce(self, f, ctx)
                    .into_iter()
                    .filter(|t| *t != ManaType::C)
                    .collect();
                if types.is_empty() {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types)]
                }
            }
            ManaProduction::ColoredSymbolsOf(sel) => {
                // (Of each milled card, if a replacement effect had more than one milled,
                // CR 701.17d.)
                let symbols: Vec<crate::mana::ManaSymbol> = self
                    .info_sel_objects(sel, ctx)
                    .into_iter()
                    .filter_map(|o| self.obj(o).chars.mana_cost.as_ref())
                    .flat_map(|m| m.symbols.to_vec())
                    .collect();
                let mut out = Vec::new();
                for s in symbols {
                    let opts: Vec<ManaType> = s.colors().iter().map(ManaType::from_color).collect();
                    if !opts.is_empty() {
                        out.push(self.choose_mana_color(p, ctx, &opts));
                    }
                }
                out
            }
            ManaProduction::ManaCostOf(sel) => {
                // CR 106.8–106.11: hybrid symbols let the player choose a half; Phyrexian
                // symbols add one mana of their color; generic and snow symbols add
                // colorless mana.
                let symbols: Vec<crate::mana::ManaSymbol> = self
                    .eval_sel_objects(sel, ctx)
                    .first()
                    .and_then(|o| self.obj(*o).chars.mana_cost.clone())
                    .map(|m| m.symbols.to_vec())
                    .unwrap_or_default();
                let mut out = Vec::new();
                for s in symbols {
                    match s {
                        crate::mana::ManaSymbol::TwoHybrid(c) => {
                            let t = self.choose_mana_color(
                                p,
                                ctx,
                                &[ManaType::from_color(c), ManaType::C],
                            );
                            // The generic half {2} adds two colorless mana.
                            let n = if t == ManaType::C { 2 } else { 1 };
                            out.extend(std::iter::repeat_n(t, n));
                        }
                        other => {
                            for unit in crate::mana_abilities::symbol_units(other) {
                                out.push(self.choose_mana_color(p, ctx, &unit));
                            }
                        }
                    }
                }
                out
            }
            ManaProduction::DoubleUnspent => {
                // CR 701.10f: add as much of each type as the player already has.
                let pool = &self.player(p).mana_pool;
                ManaType::ALL
                    .iter()
                    .flat_map(|t| std::iter::repeat_n(*t, pool.count(*t).min(MAX_MADE)))
                    .collect()
            }
            ManaProduction::AnyColorAmong(f) => {
                let mut cs = ColorSet::NONE;
                for o in self.objects_matching(f, ctx) {
                    cs = cs.union(self.obj(o).chars.colors);
                }
                let types: Vec<ManaType> = cs.iter().map(ManaType::from_color).collect();
                if types.is_empty() {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types)]
                }
            }
            ManaProduction::EachColorAmong(f) => {
                let mut cs = ColorSet::NONE;
                for o in self.objects_matching(f, ctx) {
                    cs = cs.union(self.obj(o).chars.colors);
                }
                cs.iter().map(ManaType::from_color).collect()
            }
            ManaProduction::DevotionToChosenColor => {
                let c = self.choose_mana_color(
                    p,
                    ctx,
                    &[
                        ManaType::W,
                        ManaType::U,
                        ManaType::B,
                        ManaType::R,
                        ManaType::G,
                    ],
                );
                let k = c.color().map_or(0, |col| {
                    self.eval_value(&Value::Devotion(ColorSet::single(col)), ctx)
                });
                vec![c; k.max(0) as usize]
            }
            ManaProduction::DraftChosenColors => {
                let types: Vec<ManaType> = crate::draft::chosen_colors(self, ctx)
                    .into_iter()
                    .map(ManaType::from_color)
                    .collect();
                if types.is_empty() {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types)]
                }
            }
            ManaProduction::CommanderIdentity => {
                // CR 903.4f: undefined without a commander; no mana.
                let types = crate::mana_abilities::commander_identity_types(self, p);
                if types.is_empty() {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types)]
                }
            }
            // CR 106.12a: one mana of any type the triggering mana ability produced.
            ManaProduction::AnyTypeProduced | ManaProduction::TypeProduced => {
                let types = produced_types(ctx);
                if types.is_empty() {
                    vec![]
                } else {
                    vec![self.choose_mana_color(p, ctx, &types)]
                }
            }
        }
    }

    /// CR 607.2c, 607.1d: objects an ability created or put onto the battlefield are
    /// linked to that ability of its source ("created with ~", "put onto the battlefield
    /// with ~"), also when the source left the battlefield before the ability resolved: to
    /// the source as it last existed, as the cards an ability exiles are (`move_objects`).
    /// Arcane Artisan's ruling: "If Arcane Artisan leaves the battlefield before its
    /// activated ability has resolved, the token that ability creates will still be exiled
    /// at the beginning of the next end step." The source itself, put back onto the
    /// battlefield, isn't linked to its old self.
    pub(crate) fn link_to_creator(&mut self, ctx: &Ctx, objs: &[ObjectId]) {
        let Some(src) = ctx.source else { return };
        for o in objs {
            if *o == src || self.current(src) == *o || !self.is_live(*o) {
                continue;
            }
            self.objects[src.0 as usize]
                .linked
                .entry(ctx.link)
                .or_default()
                .push(*o);
            self.objects[o.0 as usize].created_by = Some((src, ctx.link));
        }
    }

    /// Chooses the type of each of `k` mana "in any combination of" `opts`. A pending
    /// payment's hint names one type per unit, so each hinted type is used once.
    fn choose_mana_combination(
        &mut self,
        p: PlayerId,
        ctx: &Ctx,
        opts: &[ManaType],
        k: usize,
    ) -> Vec<ManaType> {
        let mut hint = self.mana_hint.clone().unwrap_or_default();
        let mut out = Vec::with_capacity(k);
        for _ in 0..k {
            if let Some(i) = hint.iter().position(|t| opts.contains(t)) {
                out.push(hint.remove(i));
                continue;
            }
            let saved = self.mana_hint.take();
            out.push(self.choose_mana_color(p, ctx, opts));
            self.mana_hint = saved;
        }
        out
    }

    pub(crate) fn choose_mana_color(
        &mut self,
        p: PlayerId,
        ctx: &Ctx,
        opts: &[ManaType],
    ) -> ManaType {
        if opts.len() == 1 {
            return opts[0];
        }
        // A pending payment may hint which type is needed.
        if let Some(hint) = self
            .mana_hint
            .as_ref()
            .and_then(|h| h.iter().find(|t| opts.contains(t)).copied())
        {
            return hint;
        }
        let labels = opts.iter().map(|t| format!("{t:?}")).collect();
        let i = match self.ask(
            p,
            Decision::ChooseOption {
                source: ctx.source,
                prompt: "Choose mana type".into(),
                options: labels,
            },
        ) {
            Answer::Index(i) if i < opts.len() => i,
            _ => 0,
        };
        opts[i]
    }
}

/// The distinct types of mana the triggering mana ability produced (CR 106.12a).
pub fn produced_types(ctx: &Ctx) -> Vec<ManaType> {
    let mut types: Vec<ManaType> = Vec::new();
    for t in ctx.event.iter().flat_map(|e| e.mana.iter()) {
        if !types.contains(t) {
            types.push(*t);
        }
    }
    types
}

/// A [`PlayerRef`] that always refers to a specific player (locked in at resolution).
pub fn player_const(p: PlayerId) -> PlayerRef {
    PlayerRef::Player(p)
}

/// A player filter matching exactly one player.
pub fn player_filter_const(p: PlayerId) -> PlayerFilter {
    PlayerFilter::Is(p)
}

/// Whether `e` and the instruction after it are "If you do, [A]. If you don't, [B]." (Ravenous
/// Vampire): two answers to one question, so what A did doesn't change the answer for B. The
/// other order offers something else when the first offer isn't taken ("you may pay {G}, {W},
/// or {U}", Isu the Abominable), and what follows asks about that.
fn both_answers(e: &Effect, next: Option<&Effect>) -> bool {
    let answer = |e: &Effect| match e {
        Effect::If { cond, .. } => match cond {
            Condition::PrevHappened => Some(true),
            Condition::Not(c) if matches!(**c, Condition::PrevHappened) => Some(false),
            _ => None,
        },
        _ => None,
    };
    answer(e) == Some(true) && next.and_then(answer) == Some(false)
}

/// Whether `e` is a reflexive trigger ("When you do, ..."), possibly after what it notes.
fn is_reflexive(e: &Effect) -> bool {
    match e {
        Effect::Reflexive { .. } => true,
        Effect::Seq(v) => v.last().is_some_and(is_reflexive),
        _ => false,
    }
}

/// Replaces `Filter::In(..)` parts of a locked replacement's event filter with `Any`
/// (the lock already restricts the effect to those objects).
fn unlock_replacement_def(d: &ReplacementDef) -> ReplacementDef {
    fn unlock(f: &Filter) -> Filter {
        match f {
            Filter::In(_) => Filter::Any,
            Filter::And(v) => Filter::and(v.iter().map(unlock).collect()),
            other => other.clone(),
        }
    }
    let mut d = d.clone();
    match &mut d.event {
        ReplacementEvent::Destroy(f)
        | ReplacementEvent::Dies(f)
        | ReplacementEvent::EntersBattlefield(f)
        | ReplacementEvent::ProduceMana { filter: f, .. } => *f = unlock(f),
        ReplacementEvent::ZoneChange { filter, .. } => *filter = unlock(filter),
        ReplacementEvent::Where { event, .. } => {
            let inner = ReplacementDef {
                event: (**event).clone(),
                action: ReplacementAction::Prevent,
                self_replacement: false,
                optional: false,
            };
            **event = unlock_replacement_def(&inner).event;
        }
        _ => {}
    }
    d
}

/// The filter selecting the objects a restriction applies to.
fn restriction_object_filter(r: &mut Restriction) -> Option<&mut Filter> {
    match r {
        Restriction::CantAttack(f)
        | Restriction::CantBlock(f)
        | Restriction::CantAttackOrBlock(f)
        | Restriction::MustAttack(f)
        | Restriction::MustBlock(f)
        | Restriction::MustBeBlocked(f)
        | Restriction::MustBeBlockedByAll(f)
        | Restriction::CantBeBlocked(f)
        | Restriction::DoesntUntap(f)
        | Restriction::CantBeCountered(f)
        | Restriction::CantBeSacrificed(f)
        | Restriction::CantBeRegenerated(f)
        | Restriction::CantTurnFaceUp(f)
        | Restriction::CantBeCopied(f)
        | Restriction::SourceDamageCantBePrevented(f)
        | Restriction::DamageToCantBePreventedOrRedirected(f)
        | Restriction::SourceDamageToCantBePreventedOrRedirected { source: f, .. }
        | Restriction::AttackDespiteDefender(f)
        | Restriction::AttackPlayersDespiteDefender { attackers: f, .. }
        | Restriction::BlockAsThoughUntapped(f)
        | Restriction::Goaded(f)
        | Restriction::DamageByToughness(f)
        | Restriction::AssignsNoCombatDamage(f)
        | Restriction::CantAttackAlone(f)
        | Restriction::CantBlockAlone(f)
        | Restriction::AttackOnlyAlone(f)
        | Restriction::CantTransform(f) => Some(f),
        Restriction::CantBe { what, .. } => Some(what),
        Restriction::DoesntUntapDuringUntapStepOf { what, .. } => Some(what),
        Restriction::AttackTogether { attackers, .. }
        | Restriction::MustAttackOtherThan { attackers, .. } => Some(attackers),
        Restriction::CantActivate { sources, .. } => Some(sources),
        Restriction::ExtraBlocks { blocker, .. }
        | Restriction::ExtraBlocksCounted { blocker, .. } => Some(blocker),
        Restriction::AssignAsThoughUnblocked { what, .. } => Some(what),
        Restriction::AttackOnlyWith { attackers: f, .. }
        | Restriction::BlockOnlyWith { blockers: f, .. }
        | Restriction::BlockCostAgainst { blockers: f, .. }
        | Restriction::MinBlockersCounted { attacker: f, .. }
        | Restriction::BlockIgnoringEvasion { blocker: f, .. }
        | Restriction::CantAttackPlayerAgain(f) => Some(f),
        Restriction::MinBlockers { attacker, .. }
        | Restriction::MaxBlockedBy { attacker, .. }
        | Restriction::MustBeBlockedBy { attacker, .. }
        | Restriction::BlockerCountRequirement { attacker, .. } => Some(attacker),
        Restriction::CantBeTargeted { what, .. } => Some(what),
        Restriction::TargetableAsThoughNo { what, .. } => Some(what),
        Restriction::MustAttackPlayer { attackers, .. }
        | Restriction::MustAttackObject { attackers, .. }
        | Restriction::CantAttackPermanents { attackers, .. }
        | Restriction::CantAttackPlayer { attackers, .. }
        | Restriction::AttackAsThoughHaste { attackers, .. } => Some(attackers),
        _ => None,
    }
}

/// The player filter of a restriction on players.
fn restriction_player_filter(r: &mut Restriction) -> Option<&mut PlayerFilter> {
    match r {
        Restriction::CantGainLife(f)
        | Restriction::CantLoseLife(f)
        | Restriction::CantLoseGame(f)
        | Restriction::CantWinGame(f)
        | Restriction::CantSearch(f)
        | Restriction::SorcerySpeedOnly(f)
        | Restriction::CantPlayLands(f)
        | Restriction::MaxDrawsPerTurn(f, _)
        | Restriction::MaxSpellsPerTurn(f, _)
        | Restriction::MaxSpellsOfKindPerTurn { who: f, .. }
        | Restriction::CantPlayLandCards { who: f, .. } => Some(f),
        Restriction::CantCast { who, .. }
        | Restriction::CantActivate { who, .. }
        | Restriction::DoesntUntapDuringUntapStepOf { who, .. } => Some(who),
        Restriction::TargetableAsThoughNo { by, .. } => Some(by),
        Restriction::MustAttackPlayer { defender, .. }
        | Restriction::CantAttackPlayer { defender, .. }
        | Restriction::AttackCost { defender, .. }
        | Restriction::MustAttackOtherThan {
            players: defender, ..
        }
        | Restriction::MaxBlockersOf { who: defender, .. }
        | Restriction::PlayerMustAttack {
            players: defender, ..
        }
        | Restriction::MaxAttackersAgainst {
            player: Some(defender),
            ..
        }
        | Restriction::AttackAsThoughHaste {
            defender: Some(defender),
            ..
        } => Some(defender),
        _ => None,
    }
}

fn filter_references_specific(f: &Filter) -> bool {
    match f {
        Filter::In(_) | Filter::Source | Filter::AttachedToSource => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(filter_references_specific),
        _ => false,
    }
}

#[allow(dead_code)]
fn unused(_: Event) {}

/// The controller of a delayed or reflexive triggered ability created now, and the player
/// who performs it when that's someone else: while another player performs part of the
/// resolving spell or ability ([`Effect::AsPlayer`], "they may pay {1}. If they do, they
/// draw a card at the beginning of the next end step"), the triggered ability is
/// controlled by the spell's or ability's controller (CR 603.7d–e, 603.12) and that
/// player performs it.
pub(crate) fn delayed_controller(ctx: &Ctx) -> (PlayerId, Option<PlayerId>) {
    match ctx.resolving_controller {
        Some(c) if c != ctx.controller => (c, Some(ctx.controller)),
        _ => (ctx.controller, None),
    }
}

/// `body` (of a triggered ability) performed by player `p` ("you" in it is `p`).
pub(crate) fn performed_by(mut body: Body, p: PlayerId) -> Body {
    let wrap = |e: &mut Effect| {
        let inner = std::mem::replace(e, Effect::Noop);
        *e = Effect::AsPlayer {
            who: PlayerRef::Player(p),
            effect: Box::new(inner),
        };
    };
    wrap(&mut body.effect);
    if let Some(m) = body.modal.as_mut() {
        for mode in &mut m.modes {
            wrap(&mut mode.effect);
        }
    }
    body
}

impl Game {
    /// Asks each of `who` whether they pay `cost` as a spell or ability resolves (CR 118.12),
    /// `then` being what happens if they do and `otherwise` if they don't; they pay as they
    /// decide to. Returns whether anyone paid.
    pub(crate) fn offer_payment(
        &mut self,
        who: &PlayerRef,
        cost: &Cost,
        then: &Effect,
        otherwise: &Effect,
        ctx: &mut Ctx,
    ) -> bool {
        let had_x = ctx.cost_has_x;
        ctx.cost_has_x = crate::defined_x_costs::contains_x(cost);
        let cost = &crate::mana_abilities::bind_x_for_payment(self, cost, ctx);
        // "[cost] for each ...": the total is determined now (CR 702.24a).
        let cost = &crate::kw::cumulative_upkeep::expand_repeated(self, cost, ctx);
        let players = self.eval_players(who, ctx);
        // CR 733.6: declining it is declining the [B] of "[A] unless [B]" when
        // paying does nothing more and not paying does something ("[A] unless you
        // pay {1}", "you may pay {1}. If you don't, [A]"); "you may pay {1}. If you
        // do, [C]" offers an optional action (CR 104.4b).
        let unless = crate::shortcuts::is_unless_payment(then, otherwise, ctx);
        let mut paid = false;
        for p in players {
            // CR 800.4f: a player who has left the game doesn't pay.
            if crate::multiplayer::cant_pay(self, p) {
                continue;
            }
            if !crate::entry_costs::can_pay(self, p, cost, ctx) {
                continue;
            }
            let prompt = crate::prompts::pay(self, p, cost, then, otherwise, ctx);
            let pays = self.ask_yes_no(p, ctx.source, &prompt, false);
            self.last_paid = None;
            if pays && crate::entry_costs::pay(self, p, cost, ctx) {
                // The first payment is the one "if they do" refers to; the
                // remaining players are still offered the cost, to no further
                // effect (CR 118.12a; `any-player-may-after-a-payment`).
                if !paid {
                    crate::kw::payment_mana::note(self, ctx);
                    crate::cost_effects::note_paid(self, cost, ctx);
                }
                self.last_paid = None;
                paid = true;
                continue;
            }
            if !pays && unless {
                // CR 733.6: declining the [B] of "[A] unless [B]".
                crate::shortcuts::declined_unless(self);
            }
        }
        ctx.cost_has_x = had_x;
        ctx.prev_happened = paid;
        crate::once_each_turn::offered(self, ctx, paid);
        paid
    }

    /// CR 701.19a: a regeneration shield for this turn on each object, with the rider
    /// `then` performed when it's used ("When it regenerates this way, ...").
    fn regenerate(&mut self, what: &Sel, then: Option<&Effect>, ctx: &mut Ctx) {
        for o in self.resolve_objects(what, ctx) {
            if let Some(e) = then {
                // (Riders of shields that have worn off are forgotten.)
                let live: Vec<u32> = self.replacements.iter().map(|r| r.id).collect();
                self.regeneration_riders.retain(|r| live.contains(&r.0));
                let id = self.next_effect_id;
                self.regeneration_riders.push((id, ctx.clone(), e.clone()));
            }
            let id = self.new_effect_id();
            let ts = self.new_timestamp();
            self.replacements.push(ReplacementInstance {
                id,
                source: ctx.source,
                controller: ctx.controller,
                timestamp: ts,
                duration: Duration::EndOfTurn,
                def: ReplacementDef {
                    event: ReplacementEvent::Destroy(Filter::Any),
                    action: ReplacementAction::Regenerate,
                    self_replacement: false,
                    optional: false,
                },
                uses: Some(1),
                objects: Some(vec![o]),
                remaining: None,
            });
        }
    }
}

/// Whether a filter is about the objects linked to the ability it's in ("put onto the
/// battlefield with ~", CR 607.2).
fn refers_to_linked(f: &Filter) -> bool {
    match f {
        Filter::In(s) => matches!(**s, Sel::Linked),
        Filter::And(v) | Filter::Or(v) => v.iter().any(refers_to_linked),
        Filter::Not(f) => refers_to_linked(f),
        _ => false,
    }
}
