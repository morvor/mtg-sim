# deep-review-jan1: follow-ups of the open readings 161-167

Research: docs/agents/reports/deep-review-jan1/ (QH, QI; inv-H, inv-I; skep-H, skep-I). Start it with the user's answers (docs/agents/items/user-list-dec23.md, "Asked Jan 1"); don't change 161 (a), (b), 165 or 166 without them.

1. 161 `state-between-the-parts-of-one-modified-event`: waits for the user. If changed: the parts of a modified event that come from a replacement's own instructions ("instead [A] and [B]") are carried out in order with a game state after each, which state triggers and "until" returns see (Porphyry Nodes with Kalitas; Banisher Priest holding Soul Warden: 21 life; The Darkness Crystal with Rampaging Ferocidon under the Priest: 20).
   What modifies how a permanent enters (devour) stays simultaneous with the entry (95%; 614.13a as rewritten Nov 6, 2026).
2. 162 `room-copy-exceptions-belong-to-no-door`: as the engine has it. Add the sources (Matt Tabak, Nov 15, 2024, on Machine God's Effigy; Mar 31, 2025, "half-agnostic"). Test what it says of a Room's doors: the unlocked designations stay with Absorbing Man when he becomes a copy of another Room (709.5c).
3. 163 `token-copys-counters-stay-under-a-later-copy-effect`: as the engine has it. Add the sources (Nathan Long, 2019; Mystic Reflection's ruling, 2021-02-05; against it Eli Shiffrin, 2019).
4. 164 `random-acts-of-costs-count`: as the engine has it. Add Jess Dunks, Aug 11, 2026 (Sahir) and Jan 22, 2026 (the parts of one activation cost); test two separate random costs of one spell (two triggers, 90%) and Grip of Chaos whose old target is the only legal one (80%).
5. 165 and 166: register text and sources; if kept, mark them unresolvable by the current rules.
6. 167 `tokens-made-at-once-capped`: the user's answer.
7. 170, the timestamp of a static ability that a copy effect gave (no entry yet; inv-J.md, skep-J.md): an ENGINE CHANGE, 88%: 613.7a's "whichever is later", so the later of the object's timestamp and the copy effect's. Doesn't wait for the user: register it as provisional, with what speaks against it (707.2a and 113.1a; the Onslaught FAQ, 2002, and David DeLaney, Dec 16, 2004, both before the rule changed in October 2005).
   Test: you control Mirage Mirror and Grizzly Bears, then your opponent plays Levitation and after it Gravity Sphere; the Mirror becomes Levitation: the Bears fly (613.9's example). Control: Copy Enchantment entering as Levitation after the Sphere, where they fly in both readings. Three more boards are in inv-J.md.
   The layers reference has the same timestamp (rulings-oct26-4 read it in the code): a clean-room agent checks it against 613.7a from the CR alone.
8. 168 `copy-exception-ability-defining-power-and-toughness`: as the engine has it (the power and toughness 93%; that Lhurgoyf's own ability isn't on the copy 72%). Add the sources (707.9d and the February 2011 update bulletin) and the corrections of skep-J.md; test the copy that loses all abilities (0/1), a Clone of it, and Quicksilver Gargantuan copying it (7/7).
9. 169 `a-face-down-component-gives-a-face-up-permanent-no-abilities`: as the engine has it (94%). Open beside it: whether a cloaked or disguised card underneath gives the merged permanent ward {2} (60% yes); see what the engine does and register it.
10. 171 `merged-permanent-turns-with-day-and-night`: as the engine has it (82%; inv-K.md, skep-K.md). Add the sources (731.2i's second sentence, 701.27j's example, the Midnight Hunt mechanics article) and test both positions of Gemrazer over a whole cycle of day and night with the numbers of inv-K.md; mind skep-K.md's correction about the untap step.

## Done by deep-review-jan1-a (Jan 1)

Points 2, 3, 4, 7, 8, 9 and 10; 1, 5 and 6 wait for the user. Sources are in the register entries, every quotation checked at its source.
- 7: the engine has the later timestamp, for effects on players and game rules too (`copied-static-ability-timestamped-from-the-copy-effect`, provisional). The same goes for the abilities in a text box got in an exchange (Exchange of Words), and a static ability
   an effect granted had its object's timestamp instead of the granting effect's when it was about a player or a game rule (Nerd Rage after Null Profusion).
- 9: no engine change. The engine gives no ward {2}, and that is registered as it is: `a-disguised-or-cloaked-component-gives-no-ward`, provisional, a close call; the research leans slightly the other way (60%).
   For whoever takes it up: commit ab127e4e9 holds the small change that gives the ward (`merge.rs`, `facedown.rs`, and the same test with the other outcome). It was taken back here because merged permanents belong to merged-permanents-second-look.
- Left: a question to the rules team about 9's ward and about 7; and the gap "a copy of Metamorphic Alteration" in docs/agents/engine-gaps.md.
