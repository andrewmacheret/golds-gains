# Golds Gains: No Whey Out: Puzzle Bible

This is the room-by-room plan for the whole game: 27 puzzle rooms and 9 bosses or set pieces, from the lobby to MIL. Each entry gives the "aha," the setup, the one intended solution, each hero's job, what stops the shortcuts, and how every mistake can be undone without restarting the room.

> All 36 rooms are built. The solution scripts and replays in `assets/solutions/` show the exact route for each room.
>
> **Your decisions:**
> - 36 rooms.
> - Golden Dumbbells become optional hidden collectibles.
> - A downed Uruk is hauled by Andead to an Uruk refill. If both are down, the game offers "Restart room?".
> - **Armadillo form is cut.**
> - **Jimothy is now 10 lb and takes over the armadillo's jobs:** throwable, fits mouseholes, the 10 lb weight.
> - **Telefart** (the Dagger of Telefartation) is in.
>
> **Built rules from revision 5:**
> - **Uruk is the only lifter and thrower.** He lifts up to **150 lb**: Felyna, Otto, Jimothy, every weight plate, skeletons, and sleeping or stunned enemies. Nobody lifts Andead until the Belt.
> - **Andead lifts nothing.** He pulls levers, including stiff ones.
> - **Rage powers SMASH only.** SMASH is loud and wakes nearby sleepers. It's also the only thing that moves a **heavy lever**.
> - **Only rat bites and dummy bonks down a hero.** Arrows and blasts knock heroes off ledges instead. (Batch 1 adds Logan's 45s, which down a hero on his cage floor.)
> - **Getting back to the start:** a downed hero can hold Jump for 1 s to return to their start spot, still downed, where Uruk can reach them.
> - **New in v3:** heavy objects over 150 lb (pallets, crates, racks, booth doors) need **Logan's Meathooks**, Andead's mid-game unlock. See §2.

---

## 1. Rules every room follows

1. **All four heroes are essential.** Every room has a role table, and each hero does at least one step that nobody else can.
2. **One solution.** A room may have a second solution only if it's just as complex. Each room lists its *shortcut blockers*, and the build adds a test for each one that proves the shortcut fails.
3. **Almost no restarts.** Every mistake is undone by walking:
   - refills are fixed in place and never run out;
   - pits return heroes to their start spot, and enemies to their spawn, asleep;
   - knocked-out enemies just nap and can be gassed again;
   - plates are only ever set down;
   - every room gets a soft-lock test and a recovery test for each step that can be botched.

   The only true restart is the rare "everyone who can revive is down" case (rule 4).
4. **A downed hero stays down until Uruk revives them** with Swoll Aura (1 Swoll). There is no auto-recovery.
   - **Hazard placement:** a hazard may down a hero only where Uruk can reach them and a Swoll refill is reachable. Anywhere else, a hit *shoves* the hero into a pit, which returns them to their start. For example, the Fastball archer's arrows knock heroes off the ledge (your idea).
   - **Swoll Aura reaches through walls and bars** (radius 4 tiles), so a hero downed behind bars can still be revived.
   - **Downed heroes keep their weight.** They still press plates, which is a puzzle tool (P3, 2-3).
   - **If Uruk is downed** (your decision): Andead hauls him (drags him along the floor, which is allowed even before the Meathooks) to any refill that names Uruk, and the smell of protein wakes him. Uruk doesn't get up by himself.
     - If Andead spots an awake enemy mid-haul, he drops Uruk and charges.
     - If Uruk and Andead are both down, a "Rest day? Restart room" prompt appears. Rooms are laid out so this almost never happens.
     - Every room with a hazard that can down a hero has an Uruk refill that Andead can drag him to along the floor from the start spot.
5. **Low dexterity, fully deterministic.** No timing windows. Moving things are slow or can be frozen, and throws show an arc preview.
6. **Everyone starts empty, and refills gate the order.** Each hero holds 1 unit. Where the refills sit, and whom they charge, sets the puzzle's order of operations.
7. **One flavor sign per room.** Hints live in the pause menu (Clippy, three tiers; **F1** shows the next one while paused), and F10 watches the solution.

**Uruk's Command** has three words:
- **"STOP!"** halts a charging Andead.
- **"HERE!"** walks Andead over to where Uruk is standing, even if someone is playing him, and parks him there. This is how rooms park him (1-1, Trent, Logan, and later 2-4 and 6-4).
- **"HEEL!"** (pressing Command again) sends him back to following Uruk.

When nobody is playing Andead, he follows Uruk unless he's braced or parked with HERE. A Command also ends his Back Day.

**Passage types** decide who can go where:

| Gap | Who fits |
|---|---|
| Bars / grate | Clippy |
| Vent / mousehole (1 tile) | Jimothy (walks in, or Uruk throws him in) |
| Cat flap | Panther |
| Ceiling | Sweet Pete |
| Holds / ladders | Uruk (holds), everyone (ladders) |
| Pool bottom / gas | Andead (doesn't breathe) |

---

## 2. Ability unlocks

| When | Uruk | Andead | Felyna | Otto |
|---|---|---|---|---|
| **Start** | Jump and climb, Spot Me (carry and throw), super-jump off Andead, Command, Swoll Aura | Back Day, SMASH, Charge (flaw), Undead | Panther, Belch, Fartflame, Butt Thruster, Jimothy | Slicer, Show Formulas, Clippy |
| **DOD's Final Exam** | Chalk Bullet | (eats his diploma) | Sleeping Gas | Protect Sheet |
| **1-5 Salmonleena** | | | | Freeze Panes |
| **Trent** | MLM Pitch | | | |
| **Logan** | | **Logan's Meathooks** (hook, drag and push heavy objects) | | |
| **Zone 2 Lost & Found** | | | Sweet Pete | |
| **Brody** | | | | Staff of the Necrotrainer |
| **Zone 3 vending machine** | | | | PowerPoint Slide |
| **Squeak** | | | | Super Clippy |
| **Hydra-Shawn** | Belt of Hydra Ron (lift and throw Andead) | | | |
| **Rybak** | | | **Telefart** (Dagger of Telefartation) | |
| **DOD** | | Hammer of Measure Twice (SMASH shockwave flips and launches objects) | | |

Changes from the GDD:
- **As built:** a move is learned when its room is cleared, and a reward card on the clear screen announces it. Until then its button does nothing, it's missing from the HUD key guide, and it's greyed out on the help pages.
- **Armadillo form is cut.** Felyna's forms are elf (140 lb) and panther (95 lb).
- **Jimothy is 10 lb.** He fits vents and mouseholes, Uruk can throw him, he pulls normal (not stiff) levers, carries one small item, and steals from sleepers.
- Sleeping Gas and Protect Sheet move to the end of the Prologue, because the built Zone 1 rooms need them.
- **Logan's Meathooks** (free; Andead only; first used in 2-2):
  - Andead hooks an adjacent **heavy object** (over 150 lb: pallets, crates, server racks, booth doors, the boombox) and drags or pushes it along the floor until he lets go.
  - Heavy objects can't go up ladders. They drop into pits, where they become a bridge.
  - His flaw still wins: if he sees an awake enemy, he lets go and charges.
  - In the campaign Logan fought with two meathooks, and Andead is the one who's good at hauling bodies.
- **Telefart** (1 Gas), learned from Rybak, as in the campaign, where Jimothy got the dagger "from Ryback?":
  - **Swap:** while Jimothy is out, Felyna swaps places with him in a puff of green smoke.
  - **Room to land:** Felyna needs space for her current form. Into a 1-tile vent it's just a "pfft": nothing happens and no Gas is spent.
  - **Noise:** the fart is **noise at both ends**, so it wakes sleepers at either spot. That's the main cost the puzzles use.
  - **Standing only:** both have to be standing on something, not carried or mid-air.
  - **Afterwards:** Jimothy ends up where Felyna was (he still counts on plates), and items stay with whoever was holding them.
  - **Where it's used:** it unlocks in time for Zone 6 and the finale, and is used in 6-1, 6-3, 6-4, DOD and MIL. Unlocking it this late keeps the earlier rooms' single solutions intact.
- **Silver cards follow the campaign:** Brody (#1), Yogurt (#2), Rybak (#3), DOD (#4). The vending machine trades 4 Silver for the Gold card that opens the exit.
- **Staff of the Necrotrainer, reworked:** it raises one skeleton from a fixed **bone pile** (1 Battery). The skeleton gets a random name: Sklevis Pressley, Skelly Clarkson, Bone Jovi, Bonald McBonald or Lady Jawjaw. It weighs 60 lb, marches straight ahead until blocked, holds plates and takes one hit. Uruk can carry it. Raising a new one crumbles the old one back into its pile.

---

## 3. Room list and difficulty

| # | Room | Type | ★ | Status |
|---|---|---|---|---|
| P1 | Check-In | room | 1 | **BUILT** |
| P2 | DOD's Workshop | room | 1 | **BUILT** |
| P3 | Rest Day | room | 2 | **BUILT** |
| PB | DOD's Final Exam | boss | 2 | **BUILT** |
| 1-1 | Always Rerack Your Weights | room | 2 | **BUILT** |
| 1-2 | Mirror, Mirror | room | 2 | **BUILT** (revision 5) |
| 1-3 | Nap Time | room | 2 | **BUILT** |
| 1-4 | Fastball Special | room | 3 | **BUILT** |
| 1-5 | Salmonleena | room | 3 | **BUILT** |
| 1-B1 | Trent's Totally Legit Meet | boss (logic) | 3 | **BUILT** |
| 1-B2 | Logan the Broserker | boss | 3 | **BUILT** |
| 2-1 | Lights Out | room | 3 | **BUILT** |
| 2-2 | Pre-Workout | room | 3 | **BUILT** |
| 2-3 | Fine Print | room | 4 | **BUILT** |
| 2-4 | The Swarm | room | 3 | **BUILT** |
| 2-B | Brody the Necrotrainer | boss | 4 | **BUILT** |
| 3-1 | Grease Monkey | room | 3 | **BUILT** |
| 3-2 | Spotters | room | 4 | **BUILT** |
| 3-3 | Seesaw Session | room | 4 | **BUILT** |
| 3-B | Ringmaster Squeak | boss | 4 | **BUILT** |
| 4-1 | Bouldering | room | 3 | **BUILT** |
| 4-2 | Treadmillipede | room | 4 | **BUILT** |
| 4-3 | Web Design | room | 5 | **BUILT** |
| 4-4 | All Liars | room (riddle) | 4 | **BUILT** |
| 4-B | Hydra-Shawn | boss | 5 | **BUILT** |
| 5-1 | Step Class | room | 4 | **BUILT** |
| 5-2 | Hot Yoga | room | 4 | **BUILT** |
| 5-3 | Couch Potato | room | 4 | **BUILT** |
| 5-S | Matchmaking | set piece | 4 | **BUILT** |
| 5-B | Rybak's Kitchen | boss | 5 | **BUILT** |
| 6-1 | Keycard | room | 4 | **BUILT** |
| 6-2 | Quasit Quota | room | 5 | **BUILT** |
| 6-3 | Statue Garden | room (riddle) | 4 | **BUILT** |
| 6-4 | Panic Button | room | 5 | **BUILT** |
| 6-B | DOD | boss | 5 | **BUILT** |
| F | MIL | finale | 5 | **BUILT** |

That's 36 entries at roughly 8–10 minutes each, so a first playthrough runs about **5–6 hours**.

---

## 4. Prologue: Lobby & DOD's Workshop

### P1 · Check-In ★1 (BUILT)
*Teaches swapping heroes, refills, and that each hero has a job nobody else can do.*
- **Setup:** the Golds Gains lobby, which has four obstacles in a row:
  - Flo's front desk, with the buzzer up in the wall behind bars;
  - a security shutter;
  - a floor gap, with a forklift holding a pallet of Uplink starter kits above it on a **heavy lever**;
  - a jammed revolving door (its jam sits on the floor row and only turns in a gust), then a tall step up into the Members' Lounge, where a **stiff lever** lowers a rope ladder.
- **Solution:**
  1. Felyna and Otto touch the **Gassy Cola** by the start, and Andead eats the **Turkey Leg** beside it.
  2. Otto sends **Clippy** through the bars to press the buzzer, and the shutter lifts.
  3. **Andead SMASHes** the heavy lever. The forklift drops the pallet into the gap, where it becomes a bridge.
  4. **Felyna belches** the revolving door, which spins it open.
  5. **Uruk jumps** the 4-tile step into the lounge and pulls the stiff lever, which lowers the rope ladder for the others.
- **Roles:**
  - Otto: Clippy through the bars.
  - Andead: SMASHes the heavy lever.
  - Felyna: Belch.
  - Uruk: the high jump and the stiff lever.
- **Shortcut blockers:**
  - The bars stop Jimothy, and the buzzer only answers to a hand: a belch reaches it but doesn't ring it.
  - Only SMASH moves a heavy lever, and nobody (not even Uruk) jumps the gap.
  - The door only turns in a gust: darts, a thrown Otto and SMASH all leave it jammed.
  - Nobody else can jump 4 tiles, even off Andead's back.
  - Felyna's Butt Thruster gets her into the lounge, but the ladder lever is too stiff for her.
  - The walls go all the way up, so a jump-throw can't put Otto over the shutter or the door.
- **If it goes wrong:** there are no hazards in this room. Falling in the gap sends you back to the start. A wasted belch or battery is one walk back to the Cola, and a second SMASH flips the lever back but can't take the pallet back.
- **Sign:** "WELCOME TO GOLDS GAINS. MEMBERSHIP IS FOREVER. (SEE CLAUSE 9.)"
- **Wall:** "CLIMB OR DIE" is scrawled in dripping blood above the start. It's painted background art (`bg.climb_or_die`), not a sign.

### P2 · DOD's Workshop ★1 (BUILT)
*Teaches that Fartflame comes out the back, SMASH, stiff levers, the super-jump, and shared refills.*
- The prototype room as it is: Felyna burns the web facing away from it, Andead smashes the cracked wall, Clippy goes through the bars, and Uruk super-jumps off Andead to the stiff shelf lever. All four heroes are already required.
- **Change:** none.

### P3 · Rest Day ★2 (BUILT)
*Teaches that downed heroes stay down, that they still weigh on plates, that Swoll Aura revives them, and that the panther is light.*
- **Setup:**
  - The exit door is up in a high passage, reached by a ladder from the start. It stays open only while plate P carries at least 140 lb. Past the door, a chute drops to the far floor and the exit.
  - P sits in DOD's sparring cubby, at floor level right of the start: a latched door, a cat flap, then P with DOD's spring-loaded **sparring dummy** beside it (it bonks anyone standing on P), then a second cat flap on the far side.
  - The cubby's latch lever is above it, behind bars.
  - The only **Protein Station** is on a shelf right outside the far cat flap, high above the far floor.
  - There's a **Proffee** (Uruk + Otto) at the start. It replaces the Wall Outlet, because the haul rule needs an Uruk refill on the floor.
- **Solution:**
  1. Otto charges at the Proffee, and Clippy flips the cubby latch through the bars from beside the ladder.
  2. Panther Felyna (95 lb) slips through the cat flap but is too light for P.
  3. She shifts back to elf (140 lb). *Toot.* The dummy bonks her and she's **downed**, but she's still 140 lb, so the door opens.
  4. Everyone else climbs the ladder, goes through the door and down the chute. Nobody needs to wait for her.
  5. Andead braces under the shelf on the far floor, and Uruk super-jumps off his back up to the Protein Station.
  6. The shelf is the only spot within the aura's 4 tiles of her, so from there Uruk's **Swoll Aura** revives Felyna through the wall.
  7. She shifts to panther, leaves through the far cat flap and drops to the far floor. The door shuts behind her, but everyone is already past it.
- **Roles:**
  - Felyna: panther to get in, elf to weigh enough.
  - Otto: Clippy on the latch.
  - Andead: Back Day.
  - Uruk: the super-jump and the revive.
- **Shortcut blockers:**
  - Only the panther fits a cat flap. Thrown heroes bounce off.
  - The panther (95 lb) and Jimothy (10 lb) are too light for P.
  - Only Clippy gets at the latch.
  - Uruk can't reach the shelf without Andead's back.
  - The aura only reaches her from the shelf, so the brace is needed to reach the revive spot, not the Swoll.
- **If it goes wrong:**
  - A downed Felyna can wait on P as long as it takes.
  - Tapping out early (hold Jump) costs a trip round, not a restart: Uruk drops back, fills up at the Proffee and spots her at the start.
  - A missed super-jump is just tried again, and a wasted battery is one walk back to the Proffee.
  - A trapdoor in the cubby floor and a drop-through on the far floor both lead back to the start.
  - If she gets bonked twice, the shelf station fills Uruk again for another spot.
  - Gates never close on a body, so the door can't shut on anyone.
  - There's no restart and no soft-lock.
- **Sign:** "DOD SAYS: REST DAYS ARE PART OF THE PROGRAM."

### PB · DOD's Final Exam ★2 (boss, BUILT)
*The Prologue exam: three "questions," each one a training dummy wearing a number. It rewards Chalk Bullet, Sleeping Gas and Protect Sheet, dispensed by the vending machine with DOD's voucher (a reward card on the clear screen; DOD and the vending machine stand in the exit room).*
- **Refills:** a Bowl of Beans and a Wall Outlet. There's no Rage refill, since the charge is free.
- **Q1, "Gravity":** dummy #1 hangs by a rope over a plate in a sealed, barred shaft. The rope-anchor ledge is the exit room's roof.
  - Uruk jump-throws elf Felyna, full of beans, onto the ledge. (He can also carry her up with a super-jump off Andead's back; that's still Uruk's lift.)
  - She turns her back to the rope and uses Fartflame, and the dummy drops onto the plate.
- **Q2, "Leverage":** dummy #2 sits on a pinned rack in a floating barred cage.
  - Otto charges at the outlet, and Clippy pulls the pin on the cage floor. The rack tips, and the dummy drops into its answer slot.
- **Q3, "Self-control":** dummy #3 wears a **rat costume**, so it counts as an awake enemy (Andead charges it and Otto flees it). A curtain hides it on the far side of an open trapdoor.
  - Uruk jumps onto a 3-tile perch and pulls the stiff trapdoor lever *first*, which closes the trapdoor.
  - Otto's dart (Apply Slicer) then cuts the curtain rope, which sits in a 1-tile notch.
  - Andead, waiting under the perch, sees the "rat," charges across the closed trapdoor and flattens dummy #3.
- The exit opens once all three questions are answered.
- **Roles:**
  - Uruk: the throw, the perch and the stiff lever.
  - Felyna: Fartflame.
  - Otto: Clippy and Slicer.
  - Andead: the charge.
- **Shortcut blockers:**
  - Felyna can't bring any Gas up to the ledge herself: a Butt Thruster from the floor falls short, and one off Andead's back burns her only Gas.
  - Only Clippy fits through the bars to the pin, and Clippy weighs nothing on the answer plates.
  - Andead won't charge while the curtain hangs, and only a dart cuts its rope.
  - Only Uruk moves the stiff trapdoor lever.
  - The exit stays shut until all three are answered.
- **If it goes wrong:**
  - If the curtain is cut with the trapdoor open, Andead charges into the pit, which returns him to the start unharmed. The curtain falls back down once he's out of the pit, so close the trapdoor and cut it again. There's no restart.
  - Cutting first is fine if Andead is out of range. Otto, cornered by the rat at the pit's edge, waits until Uruk closes the trapdoor.
  - Anyone caught behind the fallen curtain steps on a 100 lb escape plate in the rat's nook, which lifts the curtain so they can walk out.
  - A Fartflame the wrong way round is one trip back to the beans, a short throw just lands Felyna on the floor, and dismissing Clippy early is one trip to the outlet.
- **Sign:** "FINAL EXAM. NO TALKING. NO PHONES. NO EATING THE DUMMIES, ANDEAD."

---

## 5. Zone 1: Free Weights

*New this zone: Freeze Panes (1-5), MLM Pitch (Trent) and Logan's Meathooks (Logan). Enemies: gym rats, globold archers and plate chuckers.*

### 1-1 · Always Rerack Your Weights ★2 (BUILT)
*The exhaustive-search 135 lb room.*
- **Pieces:** plates of 45, 45, 25, 25, 2.5 and 2.5, plus a 5 locked in the shed.
- **The only answer:** **Jimothy (10 lb) + 45 + 45 + 25 + 5 + 2.5 + 2.5**, while elf Felyna sits off the scale to channel him. An exhaustive test proves it's unique.
- **Roles:**
  - Andead: SMASHes the shed.
  - Otto: Clippy fetches the 5.
  - Uruk: carries every plate, and lifts Otto up to the Proffee.
  - Felyna: Jimothy supplies the last 10 lb.
- **Change:** none. Revision 5 built it this way.

### 1-2 · Mirror, Mirror ★2 (BUILT, revision 5)
*Two gym mirrors. Andead can see through glass, and only his charge breaks one.*
- **Solution:**
  1. Otto's dart wakes the napping rat Kyle through the first floor-to-ceiling mirror.
  2. Andead charges through mirror 1 and knocks Kyle out.
  3. Andead's Turkey Leg hangs out of reach on a meat hook. Uruk carries the napping Kyle under it, and Andead uses him as a step stool.
  4. Felyna eats beans and Fartflames the cobweb blocking mirror 2, facing away from it.
  5. Uruk jump-throws Kyle over mirror 2, Otto's dart wakes him, and Andead charges through.
  6. Andead SMASHes the heavy exit lever, which sits outside SMASH's noise radius.
- **Roles:**
  - Otto: the wake-up darts.
  - Andead: two charges, the stool climb and the SMASH.
  - Uruk: carrying and throwing Kyle.
  - Felyna: Fartflame on the cobweb.
- **If it goes wrong:** a ladder behind mirror 2 brings back anyone who hops it.
- **Change:** none.

### 1-3 · Nap Time ★2 (BUILT)
*Teaches Sleeping Gas, sleepers as platforms, and that noise wakes them.*
- **Setup:**
  - Three Bro Rats (Chad, Todd, Blake) pace the middle tier. Their front plates block darts and chalk, and a belch shoves one without dazing him.
  - Everyone starts on the floor tier, where nobody can see the bros, so Andead never charges them.
  - The only way up is a 1-tile step beside the bros' tier, far above the floor.
  - The exit ledge is three naps up from the step. A rope ladder runs from it to the floor, and it needs both its pin pulled (behind bars by the outlet) and a stiff "lower" lever on the exit ledge.
  - A **Protein Station** and the **Bowl of Beans** are on the floor tier, and the **Wall Outlet** is at the far end of the bros' patrol.
- **Solution:**
  1. Felyna eats the beans, and Andead braces by the wall as a **launch pad**.
  2. Uruk carries elf Felyna onto Andead's back and super-jumps onto the step by the bros.
  3. She faces away from the bros' path and leaves a Sleeping Gas cloud behind her. Chad, Todd and Blake walk into it and fall asleep.
  4. Uruk drops back down and ferries Otto up the same way.
  5. Otto can now cross (he only flees awake enemies). He tiptoes past the sleepers to the outlet, charges, and sends Clippy through the bars to pull the ladder's pin.
  6. Uruk stacks the three sleepers into a stair against the step's edge, climbs it onto the exit ledge, and pulls the stiff lever. The unbolted rope ladder drops to the floor.
  7. Felyna and Otto hop back down to the floor, and they and Andead climb the ladder.
- **Roles:**
  - Felyna: the gas, and keeping quiet.
  - Uruk: the super-jumps, the ferrying, the stacking and the stiff lever.
  - Andead: the launch pad.
  - Otto: Clippy pulls the pin.
- **The trap:** panther Felyna shifting back to elf beside the stair **toots** and wakes it. Elf to panther is silent.
- **Shortcut blockers:**
  - Chalk and darts tink off the bros' plates, and awake bros can't be picked up.
  - The bros never set off Andead's charge.
  - Otto won't tiptoe past awake bros.
  - Two naps are a step short: no jump from them makes the ledge.
  - The ladder lever is too stiff for Clippy.
  - Without Andead's back, Uruk can't reach the step, and even a throw from the top of his jump falls short.
- **If it goes wrong:**
  - A cloud blown the wrong way: Felyna hops down for more beans, and Uruk launches her again.
  - A woken stair: Andead hauls a bitten Uruk to the Station, Uruk throws Felyna over the bros to gas them again, and he launches back up and restacks.
  - A bitten Felyna taps out, and Uruk fills up at the Station and spots her.
  - If Uruk bonks his head on the exit ledge and falls, Andead's still braced: launch and climb again.
- **Sign:** "QUIET HOURS: 5 A.M. TO 5 A.M."

### 1-4 · Fastball Special ★3 (BUILT)
- **Solution:**
  1. Uruk, carrying Jimothy, super-jumps off Andead's Back Day.
  2. At the top of the jump he throws Jimothy, who is covered by Otto's Protect Sheet.
  3. The sheet soaks the archer's arrow. Jimothy goes through the mousehole and pulls the bridge lever himself.
- **Alternate (equally complex):** a sheeted elf Felyna is thrown the same way, then summons Jimothy on the ledge for the mousehole.
- **If it goes wrong:** an unsheeted hit shoves the hero (or Jimothy) into the chasm, which sends a hero back to the start and Jimothy back to Felyna.
- **Change:** none. Revision 5 built it this way.

### 1-5 · Salmonleena ★3 (BUILT; rewards Freeze Panes)
*Teaches friendly NPCs that follow rules. Salmonela and Leena are two globolds who want to fuse.*
- **Rules:**
  - **Salmonela** follows **Jimothy** within 4 tiles. Trash pandas are her spirit animal.
  - **Leena** keeps at least 4 tiles away from Andead, backing off whenever he comes closer. She doesn't need to see him.
  - They fuse when both stand on the **Hug Pad** at the end of a 1-tile-high crawlway.
  - Nobody else moves them.
- **Setup:**
  - Leena sits on a walled shelf high in a pillar. Its 1-tile floor drops out when a stiff lever is pulled, landing her on the floor strip below, between the crawlway mouth and a pit.
  - The stiff lever is on a perch that only Uruk can jump to.
  - The crawlway gate's lever is behind bars at the left of the gym floor.
  - Only globolds and Jimothy fit the crawlway. The Hug Pad chamber is down a step a globold can't climb back up, and it has a one-way drain. There's another floor drain by the bars.
  - Past the pit is the far side, then a step up to the exit.
  - The only refill is a **Wall Outlet**.
- **Solution:**
  1. Otto charges, and Clippy opens the crawlway gate through the bars.
  2. Andead crosses the pit to the far side *before* the shelf drops, and braces so he stays put.
  3. Uruk jumps up to the perch and pulls the stiff lever, and the shelf drops Leena to the floor.
  4. Andead stands up and walks toward Leena from the far side, which drives her into the crawlway mouth and onto the pad.
  5. Felyna sends Jimothy in, and Salmonela follows him onto the pad.
  6. *Fusion!* **Salmonleena** (a hobglobold) cries "SALMONLEENA! I LOVE a frozen header row!", the exit opens, and Otto gets the *Freeze Panes* scroll on the reward card.
- **Roles:**
  - Otto: Clippy on the gate.
  - Uruk: the perch and the stiff lever.
  - Andead: scares Leena into place.
  - Felyna: Jimothy leads Salmonela.
- **Shortcut blockers:**
  - Dropping the shelf with Andead nearby runs Leena into the pit, and she keeps bolting into it while he's there.
  - Only globolds and Jimothy fit the crawlway, so the panther doesn't.
  - Only Uruk jumps up to the shelf lever. Andead has the muscle for it but not the jump, and it's rusted too stiff for Clippy or Jimothy.
  - The bars keep Jimothy from the crawlway lever.
  - Only Andead scares Leena, and only Jimothy leads Salmonela.
- **If it goes wrong:**
  - A globold who falls into the pit returns to her spawn. Pulling the shelf lever again puts the shelf back, so after that any pit or drain sends Leena home to her shelf for another go.
  - If Leena bolts onto the far side, Andead walks her back round.
  - Salmonela led into the pit comes back to her spot.
  - Sending Jimothy home early just means fetching Salmonela again.
  - Herding Leena before the gate opens pins her there until it does.
  - Jimothy and Salmonela can go in first.
  - There's no restart.
- **Sign:** "NO HUGGING ON THE GYM FLOOR. (GLOBOLDS EXEMPT.)"

### 1-B1 · Trent's Totally Legit Meet ★3 (boss: a peaceful weight-logic puzzle; BUILT; rewards MLM Pitch)
*Trent judges a "competition." All three podiums must read their exact target weights at the same time, and then the bell must ring.*
- **Targets:** **Gold 345, Silver 270, Bronze 150.** They're also on the title card ("Results final, pending Trent.") and in the first hint.
- **Weights:** Andead 320, Uruk 260, Otto 150, elf Felyna 140, panther Felyna 95, Jimothy 10.
- **Pieces:** one 25 lb plate. Show Formulas shows every hero's weight and draws each podium's "reading/target" under it.
- **Podiums:** they form a staircase, so Andead hops up onto Gold himself (nobody can lift him).
- **The only answer:**
  - Gold = **Andead + the 25 lb plate** (320 + 25).
  - Silver = **Uruk + Jimothy** (260 + 10).
  - Bronze = **Otto** (150).
  - **Felyna channels Jimothy off the podiums.**
- **Solution:**
  1. Andead hops up the steps onto Gold.
  2. Uruk carries the 25 up and sets it on Gold, calls **"ANDEAD! HERE!"** so Andead stays on Gold, and steps down onto Silver.
  3. Felyna summons Jimothy and steers him onto Silver from the floor.
  4. Otto charges at the outlet under the judges' booth, stands on Bronze, and sends Clippy through the bars to ring the bell.
- **The bell:** it hangs in the judges' booth behind bars, and only Clippy gets in. It rings for 3 seconds, and the podiums must read true while it rings. Then the exit door latches open.
- **Uniqueness:**
  - I checked every hero, form, Jimothy and plate on every podium or off it, and exactly **1** assignment works. An exhaustive search test proves it.
  - A 10 lb plate would allow a second answer only if Gold were 330 (Andead + 10): then the plate and Jimothy could swap podiums. With the 25 and Gold at 345, the answer is unique.
- **Trent is peaceful**, so Andead doesn't charge him (true to the campaign).
- **The trap:** Felyna (140) + Jimothy (10) also make Bronze's 150, but then nothing makes Silver's 270.
- **If it goes wrong:** just step off and try again.
  - Ring the bell early and the judges forget in three seconds: Otto recharges at the outlet and rings again from Bronze.
  - A plate set on Silver by mistake can be picked back up.
- **Reward:** Trent awards everybody gold, and Uruk a starter kit: the **MLM Pitch**.
- **Sign:** "WORLD'S MOST LEGIT MEET. JUDGES: TRENT, TRENT'S COUSIN, AND TRENT."

### 1-B2 · Logan the Broserker ★3 (boss; BUILT; rewards Logan's Meathooks)
*Logan is chained in the middle of the squat cage and hurls 45 lb plates in slow, telegraphed arcs at the nearest hero in his cage.*
- **Setup:**
  - The crew gears up behind the squat rack, outside the cage, where Logan ignores them. The **Turkey Leg**, the **Bowl of Beans** and the **Proffee** are all there.
  - Logan only throws at heroes in his cage. Every throw at a hero comes after a "!" and a two-second windup, and a 45 on the cage floor downs a hero.
  - The gallery is high above the cage, and it's caged off from the exit.
  - The way out is a heavy padlock on the cage, which drops a bridge over the pit to the exit.
- **Before anyone goes in:** **Only Andead's charge breaks mirrors**, so Andead has to be kept out of Logan's line of sight. Uruk calls **"ANDEAD! HERE!"** behind the rack, and Andead waits there the whole time.
- **Phase 1, Freeze the plate:**
  - Uruk walks into the cage as bait, and Logan winds up with a 45 overhead.
  - Otto (charged at the Proffee, standing on the rack) freezes the plate at the top of its arc.
  - It becomes a step, and Uruk climbs from it to the gallery.
- **Phase 2, the mirror cart:**
  - Uruk on the gallery pulls a stiff lever that rolls a gym mirror in front of Logan.
  - Logan hurls plates at his reflection, and they ricochet onto a counterweight lift that needs **180 lb**. Only plates off the mirror count, so it takes four 45s.
  - The lift raises the cage key, and Logan snaps his chain.
- **Phase 3, Unchained:** Logan charges at the nearest hero.
  1. **Uruk** drops back to the cage floor, stands still and gives his first **MLM Pitch**. Logan stops to listen, stunned.
  2. **Felyna** (at the beans) walks past him, turns her back and leaves Sleeping Gas, and Logan nods off.
  3. **Andead** leaves his spot behind the rack and hops into the cage. Logan is asleep and doesn't trigger his charge, so Andead walks over and SMASHes the cage's padlock (turkey leg). The bridge drops, and everyone tiptoes out.
- **Roles:**
  - Otto: Freeze Panes.
  - Uruk: the bait, the climb, the mirror lever, HERE and the Pitch.
  - Andead: SMASH.
  - Felyna: Sleeping Gas.
- **Shortcut blockers:**
  - Nobody reaches the gallery without a frozen plate, and nobody but Uruk jumps high enough to reach the frozen plate.
  - The Pitch doesn't reach him while he's chained ("NO TALKING DURING MY SET!"), and gas only works while he listens.
  - Andead's charge bounces off him ("CUTE, BRO."), and an Andead in sight shatters the mirror.
  - The padlock won't budge while he's awake ("NOBODY LEAVES MY CAGE, BRO!"), and nobody but Andead opens it. The pit is too wide to jump, even for the panther.
  - No Back Day in his cage, so nobody super-jumps up past his plates.
  - From the gallery, the best jump at the exit hits the cage bars and drops Uruk in the pit.
- **If it goes wrong:**
  - A hero plated on the cage floor taps out, and Uruk tops up at the Proffee and spots them.
  - A plated Uruk taps out, and Andead hauls him to the Proffee.
  - A plate can **shove** Uruk off the gallery into the pit, back to the start. The frozen plate is still there, so he climbs back up.
  - A shattered mirror re-rolls from its alcove when the lever is pulled again, once Andead is back behind the rack with HERE.
  - A woken Logan (a panther toot will do it) is pitched and gassed again. The beans never run out.
  - Loose plates, and any that fall in the pit, go back on his rack, which never runs dry.
- **Reward:** Logan, now napping and redeemed, lets Andead keep his two **meathooks**.
- **Sign:** "DO NOT FEED THE BROSERKER."

---

## 6. Zone 2: Locker Room & Office

*New: Sweet Pete (Lost & Found) and the Staff of the Necrotrainer (Brody). New enemy: **skeleton rats**. They have no lungs, so Sleeping Gas does nothing to them. When knocked out they collapse into a bone pile, and noise reassembles them.*

### 2-1 · Lights Out ★3 (BUILT)
*Teaches darkness, Sweet Pete and salt.*
- **Rules:**
  - Nobody sees in the dark, so Andead can't charge what he can't see, and Otto walks into rats he can't see.
  - Sweet Pete crawls on ceilings and glows in a radius of 4 tiles.
  - **Salt** on the shower floor un-summons Pete (he reappears with Felyna, unharmed).
- **Setup:**
  - A skeleton rat stands in the dark on the floor path.
  - The breaker is a stiff lever up a wall of climbing holds.
  - Holds can only be grabbed when lit.
- **Solution:**
  1. Felyna channels Pete across the ceiling. His glow reveals the skeleton rat, Andead sees it and charges, and it's knocked into a bone pile.
  2. Pete parks over the holds so they're lit.
  3. Otto (at the outlet) sends Clippy through the shower grate to turn the valve, and water washes the salt off the upper ledge. Pete can now cross it to light the breaker.
  4. Uruk climbs the lit holds and pulls the breaker. The lights come on and the exit opens.
- **Roles:**
  - Felyna: Pete.
  - Andead: the charge.
  - Otto: Clippy turns the valve.
  - Uruk: climbs to the stiff breaker.
- **Shortcut blockers:**
  - Unlit holds can't be grabbed.
  - Andead would smash the valve (he wrecks fiddly things).
- **If it goes wrong:**
  - A salted Pete just reappears.
  - A reassembled skeleton can be charged again.
  - A downed hero is revived by Uruk at the Protein Station.
- **Sign:** "SHOWERS ARE NOT A SALT FLAT. STOP TAKING THE SALT."
- **As built (room 12, BUILT):**
  1. Pete lights the skeleton rat, which stands behind a gym mirror. Andead sees it through the glass and charges, breaking the mirror and knocking the rat into a bone pile.
  2. Otto sends Clippy through the pipe grate to turn the valve. The water washes the salt away.
  3. Felyna steers Pete into the shower and up the wall to light the lower holds, and Uruk climbs to a one-tile step.
  4. Pete crosses and climbs to light the upper holds. Uruk climbs on and pulls the stiff breaker. The lights come on and the exit door opens.
  - **Deviations:**
    - The mirror in front of the rat keeps Andead essential, because it blocks chalk and darts.
    - The valve is a hand-only target inside a grated pipe box, so only Clippy reaches it. This also covers "Andead would smash the valve".
    - The climb is two pillars with a step between them.
    - An extra salt strip on the shower ceiling and a stall wall keep Pete from lighting the upper holds early.
    - The exit is a door that the breaker opens.
    - Otto never meets the rat, because it's behind the glass.
  - **Known alternate:** Uruk can super-jump off a braced Andead to skip the lower holds. It still needs all four heroes and is no simpler.

### 2-2 · Pre-Workout ★3 (BUILT)
*Teaches Uruk's Supplement Problem as a jump budget.*
- **Rules:**
  - Uruk drinks from the **Uplink EnerGainZ** dispenser whenever he walks past it, and it can't be avoided here.
  - That gives him **3 hasted jumps**, then a **Crash**: no jumping until he drinks from the water fountain back at the start.
  - The HUD counts his jumps.
- **Setup:** past the dispenser are four obstacles:
  - (A) a pit;
  - (B) a 2-tile wall;
  - (C) a closed lift;
  - (D) the exit ledge, which takes **3** hasted jumps.

  Unaided, Uruk would need 6 jumps but only has 3, so A, B and C each need a helper:
  - **A:** Andead drags a heavy crate into the pit with his **Meathooks** (their first use).
  - **B:** Otto freezes the slowly swinging punching bag into a step.
  - **C:** Felyna belches the fan, which raises the lift.
- **Solution:** do A, B and C with the helpers, then Uruk drinks and spends all 3 jumps on D, and drops a rope for the others.
- **Roles:**
  - Andead: A.
  - Otto: B.
  - Felyna: C.
  - Uruk: D, plus being the one who drinks.
- **If it goes wrong:** a crashed Uruk walks back to the fountain, drinks, passes the dispenser again and gets 3 new jumps. Wasted jumps cost a walk, never a restart.
- **Sign:** "UPLINK ENERGAINZ: NOW WITH 400% OF YOUR DAILY VALUE OF YES."
- **As built (room 13, BUILT):**
  1. Felyna eats the beans.
  2. Andead Meathooks the crate into the pit (A).
  3. Otto charges at the outlet and freezes the swinging bag at the bottom of its swing, flush with the floor (B).
  4. Felyna belches the fan, and the lift comes up (C).
  5. Uruk drinks: the dispenser sits in a tunnel he can't avoid. He walks over A, B and C and spends his three hasted jumps on three floors (D).
  6. Crashed on the top floor, Uruk pulls a stiff lever and three rope ladders drop for the others.
  - **Deviations (engine limits):**
    - **B** is a 3-wide drop bridged by the bag frozen flush with the floor, not a 2-tile wall. The engine has no step-up beyond 6 px.
    - **C** is a Bridge gate that a fan raises. Only a belch spins the fan.
    - **D** is a three-floor switchback, one hasted jump per floor, with three rope ladders on one stiff lever.
    - **A** is a 1-wide shelf where the crate lands, next to a 1-wide bottomless drain.
    - Walking back left over A can drop Uruk into the drain, which puts him back at the start beside the fountain. That still costs only a walk.
    - The HUD counts his jumps on his status pill ("PRE x3" … "CRASH").
  - **Known risk:** freezing a falling Felyna or Andead in a gap as a bridge is a 1–2 tick trick. It's accepted rather than changing the rules.

### 2-3 · Fine Print ★4 (BUILT)
*Teaches chalk revealing invisible ink, and a clause-logic puzzle.*
- **Setup:**
  - Brody's waiver must be "signed" by all four heroes standing on four signature plates at once.
  - Plates are in hard places: a high ledge, a vent nook, behind a cat flap, and the floor.
  - Only Otto reads the clauses, and only up close: standing under a clause's text, or within 4 tiles of it and facing it.
  - Clause 4 is in **invisible ink**: Otto reads "4. [INVISIBLE INK]" and the spot shimmers. Uruk's **Chalk Bullet** (1 Swoll) reveals the text. Reading it is optional help: the clause binds either way.
- **Sample clauses** (final wording comes from a solver):
  1. "No signatory shall stand next to a zombie."
  2. "The party of the first part signs above all others."
  3. "The lightest party signs in the dark."
  4. *(invisible)* "Signatory 2 must be **resting**," which means downed.
- **Solution:**
  - Exactly one hero-to-plate assignment satisfies all four clauses.
  - Signatory 2 has to be downed on purpose: walk them into the skeleton rat by plate 2, and they still count, because downed heroes keep their weight.
  - Uruk revives them afterward.
- **Roles:** all four sign, and the clauses decide who goes where.
  - Otto reads the clauses.
  - Uruk chalks the invisible one and revives.
  - Jimothy or the panther reaches the hard plates.
- **Shortcut blockers:** a solver test proves exactly one assignment works.
- **If it goes wrong:** step off and rearrange.
- **Sign:** "BY ENTERING THIS ROOM YOU AGREE TO THE TERMS. THE TERMS ARE ALSO IN THIS ROOM."
- **As built (room 14, BUILT):**
  1. Felyna goes panther, slips through the cat flap and lies low on dark plate 4.
  2. Otto reads the wall up close, walks into the rat pen onto plate 2 and lets the skeleton rat bite him. He's now "resting".
  3. Uruk uses HERE to park Andead, the zombie, on the rim at plate 3.
  4. Uruk refills, jumps to the high ledge (plate 1) onto plate 1. (Chalking the ink first, to read clause 4, is optional.) The waiver is signed, and the door opens and stays open.
  5. Uruk refills again, drops into the pen behind the rat and chalks it into a bone pile.
  6. He refills once more and revives Otto with Swoll Aura. Everyone crosses the pen to the exit.
  - **Clauses as built:**
    1. "No signatory shall stand next to a zombie."
    2. "The party of the first part (Uruk) signs above all others."
    3. "The lightest party signs in the dark."
    4. (invisible) "Signatory 2 must be resting. The rest may not."
    - The zombie is **Andead**, a Zombie Zealot Barbarian.
    - Clause 1 counts only signatories who are standing.
    - Only the four heroes can sign; Jimothy and Pete don't count.
  - **Deviations:**
    - **Clause 4 binds unread.** Clauses 1–3 alone allow two arrangements; only the one that also keeps clause 4 signs. The door checks exactly the signing, so every plate ticks (teal) exactly when it opens; an occupied plate that isn't yet part of a valid signing shows a grey dot.
    - **Clause 4 adds "the rest may not"**, which leaves exactly one arrangement.
    - **The vent nook became the rat pen** at plate 2.
    - **"Dark" is a flag on plate 4**, a shaded cubby, not room lighting.
    - **Uruk, not Andead, knocks out the rat afterwards.** Andead's 40-tick wind-up loses to the rat's 20-tick bite in the narrow pen.
  - **Solver test:** every arrangement (24 orders × 16 downed sets × both of Felyna's forms) leaves exactly one valid signing, or two without the ink clause. The sim agrees with the solver in every case.
  - **If Uruk is bitten in the pen:** he holds Jump to tap out back to his start, still downed, and Andead hauls him to the Protein Station. The soft-lock test checks that path.

### 2-4 · The Swarm ★3 (BUILT)
*The DM's least favorite fight, turned into a one-combo room.*
- **Setup:**
  - Fifty 1-HP rats pour out of a drain when anyone crosses the middle of the room. They move as one slow mass toward the nearest hero.
  - The exit is 6 tiles up a smooth shower wall.
- **Solution:**
  1. Felyna (at the beans) leaves Sleeping Gas in the center stall.
  2. **Otto is the bait.** He crosses the middle, the swarm appears, and he flees toward the allies on the far side, straight past the stall. The swarm follows into the cloud and falls asleep in a heap that makes a **ramp**.
  3. **Uruk** parks Andead behind the lockers beforehand with **"HERE!"**. Otherwise Andead charges the swarm and scatters it before it reaches the cloud.
  4. Andead climbs the heap and braces with **Back Day** on top. Uruk super-jumps to the stiff chain lever, and a ladder drops.
- **Roles:**
  - Felyna: the gas.
  - Otto: the bait.
  - Uruk: HERE and the super-jump.
  - Andead: Back Day on the heap.
- **The trap:** any toot or belch wakes the ramp.
- **If it goes wrong:** the swarm drains back down when nobody is in the middle, so set up and lure it again. A downed hero gets revived at the Proffee.
- **Sign:** "PLEASE DO NOT FEED THE RATS. THERE ARE ENOUGH RATS."
- **As built (room 15, BUILT):**
  - The sleeping swarm is a flat-topped heap (40×32 px), not a ramp: Andead hops onto it and braces with Back Day, and Uruk super-jumps from his back to the stiff chain, pulling it in mid-air.
  - Felyna eats the beans and gases the middle with her back to the drain. Otto walks up to the rats, bolts (his flaw) and leads them into the cloud right under the chain.
  - **HERE** replaces HEEL (built rule): Uruk parks Andead behind the lockers before the lure.
  - A bitten Uruk is hauled by Andead back to the Proffee; the swarm drains back down whenever nobody is in the middle.

### 2-B · Brody the Necrotrainer ★4 (boss; BUILT; rewards the Staff and Silver #1)
- **Setup:**
  - Brody sits behind his desk with the Staff.
  - Any noise makes him reassemble every bone pile into a skeleton rat.
  - Brody breathes; his skeletons don't.
- **Solution:**
  1. **Uruk MLM Pitches.** Brody and his skeleton rats are all gym rats, so they all stop to listen.
  2. **Felyna** leaves gas behind her at the desk, and Brody falls asleep. His skeletons are still only stunned by the Pitch.
  3. **Jimothy** runs the desk vent and steals the Staff and Silver #1 from the sleeping Brody.
  4. Uruk stops pitching. **Andead** charges the skeletons one by one, knocking each into a bone pile. A knockout isn't noise, so Brody keeps sleeping.
  5. **Otto** uses his brand-new Staff to raise *Bone Jovi* from a pile. Bone Jovi marches onto the exit plate.
- **Roles:**
  - Uruk: the Pitch.
  - Felyna: gas and Jimothy.
  - Andead: the charges.
  - Otto: the Staff.
- **If it goes wrong:** if Brody wakes, he raises the piles again. Gas him again (the beans never run out); the skeletons stay stunned while Uruk pitches.
- **Sign:** "BRODY'S OFFICE. NECROTRAINING BY APPOINTMENT. NO REFUNDS. NO PULSE REQUIRED."
- **As built (room 16, BUILT):**
  1. Felyna eats the beans. Uruk drinks Proffee, hops the low wall and pitches, and all three skeleton rats stop to listen.
  2. Andead charges the stunned skeletons one at a time into bone piles. A knockout isn't noise.
  3. Uruk moves up beside the desk and pitches again, and Brody listens.
  4. Felyna leaves gas behind her at the desk, and Brody falls asleep.
  5. Jimothy runs the desk vent and robs the sleeping Brody. Otto learns the Staff on the spot (`Ev::Steal`).
  6. Otto drinks Proffee for a Battery and raises Bone Jovi from a pile with DOWN+A3. Bone Jovi marches onto the exit pan, which reads exactly 60 lb, and the door opens.
  - **Deviations:**
    - **Brody only breathes in the gas while he's listening to the Pitch.** Otherwise he holds his breath, which makes Uruk essential.
    - **Brody ignores noise while he's listening.** Otherwise a belch could raise a pile pinned to the wall beside an awake skeleton, and Andead's charge would keep hitting the pile forever.
      - When he's awake and not listening, any noise raises every pile.
      - Noise that wakes him also raises them, and so does a hit (a tink).
    - **The exit is a pan that must read exactly 60 lb**, which only a minion weighs. Skeletons weigh 200 lb while Brody is standing.
    - **The steal is automatic** when Jimothy touches a sleeping Brody; an awake Brody shoos him. Silver #1 is granted on clearing the room.
    - **Andead may charge during the first Pitch**, before the gas. Either order works.
    - A 2-tile wall keeps roaming skeletons out of the start area, and a ladder gets heroes home from the office.

---

## 7. Zone 3: The Boxing Ring

*New: PowerPoint Slide (vending machine) and Super Clippy (Squeak).*

### 3-1 · Grease Monkey ★3 (BUILT)
*Teaches grease: a greased charge slides Andead **through** his target and into whatever is behind it.*
- **Setup:**
  - Brad (asleep) is chained to his bench, so he can't be carried. He wears a front plate and his bench backs onto the wall, so darts and chalk can't wake him; only noise does.
  - A gym mirror stands 6 tiles behind him, and the exit is behind the mirror.
  - Otto's **Proffee** (Uruk + Otto) is on a high shelf.
  - Nothing in the room can be SMASHed, so Andead can't make noise.
- **Solution:**
  1. Uruk carries Otto up to the Proffee, and both charge.
  2. Otto greases the floor between Andead and Brad.
  3. Felyna shifts back to elf nearby. *Toot.* Brad wakes up.
  4. Andead sees Brad, charges, slides straight through him (knocking him out), and on into the **mirror**, which shatters.
- **Roles:**
  - Uruk: ferries Otto.
  - Otto: the grease.
  - Felyna: the toot.
  - Andead: the charge.
- **Shortcut blockers:**
  - Without grease, Andead's charge stops at Brad.
  - Brad is chained, so he can't be moved in front of the mirror.
  - Only a charge breaks mirrors.
  - Darts and chalk bounce off Brad's plate.
- **If it goes wrong:** a knocked-out Brad naps and can be woken again. Grease lasts until Andead slides through it. Otto flees an awake Brad, so he greases first.
- **Sign:** "SLIPPERY WHEN SWOLE."
- **As built (room 17, BUILT):**
  1. Uruk picks Otto up, jumps onto the shelf (a solid 4-tile block) and sets him down by the Proffee. Both take a pip.
  2. Otto drops down and greases the 5 tiles toward Brad with DOWN+A1.
  3. Uruk walks into range, and Andead follows him.
  4. Felyna goes panther and back to elf near Brad. *Toot.* Brad wakes up.
  5. Andead charges, hits the grease, slides through Brad (knocking him out) and shatters the bottom of the mirror.
  - **Deviations:**
    - **Brad is a new `chained` rat:** he never walks, knockback doesn't move him, and Uruk can't lift him even asleep. Without this, Uruk could carry a 60 lb sleeping rat.
    - **The shelf is 64 px high**, above Otto's reach off a braced Andead, so only Uruk's ferry gets Otto to the Proffee.
    - **Brad's plate tinks darts and chalk from every side** (the built plated rule). The bench backing onto the wall is decoration.
    - **Grease lasts 1200 ticks** and survives Andead walking over it. A dry charge (toot before greasing) just knocks Brad out; grease, then toot again.
    - **A floor Protein Station** lets Uruk revive anyone Brad bites.

### 3-2 · Spotters ★4 (BUILT)
*Teaches buff chains, a dependency-graph puzzle.*
- **Rules:**
  - Globold spotters "spot" one creature each with a visible beam.
  - Anything being spotted **can't be knocked out**.
  - **Show Formulas** draws the beams as Excel trace-precedent arrows.
- **Setup:**
  - T-Bone benches in front of the exit.
  - Three spotters form a chain to him: A → B → C → T-Bone.
  - Each spotter is in a spot that only one hero's attack can reach:
    - A is behind bars, so **Slicer** is the only thing that reaches it.
    - B is on a high perch out of Otto's sight, so it takes Uruk's **MLM Pitch** (as built; the bible had a Chalk Bullet).
    - C is on a ledge, where Felyna's **Belch** knocks it into the pit and back to its spawn, asleep.
- **Solution:** knock them out in dependency order, A then B then C. Then **Andead charges** T-Bone, who is no longer spotted.
- **Roles:**
  - Otto: reads the graph and Slicers A.
  - Uruk: pitches B until he signs up.
  - Felyna: belches C.
  - Andead: takes out T-Bone.
- **If it goes wrong:** any noise wakes the spotters, and their beams come back, so knock them out again (all the refills are close). It's never a restart.
- **Sign:** "NO SPOT, NO GLORY."
- **As built (room 18, BUILT):**
  1. Felyna goes panther through the cat flap, eats the beans, turns back to elf and stands by C.
  2. Otto stands under the cage and Slicers: the darts fly up through the bars and knock A out.
  3. Uruk climbs the holds into the loft and holds the MLM Pitch at B until he signs up ("A triangle? ...go on." / "My own boss? I'm IN, bro!"). B sits down with the brochure and stops spotting C.
  4. Felyna belches C into the pit, and it comes back to its spawn asleep.
  5. Andead eats the drumstick, climbs the ladder and charges the unspotted T-Bone.
  6. Everyone climbs over the sleeping T-Bone to the exit. Felyna leaves her chamber by dropping into the pit, which returns her to the start.
  - **Deviations:**
    - **Darts knock out spotters** (built-rule conflict: darts otherwise only wake sleepers). A spotter has 1 HP, so any hit works, but only Otto's darts reach A through the bars.
    - **An awake spotter wakes the buddy it spots,** so noise brings the beams back down the chain. That's the "if it goes wrong" loop.
    - **T-Bone is gas-, chalk-, dart- and blast-proof.** Only a damage-3 hit (Andead's charge or SMASH) downs him. Awake, he shoves heroes back instead of being a wall.
    - **A panther pounce also knocks C out.** It's still Felyna's job.
    - **The exit is 3 tiles wide**, because heroes jostled Andead out of a 2-tile one. There's no Outlet: the Slicer is free.
    - **The beams** are a faint red dotted line, and a solid blue trace-precedent arrow under Show Formulas.
    - **B and C wear safety gear** (`plated: true`): chalked head to toe, so any hit short of Andead's tinks (Chalk Bullet, darts, Fartflame), and a nose clip, so Sleeping Gas won't take. Felyna says why when she tries. A belch still shoves them and the MLM Pitch still gets through. Spotted, B answers the pitch "Not now, bro. Mid-set." C is out of earshot from anywhere Uruk can stand.
    - **C greets Felyna** the first time she's near him as an elf: "Nose clip in, chalked to the eyebrows. Gas and fire can't touch a spotter, sis." / "Ugh. Then we do this the old-fashioned way."

### 3-3 · Seesaw Session ★4 (BUILT)
*Teaches a seesaw launcher where the height depends on the weight difference.*
- **Setup:**
  - A seesaw in the kettlebell corner.
  - A mousehole high on the wall leads to the ring-gate lever.
  - A high ledge sits above the heavy end.
- **Solution:**
  1. Felyna sends Jimothy (10 lb) to wait on the low end.
  2. Andead braces under the high ledge, and Uruk super-jumps up to it.
  3. Uruk drops onto the high end. The 250 lb difference launches Jimothy into the mousehole.
  4. Jimothy pulls the lever, which opens the ring gate.
  5. **Otto freezes the seesaw** while it's tilted, turning it into a ramp up to the gate for Andead and Otto.
- **Roles:**
  - Felyna: Jimothy is the payload and pulls the lever.
  - Andead: Back Day.
  - Uruk: the drop.
  - Otto: freezes the ramp.
- **Shortcut blockers:**
  - Andead dropped from the floor is too low to launch Jimothy.
  - Panther (95 lb) and elf are too heavy to launch far enough.
  - Uruk can't throw Jimothy into the mousehole, because it's straight above a low ceiling with no arc.
- **If it goes wrong:** a launch that misses rolls back down. Unfreezing the seesaw is free.
- **Sign:** "KETTLEBELLS ARE NOT TOYS. SEESAWS ARE NOT KETTLEBELLS."
- **As built (room 19, BUILT):**
  1. Otto charges at the Outlet. Felyna summons Jimothy and walks him through the vent onto the seesaw's low end.
  2. Andead braces (Back Day), and Uruk super-jumps off him to the high ledge.
  3. Uruk drops onto the pad. The 250 lb difference launches Jimothy up the shaft into the mousehole, and he stands on the gate switch.
  4. Uruk steps off, the kettlebell swings the seesaw back to rest, and Otto freezes it: its up end is now a step to the gate.
  5. Uruk jumps through the gate from the floor. The others hop up off the frozen pad.
  - **Deviations:**
    - **The lever is a weight switch** (1 lb, latching). Clippy's tether doesn't clamp inside tight tunnels, so Clippy could fly the mousehole and pull a lever. Clippy and Pete weigh nothing.
    - **The step is the frozen pad at rest**, not a frozen tilted plank. The gate is a door above a 48 px step.
    - **Launch height = drop × weight difference / 250 lb**, with the drop measured from where the lander last stood, so jumping onto the pad adds nothing.
    - **Felyna can't be the payload**: neither form fits the 16 px vent, and an elf placed on the low end by hand only reaches 85 px (the mousehole is at 128 px).
    - **Uruk's throw is blocked by solid rock**: the mousehole is only reachable up a closed shaft above the low end.

### 3-B · Ringmaster Squeak ★4 (boss; BUILT; rewards Super Clippy)
- **Setup:**
  - Squeak, a globold sorcerer, floats above the ring with **4 mage fists**, one per corner. Each fist downs anyone who enters its corner.
  - **Split the Decision:** whenever someone steps in the **red corner**, his whistle swaps them with whoever is standing in the **blue corner**.
  - **Pocket sand** blinds the hero looking at him, so a blinded Andead can't see him to charge.
- **Solution:**
  1. Otto freezes a fist mid-swing; it becomes a platform.
  2. Uruk climbs it and stands on the **blue pad** up on Squeak's level.
  3. Andead steps into the red corner. *Whistle!* Andead and Uruk swap, so Andead is now up on Squeak's level.
  4. Squeak throws pocket sand, and Felyna's Belch blows the cloud away.
  5. Andead sees Squeak and charges. Knockout!
- **Roles:**
  - Otto: freezes the fist.
  - Uruk: the climb and the blue pad.
  - Andead: the charge.
  - Felyna: Belch.
- **Reward:** Squeak drops the **Ring of Mage Fist**, which makes Super Clippy. He also drops the Ring of the Quad God; Otto reads its tooltip, says "nope" and puts it back (a campaign joke).
- **If it goes wrong:** a hero downed by a corner fist is revived from outside, through the ropes (the aura passes through walls).
- **Sign:** "TONIGHT: RINGMASTER SQUEAK VS. ANYONE. PAY-PER-VIEW: YOUR DIGNITY."
- **As built (room 20, BUILT):**
  1. Otto drinks Proffee, steps into the red corner to bait the fist, backs off, and freezes the fist low.
  2. Uruk climbs the holds, jumps onto the frozen fist and then onto Squeak's gallery, and stands on the blue pad.
  3. Andead steps into the red corner. *Whistle!* He and Uruk swap, so Andead is up on the gallery.
  4. Squeak's sand cloud blocks the charge. Felyna climbs to the grated cubby, eats the beans and belches the cloud away through the bars.
  5. Andead charges Squeak and knocks him out. The gate opens (`Cond::Down("squeak")`).
  - **Deviations:**
    - **2 fists, not 4**; the second is decoration. Fists punch only when someone is in their corner, after a 50-tick visible wind-up, so a freeze can be timed. A thawed fist snaps home.
    - **The blue pad only counts Uruk or Andead** (200 lb or more), so Felyna or Otto can't stand in for Uruk.
    - **The sand is a cloud beside Squeak** that blocks Andead's charge, not a blindness status on a hero.
    - **The ring is roofed** and the gallery's headroom capped, so Back Day falls short and only the swap gets Andead up.
    - **A grated cubby with a ladder** puts Felyna within belch range of the cloud. There are no actual ropes: a punched hero is revived with Swoll Aura from outside the corner.
    - **The Ring of the Quad God is an Otto speech line** at the knockout.
    - **Showier alternates** (Uruk super-jumping off Andead onto the frozen fist; Otto freezing a boosted Felyna; belching before the swap) also work, and each still needs all four heroes.

---

## 8. Zone 4: Climbing Wall & Cardio

*New: the Belt of Hydra Ron, which lets Uruk lift and throw Andead.*

### 4-1 · Bouldering ★3 (BUILT)
- **Setup:**
  - A dark climbing wall where holds are grabbable only when lit.
  - One section has no holds; there's a **falling boulder** there instead.
  - A **belay winch** at the top (stiff) lifts anyone in the harness at the bottom, but only while the belay plate holds 300 lb or more.
- **Solution:**
  1. Pete lights the holds from the ceiling.
  2. Uruk climbs. When he passes, the boulder falls, and **Otto freezes it** mid-air as a hold.
  3. Andead stands on the belay plate as the anchor, and Uruk winches Felyna and Otto up.
  4. Finally Uruk winches Andead himself up on the light-load setting.
- **Roles:**
  - Felyna: Pete's light.
  - Otto: freezes the boulder.
  - Andead: the anchor.
  - Uruk: climbs and winches.
- **If it goes wrong:** a fall returns the climber to the start. The boulder resets to its perch.
- **Sign:** "ROUTE SET BY: SOMEONE WHO HATES YOU."
- **As built** (`21_bouldering.ron`)
  - Only the left wall is dark. Move Pete up in two stages, ending under the overhang. Hold Up and Uruk waits at the last lit grip. The gap is too wide to jump straight across, and Back Day alone falls short.
  - The rock slows between the chalk marks and keeps coming back. Freeze it there, jump onto it, then jump to the deck. Landing upstairs lights the wall. Landing on either floor returns the rock and releases the freeze. Otto can recharge under the drop.
  - Uruk cranks from the deck. Brace Andead on the plate so he stays put when you swap. Felyna and Otto can ride together or separately. If the anchor moves off, the riders drop safely and can try again.
  - Once both are up, the plate reads SOLO. Brace Andead in the sling, switch to Uruk and crank once more.

### 4-2 · Treadmillipede ★4
*Teaches the treadmill generator: Andead charging on a treadmill never arrives, so he runs forever and powers it.*
- **Setup:**
  - A slow **treadmillipede**, a bug with a conveyor on its back, paces a gap.
  - A giant treadmill powers the exit lift. A glass booth sits at the treadmill's far end.
  - Spike sleeps on a high shelf.
- **Solution:**
  1. Otto freezes the treadmillipede over the gap as a bridge.
  2. Uruk climbs to Spike, carries him down and sets him inside the glass booth.
  3. Andead takes his place on the treadmill.
  4. Felyna toots, and Spike wakes.
  5. Andead sees Spike, charges and runs in place forever. The generator powers the lift.
- **Roles:**
  - Otto: the bridge.
  - Uruk: carries Spike.
  - Felyna: the toot.
  - Andead: the engine.
- **Shortcut blockers:**
  - Without the treadmill, Andead charges into the booth and knocks Spike out.
  - Only a charge is fast enough to spin the generator.
- **If it goes wrong:** a knocked-out Spike naps, so carry him back and wake him again.
- **Sign:** "CARDIO IS JUST RUNNING AWAY FROM NOTHING."

### 4-3 · Web Design ★5
*Teaches chain-burning webs: fire spreads along connected strands, and frozen strands don't burn.*
- **Setup:**
  - A web lattice holds up three things:
    - the mother spider's **egg clutch**, a refill for Felyna and Andead;
    - the bridge walkway;
    - a cage over a cracked wall.
  - **Show Formulas** shows which strands connect, as trace dependents.
  - The ignition point is on a high anchor ledge.
- **The aha:** there's exactly one ignition point plus one frozen strand that burns the clutch web and the cage web but **not** the bridge web.
- **Solution:**
  1. Otto freezes the one strand that has to survive.
  2. Uruk throws elf Felyna up to the anchor ledge.
  3. She faces away from it and uses Fartflame.
  4. The clutch drops, Andead eats it, and he SMASHes the cracked wall.
- **Roles:**
  - Otto: reads the web and freezes the strand.
  - Uruk: the throw.
  - Felyna: the burn.
  - Andead: SMASH.
- **If it goes wrong:** a burned bridge is regrown by the spiders after two seconds. Felyna refills at the beans by the entrance.
- **Sign:** "WEB DESIGN BY MOTHER. 5 STARS. NO NOTES."

### 4-4 · All Liars ★4 (riddle room)
*The Bisnakeles campaign riddle.*
- **Setup:**
  - Three doors, each with a bisnakeles that speaks only to one hero:
    - A speaks to Otto, in spreadsheet speak.
    - B speaks to Felyna, in hisses she understands.
    - C speaks to Andead, in pictogram speech bubbles.
  - Each listening spot needs a teammate's help to reach.
  - The doors are stiff.
- **Clues in this build** (the campaign notes give the premise). A claims that B tells the truth or A is the exit. B claims that C tells the truth or C is the exit. C shows “A honest AND C lying.” Only B can be the exit.
- **The logic:** the statements are written so that **exactly one consistent world exists, and in it all three lie**, which points to a single safe door. The solver test checks all 24 combinations of truth values and door choices.
- **Roles:** Otto, Felyna and Andead each hear one clue. Uruk works each foot pump while the right listener stands at the door. He opens the chosen door.
- **If it goes wrong:** a wrong door drops whoever opened it into a rat pit with a ladder back. It's never a restart.
- **Sign:** "THE BISNAKELES: HONEST SINCE NEVER."

### 4-B · Hydra-Shawn ★5 (boss; rewards the Belt of Hydra Ron)
- **Setup:**
  - Six heads: Shawn, Jon, Xian, Ron, Tron and Vaughn.
  - Each head **turns to look at the nearest hero**.
  - A cut head regrows as two unless its stump is burned.
  - **Noise regrows** any unburned stump right away.
- **The aha:** line the heads up so that one Andead charge cuts them in a row, then one Fartflame jet burns the whole row of stumps.
- **Solution:**
  1. Otto freezes the two heads guarding the pantry vent.
  2. Jimothy runs the vent and opens the pantry hatch. The beans are fixed in place, so Felyna can now walk in and refill.
  3. Panther Felyna stands as the "nearest hero" in the right spot, so the remaining necks line up.
  4. Uruk uses Command with Andead on START and the panther on PAW. Andead winds up and charges along the line.
  5. Shift back to elf during the wind-up so the toot precedes the cut. Burn the exposed row with one flame.
  6. Repeat for the remaining heads.
- **Roles:**
  - Otto: the freezes.
  - Felyna: Jimothy, the lure and the burn.
  - Uruk: aims the charge.
  - Andead: the charge.
- **If it goes wrong:** a head that regrows is just another lineup, and the beans never run out.
- **Sign:** "HYDRATE OR DIE-DRATE."

---

## 9. Zone 5: Studio, Spa & Kitchen

### 5-1 · Step Class ★4
*Barbarella's jazzercise class: hopping dumbbells, a Sokoban-style puzzle.*
- **Rules:**
  - Four animated dumbbells, each color-coded to one hero.
  - When **that hero jumps**, their dumbbell hops one tile in the direction the hero is facing.
  - Four plates need four dumbbells.
- **Solution:** one shortest sequence of 14 moves. The breadth-first search in `campaign.rs` counts shortest paths on the actual gate layout. Every hero's jumps steer their own dumbbell, so everyone is essential.
- **If it goes wrong:** Barbarella's **"From the top!" cowbell** puts the dumbbells back where they started. This isn't a room restart: heroes and refills stay put. The soft-lock test counts it as recovery.
- **Sign:** "AND FIVE, SIX, SEVEN, EIGHT, AND SQUAT!"

### 5-2 · Hot Yoga ★4 (Silver #2)
*Yogurt, the yoga slime, and her two-headed dog.*
- **Rules:**
  - **Upward Dog** fetches anything thrown on its left and carries it **up** to its bed on the top shelf.
  - **Downward Dog** fetches anything on its right and carries it **down**, to the bottom of the yogurt pool.
  - Dogs chase cats.
- **Solution:**
  1. **Andead** walks the bottom of the yogurt pool (he doesn't breathe) and brings up Silver #2.
  2. **Uruk** throws it to the dog's left.
  3. **Panther Felyna** lures Downward Dog away.
  4. Upward Dog carries the card up to its bed, which is the only way to reach the card shelf.
  5. **Otto freezes** Upward Dog on the shelf, and **Clippy** takes the card.
- **Roles:**
  - Andead: the dive.
  - Uruk: the throw.
  - Felyna: the lure.
  - Otto: the freeze and Clippy.
- **If it goes wrong:** if the card goes down, Andead dives again.
- **Sign:** "NAMASTAY OUT OF THE YOGURT."

### 5-3 · Couch Potato ★4
*A procrastination aura: anyone inside it sits and watches TV, and the channel decides what happens.*
- **Rules:** the channel controls who reacts.
  - **Nature doc** transfixes Felyna.
  - **Uplink infomercial** transfixes Uruk.
  - **Spreadsheet tutorial** transfixes Otto.
  - **Wrestling** makes Andead **charge the TV**, because wrestlers count as enemies.
- **Setup:** the TV is across a pit from the couch.
- **Solution:**
  1. Jimothy (familiars are immune to the aura) steals the remote from the Potato.
  2. Clippy takes the remote from Jimothy at the grate, and Otto, outside the aura, flips channels.
  3. On wrestling, **Uruk uses the Belt to throw Andead** over the pit, and Andead lands mid-charge and smashes the TV.
- **Roles:**
  - Felyna: Jimothy.
  - Otto: Clippy and the remote.
  - Uruk: the Belt throw.
  - Andead: the charge.
- **The trap:** if the channel passes the infomercial while Uruk is in the aura, he sits and nods along. He's only stuck until the channel changes.
- **If it goes wrong:** a charge into the pit returns Andead to the start.
- **Sign:** "JUST FIVE MORE MINUTES."

### 5-S · Matchmaking ★4 (set piece)
*Get Barbarella and Rogre onto the dance floor together.*
- **Rules:**
  - Barbarella follows the boombox's beat.
  - Rogre follows the **sorest** hero: Uruk, after he uses haste jumps.
  - Twin **flame elementals** block the sauna between them.
- **Solution:**
  1. Felyna's Belch blows out an elemental. Her Butt Thruster can't do both, so she refills in between.
  2. Andead shoves the boombox and Barbarella follows it.
  3. Uruk drinks EnerGainZ and jumps until he's sore, and Rogre follows him.
  4. Super Clippy dims the disco lights.
- **The payoff:** the 80s power-ballad dance cutscene.
- **Sign:** "SAUNA: ONE ELEMENTAL PER BENCH."

### 5-B · Rybak's Kitchen ★5 (boss; rewards **Telefart** and Silver #3)
*Head Chef Rybak hands out ticket orders, and Chef Sue repeats them.*
- **Hazards:**
  - Rybak throws knives along the counter line. A knife downs a hero on the floor, and *shoves* a hero on the pass shelf into the dish pit.
  - Salt is everywhere, so there's no Pete in this fight.
- **Four orders, one per hero:**
  - **Flambé:** Felyna uses Fartflame on the pan, facing away from it.
  - **Frozen dessert:** Otto freezes it.
  - **Tenderized:** Andead SMASHes the steak.
  - **Plate up:** Uruk carries each dish to the high pass.
- **Protect Sheet** covers the carrier crossing the knife line.
- **If it goes wrong:** a dropped dish goes back on its station.
- **Reward:** Rybak drops his **Dagger of Teleportation**. Jimothy grabs it, it goes off with a fart, and it's renamed the **Dagger of Telefartation** on the spot. Silver #3 and the Fork of Leftovers (cosmetic) come with it.
- **Sign:** "KITCHEN RULE #1: YES, CHEF. KITCHEN RULE #2: SEE RULE #1."

---

## 10. Zone 6: Server Room & Storeroom

### 6-1 · Keycard ★4 (teaches Telefart)
*Teaches Telefart: a raccoon can reach the reader, but only a person can swipe.*
- **Setup:**
  - The exit's card reader is on a high server catwalk.
  - Ceiling-high mesh walls in the catwalk off. The only way in is a 1-tile vent high on the wall.
  - Chet the security rat sleeps on the catwalk with the keycard on his belt.
  - The reader buzzes **"NOT PERSONNEL"** at raccoons and mage hands.
  - A floor camera watches the catwalk and locks the exit if it sees a *person* up there.
- **Solution:**
  1. Andead shoves a server rack into the camera's line of sight.
  2. Otto freezes the sleeping Chet in place from the floor. A frozen sleeper stays put even when he wakes.
  3. Uruk throws Jimothy into the high vent.
  4. Jimothy steals the keycard and sets it down at the reader.
  5. Felyna **Telefarts**: she's now on the catwalk, and Jimothy is down by the team. *PFFRT.* Chet wakes, but he's frozen.
  6. Felyna swipes, and the exit opens. She drops through the open hatch.
- **Roles:**
  - Andead: the rack.
  - Otto: Freeze.
  - Uruk: the throw.
  - Felyna: Jimothy, Telefart and the swipe.
- **Shortcut blockers:**
  - Neither Jimothy nor Clippy can swipe.
  - The mesh stops a thrown elf.
  - Without the rack, the camera catches Felyna.
- **If it goes wrong:**
  - If Chet wakes unfrozen, he takes the card back to his post and dozes off again ("sleeps on the job"). Freeze him and repeat.
  - Felyna refills at the Gassy Cola by the door.
- **Sign:** "AUTHORIZED PERSONNEL ONLY. YOU ARE NOT A PERSONNEL."

### 6-2 · Quasit Quota ★5
- **Rules:**
  - Three invisible quasit sales reps (Qzar, Kmart and Xfinity) drift toward Uruk.
  - Any quasit that reaches him **recruits** him: he stands there nodding, and they pin themselves in place to keep pitching.
  - **Chalk** reveals them.
  - Otto's **Show Formulas** shows the "hidden fees," and quasits flee disclosure.
- **The aha:** use Uruk's flaw on purpose.
- **Solution:**
  1. Uruk chalks the room and stands inside the *Cancel Membership* booth as bait.
  2. All three quasits come in and pitch to him.
  3. Andead shoves the booth door shut.
  4. Felyna belches Uruk out through the back hatch.
  5. Otto's fine print keeps the quasits cowering inside.
- **Roles:**
  - Uruk: the bait and the chalk.
  - Andead: the door.
  - Felyna: Belch.
  - Otto: Show Formulas.
- **Sign:** "ASK US ABOUT SILVER MEMBERSHIP! (PLEASE DON'T.)"

### 6-3 · Statue Garden ★4 (riddle room)
- **Setup:** two muscle statues ask the campaign riddles.
  - Riddle 1's answer is **weights**: a plate placed on the plinth.
  - Riddle 2 is the ants on the 1-meter table. The answer, **1 second**, is set on a dial.
- **Getting there:** each plinth needs a team combo to reach.
  - Statue 1 is reached by Uruk super-jumping off Andead, carrying the plate.
  - Statue 2's dial is inside the statue's hollow head. The only way in is a 1-tile ear vent, and the dial is too stiff for a raccoon. Jimothy goes in, and Felyna **Telefarts** in to turn it.
  - Bone Jovi (the Staff) holds the gate plate.
- **Roles:**
  - Uruk: the plate.
  - Andead: Back Day.
  - Felyna: Jimothy, Telefart and the dial.
  - Otto: Bone Jovi.
- **If it goes wrong:** a wrong answer just gets a flex and a "nope."
- **Sign:** "WE ARE THE GAINS. ANSWER OR DON'T SKIP LEG DAY."

### 6-4 · Panic Button ★5
*Nobody press it. Then press it.*
- **Rule:** the emergency exit only opens during an alarm, and the alarm is noise that wakes everything.
- **Setup:** the big red button sits in the sealed manager's booth, which can only be reached through a vent. It needs a firm press, and raccoons can't press it.
- **Prepare first:**
  - Otto greases the path.
  - Bone Jovi stands on the door plate.
  - Jimothy waits in the booth.
  - Uruk parks Andead in line with the glass with "HERE!".
- **Then:**
  1. Felyna **Telefarts** into the booth and presses the button.
  2. The swap wakes the guard. Andead slides along the grease through the glass. The button press and the break can happen in either order during the eight-second alarm.
  3. The exit and the booth's hatch open.
- **Roles:**
  - Otto: grease and the Staff.
  - Felyna: Jimothy, Telefart and the press.
  - Uruk: Command.
  - Andead: the charge.
- **The trap:** doing it in the wrong order. Any early noise, including the Telefart itself, wakes the rats before the path is greased.
- **If it goes wrong:** the alarm resets the glass and moves stranded heroes clear.
- **Sign:** "DO NOT PRESS. SERIOUSLY. WE MEAN IT. (IT'S RIGHT THERE.)"

### 6-B · DOD ★5 (boss; Hammer of Measure Twice, Silver #4 and the keys)
- **Phase 1, the swap:**
  - DOD works at his bench with his back turned.
  - Jimothy swaps the Silver card in his back pocket for a piece of paper.
  - Any noise turns DOD around.
- **Phase 2, caught:**
  - The **Trash Picker-Upper claw** carries a hero up to the Lost & Found bin on a high shelf. They climb back down by ladder, so there's no soft-lock.
  - The **Mechanical Snoopys** are layered shields, and each layer is drained by one hero's specialty: Fartflame, Freeze, Chalk, then SMASH.
  - The Fartflame Snoopy keeps its back to a corner. Jimothy slips in behind it through a vent, and Felyna **Telefarts** into the gap to flame it facing away.
- **Phase 3, the bomb:**
  - The definitely-not-TNT is counting down. **Otto freezes the bomb's clock**, so there's no time pressure.
  - Andead knocks out the **Mimic-rowave**.
  - Uruk carries the bomb inside, and Andead slams the stiff door.
- **Cutscene:** Otto raises **UnDOD** with the Staff.
- **Sign:** "DOD'S STOREROOM. IF YOU CAN READ THIS, YOU'RE TOO CLOSE TO THE CRATE."

---

## 11. Finale: MIL ★5

*An exam of everything the party has learned. Tates, a half-orc whose lower half is a cake, warns the party first.*
- **Phase 1:** MIL raises Brody and Logan as minions. Gas, the Pitch, and frozen plates come back.
- **Phase 2:** four **Kransekake towers**, ring stacks that come apart in order. Each tower answers to one hero's specialty:
  - a Fartflame bake (Jimothy climbs up through the hollow rings, and Felyna Telefarts to the top);
  - a Freeze;
  - a Chalk reveal;
  - a Hammer shockwave.
- **Phase 3, lights out:** Pete glows, and the **ghoulash swarm** finally gets its payoff: a Sleeping Gas cloud plus Fartflame makes one glorious **explosion**. Otto slips on ghoulash, as in the campaign.
- **Phase 4, Sweet UnDOD of Mine** (an almond golem):
  1. Uruk throws Andead with the Belt.
  2. Otto freezes him at the height of the golem's head.
  3. Andead uses the Hammer SMASH.
  4. Felyna burns the marzipan seams.
- **Ending:** Jimothy, Super Clippy and every skeleton Otto raised wave the party up the final stairs. The Gold card opens the exit, and they're back home.

---

## 12. Mechanics by room

| Mechanic | First room | Notes |
|---|---|---|
| Downed heroes keep their weight; the aura works through walls | P3 | core rule; built (radius 4 tiles) |
| Cat flaps and passage types | P3 | the passage table above; built |
| Friendly NPC follow and avoid rules | 1-5 | Salmonela, Leena, ogres; built for the globolds (Leena keeps 4 tiles from Andead, and an NPC in a pit returns to her spawn) |
| Supplement dispenser, fountain, jump counter | 2-2 | an existing GDD flaw |
| Darkness, glow and salt | 2-1 | Pete |
| Skeleton rats and bone piles | 2-1 | immune to gas |
| Invisible ink and chalk reveal | 2-3 | |
| The swarm as one mass | 2-4 | |
| Grease (PowerPoint Slide) | 3-1 | a charge slides *through* its target |
| Spotter beams | 3-2 | Show Formulas draws them |
| Seesaw launch | 3-3 | |
| Light-dependent holds, falling boulder, winch | 4-1 | built |
| Treadmill generator, treadmillipede | 4-2 | |
| Chain-burning webs; frozen means fireproof | 4-3 | |
| Speaker-specific statements | 4-4 | solver test |
| Hydra heads tracking the nearest hero | 4-B | |
| Jump-linked dumbbells, cowbell reset | 5-1 | |
| Fetch dog | 5-2 | |
| TV channels and transfix | 5-3 | |
| Ticket orders | 5-B | |
| Camera sightline, keycard, "not personnel" readers | 6-1 | |
| **Telefart** (Felyna and Jimothy swap) | 6-1 | 1 Gas; noise at both ends; needs room for her form |
| Jimothy at 10 lb, throwable; armadillo removed | 1-1 / 1-4 | done in revision 5 |
| Downed Uruk: Andead hauls him to an Uruk refill; "Restart room?" if both are down | P3 | replaces revision 5's "walk it off"; built |
| Heavy levers (SMASH only) | P1 | built in revision 5 |
| Uruk's Command: STOP, HERE, HEEL | 1-1 | built; HERE parks Andead (see §1) |
| Hit-typed targets: hand only, gust only, blade only | P1 | built: Flo's buzzer, the revolving-door jam, the exam's curtain rope |
| Gates never close on a body | P3 | built |
| Sparring dummy: bonks whoever presses its plate | P3 | built; no knockback |
| Training dummies and the rat costume | PB | built; dummies can't be lifted or darted, and Otto flees the costume |
| Ability gating and reward cards | PB | built; see §2 |
| Plated Bro Rats | 1-3 | built; darts and chalk tink off, and a belch shoves without dazing |
| Hug Pad fusion | 1-5 | built |
| Podium scales with Show Formulas targets | 1-B1 | built; "reading/target" under each podium |
| Logan: telegraphed 45s, frozen plates as steps, mirror ricochets, counterweight lift | 1-B2 | built |
| **Logan's Meathooks:** drag and push heavy objects | 2-2 | free; Andead only |
| Quasits and recruiting | 6-2 | |
| Answer dial | 6-3 | |
| Alarm | 6-4 | |
| Claw, Snoopy shields, bomb clock | 6-B | |
| Kransekake, ghoulash, golem | F | |

## 13. Decisions

- **Cut:**
  - **Octopus form.** No room needs it.
  - **Armadillo form.** Jimothy at 10 lb covers its jobs.
- **Added:** **Telefart** from Rybak, and **Logan's Meathooks** for Andead. Rage stays SMASH-only.
- **Kept as jokes or cosmetics:** Ring of the Quad God, Fork of Leftovers, Spoon of Namastir.
- **Golden Dumbbells:** optional hidden collectibles, each needing one extra step, never a second route.
- **Room count:** the full 36.
- **Downed Uruk:**
  - Andead hauls him to any refill that names Uruk, and it revives him.
  - If Uruk and Andead are both down, the game offers "Restart room?".

## 14. Calls made while the user was away

Design calls the build made without the user, for review. Each keeps the room's aha and role split.

- Batch 1 as-built deviations are folded into §4–§5 above.

**Zone 2 shared mechanics (batch 2):**
- **Sweet Pete arrives, not rewarded.** The Lost & Found is at the start of 2-1, so Pete is announced on 2-1's title card instead of a clear screen. The same goes for the PowerPoint Slide at the start of 3-1.
- **Sweet Pete is free.** Felyna (elf, standing) calls him with DOWN + INTERACT, and {A3} recalls him. She stands still and channels while he's out, like Jimothy. He crawls along floors, walls and ceilings but never lets go, and lights 4 tiles around him. Steering follows the surface: he goes the way along it that best matches the stick, pushing into a wall climbs it, pushing into his surface at an edge rolls him over it, and while the stick is held unchanged he keeps following the surface round inner and outer corners. He leaves a fleeting slime trail (cosmetic, view-only). Salt, or Felyna being downed, carried, frozen or shifted, sends him home.
- **Darkness is per room.** A dark room has one light switch condition. Until it's on, only Pete's glow lights things. On screen it's near pitch black: each hero has only a dim halo right around them, player tags and the HUD draw above the dark, and levers, buttons, valves, refills, shut doors and the exit show a faint corner outline with a slow twinkle (view-only; the sim's lighting is unchanged).
- **Satisfied marks (every room).** A small tick shows at the edge of every pressed plate or button, every scale at a gate's target weight, and every occupied signature plate (gold, then teal once the waiver is signed). View-only.
- **2-B is raised one tile** (an empty top row dropped, a solid row added under the floor) so the pan scale's read-out clears the bottom key guide. Same solution, replay re-recorded.
- **Fine print is read up close.** Otto (claimed, standing) reads a clause only within 4 tiles across of it and facing it; otherwise it's an illegible scribble on the wall.
- **Only lit things count.** Andead charges only enemies he can see in the light, and Uruk's climbing holds only work where they're lit. Ladders work in the dark.
- **Salt is a gate.** A salt line is a passage only Pete can't cross. A floor valve (or any gate condition) washes it away for good.
- **Crates weigh 200 lb.** Nobody can lift them, and they drag with friction. A crate whose centre passes over a 1–2 tile gap drops into it and becomes floor.
- **Meathooks:** Andead's INTERACT next to a crate hooks it (priority: let go, unhook, haul Uruk, hook, lever). He lets go to charge, as the bible says.
- **Skeleton rats** ignore gas (no lungs). A knockout leaves a bone pile, and any noise within earshot puts it back together, awake.
- **The Staff** raises one minion from a bone pile (DOWN + {A3}, 1 Battery). It's 60 lb, marches until a wall stops it, and crumbles after one hit. Raising another crumbles the first.
- **The MLM Pitch keeps going after you swap away** from a pitching Uruk, so one player can run 2-B's "Uruk holds the Pitch while the others act" (bible conflict: the pitch used to stop on release).
- **The Swarm (2-4)** is one body (`swarm.rs`): drained, pouring, then out as a mass that chases the nearest *running* hero. Sleeping Gas turns it into a 40×32 heap you can stand on. Andead's charge scatters it back down the drain, and any toot, belch or snack nearby wakes it.
- **PowerPoint Slide** (Otto, DOWN + {A1}, 1 Battery, learned at the Zone 3 vending machine): greases his tile and up to 4 tiles ahead (one patch at a time). A charging Andead who reaches it goes *slick*: he knocks out every awake enemy he passes through and stops only at a wall, which uses up the grease.
- **Super Clippy** (from Squeak): Clippy can pull stiff levers and carry items up to 25 lb.
- **2-1 adds two barked objects,** the breaker (a stiff lever with `look: "breaker"`) and the shower valve (a hand-only target with `look: "valve"`).
- **Brody's waiver (2-3)** (`waiver.rs`): signature plates and clauses are room data (`SigPlate`, `Clause`, `Cond::Signed`). The clauses are drawn only through Show Formulas, and the ink clause only once a `Hit::Chalk` target latches. Clause 1's zombie is Andead. The door wants both the ink and the signatures, so the chalk can't be skipped by guessing.
- **Brody (2-B)** (`brody.rs`) breathes the gas only while he's listening to the Pitch, and ignores noise while listening. The exit pan reads exactly 60 lb (one minion). Jimothy's steal teaches the Staff mid-room (`Known::insert`).
- **The heavy bag (2-2)** (`bag.rs`, 32×16 px, 700 lb) swings on its chain over a drop and sags 4 px below the floor at the bottom of each swing. Only Freeze Panes stops it. Frozen at the bottom it's a floor, and frozen anywhere else it's too high to step onto. A belch spins the fan (`look: "fan"`, a Gust target).
- **Silver is saved:** clearing 2-B, 5-2, 5-B or 6-B banks one Silver card for that room in the save slot.
- **Silver cards** are counted in the world state (`World::silver`), shown top-right on the HUD once you have one, and announced on the clear card of 2-B, 5-2, 5-B and 6-B.
- **Chained rats (3-1):** a rat with `chained: true` never walks, knockback doesn't move him, and Uruk can't lift him even asleep. Brad's shelf is 64 px high so Otto can't reach his Proffee off Andead's back; Uruk has to ferry him.
- **Spotters (3-2)** (`spotters.rs`): one 1-HP globold per beam, so even a dart knocks one out (the built dart only wakes sleepers otherwise). Anything spotted is armored against hits, gas and pits. An awake spotter wakes the buddy it spots, so noise rebuilds the chain from the top. T-Bone (the bench) only falls to a damage-3 hit, and awake he shoves heroes back.
- **The seesaw (3-3)** (`seesaw.rs`): the body is the 16 px pad at the up end. Landing on it heavier than whatever stands on the low end tips it and launches the payload by drop × weight difference / 250 lb. A kettlebell swings it back to rest; frozen, it holds its tilt. 3-3's gate takes a weight switch, because Clippy's tether doesn't clamp inside tight tunnels (an engine leak other rooms may share).
- **Squeak (3-B)** (`squeak.rs`): fists punch only an occupied corner, after a visible wind-up, and freeze into platforms. The red corner swaps whoever steps in with a 200 lb-plus hero on the blue pad. The pocket sand is a cloud that blocks Andead's charge until a belch clears it, and only his charge knocks Squeak out.
- **Accuracy pass:** 1-B1 now has **Trent's Cousin**, a non-fighting judge prop at a table beside the podiums who holds up scorecards, so the sign's "JUDGES: TRENT, TRENT'S COUSIN, AND TRENT" is true. P2 now has the **DEFINITELY NOT TNT crate** its sign warns about (decoration; it pays off at 6-B). Both are view-only props, so no solution or replay changed.
- **Fine Print fix (user playtest):** Otto couldn't read the clauses from where players stand, the door waited on the chalk even with all four plates ticked, and nothing said to chalk the rules. Now reading measures to the clause's whole line of text and needs no Show Formulas toggle; the door's condition is just the signing; plate ticks appear only when it's signed; the invisible-ink clause says so and shimmers, and chalking it is optional.
- **Spotters pitch (user playtest):** the user wanted Uruk's MLM Pitch, not a Chalk Bullet, to deal with the loft spotter, and Felyna to explain why her fire and gas fail. B and C now wear safety gear (chalk and a nose clip). After about 1¼ s of pitch, an unspotted B signs up and sits with the brochure (asleep to the sim; noise wakes him like any sleeper). The solution swaps Uruk's chalk for the pitch, and the replay was re-recorded. Speech bubbles everywhere now stay below the hero cards, and they sit side by side when there's no room to stack.
- **Squeak hat and pitch (user playtest):** Uruk's Chalk Bullet now visibly bounces off Squeak's top hat (a *tink*), and Uruk says "It bounced off his hat! Need something stronger." on the first hit and on every fourth after that. Uruk's MLM Pitch reaches Squeak from anywhere on the gallery. Squeak turns it down ("A pyramid? Darling, I RUN a circus."), and Uruk answers "...is that a no on the triangle?". Neither has any mechanical effect, so the solution is unchanged. The replay was re-recorded only because the state hash changed.


### Completing the campaign

- Rooms 22–36 store their puzzle state in `World::challenge`. The goal latches, so the party can regroup after solving it. Return hatches use Down + Jump. DOD's clock loops if it expires.
- Silver comes from four distinct clears in the host's slot. Skipping or watching a Silver room leaves that card unearned. The finale checks the slot on entry, and the trade consumes the room's four cards. This keeps practice and replays independent of the save.
- Each new room has a walkthrough, a recorded replay and a test replaying the inputs four more times, each time with a different hero absent. The finale also runs with a host and three guests on a simulated network.
