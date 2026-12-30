# merged-permanents-second-look: check the merge of two designs for merged and melded permanents

WHY: engine-fixes-dec23-6 (4316dda91) and cards7-trek (5cc31d5b1) both built "find every card of a merged or melded permanent" (713.8c, 731.3c). The designs didn't combine, so the merge 6c6911c57 kept cards7-trek's: instructions store
each card and note which were one permanent (`merge::found_moved`, `count_moved`). It removed engine-fixes-dec23-6's, which expanded variables as they are read (`merge::found_in_variable`, `left_before`, `picked_some`, `note_left`, `note_moved`, `first_of_each`, `Ctx::left_as_one`, `Window::objects`).
All tests of both passed after it, but the deeper checks ran only before it.

DO (effort max; a session that worked on neither item):
1. Read both items' diffs and the merge. For every case engine-fixes-dec23-6 fixed ("Melded and merged permanents" in its yield row, and its tests in tests/cr/engine_fixes_dec23_6*.rs), check that the kept design covers the general case, not just the test's card. The cards it named: Specter of
   Mortality, Scroll Rack, Undying Evil, Banisher Priest, Cosmic Intervention, Faith's Reward, Endless Whispers, Tawnos's Coffin, God-Eternal Bontu.
2. Repeat on today's code: the sweeps of permanents merged in either order, faults put into `merge.rs` and what calls it, and the whole-pool comparison of compiled forms.
3. Borg Queen, Perfection Manifest dropped to round-trip ("slow": two Queens and the legend rule, a loop the loop watch doesn't see). Confirm on the code before cards7-trek whether it's older. Loop recognition itself is set aside by the user: change nothing there.
   ANSWER: older. On e7cc8e8a two of her first eight sweep games end up in the same loop (5 and 6; today 0 and 1, the two the sweep plays), and the loop set up by hand runs on without end on both (engine-gaps.md, "Left by the review of cards7-trek", has the commands).
4. Solstice Revelations and Bre of Clan Stoutarm: "if the spell's mana value ..." for split and Adventure cards must judge the spell each face would be (601.3e).
