//! Translating the engine's records (`mtg_engine::stack_export`) into the reference's model
//! (`mtg_stack_ref`): the board, the target slots and the spell or ability.

use mtg_stack_ref::*;
use serde_json::Value as J;
use std::collections::BTreeMap;

/// A board in the reference's model, with the engine's ids mapped.
pub struct Built {
    pub game: Game,
    /// Engine object id → reference id.
    pub ids: BTreeMap<u64, ObjId>,
    /// Reference id → engine object id.
    pub back: BTreeMap<ObjId, u64>,
}

impl Built {
    pub fn tref(&self, t: &J) -> Result<TargetRef, String> {
        if let Some(p) = t["p"].as_u64() {
            return Ok(TargetRef::Player(p as usize));
        }
        let o = t["o"].as_u64().ok_or("bad target")?;
        self.ids
            .get(&o)
            .map(|id| TargetRef::Object(*id))
            .ok_or_else(|| format!("target {o} not on the board"))
    }

    /// A reference target as the engine's ("p0", "o12").
    pub fn show(&self, t: &TargetRef) -> String {
        match t {
            TargetRef::Player(p) => format!("p{p}"),
            TargetRef::Object(o) => match self.back.get(o) {
                Some(e) => format!("o{e}"),
                None => format!("ref{}", o.0),
            },
        }
    }
}

/// The engine's target as text ("p0", "o12").
pub fn show_json(t: &J) -> String {
    if let Some(p) = t["p"].as_u64() {
        format!("p{p}")
    } else {
        format!("o{}", t["o"].as_u64().unwrap_or(0))
    }
}

fn color(s: &str) -> Option<Color> {
    Some(match s {
        "W" => Color::White,
        "U" => Color::Blue,
        "B" => Color::Black,
        "R" => Color::Red,
        "G" => Color::Green,
        _ => return None,
    })
}

fn card_type(s: &str) -> Option<CardType> {
    Some(match s {
        "artifact" => CardType::Artifact,
        "battle" => CardType::Battle,
        "creature" => CardType::Creature,
        "enchantment" => CardType::Enchantment,
        "instant" => CardType::Instant,
        "land" => CardType::Land,
        "planeswalker" => CardType::Planeswalker,
        "sorcery" => CardType::Sorcery,
        _ => return None,
    })
}

fn quality(s: &str) -> Result<Quality, String> {
    if s == "all" {
        return Ok(Quality::Everything);
    }
    if s == "mono" {
        return Ok(Quality::Monocolored);
    }
    if let Some(t) = s.strip_prefix("t:") {
        return card_type(t)
            .map(Quality::CardType)
            .ok_or(format!("quality {s}"));
    }
    color(s).map(Quality::Color).ok_or(format!("quality {s}"))
}

fn qualities(v: &J) -> Result<Vec<Quality>, String> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|q| quality(q.as_str().unwrap_or("")))
        .collect()
}

/// The tag subtype of a slot (never a real subtype).
pub fn tag_subtype(t: &str) -> String {
    format!("#{t}")
}

pub fn chars(o: &J) -> Result<Characteristics, String> {
    let mut c = Characteristics::new(o["name"].as_str().unwrap_or(""), &[], &[]);
    for t in o["types"].as_array().into_iter().flatten() {
        if let Some(t) = card_type(t.as_str().unwrap_or("")) {
            c.types.push(t);
        }
    }
    for s in o["subtypes"].as_array().into_iter().flatten() {
        c.subtypes.push(s.as_str().unwrap_or("").to_string());
    }
    for t in o["tags"].as_array().into_iter().flatten() {
        c.subtypes.push(tag_subtype(t.as_str().unwrap_or("")));
    }
    for s in o["colors"].as_array().into_iter().flatten() {
        if let Some(col) = color(s.as_str().unwrap_or("")) {
            c.colors.push(col);
        }
    }
    c.power = o["power"].as_i64().unwrap_or(0) as i32;
    c.toughness = o["toughness"].as_i64().unwrap_or(0) as i32;
    c.mana_value = o["mana_value"].as_i64().unwrap_or(0) as i32;
    c.flying = o["flying"] == true;
    c.shroud = o["shroud"] == true;
    c.hexproof = o["hexproof"] == true;
    c.hexproof_from = qualities(&o["hexproof_from"])?;
    c.protection = qualities(&o["protection"])?;
    for b in o["bans"].as_array().into_iter().flatten() {
        c.bans.push(TargetBan {
            qualities: qualities(&b["q"])?,
            spells: b["spells"] == true,
            abilities: b["abilities"] == true,
        });
    }
    // A permanent's bans on the objects in another zone ("Cards in graveyards can't be the
    // targets of spells or abilities"): the reference's `ZoneBan`.
    for b in o["zone_bans"].as_array().into_iter().flatten() {
        let z = match b["zone"].as_str() {
            Some("graveyard") => Zone::Graveyard,
            Some("stack") => Zone::Stack,
            Some("exile") => Zone::Exile,
            Some("hand") => Zone::Hand,
            Some("library") => Zone::Library,
            z => return Err(format!("zone ban in zone {z:?}")),
        };
        c = c.zone_ban(
            z,
            TargetBan {
                qualities: qualities(&b["q"])?,
                spells: b["spells"] == true,
                abilities: b["abilities"] == true,
            },
        );
    }
    if o["ward"] == true {
        c = c.ward("");
    }
    Ok(c)
}

fn zone(s: &str) -> Zone {
    match s {
        "battlefield" => Zone::Battlefield,
        "stack" => Zone::Stack,
        "graveyard" => Zone::Graveyard,
        "hand" => Zone::Hand,
        "library" => Zone::Library,
        _ => Zone::Exile,
    }
}

fn item_kind(s: &str) -> ItemKind {
    match s {
        "spell" => ItemKind::Spell,
        "activated" => ItemKind::Activated,
        _ => ItemKind::Triggered,
    }
}

/// The reference's filter of a slot.
pub fn filter(f: &J) -> Result<Filter, String> {
    if let Some(v) = f["or"].as_array() {
        return v
            .iter()
            .map(filter)
            .collect::<Result<_, _>>()
            .map(Filter::Or);
    }
    let tagged = |k: &str| f[k].as_str().map(|t| Pred::Subtype(tag_subtype(t)));
    if let Some(p) = tagged("perm") {
        return Ok(Filter::Permanent(p));
    }
    if let Some(p) = tagged("gy") {
        return Ok(Filter::CardInGraveyard {
            yours: false,
            pred: p,
        });
    }
    if let Some(p) = tagged("stack") {
        return Ok(Filter::SpellOrAbility(p));
    }
    if let Some(p) = tagged("spell") {
        return Ok(Filter::Spell(p));
    }
    if f["any_target"] == true {
        return Ok(Filter::AnyTarget);
    }
    match f["player"].as_str() {
        Some("any") => Ok(Filter::Player(PlayerPred::Any)),
        Some("opponent") => Ok(Filter::Player(PlayerPred::Opponent)),
        _ => Err(format!("filter {f}")),
    }
}

/// A "for each opponent ... that player controls" filter: also controlled by the instance's
/// player.
fn bound_filter(f: Filter) -> Filter {
    let b = |p: Pred| Pred::And(vec![p, Pred::ControlledByBound]);
    match f {
        Filter::Permanent(p) => Filter::Permanent(b(p)),
        Filter::Spell(p) => Filter::Spell(b(p)),
        Filter::SpellOrAbility(p) => Filter::SpellOrAbility(b(p)),
        Filter::CardInGraveyard { yours, pred } => Filter::CardInGraveyard {
            yours,
            pred: b(pred),
        },
        Filter::Or(v) => Filter::Or(v.into_iter().map(bound_filter).collect()),
        f => f,
    }
}

/// The reference's definition of the record's spell or ability (targets only: its
/// instructions aren't compared).
pub fn def(item: &J, with_division: bool) -> Result<SpellDef, String> {
    let mut slots = Vec::new();
    for s in item["slots"].as_array().into_iter().flatten() {
        let mut f = filter(&s["filter"])?;
        if s["for_each_opponent"] == true {
            // The tag says what the slot describes for some opponent; the object must be
            // controlled by the instance's own (the export checks that the description
            // implies it).
            f = bound_filter(f);
        }
        let mut slot = TargetSlot::range(
            f,
            s["min"].as_u64().unwrap_or(0) as usize,
            s["max"].as_u64().map(|m| m as usize),
        );
        slot.mode = s["mode"].as_u64().map(|m| m as usize);
        slot.only_if_kicked = s["only_if_kicked"] == true;
        slot.other_than = s["other_than"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(J::as_u64)
            .map(|x| x as usize)
            .collect();
        slot.for_each_opponent = s["for_each_opponent"] == true;
        slot.relation = match s["relation"].as_str() {
            Some("different_controllers") => Some(Relation::DifferentControllers),
            Some("share_card_type") => Some(Relation::ShareCardType),
            _ => None,
        };
        if with_division {
            slot.divided = s["divided"].as_i64().map(|n| Amount::Fixed(n as i32));
        }
        slots.push(slot);
    }
    let m = &item["modal"];
    Ok(SpellDef {
        name: item["name"].as_str().unwrap_or("").to_string(),
        slots,
        instrs: Vec::new(),
        modes: m["modes"].as_u64().unwrap_or(0) as usize,
        mode_min: m["min"].as_u64().unwrap_or(0) as usize,
        mode_max: m["max"].as_u64().unwrap_or(0) as usize,
        aura: item["aura"] == true,
        permanent: item["permanent"] == true,
    })
}

/// The board of a record. Without `with_item`, the record's spell or ability itself is left
/// out (an announcement puts it on the stack).
pub fn board(rec: &J, with_item: bool) -> Result<Built, String> {
    let b = &rec["board"];
    let players = b["players"].as_array().ok_or("no players")?;
    let mut game = Game::new(players.len());
    for (i, p) in players.iter().enumerate() {
        let pl = &mut game.players[i];
        pl.life = p["life"].as_i64().unwrap_or(20) as i32;
        pl.in_game = p["in_game"] != false;
        pl.hexproof = p["hexproof"] == true;
        pl.shroud = p["shroud"] == true;
        pl.protection = qualities(&p["protection"])?;
    }
    let item_id = rec["item"]["id"].as_u64();
    let mut ids = BTreeMap::new();
    let mut back = BTreeMap::new();
    let objects = b["objects"].as_array().ok_or("no objects")?;
    for o in objects {
        let id = o["id"].as_u64().ok_or("object without id")?;
        if !with_item && Some(id) == item_id {
            continue;
        }
        let owner = o["owner"].as_u64().unwrap_or(0) as usize;
        let r = game.add(owner, zone(o["zone"].as_str().unwrap_or("")), chars(o)?);
        let ob = game.obj_mut(r);
        ob.controller = o["controller"].as_u64().unwrap_or(0) as usize;
        ob.exists = o["exists"] != false;
        ids.insert(id, r);
        back.insert(r, id);
    }
    // Stack objects carry their kind (a spell, or an ability) and controller.
    for o in objects {
        let id = o["id"].as_u64().unwrap_or(0);
        let Some(r) = ids.get(&id).copied() else {
            continue;
        };
        let it = &o["item"];
        if it.is_null() {
            continue;
        }
        let source = it["source"]
            .as_u64()
            .and_then(|s| ids.get(&s).copied())
            .unwrap_or(r);
        game.obj_mut(r).item = Some(StackItem {
            kind: item_kind(it["kind"].as_str().unwrap_or("")),
            def: SpellDef::default(),
            controller: it["controller"].as_u64().unwrap_or(0) as usize,
            source,
            is_copy: it["copy"] == true,
            modes: Vec::new(),
            x: 0,
            kicks: 0,
            sacrificed: None,
            chosen: Vec::new(),
        });
        if game.obj(r).zone == Zone::Stack && game.obj(r).exists {
            game.stack.push(r);
        }
    }
    Ok(Built { game, ids, back })
}

/// The record's chosen targets as the reference's instances.
pub fn chosen(built: &Built, inst: &J) -> Result<Vec<Chosen>, String> {
    let mut out = Vec::new();
    for c in inst.as_array().into_iter().flatten() {
        let targets = c["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| built.tref(t))
            .collect::<Result<Vec<_>, _>>()?;
        out.push(Chosen {
            slot: c["slot"].as_u64().unwrap_or(0) as usize,
            bound: c["bound"].as_u64().map(|p| p as usize),
            targets,
            division: c["division"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(J::as_i64)
                .map(|n| n as i32)
                .collect(),
        });
    }
    Ok(out)
}

/// The record's spell or ability, set up on the board with `chosen` as its targets.
pub fn set_item(
    built: &mut Built,
    rec: &J,
    chosen: Vec<Chosen>,
    with_division: bool,
) -> Result<ObjId, String> {
    let item = &rec["item"];
    let id = item["id"].as_u64().ok_or("no item")?;
    let r = *built.ids.get(&id).ok_or("item not on the board")?;
    let source = item["source"]
        .as_u64()
        .and_then(|s| built.ids.get(&s).copied())
        .ok_or("source not on the board")?;
    let modes: Vec<usize> = rec["modes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(J::as_u64)
        .map(|m| m as usize)
        .collect();
    let it = StackItem {
        kind: item_kind(item["kind"].as_str().unwrap_or("")),
        def: def(item, with_division)?,
        controller: item["controller"].as_u64().unwrap_or(0) as usize,
        source,
        is_copy: item["copy"] == true,
        modes,
        x: item["x"].as_i64().unwrap_or(0) as i32,
        kicks: 0,
        sacrificed: None,
        chosen,
    };
    built.game.obj_mut(r).item = Some(it);
    if !built.game.stack.contains(&r) {
        built.game.stack.push(r);
    }
    Ok(r)
}

/// Adds a temporary item for the record's spell or ability (an announcement's) with these
/// modes, runs `f`, and removes it.
pub fn with_temp_item<R>(
    built: &mut Built,
    rec: &J,
    modes: &[usize],
    f: impl FnOnce(&Game, ObjId) -> R,
) -> Result<R, String> {
    let item = &rec["item"];
    let item_obj = item_object(rec)?;
    let ctl = item["controller"].as_u64().unwrap_or(0) as usize;
    let kind = item_kind(item["kind"].as_str().unwrap_or(""));
    let chars = if kind == ItemKind::Spell {
        chars(&item_obj)?
    } else {
        Characteristics::new(item["name"].as_str().unwrap_or(""), &[], &[])
    };
    let g = &mut built.game;
    let id = g.add(ctl, Zone::Stack, chars);
    let source = match kind {
        ItemKind::Spell => id,
        _ => item["source"]
            .as_u64()
            .and_then(|s| built.ids.get(&s).copied())
            .ok_or("source not on the board")?,
    };
    let g = &mut built.game;
    g.obj_mut(id).item = Some(StackItem {
        kind,
        def: def(item, true)?,
        controller: ctl,
        source,
        is_copy: item["copy"] == true,
        modes: modes.to_vec(),
        x: item["x"].as_i64().unwrap_or(0) as i32,
        kicks: 0,
        sacrificed: None,
        chosen: Vec::new(),
    });
    g.stack.push(id);
    built.back.insert(id, item["id"].as_u64().unwrap_or(0));
    let r = f(&built.game, id);
    built.back.remove(&id);
    let g = &mut built.game;
    g.stack.retain(|s| *s != id);
    g.objects.pop();
    Ok(r)
}

/// The record's spell or ability as an object of its board.
pub fn item_object(rec: &J) -> Result<J, String> {
    let id = rec["item"]["id"].as_u64();
    rec["board"]["objects"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|o| o["id"].as_u64() == id)
        .cloned()
        .ok_or_else(|| "item not on the board".into())
}
