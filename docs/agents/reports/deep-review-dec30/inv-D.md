# Investigator D: D1–D6

**Sources and how they are cited.** CR = `data/comprehensive-rules.txt`, effective 2026-11-06. "Ruling" = `data/rulings.jsonl.gz` (all from Wizards), with its date. Links: judge forum = `https://apps.magicjudges.org/forum/topic/<number>/`; Cranial Insertion (CI, a judges' column, not official) = `https://www.cranial-insertion.com/article/<number>`; the archive of Wizards' old columns = `https://archive.ormos.uk/en/articles/<path>`.

**Standing of the people quoted.** Jess Dunks: Magic Rules Architect at Wizards. Matt Tabak: Magic Rules Manager from 2010, still answers with #WotCstaff. Eli Shiffrin: Rules Manager 2016–2020. Paul Barclay: "TCG Rules Manager" in 2002. Rune Horvik (Saturday School, 2002–2004): "certified level 4 judge … also the NetRep for the DCI Judge Mailing List"; John Carter (Saturday School from August 2004): level 4 judge; both columns ran on Wizards' own site. Daniel Kitachewsky: level 3 judge, rules NetRep. Nathan Long: rules NetRep. Callum Milne: forum moderator, a judge without the NetRep title in the posts I read.

| | Verdict | Deciding source |
|---|---|---|
| D1 entering permanent triggers | LIKELY 95 % | CR 603.6d with 603.10; ruling Bioessence Hydra (2019-05-03) |
| D1 permanent leaving at the same time doesn't | LIKELY 97 % | CR 603.10/603.10a; ruling Dralnu, Lich Lord (2021-03-19) |
| D2a which wording counts once per source, which once for all | SETTLED | rulings Phantom Centaur (2022-12-08), Protection of the Hekma (2017-04-18), Force Bubble (2004-10-04) |
| D2b the mix (doubler per source + effect on all the damage) | OPEN: free choice source by source 75 %, whole-damage effect first 15 %, doubler for all sources or none 10 % | no source on several sources; rulings Dictate of the Twin Gods (2014-04-26), Fiery Emancipation (2023-09-01) |
| D2c Vigor: one application, one placement of counters per creature | LIKELY 90 % | CR 615.5; ruling Vizier of Remedies (2017-04-18) |
| D2d redirected damage joins the other damage in one event | LIKELY 93 % | CI 2487 (Pariah + enrage); Carter 2005-11-05 (Pariah's Shield + Phytohydra) |
| D3 Ashiok's effect first | LIKELY 85 % | CR 616.1g (with 119.4); forum 16936 (Milne 2015, destroyed / dies) |
| D3 the cost is paid whatever replaces it | SETTLED | CR 118.11 |
| D3 several symbols of one mana cost paid with life = one event with the total | LIKELY 88 % | ruling Rakshasa Vizier (2014-09-20); Tabak 2026-06-23; CI 4259 |
| D3 a symbol and an additional cost of life = one event | OPEN, 60 % (two events 40 %) | CR 118.8 against 601.2h and ruling Falco Spara (2022-04-29) |
| D4 nothing goes on the waiting marker's stack | LIKELY 80 % (triggers), 90 % (spells) | CR 807.5b with 117.3a, 603.3 |
| D5 {1} and 2 life | LIKELY 97 % | Tabak's June 2011 bulletin with the rulings on Training Grounds (2025-10-02) |
| D6 life paid isn't mana: the minimum fills up with generic mana | SETTLED | Tabak's June 2011 bulletin |

---

## D1 (id 145): "as this enters, pay / discard" and permanents entering or leaving at the same time

**Readings.**
- **R1**: the payment or discard is part of the event in which the permanents enter. Abilities are checked against the board immediately after that event: an ability of a permanent that entered in it triggers; an ability of a permanent that left in it doesn't (unless it is one of the abilities that look back).
- **R2**: the payment or discard happens before the permanents enter. The permanent entering isn't there yet and doesn't trigger; the one that leaves still is and does.

**Rules.**
- 603.6d: "Such text is a static ability—not a triggered ability—whose effect occurs as part of the event that puts the permanent onto the battlefield."
- 603.10: "Normally, objects that exist immediately after an event are checked to see if the event matched any trigger conditions". The exceptions, 603.10a: "leaves-the-battlefield abilities, abilities that trigger when a player sacrifices a permanent, abilities that trigger when a card leaves a graveyard, and abilities that trigger when an object that all players can see is put into a hand or library" (and 603.10b–g: phasing out, becoming unattached, losing control, being countered, losing the game, planeswalking away). Losing life and discarding are in none of them.
- 614.12a puts only the *choice* before the event ("that choice is made before the permanent enters the battlefield"), not the payment.

**For R1, official.**
- The closest ruling, on something that is part of *another* permanent's entry and seen by a permanent entering beside it: Bioessence Hydra (2019-05-03): "If Bioessence Hydra enters the battlefield at the same time as a planeswalker you control, the loyalty counters that planeswalker will receive won't be counted to determine how many counters Bioessence Hydra enters the battlefield with, but they will cause its last ability to trigger."
- Fathom Mage (2013-01-24): "If Fathom Mage enters with a +1/+1 counter on it (perhaps due to Master Biomancer), its last ability will trigger once for each +1/+1 counter it entered with."
- Kindred Discovery (2022-06-10): the type is chosen as it enters, and "if it is entering the battlefield at the same time as any creatures of the chosen type, its last ability will trigger."
- Monstrous War-Leech (2022-09-09), "As this creature enters, … mill four cards": "It happens at the same time that Monstrous War-Leech enters the battlefield". Minion of the Wastes (2011-01-25): "The life is paid as Minion of the Wastes enters." Nameless Race (2004-10-04): "The life payment is made just as the card is being put onto the battlefield."
- Lakeside Shack and the other lands of its cycle (2024-09-20) entering with a shock land: they "use the life totals of all players before choices are made for that shock land's replacement effect", so the life isn't gone yet when the entry is worked out.
- Jess Dunks, 2026-04-24, on devour (https://bsky.app/profile/wotcjess.bsky.social/post/3mkb7xjsr6c2j): "Even though you've chosen which creatures to devour at that point, they aren't actually sacrificed until the moment the creature enters. #WotCstaff"

**For the leaving half of R1, official.**
- Dralnu, Lich Lord (2021-03-19), permanents sacrificed in the same event in which they are dealt damage: "Any abilities of the sacrificed permanents that would trigger on that damage don't trigger, but abilities of other permanents that trigger on that damage do." Damage, like losing life and discarding, isn't in 603.10a's list.
- Myth Unbound (2018-07-13): "If Myth Unbound leaves the battlefield at the same time as your commander is put into the command zone, its last ability won't trigger."
- Devouring Hellion (2019-05-03): "If any of the sacrificed permanents have abilities that trigger when Devouring Hellion enters the battlefield (such as that of Kronch Wrangler), those abilities won't trigger." Rescuer Sphinx (2019-05-03) says the same of the permanent it returns.
- Deathless Knight (2019-10-04), for a life trigger: it "must be in your graveyard immediately after you gain life for its last ability to trigger."

**For R1, judges.** Kitachewsky, forum 2413 (2013-01-21): "For the ability to trigger, you therefore need two conditions: - the triggering event happens, - the triggered ability exists just after the triggering event." Milne, forum 38698 (2017-10-05, The Gitrog Monster destroyed together with a land): the game "doesn't "look back in time", so it cannot "see" other permanents that are being put into the graveyard at the same time". CI 2165 (2016-12-19), Lumberknot entering with devour, says both halves: "most triggered abilities trigger based on the game state after the event that triggered them, but some triggers look back in time to the game state before the event. "Dies" triggers belong to the category of triggers that look back in time. The event in question is that Lumberknot enters the battlefield while the chosen creatures die at the same time. Before this event, Lumberknot wasn't on the battlefield, so its ability wasn't around to trigger." A trigger on losing life or discarding isn't of the kind that looks back. CI 283 (2010-06-07), Predator Dragon devouring Bladewing's Thrall, whose own ability then triggers from the graveyard on the Dragon: "Predator Dragon's resolution is one event in which the Thralls go to the graveyard due to being devoured and Predator Dragon enters the battlefield at the same time. After this event, the game checks for any triggered abilties whose trigger condition matches the event that just happened." CI 213 (2009-01-26), Caldera Hellion devouring a creature with persist: both triggers go on the stack together. Horvik, Saturday School #83 (2004-06-19, `saturdayschool/2004/06-19-saturday-school-83`), Minion of the Wastes with Lich's Tomb: "The Minion is in play when you make the sacrifice".

**Against.**
- Old rulings say "before": Shimatsu the Bloodcloaked (2004-12-01) "You sacrifice the permanents before Shimatsu enters"; Overlaid Terrain (2004-10-04) and Wood Elemental (2004-10-04) "right before". They explain why you can't use what is sacrificed, and are older than the rulings above.
- Tabak, 2025-05-09 (https://bsky.app/profile/wotcmatt.bsky.social/post/3loqx3vmrfc2i), asked whether "As ~ enters, X" is a synonym for "instead X and then ~ enters": "It gets technical, but basically yes." And on 2025-06-27 (https://bsky.app/profile/wotcmatt.bsky.social/post/3lsmaq6hrps22), on a replaced event with two actions, that they are performed "sequentially, just like everything else"; but the next day (https://bsky.app/profile/wotcmatt.bsky.social/post/3lso7qawu3c2w): "The two actions are still part of the same event." 603.10 asks about the board after the *event*, so this fits R1; it is the reason I don't call the point settled.
- Dunks, 2026-04-09 (https://bsky.app/profile/wotcjess.bsky.social/post/3mj3ncq4tis2y): "I'd expect it to be simultaneous, though looking at the devour rules, there may be some ambiguity that needs to be cleaned up." No rule on this was changed since (603.6d is as before; 614.13a and 603.10a were only clarified in 2026).
- No ruling names a trigger on such a discard or payment itself. I went through the rulings of all 157 cards that pay, discard, sacrifice, reveal, exile, return or mill something as they enter (Heightened Awareness, Phyrexian Processor, Indominus Rex, Minion of the Wastes, Nameless Race, the shock lands, devour, amplify, Rescuer Sphinx, Sutured Ghoul and so on). Mox Diamond and Lotus Vale have another template ("instead. If you do, put this … onto the battlefield") and prove nothing here.

**Verdict.** The entering permanent's ability triggers: **LIKELY 95 %** (603.6d + 603.10; Bioessence Hydra). A permanent that leaves at the same time doesn't trigger on the life or the discards: **LIKELY 97 %** (603.10/603.10a; Dralnu). For "whenever a player sacrifices" and leaves-the-battlefield abilities it is the other way round, by 603.10a: the leaving permanent's triggers, the entering one's doesn't.

**Test situations.**
1. One effect (Genesis Wave) puts Vilis and Phyrexian Processor onto the battlefield together; you pay 3 life. R1: draw 3. R2: draw 0.
2. The same with Bone Miser and Heightened Awareness, hand of two creature cards, one land card and one instant. R1: two Zombies, {B}{B}, draw 1. R2: nothing.
3. Vilis is on the battlefield; Rescuer Sphinx and Phyrexian Processor enter together, the Sphinx returns Vilis to its owner's hand, you pay 3. R1: draw 0. R2: draw 3.
4. Contrast: Mayhem Devil entering together with Overlaid Terrain doesn't see the lands sacrificed; a Mayhem Devil sacrificed to an entering devour creature sees all of them, itself included.
5. Official: Bioessence Hydra entering together with a planeswalker of loyalty 4 gets no counters as it enters and then four from its ability.

---
## D2 (id 146): combat damage from two creatures at the same time

### D2a. Which effects count once per source, which once for all the damage?

**Readings.** (1) The wording decides: "a source would deal damage" looks at each source's damage, "damage would be dealt to [X]" / "the next time damage would be dealt" / "all damage that would be dealt" looks at everything dealt to X at that time. (2) Every source's damage is always an event of its own. (3) All of it is always one event.

**Rule.** 700.1: "The text of triggered abilities and replacement effects defines the event they're looking for. One "happening" may be treated as a single event by one ability and as multiple events by another."

**Once for all the damage of that time (rulings).**
- Phantom Centaur and the other Phantoms (2022-12-08): "all of the damage is prevented and only one +1/+1 counter is removed." Oathsworn Knight (2019-10-04): "its last ability applies once." Undergrowth Champion (2015-08-25): "its prevention effect will apply once to all that damage."
- Force Bubble (2004-10-04): "that one replaces all of the damage. You can't split the damage between them. … Note that damage from multiple sources that happens at one time (such as combat damage) gives one choice, not one per source."
- Pariah (2024-04-12): "You can't divide damage dealt by one source or combat damage dealt by multiple creatures simultaneously."
- "The next time damage would be dealt": Mirrorwood Treefolk (2004-10-04): "during combat it is possible for multiple sources to damage the Treefolk at one time, in which case damage from all of those sources is redirected"; Glarecaster (2004-10-04) the same.
- Shields with an amount, CR 615.7: "Such effects count only the amount of damage; the number of events or sources dealing it doesn't matter." With several sources at once the damaged player "chooses which damage the shield prevents".
- Triggers alike: Requiem Monolith (2025-07-25), the enrage creatures (2018-01-19): once, for the total.

**Once per source (rulings).** Protection of the Hekma (2017-04-18): "1 damage from each of those sources is prevented." Ajani Steadfast (2014-07-18): two unblocked 3/3s, "You'll be dealt a total of 2 damage." Nine Lives (2020-06-23): one counter for each source. Likewise Lymph Sliver (2021-03-19), Temple Altisaur (2018-01-19), Shield of the Realm (2018-04-27), Djeru, With Eyes Open (2017-07-14). CR 615.10: "It will apply separately to damage from other applicable events that would happen at the same time".

**Judges, saying why.** CI 680 (2012-11-19), four attackers and two Palisade Giants: "Palisade Giant doesn't look for "a source" dealing damage - it just looks for any one time of damage being dealt and moves it around." CI 634 (2012-10-08) has the same answer for two attackers, and its author Carsten Haese adds in a comment, on two shields of 3 and two sources of 2: "The damage constitutes one event in which 4 total damage would be dealt to the shielded creature." CI 240 (2009-08-10), Protean Hydra and Fog against two 2/2s: "both effects want to replace all combat damage at once, and not the damage "from a source," so your Hydra will lose 4 or 0 counters - 2 isn't an option." CI 2508 (2017-11-20), Phantom Tiger blocked by two creatures: "Just one counter is removed." Horvik, Saturday School #44 (2003-09-20, `saturdayschool/2003/09-20-saturday-school-44`): Sphere of Duty "applies to each green source that deals damage, so if damage is dealt by 3 sources, it will apply 3 times. Phantom Centaur, on the other hand, simply applies "If damage would be dealt to Phantom Centaur". It doesn't refer to a "source" at all, so no matter how many sources deal damage, it can prevent all of it in one go." Milne, forum 15946 (2015-02-10), two attackers and two Channel Harms: "there is only one instance of the event … When you apply a Channel Harm to that one event, it will prevent all of the applicable damage". Milne, forum 44107 (2018-06-25): "there's no inherent property of the creatures dealing damage that defines how many events it "actually is"–there is only how many events a particular ability sees in it."

**Against.** Carter, 2006-02-04 (`saturdayschool/2006/02-04-the-gruul-hounds-of-war`) let each of two attackers' damage go to a different Pariah's Shield, and the 2024 Pariah ruling says the opposite and decides. CI 196 (2008-10-06) split the damage between two Empyrial Archangels too, but took it back a week later, CI 197 (2008-10-13): "Any time a lump of damage is being dealt to you, from any number of sources (such as combat damage), you will get to choose one of your Archangels".

**Special case, life.** 119.9 and 119.10 (since Core Set 2020) make "whenever/if [a player] (would) gain life" count per *source*. No such rule exists for damage or for losing life, so it isn't to be carried over.

**Verdict: SETTLED**, reading (1).

**Tests.** Phantom Centaur with three counters is dealt damage by two creatures at once: two counters stay (reading 2: one). Protection of the Hekma, attackers with power 2 and 3: 3 damage (reading 3: 4). Two Force Bubbles, attackers 2 and 3: all 5 counters on one of them.

### D2b. The mix: a doubler on "a source" and an effect on all the damage

*Situation*: Furnace of Rath ("If a source would deal damage …, it deals double that damage") and Phytohydra ("If damage would be dealt to this creature, put that many +1/+1 counters on it instead") or Force Bubble; two creatures deal 2 and 3 at once.

**Readings.**
- **(i)** 616.1 is followed literally: the damaged player (or the creature's controller) chooses one application at a time; the doubler is applicable to each source's damage separately, the other effect to whatever damage is there when it is chosen, after which nothing is left. Results: 5, 7 (the 2 doubled), 8 (the 3 doubled) or 10.
- **(ii)** One source's damage is "an event contained within" all the damage, so 616.1g makes the whole-damage effect go first: 5 only.
- **(iii)** The doubler is one effect and is chosen once, for all sources or none: 5 or 10.

**No source answers this for several sources.** I searched the rulings, the forum (every page of the results for Furnace of Rath, Phytohydra, Gratuitous Violence, Fiery Emancipation, Dictate, Angrath's Marauders, Vigor, Gisela, Crumbling Sanctuary, Force Bubble, Torbran, Inkshield, Selfless Squire, "616.1f", "616.1g", "damage event", "one event", "prevention effect", "double damage" and others), Cranial Insertion (the same cards), the archive and the three Bluesky accounts.

**For (i).**
- The rulings on doublers and shields always give a free choice, with no exception for several sources, also after 616.1g was written (April 2017): Fiery Emancipation (2023-09-01): "If multiple replacement or prevention effects try to modify damage that would be dealt to a player or permanent, the player or the controller of the permanent chooses the order in which they apply." Likewise Torbran (2019-10-04), Twinflame Tyrant (2024-11-08), Fated Firepower (2025-10-02), Phytohydra itself (2005-10-01).
- Dictate of the Twin Gods (2014-04-26) works the mix through with a whole-damage shield (Decorated Griffin, "Prevent the next 1 combat damage that would be dealt to you this turn") on "3 combat damage": "You can either (a) prevent 1 damage first and then let Dictate of the Twin Gods's effect double the remaining 2 damage … or (b) double the damage to 6 and then prevent 1 damage". So the per-source effect may go first, against (ii).
- With one source, judges say the same of exactly this mix: CI 3850 (2022-09-26), Gisela's doubling and Selfless Squire's "prevent all damage that would be dealt to you this turn", 2 damage: "Bran can choose between two and four"; CI 52 (2006-01-09), Phytohydra and Ghosts of the Innocent (halving, per source): 4 or 2 counters, its controller's choice; CI 3557 (2021-05-31), Hostility (per source) and Purity (all noncombat damage): the damaged player chooses.
- With several sources and two effects that both count per source, judges let the choice be made for each source: CI 1332 (2014-07-07), Lymph Sliver (absorb 1) blocked by two creatures under Dictate of the Twin Gods: "For each of the two, you may choose to prevent 1 damage, and then double it to 2." So the doubler isn't chosen once for all sources, against (iii). CI 3557 also, one source hurting two players under Furnace of Rath: each player orders the effects on their own part.
- 615.10 (above) and Horvik's "it will apply 3 times" make each source's damage an application of its own, and 616.1f repeats the choice after each: this gives 7 and 8, against (iii).
- 615.13 speaks of a prevention effect "applied to one or more simultaneous damage events", and 615.7 lets the damaged player choose which source's damage a shield prevents. So the effect on all the damage is applied to several events side by side, not to one large event that contains them, against (ii).
- 120.4d's second example applies an effect on one source (Awe Strike) to its part of one combined event "[10 damage is dealt to the defending player]" and leaves the rest.

**For (ii).** The letter of 616.1g: "one replacement or prevention effect may apply to an event, and another may apply to an event contained within the first event. In this case, the second effect can't be chosen until after the first effect has been chosen." It was written for tokens (Shiffrin, 2017-04-28, `feature/2017/04-28-amonkhet-update-bulletincomprehensive-rules-changes`: "you have to double token creation before you apply "as this enters the battlefield" effects"), but there is an official parallel, drawing cards: an effect on "one or more cards" comes before one on "a card" (CR 121.2a; Alms Collector 2017-08-25; Quantum Riddler 2025-07-25: "applies to an instruction to draw more than one card before any replacement effects apply to individual cards drawn"). What speaks against the parallel: for draws and tokens the rules say so expressly, and with tokens the order holds even when there is only one part (the rule's example creates a single token), while for damage from a single source the rulings leave the choice free; so they don't treat a source's damage as "contained" in the damage dealt to the creature. And that free choice would vanish as soon as a second source deals damage.

**For (iii).** Only the rulings' way of speaking of "the order in which [the effects] apply", as if each were applied once.

**Verdict: OPEN.** (i) 75 %, (ii) 15 %, (iii) 10 %. The result 5 is legal under every reading, 10 under (i) and (iii); 7 and 8 rest on (i) alone.

**Tests.** Phytohydra with Furnace of Rath, blocked by creatures with power 2 and 3: which of 5, 7, 8, 10 counters can its controller get? Dictate of the Twin Gods and one shield of Decorated Griffin ("Prevent the next 1 combat damage"), attackers 2 and 3: 8 or 9 damage under (i) and (iii), only 8 under (ii).

### D2c. Vigor

**Readings.** One application to all the damage dealt to the creature at that time, with one placement of counters; or one for each source.

**For the first.** The text has no "source" (D2a). 615.5: "The prevention takes place at the time the original event would have happened; the rest of the effect takes place immediately afterward." 615.13 speaks of a prevention effect "applied to one or more simultaneous damage events", and Shiffrin's note on its introduction (2017-01-20, `feature/2017/01-20-aether-revolt-update-bulletincomprehensive-rules-changes`; it was 615.12 then) says of three attackers and a Fog: "it triggers once." For counters that come from several creatures' damage at once: Vizier of Remedies (2017-04-18): "causes only one counter fewer to be put on that creature. Its effect doesn't apply separately for each creature dealing damage"; All Will Be One (2023-02-04): "those counters are placed as a single event, and the ability triggers one time."
**Against.** Nothing found; no ruling of Vigor's speaks of several sources.
**Verdict: LIKELY 90 %** (one application per damaged creature, one placement of counters on it).
**Test.** Vigor and Hardened Scales; another creature of yours is dealt 2 and 3 at once: 6 counters (one placement) or 7 (two). Two of your creatures damaged at once: one placement each.

### D2d. Redirected damage and other damage to the same creature

**Readings.** The redirected damage joins the damage the creature is dealt anyway (one event for an ability that doesn't mention sources); or it is an event of its own.

**For one event.**
- CI 2487 (2017-10-30), the question itself, for a trigger: Ripjaw Raptor with Pariah, Pyrohemia once: "Just one. Pyrohemia deals all of its damage at the exact same time regardless of where it's going, so Ripjaw's enrage ability sees the 2 damage all as one instance of damage being dealt, and will therefore trigger only once." CI 48 (2005-12-12), Coalhauler Swine with Pariah's Shield and Flame Wave: 8 damage, one trigger for 8.
- For a replacement effect: Carter, 2005-11-05 (`saturdayschool/2005/11-05-turning-of-the-leaves`), Pariah's Shield on Phytohydra with Earthquake: the two effects "are trying to apply to one event. Each replacement gets to affect the "stuff takes damage" event only once. [CR 419.6a] The optimal choice would be to apply the Pariah's Shield replacement first, and then let the Phytohydra get counters for all of the damage. However, you could apply the Phyto replacement and get counters and then apply the Pariah's replacement giving your damage to the Hydra (which the Hydra's replacement won't apply to)." 419.6a is today's 614.5 ("it gets only one opportunity to affect an event or any modified events that may replace that event"), so it still holds.
- For an effect that does count sources, when both parts come from the *same* source: Kitachewsky, "L3 … Rules NetRep", forum 4521 (2013-06-09): "Damage redirection effects don't modify the number of instances of damage - they just modify the recipients." CI 3862 (2022-10-17, Seismic Wave with Torbran) says the same of 2 and 1 damage from one source to one creature.
- For *prevention* effects Milne adds (forum 16159, 2015-02-16): "unless the damage is unpreventable, prevention effects can and will invoke themselves repeatedly to the same event if they're still applicable" (614.5 speaks of replacement effects only; 615.12a limits only unpreventable damage). So Protean Hydra's or Vigor's effect, used before the redirection, applies again to what is redirected.

**Against.** Nothing found.
**Verdict: LIKELY 93 %**, one event.
**Tests.** Ripjaw Raptor wearing your Pariah blocks a 2-power attacker while a 3-power attacker is unblocked: one enrage trigger (reading 2: two). Phytohydra wearing your Pariah, 3 damage to you and 2 to it at once: 5 counters (Pariah first), or 2 counters and 3 damage (its own effect first); reading 2 would also give 2 + 3 = 5 counters in the second order. Undergrowth Champion with three counters in that place: one counter removed if Pariah goes first.

---
## D3 (id 147): paying life under Ashiok with Enduring Angel or Bloodletter of Aclazotz

### D3a. Which effect applies to the payment, and is the cost paid?

**Readings.**
- **(A)** Paying life is the outer event and the loss of life (or the reduced life total) is contained in it, so by 616.1g Ashiok's effect must be chosen first. Then no life is lost and the other two have nothing to replace.
- **(B)** Paying life *is* losing life, one event, so by 616.1e the player who pays may choose any of the effects first.

**Settled around it.**
- *Who chooses*: "the affected player" (616.1), so the player who pays; never Bloodletter's controller, who is their opponent.
- *The cost is paid whatever happens*: 118.11: "The actions performed when paying a cost may be modified by effects. Even if they are, meaning the actions that are performed don't match the actions that are called for, the cost has still been paid." CI 1318 (2014-06-16, Birthing Pod under Rest in Peace) says the same, and Kitachewsky, forum 8542 (2014-02-18), of a commander that goes to the command zone instead of being exiled as a cost: "The fact that the actions to pay the cost are replaced and do something else doesn't matter."
- *Ashiok's effect can't be declined*: ruling (2023-09-01): "isn't optional. You can't choose to pay life instead of exiling cards from the top of your library while you control Ashiok, and you can't split the payment between life and cards."
- *What may be attempted*: 119.4 compares the life total with "the amount of the payment", and the ruling (2023-09-01) says Ashiok doesn't allow "an amount of life greater than your current life total". So at 2 life a payment of 2 may be begun, also under Bloodletter.

**For (A).**
- 118.3b and 119.4 describe the payment by what happens inside it: "Paying life is done by subtracting the indicated amount of life from a player's life total"; "the player loses that much life". 616.1g: "one replacement or prevention effect may apply to an event, and another may apply to an event contained within the first event. In this case, the second effect can't be chosen until after the first effect has been chosen."
- The nearest parallel, an action and what it consists of: Milne, forum 16936 (2015-03-24), totem armor ("would be destroyed") and Anger of the Gods ("would die"): "Totem Armor is looking for the creature to be destroyed, while Anger of the Gods is looking for the creature to die, which is what would happen if it gets destroyed. We apply Totem Armor's replacement first, and it replaces the destruction event entirely. This means the game never gets around to the creature dying, so Anger of the Gods never has a chance to apply." Put paying for destroying and losing life for dying, and this is the question.
- 616.1g isn't for tokens alone: 121.2a applies it to drawing several cards ("This modification occurs before considering any of the individual card draws. See rule 616.1g."), with the rulings Alms Collector (2017-08-25) and Quantum Riddler (2025-07-25).
- Milne on the same rule (then 616.1f), forum 46001 (2018-10-22): "Since Parallel Lives applies to the larger event, its effect must be applied first".
- The CR orders damage and its results the same way: 120.4b (effects on the damage) before 120.4c (effects on "those results (such as life loss or counters)").
- 614.13b's example has Ashiok's effect simply applied to a payment ("the next two cards will be exiled"), and the ruling above says you *can't* pay life instead.

**For (B).** 119.4's "in other words, the player loses that much life" reads as one event under two names, and the rulings on Exquisite Blood (2012-05-01) and Vilis (2019-07-12, "A player loses life if they pay life") treat them so. Before 616.1g existed Kitachewsky let the player choose, for the same pair destroyed / put into the graveyard: forum 4617 (2013-06-18), "Both replacement effects are thus eligible, since both events are about to happen"; the rule of 2017 now says otherwise. For an effect on a discard and one on the card going to the graveyard the player chooses (Obstinate Baloth 2017-11-17 and 2022-10-14, Wilt-Leaf Liege 2024-11-08: "you choose which one to apply"), but there both only change where the card goes, and the discard still happens.

**No direct answer found** in the rulings, on the forum, in Cranial Insertion, on Bluesky or by web search for Ashiok with Enduring Angel, Bloodletter, Vilis or K'rrik.

**Verdict.** (A) **LIKELY 85 %**, (B) 15 %. That the cost is paid in every case: **SETTLED** (118.11).

**Tests** (2 life, library of 10, pay 2 life as a cost).
| Board | (A) | also possible under (B) |
|---|---|---|
| Ashiok + Enduring Angel | 2 cards exiled, life 2, Angel not transformed | nothing exiled, Angel transformed, life 3 |
| Ashiok, opponent's Bloodletter, opponent's turn | 2 cards exiled, life 2 | the doubling first: then Ashiok's effect still applies if the doubled loss still counts as paying life (616.1f), and cards are exiled; if it doesn't, you lose 4 life and the game. No player would choose this |
| Enduring Angel alone | transformed, life 3, cost paid | the same |
| Bloodletter alone | life −2, cost paid, you lose | the same |
| Ashiok + Angel, library of 1 | Ashiok doesn't apply: transformed, life 3 | the same |

### D3b. Several life payments in one cost

**Readings.** One event with the total; or one event for each symbol or cost.

**For one event.**
- The closest ruling, on payments made in place of single mana symbols: Rakshasa Vizier (2014-09-20): "Exiling cards from your graveyard to pay the cost of a spell with delve is a single action. It will cause Rakshasa Vizier's ability to trigger once, putting a number of +1/+1 counters on it equal to the number of cards you exiled."
- Matt Tabak, 2026-06-23 (https://bsky.app/profile/wotcmatt.bsky.social/post/3mowdjupbgs2t), a cumulative upkeep of several coin flips under Edgar, a *replacement* effect: "All costs are paid at the same time, so the cost becomes "flip three coins," etc. Edgar will affect all the flips. … #WotCstaff"
- CI 4259 (2024-07-22), the exact case with a trigger, K'rrik cast for three times 2 life beside Vilis: "K'rrik's cost is paid all at once, in one lump sum, so Vilis sees you lose 6 life in one go".
- An additional cost beside them: 118.8, which the controller "must pay at the same time they pay the spell's mana cost or the ability's activation cost"; Thornscape Battlemage (2017-03-14): "at the same time". Costs to attack: Tax Taker (2024-11-08): "aggregated and are paid all at once". Killing Wave (2012-05-01): "Then each player pays life and sacrifices creatures at the same time."
- Dunks on 606.4–6 (2021-06-18, `feature/2021/06-18-comprehensive-rules-changes`), loyalty costs: "combined into a single cost … This also matters for replacement effects that care about putting counters on objects."
- Ashiok's ruling "you can't split the payment between life and cards" would be broken by separate events with a small library.

**Against, for costs that are separate components.** 601.2h: costs are paid "in any order", so one after another. Official rulings use that: Falco Spara, Pactweaver (2022-04-29): "you can pay the costs in any order, which means that you may remove a counter from a creature then sacrifice it to pay the casualty cost"; Sinister Concoction (2016-04-08) likewise. Milne, forum 45775 (2018-09-18): "Each such part is a separate component, and when an activated ability has more than one component to its costs, those different costs can be paid in any order relative to each other." By that measure several symbols of one mana cost are one component, and a symbol and an additional cost of life are two. The explicit rule for loyalty costs (606.5) also suggests there is no general one. Plague of Vermin (2008-05-01) counts three payments as "three separate instances of losing life", but those are made at different times.

**A library with enough cards for one payment but not for all.** Under one event Ashiok's condition ("while your library has at least that many cards in it") is asked of the total: it fails, and all of it is paid with life ("you'll just pay life as normal", ruling 2023-09-01).

**Verdict.** Several symbols in one mana cost: one event with the total, **LIKELY 88 %**. A symbol and an additional cost beside it: **OPEN**, one event 60 % (118.8, Tabak's "All costs are paid at the same time"), two events in the order the player chooses 40 % (601.2h with Falco Spara).

**Tests** (Dismember, {1}{B/P}{B/P}, life for both symbols, under Ashiok, 20 life).
- Library of 3: one event: 4 life paid, life 16, nothing exiled. Two events: 2 cards exiled and 2 life paid, life 18.
- Library of 4 or more: 4 cards exiled either way.
- At 3 life with a large library: one event: not allowed (4 is more than 3). Two events: allowed.
- With Vilis instead of Ashiok: one trigger, draw 4 (not twice 2).
- A spell with one {B/P} paid with life and "pay 2 life" as an additional cost, library of 3: one event: 4 life. Two events: 2 cards exiled and 2 life.

---
## D4 (id 148): Grand Melee, the stack of a marker whose holder must wait

*Situation*: eight players A–H in seating order to the left. B is taking a turn with marker 1. H's turn has ended and A has received marker 2, but can't begin (807.4d: a marker is within three seats to the left). An ability A controls triggers in B's turn, which is within A's range of influence (B sits next to A).

**Readings.**
- **(A)** No turn, phase or step runs on the waiting marker, so nobody receives priority for its stack and nothing is put there. The trigger goes on the stack of the turn that is running, and so does any spell A casts.
- **(B)** The marker "represents its own stack" from the moment A has it and it is within A's range, so A may choose it. (B1) The ability then waits there until A's turn begins, that is, it resolves in A's upkeep at the earliest; or (B2) A and both neighbours get priority for it at once, outside any turn.

**Rules.**
- 807.5: "Each turn marker represents its own stack." 807.4: "Each turn marker represents an active player's turn." 807.4c and 807.4g distinguish a holder "during their turn" from one "before their turn begins" / "who's not taking a turn".
- 807.5b gives the choice only "If a player *has priority* for multiple stacks": "the player must specify which one of *those* stacks the spell or ability is put on. If an object on one of those stacks caused the triggered ability to trigger, the player must put it on that stack." (emphasis mine)
- 807.5a: "A player gets priority for a particular turn marker's stack *only if* the turn marker is within their range of influence or an object on that stack is controlled by a player within their range of influence": a condition, not a grant. What grants priority is 117.3: the active player "at the beginning of most steps and phases", after something resolves, after casting, or when it is passed on. None of that happens for a marker without a turn.
- 603.3: a triggered ability is put on the stack "the next time a player would receive priority": here in B's turn. 117.1: only "the player with priority may cast spells".

**For (A).** The rules above taken together. Then 807.4g: a marker "designated for removal" whose holder isn't taking a turn "is removed immediately", and 807.4c hands a waiting marker on at once when its holder leaves the game; neither says a word about objects on its stack, so the rules assume there are none. 500.12: "No game events can occur between steps, phases, or turns", which is where a waiting marker is.

**For (B).** 807.5 makes no exception for a marker that waits, and 807.5a's condition is met for A and both neighbours.

**What I looked for without finding an answer.** The history of 807.4d, 807.4i, 807.5, 807.5a and 807.5b (only changes of pronouns); the CR changes of 2007 (after the Grand Melee at Gen Con) and of July 2010 (Gottlieb: turn-marker passing and removal, nothing on stacks); the reports of the Gen Con Grand Melees of 2014 (https://blogs.magicjudges.org/reports/2014/10/02/gencon-2014-grand-melee-head-judge-tournament-report/) and 2015; the forum (7861, 13943: logistics only); CI 3957; Usenet; Bluesky (Dunks, 2026-02-16, https://bsky.app/profile/wotcjess.bsky.social/post/3mex3qn54es2r, says only that spells can be on several stacks at once).

**Verdict.** (A) **LIKELY 80 %** for a triggered ability (a player might be thought to have "priority" in a loose sense), 90 % for a spell or activated ability, which needs priority for that stack. (B1) 15 %, (B2) 5 % for a trigger. It is an inference from the rules, not anyone's answer: a good question for the rules team.

**Test.** The situation above; A controls Blood Artist and a creature dies in combat in B's turn.
- (A): the ability goes on marker 1's stack. A, B and C get priority there, and H too, since an object on it is controlled by A (807.5a); once they pass it resolves, in that combat and before A's turn begins. A isn't offered marker 2's stack.
- (B1): A may choose marker 2's stack; it resolves in A's upkeep.
- If an object on marker 1's stack caused the trigger, (A) and (B) agree: marker 1's stack.

---

## D5 (id 149): Training Grounds and Hex Parasite, X = 2, life for {B/P}

**Readings.**
- **(A)** {1} and 2 life: the mana in the cost is {2} (the X) once life is announced for {B/P}; the reduction can't take it below one mana.
- **(B)** 2 life alone: the symbol {B/P} counts as the "one mana" that stays, or the life does.

**Rules.** 601.2b comes first: "If a cost that will be paid as the spell is being cast includes Phyrexian mana symbols, the player announces whether they intend to pay 2 life or a corresponding colored mana cost for each of those symbols"; 118.13a and 602.2b say the same for activation costs. Then 601.2f: the total cost is the cost "as determined in rule 601.2b" plus increases, minus reductions. 107.4f: the symbol "represents a cost that can be paid either with one mana of its color or by paying 2 life". 118.7a: the reduction touches only generic mana.

**For (A), official.**
- Matt Tabak, June 2011 Update Bulletin (2011-06-10, https://archive.ormos.uk/en/articles/feature/2011/06-10-june-2011-update-bulletin), explaining the Phyrexian part of 601.2b: "To be clear, a Phyrexian mana symbol represents a cost that can be paid either by spending mana or paying life. If you choose to pay 2 life to cast Surgical Extraction, for example, you have not spent any mana to do so, so it could be countered by Nix. Similarly, Trinisphere will see that you are casting a spell that costs fewer than three mana and changes the cost to [3 generic mana] and 2 life." So the life isn't mana when effects look at how much mana a cost has.
- Training Grounds (2025-10-02): the ability "can reduce the part of an activation cost represented by generic mana symbols down to nothing, as long as it still costs at least one mana. For example, if an activation cost is {2}{G}, you'd have to pay only {G}. If an activation cost is {2}, though, you'd still have to pay {1}." And: "It also won't affect nonmana parts of an activation cost, if there are any."
- Tazri, Beacon of Unity (2020-09-25), for symbols payable in two ways: "you choose which cost you'll pay for each of the four mana symbols", then "add up the total cost, apply any additional costs, then apply any cost reductions." Zirda, the Dawnwaker (2020-04-17): "The activation cost is reduced by only {1} if doing so reduces that cost to one mana."
- The nearest parallel, reductions and symbols such as {2/B}: Flame Javelin, Reaper King and others (2008-05-01): "If an effect reduces the cost to cast a spell by an amount of generic mana, it applies to a monocolored hybrid spell only if you've chosen a method of paying for it that includes generic mana." The reduction looks at the cost as it is after the choice of 601.2b, not at the printed symbols.
- Paul Barclay, Ask Wizards, 2002-09-16 (https://archive.ormos.uk/en/articles/askwizards/2002/09-02-ask-wizards-september-2002), on Heartstone's wording then: "If this would make an ability cost 0 or less mana to play, it costs {1}, plus any nonmana costs." Its present wording is Training Grounds'.

**For (A), judges.** CI 3172 (2019-12-02): "Training Grounds doesn't care about non-mana portions of the costs it reduces and can only ever reduce the mana portion of an activated ability's cost to one mana no matter what other non-mana components the cost may have."

**For (B).** {B/P} is a colored mana symbol (107.4f), whatever is paid for it, and one ruling read to the letter counts symbols: Biomancer's Familiar (2019-01-25): "An ability that has only one generic mana and some amount of other mana symbols in its activation cost will have its cost reduced by {1}." It doesn't speak of symbols paid with life; 601.2b/f and Tabak's note do.

**The other cards** (Zirda; Biomancer's Familiar; Heartstone; Power Artifact; Agatha of the Vile Cauldron; Forensic Gadgeteer; Convergence of Dominion) have the same sentence, "can't reduce the mana in that cost to less than one mana", so the answer is the same. I found no source that names one of them together with a Phyrexian symbol, which is why this isn't called settled.

**Verdict: (A) LIKELY 97 %.**

**Tests** (Training Grounds, Hex Parasite {X}{B/P}).
| X | {B/P} paid with | (A) | (B) |
|---|---|---|---|
| 2 | life | {1} and 2 life | 2 life |
| 2 | {B} | {B} | {B} |
| 3 | life | {1} and 2 life | {1} and 2 life |
| 1 | life | {1} and 2 life | 2 life |
| 0 | life | 2 life | the same |

(For X = 0: Training Grounds, 2025-10-02: if the ability "costs no generic mana to activate", it "simply won't affect it. In particular, it won't increase the cost to include a mana payment of {1}.")

---

## D6: Trinisphere-like minimums and Phyrexian symbols paid with life

**Readings.** (A) Life isn't mana, so the minimum fills up with generic mana. (B) A symbol paid with life counts as one of the three mana.

**For (A), official.** Tabak's June 2011 bulletin, quoted in D5: Surgical Extraction for 2 life under Trinisphere costs three generic mana and 2 life. Trinisphere (2020-08-07): "Finally, apply Trinisphere's effect if the mana component of the spell's cost is less than three mana." Darksteel FAQ (2004-01-22, `faq/2004/01-22-darksteel-frequently-asked-questions`): "Finally look at the amount of mana you have to pay. If it's less than three mana, you'll pay three mana."

**Judges.** Nathan Long, "Magic Rules NetRep", forum 48018 (2019-01-21): "Choosing to pay 2 life instead of B means that you're spending less mana to cast it, and can make Trinisphere apply to the spell. For example, if you want to cast Dismember with a Trinisphere in play, you have three options: 1BB, 2B and pay 2 life, or 3 and pay 4 life." CI 2465 (2017-10-09), Gitaxian Probe: "will make you pay 3 in addition to the 2 life"; CI 332 and CI 727 say the same.

**Against.** Nothing. 601.2f's last step ("any effects that directly affect the total cost are applied") is unchanged since.

**Agreement with D5.** Complete: both count the mana in the cost after the choices of 601.2b, and life isn't part of it.

**Verdict: SETTLED**, (A).

**Tests.** Dismember under Trinisphere: {1}{B}{B}; {2}{B} and 2 life; {3} and 4 life. Surgical Extraction with life: {3} and 2 life. With a reduction of the spell's cost as well: the reduction first, then the minimum (the 2020 ruling).

---
## Refused, missing, seen by accident

**Refused.**
- Stack Exchange API: 3 of 8 searches got HTTP 400 "too many requests from this IP" ("Phyrexian mana cost reduction", "Heartstone activation cost", "Grand Melee turn marker"). Not retried, not reached another way.
- `blogs.magicjudges.org/ftw/` pages: four came back with an empty body. Not fetched another way.
- `www.essentialmagic.com`: its robots.txt answered 503, so the site was left alone.
- Two guessed addresses of update bulletins on magic.wizards.com (Spider-Man, Wilds of Eldraine) gave 404.

**Not read.** Cranial Insertion's archive lists only the newest 52 articles for a search word; I searched single distinctive names and read or scanned every article listed (700 stored), so only the lists for "Trinisphere" and "Phyrexian" are cut off. 63 of the 648 pages I had listed from the archive (nearly all release notes of 2016–2022, whose notes are in `data/rulings.jsonl.gz`); questions on Reddit, RulesGuru and the other sites on the leave-alone list.

**Seen by accident.** Search results showed titles or summaries of issues and pull requests of other programs on GitHub; one summary told how such a program treats 807.5b. I opened none of them and used none of it. No text of this repository that the brief forbids was seen.

**Unanswered questions on the judge forum** that come close, in case somebody wants to follow them: 42679, 42536, 35165, 53388 (D2), 54815, 56625 (D3).
