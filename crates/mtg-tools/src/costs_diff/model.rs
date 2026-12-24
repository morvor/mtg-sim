//! Translation of the engine's cost records (`mtg_engine::costs_export`, JSON) into the
//! clean-room reference's model (`mtg-costs-ref`).

use mtg_costs_ref::*;
use serde_json::Value as J;

pub fn color(s: &str) -> Result<Color, String> {
    Ok(match s {
        "W" => Color::W,
        "U" => Color::U,
        "B" => Color::B,
        "R" => Color::R,
        "G" => Color::G,
        other => return Err(format!("unknown color {other}")),
    })
}

pub fn mana_type(s: &str) -> Result<ManaType, String> {
    Ok(match s {
        "C" => ManaType::C,
        c => ManaType::Color(color(c)?),
    })
}

pub fn type_letter(t: ManaType) -> &'static str {
    match t {
        ManaType::Color(Color::W) => "W",
        ManaType::Color(Color::U) => "U",
        ManaType::Color(Color::B) => "B",
        ManaType::Color(Color::R) => "R",
        ManaType::Color(Color::G) => "G",
        ManaType::Colorless => "C",
    }
}

fn card_type(s: &str) -> Result<CardType, String> {
    Ok(match s {
        "artifact" => CardType::Artifact,
        "battle" => CardType::Battle,
        "creature" => CardType::Creature,
        "enchantment" => CardType::Enchantment,
        "instant" => CardType::Instant,
        "kindred" => CardType::Kindred,
        "land" => CardType::Land,
        "planeswalker" => CardType::Planeswalker,
        "sorcery" => CardType::Sorcery,
        other => return Err(format!("unknown card type {other}")),
    })
}

fn strs(v: &J) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(String::from))
        .collect()
}

fn u(v: &J) -> u64 {
    v.as_u64().unwrap_or(0)
}

pub fn parse_mana(s: &str) -> Result<ManaCost, String> {
    ManaCost::parse(s).map_err(|e| format!("mana cost {s}: {}", e.0))
}

fn types(v: &J) -> Result<Vec<CardType>, String> {
    strs(v).iter().map(|s| card_type(s)).collect()
}

fn colors(v: &J) -> Result<Vec<Color>, String> {
    strs(v).iter().map(|s| color(s)).collect()
}

/// Subtypes plus the harness's tags (a cost part names the objects it may take by a tag).
fn subtypes(v: &J) -> Vec<String> {
    let mut s = strs(&v["subtypes"]);
    s.extend(strs(&v["tags"]));
    s
}

fn tag_filter(t: &str) -> Filter {
    Filter::subtype(t)
}

/// A `CostSpec` from the export's cost JSON.
pub fn cost_spec(v: &J) -> Result<CostSpec, String> {
    let mut c = CostSpec::nothing();
    if let Some(m) = v["mana"].as_str() {
        c.mana = Some(parse_mana(m)?);
    }
    c.life = Amount::Fixed(u(&v["life"]));
    if let Some(l) = v["loyalty"].as_i64() {
        c = c.with_loyalty(l);
    }
    for p in v["other"].as_array().into_iter().flatten() {
        let count = u(&p["count"]) as u32;
        let part = if p.get("tap_self").is_some() {
            NonManaCost::TapSelf
        } else if p.get("untap_self").is_some() {
            NonManaCost::UntapSelf
        } else if p.get("sacrifice_self").is_some() {
            NonManaCost::SacrificeSelf
        } else if let Some(t) = p["sacrifice"].as_str() {
            NonManaCost::Sacrifice {
                filter: tag_filter(t),
                count,
            }
        } else if let Some(t) = p["discard"].as_str() {
            NonManaCost::Discard {
                filter: tag_filter(t),
                count,
            }
        } else if let Some(t) = p["exile_hand"].as_str() {
            NonManaCost::ExileFromHand {
                filter: tag_filter(t),
                count,
            }
        } else if let Some(t) = p["exile_graveyard"].as_str() {
            NonManaCost::ExileFromGraveyard {
                filter: tag_filter(t),
                count,
            }
        } else if let Some(t) = p["tap_untapped"].as_str() {
            NonManaCost::TapUntapped {
                filter: tag_filter(t),
                count,
            }
        } else if let Some(k) = p["remove_counters"].as_str() {
            NonManaCost::RemoveCountersSelf {
                kind: k.into(),
                count: u(&p["count"]),
            }
        } else if let Some(k) = p["put_counters"].as_str() {
            NonManaCost::PutCountersSelf {
                kind: k.into(),
                count: u(&p["count"]),
            }
        } else {
            return Err(format!("unknown cost part {p}"));
        };
        c.other.push(part);
    }
    Ok(c)
}

fn card(v: &J, owner: PlayerId) -> Result<Card, String> {
    let cost = match v["mana_cost"].as_str() {
        Some(s) => Some(parse_mana(s)?),
        None => None,
    };
    let mut c = Card::new(
        v["id"].as_u64().unwrap_or(0) as u32,
        owner,
        v["name"].as_str().unwrap_or(""),
        cost,
        &types(&v["types"])?,
    );
    c.subtypes = subtypes(v);
    c.colors_override = Some(colors(&v["colors"])?);
    c.snow = v["snow"].as_bool().unwrap_or(false);
    c.power = v["power"].as_i64().unwrap_or(0);
    c.discard_misses_graveyard = v["not_to_graveyard"].as_bool().unwrap_or(false);
    Ok(c)
}

fn mana_unit(v: &J) -> Result<ManaUnit, String> {
    let ty = mana_type(v["ty"].as_str().unwrap_or("?"))?;
    let source = if v["source"].is_null() {
        // Mana of an undescribed source: still snow if the engine says so.
        if v["snow"].as_bool().unwrap_or(false) {
            Some(ManaSource {
                snow: true,
                ..Default::default()
            })
        } else {
            None
        }
    } else {
        Some(ManaSource {
            types: types(&v["source"]["types"])?,
            subtypes: strs(&v["source"]["subtypes"]),
            snow: v["source"]["snow"].as_bool().unwrap_or(false),
        })
    };
    Ok(ManaUnit {
        ty,
        source,
        restriction: None,
    })
}

/// The owner given to a permanent that something would put elsewhere than into a graveyard
/// if it were sacrificed (Rest in Peace): a player who isn't in the game. The reference has
/// no replacement effects; it puts the card into its owner's graveyard, so into none.
const NO_GRAVEYARD: PlayerId = PlayerId(u32::MAX);

fn permanent(v: &J) -> Result<Permanent, String> {
    let controller = PlayerId(v["controller"].as_u64().unwrap_or(0) as u32);
    let mut p = Permanent::new(
        v["id"].as_u64().unwrap_or(0) as u32,
        controller,
        v["name"].as_str().unwrap_or(""),
        &types(&v["types"])?,
    );
    p.subtypes = subtypes(v);
    p.colors = colors(&v["colors"])?;
    p.snow = v["snow"].as_bool().unwrap_or(false);
    p.token = v["token"].as_bool().unwrap_or(false);
    // A sacrificed permanent's card goes to its owner's graveyard (CR 400.3).
    if v["not_to_graveyard"].as_bool().unwrap_or(false) {
        p.owner = NO_GRAVEYARD;
    } else if let Some(o) = v["owner"].as_u64() {
        p.owner = PlayerId(o as u32);
    }
    p.mana_value = u(&v["mana_value"]);
    p.power = v["power"].as_i64().unwrap_or(0);
    p.tapped = v["tapped"].as_bool().unwrap_or(false);
    p.summoning_sick = v["sick"].as_bool().unwrap_or(false);
    p.haste = v["haste"].as_bool().unwrap_or(false);
    if let Some(m) = v["counters"].as_object() {
        for (k, n) in m {
            p.counters.insert(k.clone(), u(n));
        }
    }
    for a in v["mana_abilities"].as_array().into_iter().flatten() {
        let outputs = a["outputs"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|o| strs(o).iter().map(|t| mana_type(t)).collect())
            .collect::<Result<Vec<Vec<ManaType>>, String>>()?;
        p.mana_abilities.push(ManaAbility {
            cost: ManaAbilityCost {
                tap: a["tap"].as_bool().unwrap_or(false),
                sacrifice_self: a["sacrifice"].as_bool().unwrap_or(false),
                life: u(&a["life"]),
            },
            outputs,
            restriction: None,
        });
    }
    Ok(p)
}

/// The reference's game for a record: the payer's resources (other players' life).
pub fn game(rec: &J) -> Result<Game, String> {
    let mut g = Game::two_player();
    g.players.clear();
    for p in rec["players"].as_array().into_iter().flatten() {
        let id = PlayerId(p["id"].as_u64().unwrap_or(0) as u32);
        let mut pl = Player::new(id.0, p["life"].as_i64().unwrap_or(0));
        pl.left_game = p["left"].as_bool().unwrap_or(false);
        for m in p["pool"].as_array().into_iter().flatten() {
            pl.pool.push(mana_unit(m)?);
        }
        for c in p["hand"].as_array().into_iter().flatten() {
            pl.hand.push(card(c, id)?);
        }
        for c in p["graveyard"].as_array().into_iter().flatten() {
            pl.graveyard.push(card(c, id)?);
        }
        g.players.push(pl);
    }
    for p in rec["permanents"].as_array().into_iter().flatten() {
        g.battlefield.push(permanent(p)?);
    }
    g.active_players = rec["active"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| PlayerId(x.as_u64().unwrap_or(0) as u32))
        .collect();
    g.main_phase = rec["main_phase"].as_bool().unwrap_or(false);
    g.stack_empty = true;
    Ok(g)
}

/// The cost-changing effects the engine applied, as the reference's effects (each applying
/// to this spell or ability, with its amount fixed), and the spell's own additional costs.
pub fn effects(rec: &J, spells: bool) -> Result<(Vec<CostEffect>, Vec<CostSpec>), String> {
    let mut out = Vec::new();
    let mut own = Vec::new();
    let wrap = |k: EffectKind| {
        if spells {
            CostEffect::spells(SpellScope::default(), k)
        } else {
            CostEffect::abilities(AbilityScope::default(), k)
        }
    };
    for e in rec["effects"].as_array().into_iter().flatten() {
        match e["kind"].as_str() {
            Some("increase") => out.push(wrap(EffectKind::Increase {
                cost: cost_spec(&e["cost"])?,
                per: Count::One,
            })),
            Some("reduce_generic") => out.push(wrap(EffectKind::ReduceGeneric {
                amount: u(&e["amount"]),
                per: Count::One,
                max: None,
                floor_one: e["floor_one"].as_bool().unwrap_or(false),
            })),
            Some("reduce_mana") => out.push(wrap(EffectKind::ReduceMana {
                cost: parse_mana(e["cost"].as_str().unwrap_or(""))?,
                per: Count::Fixed(u(&e["times"])),
                colored_only: e["colored_only"].as_bool().unwrap_or(false),
            })),
            other => return Err(format!("unknown effect {other:?}")),
        }
    }
    for a in rec["own_additional"].as_array().into_iter().flatten() {
        own.push(cost_spec(a)?);
    }
    let min = u(&rec["minimum"]);
    if min > 0 {
        out.push(wrap(EffectKind::MinimumTotalMana(min)));
    }
    Ok((out, own))
}

/// The spell card being cast.
pub fn spell(rec: &J, payer: PlayerId, own: &[CostSpec]) -> Result<Card, String> {
    let s = &rec["spell"];
    let mut c = card(s, payer)?;
    c.convoke = s["convoke"].as_bool().unwrap_or(false);
    c.delve = s["delve"].as_bool().unwrap_or(false);
    c.improvise = s["improvise"].as_bool().unwrap_or(false);
    if !s["x_colors"].is_null() {
        c.x_colors = Some(colors(&s["x_colors"])?);
    }
    c.any_type = rec["engine"]["total"]["any_type"]
        .as_bool()
        .unwrap_or(false);
    match &rec["alt"] {
        J::Null => {}
        J::String(s) if s == "free" => c
            .alt_costs
            .push(AltCostDef::new("alt", AltBase::WithoutPayingManaCost)),
        v => c
            .alt_costs
            .push(AltCostDef::new("alt", AltBase::Cost(cost_spec(v)?))),
    }
    for a in rec["additional"].as_array().into_iter().flatten() {
        c.additional_costs
            .push(AddCostDef::mandatory(cost_spec(a)?));
    }
    for a in own {
        c.additional_costs.push(AddCostDef::mandatory(a.clone()));
    }
    Ok(c)
}

/// The mana costs whose hybrid and Phyrexian symbols are announced, in the reference's
/// order: the base (the alternative cost or the mana cost), then each additional cost.
pub fn announced_costs(card: &Card) -> Vec<ManaCost> {
    let mut v = Vec::new();
    let base = match card.alt_costs.first() {
        Some(AltCostDef {
            base: AltBase::Cost(c),
            ..
        }) => c.mana.clone(),
        Some(_) => None,
        None => card.mana_cost.clone(),
    };
    v.extend(base);
    for a in &card.additional_costs {
        v.extend(a.cost.mana.clone());
    }
    v
}
