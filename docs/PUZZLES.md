# Golds Gains: No Whey Out: Puzzle Bible (Stage 4 draft)

This is the room-by-room plan for the whole game: 27 puzzle rooms and 9 bosses or set pieces, from the lobby to MIL. Each entry gives the "aha," the setup, the one intended solution, each hero's job, what stops the shortcuts, and how every mistake can be undone without restarting the room.

> **Status:** v3, **approved with changes** and reconciled with prototype revision 5. Rooms marked **BUILT** already exist in the prototype.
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
> - **Only rat bites and dummy bonks down a hero.** Arrows and blasts knock heroes off ledges instead.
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
   - **Swoll Aura reaches through walls and bars** (radius 4), so a hero downed behind bars can still be revived.
   - **Downed heroes keep their weight.** They still press plates, which is a puzzle tool (P3, 2-3).
   - **If Uruk is downed** (your decision): Andead hauls him (drags him along the floor, which is allowed even before the Meathooks) to any refill that names Uruk, and the smell of protein wakes him. Uruk doesn't get up by himself.
     - If Andead spots an awake enemy mid-haul, he drops Uruk and charges.
     - If Uruk and Andead are both down, a "Rest day? Restart room" prompt appears. Rooms are laid out so this almost never happens.
     - Every room with a hazard that can down a hero has an Uruk refill that Andead can drag him to along the floor from the start spot.
5. **Low dexterity, fully deterministic.** No timing windows. Moving things are slow or can be frozen, and throws show an arc preview.
6. **Everyone starts empty, and refills gate the order.** Each hero holds 1 unit. Where the refills sit, and whom they charge, sets the puzzle's order of operations.
7. **One flavor sign per room.** Hints live in the pause menu (Clippy, three tiers), and F10 watches the solution.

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
| P1 | Check-In | room | 1 | new |
| P2 | DOD's Workshop | room | 1 | **BUILT** |
| P3 | Rest Day | room | 2 | new |
| PB | DOD's Final Exam | boss | 2 | new |
| 1-1 | Always Rerack Your Weights | room | 2 | **BUILT** |
| 1-2 | Mirror, Mirror | room | 2 | **BUILT** (revision 5) |
| 1-3 | Nap Time | room | 2 | new |
| 1-4 | Fastball Special | room | 3 | **BUILT** |
| 1-5 | Salmonleena | room | 3 | new |
| 1-B1 | Trent's Totally Legit Meet | boss (logic) | 3 | new |
| 1-B2 | Logan the Broserker | boss | 3 | new |
| 2-1 | Lights Out | room | 3 | new |
| 2-2 | Pre-Workout | room | 3 | new |
| 2-3 | Fine Print | room | 4 | new |
| 2-4 | The Swarm | room | 3 | new |
| 2-B | Brody the Necrotrainer | boss | 4 | new |
| 3-1 | Grease Monkey | room | 3 | new |
| 3-2 | Spotters | room | 4 | new |
| 3-3 | Seesaw Session | room | 4 | new |
| 3-B | Ringmaster Squeak | boss | 4 | new |
| 4-1 | Bouldering | room | 3 | new |
| 4-2 | Treadmillipede | room | 4 | new |
| 4-3 | Web Design | room | 5 | new |
| 4-4 | All Liars | room (riddle) | 4 | new |
| 4-B | Hydra-Shawn | boss | 5 | new |
| 5-1 | Step Class | room | 4 | new |
| 5-2 | Hot Yoga | room | 4 | new |
| 5-3 | Couch Potato | room | 4 | new |
| 5-S | Matchmaking | set piece | 4 | new |
| 5-B | Rybak's Kitchen | boss | 5 | new |
| 6-1 | Keycard | room | 4 | new |
| 6-2 | Quasit Quota | room | 5 | new |
| 6-3 | Statue Garden | room (riddle) | 4 | new |
| 6-4 | Panic Button | room | 5 | new |
| 6-B | DOD | boss | 5 | new |
| F | MIL | finale | 5 | new |

That's about 36 entries at roughly 8–10 minutes each, so a first playthrough runs about **5–6 hours**.

---

## 4. Prologue: Lobby & DOD's Workshop

### P1 · Check-In ★1 (new)
*Teaches swapping heroes, refills, and that each hero has a job nobody else can do.*
- **Setup:** the Golds Gains lobby, which has four obstacles in a row:
  - Flo's front desk, with the buzzer behind bars;
  - a security shutter;
  - a floor gap, with a forklift holding a pallet of Uplink starter kits above it on a **heavy lever**;
  - a jammed revolving door, then a tall step up into the Members' Lounge.
- **Solution:**
  1. Felyna and Otto touch the **Gassy Cola** by the door, and Andead eats the **Turkey Leg**.
  2. Otto sends **Clippy** through the bars to press the buzzer, and the shutter lifts.
  3. **Andead SMASHes** the heavy lever. The forklift drops the pallet into the gap, where it becomes a bridge.
  4. **Felyna belches** the revolving door, which spins it open.
  5. **Uruk jumps** the 4-tile step into the lounge and kicks down a rope ladder for the others.
- **Roles:**
  - Otto: Clippy through the bars.
  - Andead: SMASHes the heavy lever.
  - Felyna: Belch.
  - Uruk: the high jump.
- **Shortcut blockers:** bars stop Jimothy, only SMASH moves a heavy lever, nobody else can jump 4 tiles, and the door only turns in a gust.
- **If it goes wrong:** there are no hazards in this room.
- **Sign:** "WELCOME TO GOLDS GAINS. MEMBERSHIP IS FOREVER. (SEE CLAUSE 9.)"
- **Wall:** "CLIMB OR DIE" is scrawled in dripping blood above the start. It's painted background art (`bg.climb_or_die`), not a sign.

### P2 · DOD's Workshop ★1 (BUILT)
*Teaches that Fartflame comes out the back, SMASH, stiff levers, the super-jump, and shared refills.*
- The prototype room as it is: Felyna burns the web facing away from it, Andead smashes the cracked wall, Clippy goes through the bars, and Uruk super-jumps off Andead to the stiff shelf lever. All four heroes are already required.
- **Change:** none.

### P3 · Rest Day ★2 (new)
*Teaches that downed heroes stay down, that they still weigh on plates, that Swoll Aura revives them, and that the panther is light.*
- **Setup:**
  - The exit door stays open only while plate P carries at least 140 lb.
  - P sits in a sparring cubby inside the door frame. It has cat flaps on both sides, a locked latch behind bars, and DOD's spring-loaded **sparring dummy**, which bonks anyone standing on P.
  - The only **Protein Station** is past the door, on a high shelf.
  - There's a **Wall Outlet** at the start.
- **Solution:**
  1. Otto charges at the outlet, and Clippy flips the cubby latch through the bars.
  2. Panther Felyna (95 lb) slips through the cat flap but is too light for P.
  3. She shifts back to elf (140 lb). *Toot.* The dummy bonks her and she's **downed**, but she's still 140 lb, so the door opens.
  4. Andead braces under the shelf beyond the door, and Uruk super-jumps up to the Protein Station.
  5. Back beside the cubby, Uruk's **Swoll Aura** revives Felyna through the wall.
  6. She shifts to panther and leaves through the far cat flap.
- **Roles:**
  - Felyna: panther to get in, elf to weigh enough.
  - Otto: Clippy on the latch.
  - Andead: Back Day.
  - Uruk: the super-jump and the revive.
- **Shortcut blockers:**
  - Only the panther fits a cat flap.
  - Jimothy (10 lb) is too light.
  - Uruk can't reach the Swoll without the brace.
- **If it goes wrong:** a hero downed on P stays there safely until Uruk walks back to the station, which never runs out. There's no restart and no soft-lock.
- **Sign:** "DOD SAYS: REST DAYS ARE PART OF THE PROGRAM."

### PB · DOD's Final Exam ★2 (boss, new)
*The Prologue exam: three "questions," each one a training dummy wearing a number. It rewards Chalk Bullet, Sleeping Gas and Protect Sheet, dispensed by the vending machine with DOD's voucher.*
- **Q1, "Gravity":** dummy #1 hangs by a rope over a plate.
  - Uruk throws elf Felyna onto the rope-anchor ledge.
  - She turns her back to the rope and uses Fartflame, and the dummy drops onto the plate.
- **Q2, "Leverage":** dummy #2 sits behind bars on a tilted rack.
  - Clippy pulls the pin and it slides into the answer slot.
- **Q3, "Self-control":** dummy #3 wears a **rat costume**, so it counts as an awake enemy, and a curtain hides it on the far side of an open trapdoor.
  - Uruk pulls the stiff trapdoor lever *first*, which closes the trapdoor.
  - Otto's Slicer then cuts the curtain rope.
  - Andead sees the "rat," charges across the closed trapdoor and flattens dummy #3.
- **Roles:**
  - Uruk: the throw and the stiff lever.
  - Felyna: Fartflame.
  - Otto: Clippy and Slicer.
  - Andead: the charge.
- **If it goes wrong:** if the curtain is cut with the trapdoor open, Andead charges into the pit, which returns him to the start unharmed. The curtain falls back down once he's out of the pit, so close the trapdoor and cut it again. There's no restart.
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

### 1-3 · Nap Time ★2 (new)
*Teaches Sleeping Gas, sleepers as platforms, and that noise wakes them.*
- **Setup:**
  - Three Bro Rats (Chad, Todd, Blake) pace the middle tier. Their front plates block darts and chalk.
  - The exit ledge is 3 "rat heights" up.
  - Andead is on the floor tier, so he can't see the rats.
  - The **Bowl of Beans** is on the floor tier, and the **Wall Outlet** is across the rats' patrol.
- **Solution:**
  1. Felyna eats the beans *now*. Eating makes her belch, but the rats are awake anyway.
  2. Uruk carries elf Felyna up to the middle tier.
  3. She faces away from the rats' path and leaves a Sleeping Gas cloud behind her. The rats walk into it and fall asleep.
  4. Otto can now cross (he only flees awake enemies), charges at the outlet, and sends Clippy through the bars to unbolt the ladder at the exit.
  5. Uruk stacks the sleeping rats into a stair.
  6. Andead's **Back Day** makes the bottom step.
  7. Everyone climbs. Uruk goes last and lowers the unbolted ladder for Andead.
- **Roles:**
  - Felyna: the gas, and keeping quiet.
  - Uruk: carrying and stacking.
  - Andead: the bottom step.
  - Otto: Clippy unbolts the ladder.
- **The trap:** panther Felyna climbing the stair and then shifting back to elf **toots** and wakes the stair. Elf form only.
- **Shortcut blockers:**
  - Plated rats ignore Slicer and chalk.
  - Rats on the middle tier never trigger Andead's charge.
  - The stair is one step short without Andead.
- **If it goes wrong:** woken rats can be gassed again, because the beans never run out. A downed hero gets revived by Uruk at the **Proffee** by the door.
- **Sign:** "QUIET HOURS: 5 A.M. TO 5 A.M."

### 1-4 · Fastball Special ★3 (BUILT)
- **Solution:**
  1. Uruk, carrying Jimothy, super-jumps off Andead's Back Day.
  2. At the top of the jump he throws Jimothy, who is covered by Otto's Protect Sheet.
  3. The sheet soaks the archer's arrow. Jimothy goes through the mousehole and pulls the bridge lever himself.
- **Alternate (equally complex):** a sheeted elf Felyna is thrown the same way, then summons Jimothy on the ledge for the mousehole.
- **If it goes wrong:** an unsheeted hit shoves the hero (or Jimothy) into the chasm, which sends a hero back to the start and Jimothy back to Felyna.
- **Change:** none. Revision 5 built it this way.

### 1-5 · Salmonleena ★3 (new; rewards Freeze Panes)
*Teaches friendly NPCs that follow rules. Salmonela and Leena are two globolds who want to fuse.*
- **Rules:**
  - **Salmonela** follows **Jimothy** within 4 tiles. Trash pandas are her spirit animal.
  - **Leena** backs away from Andead, one tile per step he takes toward her.
  - They fuse when both stand on the **Hug Pad** at the end of a 1-tile-high crawlway.
- **Setup:**
  - Leena sits on a high shelf.
  - The crawlway gate is behind a grate.
  - Only Jimothy fits the crawlway.
- **Solution:**
  1. Otto charges, and Clippy opens the crawlway gate through the grate.
  2. Uruk pulls the stiff lever that lowers Leena's shelf to the floor.
  3. Andead walks toward Leena from the far side, which drives her into the crawlway mouth and onto the pad.
  4. Felyna sends Jimothy in, and Salmonela follows him onto the pad.
  5. *Fusion!* **Salmonleena** (a hobglobold) gives Otto the *Freeze Panes* scroll ("I LOVE a frozen header row").
- **Roles:**
  - Otto: Clippy on the gate.
  - Uruk: the stiff lever.
  - Andead: scares Leena into place.
  - Felyna: Jimothy leads Salmonela.
- **Shortcut blockers:**
  - Pulling the lever with Andead nearby scares Leena off the wrong end of the shelf.
  - The panther doesn't fit the crawlway.
- **If it goes wrong:** a globold who falls into the pit returns to her spawn. There's no restart.
- **Sign:** "NO HUGGING ON THE GYM FLOOR. (GLOBOLDS EXEMPT.)"

### 1-B1 · Trent's Totally Legit Meet ★3 (boss: a peaceful weight-logic puzzle; rewards MLM Pitch)
*Trent judges a "competition." All three podiums must read their exact target weights at the same time, and then the bell must ring.*
- **Targets:** **Gold 345, Silver 270, Bronze 150.**
- **Pieces:** one 25 lb plate. Show Formulas reveals the targets and every hero's weight.
- **The only answer:**
  - Gold = **Andead + the 25 lb plate**.
  - Silver = **Uruk + Jimothy** (10 lb).
  - Bronze = **Otto**.
  - **Felyna channels Jimothy off the podiums.**
- **The bell:** it hangs in the judges' booth behind bars. Clippy rings it, using the outlet by the booth.
- **Uniqueness:**
  - I checked every hero, form, Jimothy and plate on every podium or off it, and exactly **1** assignment works.
  - A 10 lb plate would have allowed a second answer, so this room uses a 25.
  - The build will include an exhaustive search test.
- **Trent is peaceful**, so Andead doesn't charge him (true to the campaign).
- **If it goes wrong:** nothing; just step off and try again.
- **Sign:** "WORLD'S MOST LEGIT MEET. JUDGES: TRENT, TRENT'S COUSIN, AND TRENT."

### 1-B2 · Logan the Broserker ★3 (boss; rewards Logan's Meathooks)
*Logan is chained in the middle of the squat cage and hurls 45 lb plates in slow, telegraphed arcs at the nearest hero.*
- **Phase 1, Freeze the plate:**
  - Otto (at the Proffee) freezes a hurled plate mid-air.
  - It becomes a step, and Uruk climbs from it to the gallery.
- **Phase 2, the mirror cart:**
  - Uruk on the gallery pulls a stiff lever that rolls a gym mirror in front of Logan.
  - Logan hurls plates at his reflection, and they bounce onto a counterweight lift that needs **180 lb** (four 45s).
  - The lift raises the cage key.
  - **Only Andead's charge breaks mirrors**, so Andead has to be kept out of Logan's line of sight. Uruk commands him to HEEL behind the rack.
- **Phase 3, Unchained:** Logan snaps his chain and charges at the nearest hero.
  1. **Uruk** stands still and gives his first **MLM Pitch**. Logan stops to listen, stunned.
  2. **Felyna** (at the beans) leaves Sleeping Gas behind her, and Logan nods off.
  3. **Andead** is released from HEEL. Logan is asleep and doesn't trigger his charge, so Andead walks over and SMASHes the cage lock (turkey leg).
- **Roles:**
  - Otto: Freeze Panes.
  - Uruk: the climb, the mirror lever, HEEL and the Pitch.
  - Andead: SMASH.
  - Felyna: Sleeping Gas.
- **If it goes wrong:**
  - A plate hit near the cage downs a hero where Uruk can revive them.
  - A plate hit on the gallery edge **shoves** the hero into the pit, back to the start.
  - A shattered mirror re-rolls from its alcove when the lever is pulled again.
- **Reward:** Logan, now napping and redeemed, lets Andead keep his two **meathooks**.
- **Sign:** "DO NOT FEED THE BROSERKER."

---

## 6. Zone 2: Locker Room & Office

*New: Sweet Pete (Lost & Found) and the Staff of the Necrotrainer (Brody). New enemy: **skeleton rats**. They have no lungs, so Sleeping Gas does nothing to them. When knocked out they collapse into a bone pile, and noise reassembles them.*

### 2-1 · Lights Out ★3 (new)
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

### 2-2 · Pre-Workout ★3 (new)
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

### 2-3 · Fine Print ★4 (new)
*Teaches chalk revealing invisible ink, and a clause-logic puzzle.*
- **Setup:**
  - Brody's waiver must be "signed" by all four heroes standing on four signature plates at once.
  - Plates are in hard places: a high ledge, a vent nook, behind a cat flap, and the floor.
  - The clauses are only readable through **Show Formulas**.
  - Clause 4 is in **invisible ink**, which Uruk's **Chalk Bullet** reveals (1 Swoll).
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

### 2-4 · The Swarm ★3 (new)
*The DM's least favorite fight, turned into a one-combo room.*
- **Setup:**
  - Fifty 1-HP rats pour out of a drain when anyone crosses the middle of the room. They move as one slow mass toward the nearest hero.
  - The exit is 6 tiles up a smooth shower wall.
- **Solution:**
  1. Felyna (at the beans) leaves Sleeping Gas in the center stall.
  2. **Otto is the bait.** He crosses the middle, the swarm appears, and he flees toward the allies on the far side, straight past the stall. The swarm follows into the cloud and falls asleep in a heap that makes a **ramp**.
  3. **Uruk** commands Andead to **HEEL** behind the lockers beforehand. Otherwise Andead charges the swarm and scatters it before it reaches the cloud.
  4. Andead climbs the heap and braces with **Back Day** on top. Uruk super-jumps to the stiff chain lever, and a ladder drops.
- **Roles:**
  - Felyna: the gas.
  - Otto: the bait.
  - Uruk: HEEL and the super-jump.
  - Andead: Back Day on the heap.
- **The trap:** any toot or belch wakes the ramp.
- **If it goes wrong:** the swarm drains back down when nobody is in the middle, so set up and lure it again. A downed hero gets revived at the Proffee.
- **Sign:** "PLEASE DO NOT FEED THE RATS. THERE ARE ENOUGH RATS."

### 2-B · Brody the Necrotrainer ★4 (boss; rewards the Staff and Silver #1)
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

---

## 7. Zone 3: The Boxing Ring

*New: PowerPoint Slide (vending machine) and Super Clippy (Squeak).*

### 3-1 · Grease Monkey ★3 (new)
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

### 3-2 · Spotters ★4 (new)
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
    - B is on a high perch out of Otto's sight, so it takes Uruk's **Chalk Bullet**.
    - C is on a ledge, where Felyna's **Belch** knocks it into the pit and back to its spawn, asleep.
- **Solution:** knock them out in dependency order, A then B then C. Then **Andead charges** T-Bone, who is no longer spotted.
- **Roles:**
  - Otto: reads the graph and Slicers A.
  - Uruk: chalks B.
  - Felyna: belches C.
  - Andead: takes out T-Bone.
- **If it goes wrong:** any noise wakes the spotters, and their beams come back, so knock them out again (all the refills are close). It's never a restart.
- **Sign:** "NO SPOT, NO GLORY."

### 3-3 · Seesaw Session ★4 (new)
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

### 3-B · Ringmaster Squeak ★4 (boss; rewards Super Clippy)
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

---

## 8. Zone 4: Climbing Wall & Cardio

*New: the Belt of Hydra Ron, which lets Uruk lift and throw Andead.*

### 4-1 · Bouldering ★3 (new)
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

### 4-2 · Treadmillipede ★4 (new)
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

### 4-3 · Web Design ★5 (new)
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
- **If it goes wrong:** a burned bridge is regrown by the spiders when nobody is on it, after a reset of that web section only. Felyna refills at the beans by the entrance.
- **Sign:** "WEB DESIGN BY MOTHER. 5 STARS. NO NOTES."

### 4-4 · All Liars ★4 (riddle room, new)
*The Bisnakeles campaign riddle.*
- **Setup:**
  - Three doors, each with a bisnakeles that speaks only to one hero:
    - A speaks to Otto, in spreadsheet speak.
    - B speaks to Felyna, in hisses she understands.
    - C speaks to Andead, in pictogram speech bubbles.
  - Each listening spot needs a teammate's help to reach.
  - The doors are stiff.
- **The logic:** the statements are written so that **exactly one consistent world exists, and in it all three lie**, which points to a single safe door. The build's solver test proves this.
- **Roles:** Otto, Felyna and Andead each hear one clue. Uruk carries the heroes to the listening spots and opens the chosen door.
- **If it goes wrong:** a wrong door drops whoever opened it into a rat pit for a short scuffle, and a ladder leads back. It's never a restart.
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
  4. Uruk commands "SMASH!" and Andead charges along the line.
  5. Felyna (as an elf; she shifted earlier, away from the stumps) turns her back on the stumps and burns the whole row at once.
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

### 5-1 · Step Class ★4 (new)
*Barbarella's jazzercise class: hopping dumbbells, a Sokoban-style puzzle.*
- **Rules:**
  - Four animated dumbbells, each color-coded to one hero.
  - When **that hero jumps**, their dumbbell hops one tile in the direction the hero is facing.
  - Four plates need four dumbbells.
- **Solution:** a single move sequence. Every hero's jumps steer their own dumbbell, so everyone is essential.
- **If it goes wrong:** Barbarella's **"From the top!" cowbell** puts the dumbbells back where they started. This isn't a room restart: heroes and refills stay put. The soft-lock test counts it as recovery.
- **Sign:** "AND FIVE, SIX, SEVEN, EIGHT, AND SQUAT!"

### 5-2 · Hot Yoga ★4 (new; Silver #2)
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

### 5-3 · Couch Potato ★4 (new)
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

### 6-1 · Keycard ★4 (new; teaches Telefart)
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
  6. Felyna swipes, and the exit opens. She climbs down the catwalk's drop ladder.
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

### 6-2 · Quasit Quota ★5 (new)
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

### 6-3 · Statue Garden ★4 (riddle room, new)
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

### 6-4 · Panic Button ★5 (new)
*Nobody press it. Then press it.*
- **Rule:** the emergency exit only opens during an alarm, and the alarm is noise that wakes everything.
- **Setup:** the big red button sits in the sealed manager's booth, which can only be reached through a vent. It needs a firm press, and raccoons can't press it.
- **Prepare first:**
  - Otto greases the path.
  - Bone Jovi stands on the door plate.
  - Jimothy waits in the booth.
  - Uruk commands Andead to HEEL in line with the glass.
- **Then:**
  1. Felyna **Telefarts** into the booth and presses the button.
  2. The rats wake, Andead charges, and he slides along the grease straight through the glass.
  3. The exit and the booth's hatch open.
- **Roles:**
  - Otto: grease and the Staff.
  - Felyna: Jimothy, Telefart and the press.
  - Uruk: Command.
  - Andead: the charge.
- **The trap:** doing it in the wrong order. Any early noise, including the Telefart itself, wakes the rats before the path is greased.
- **If it goes wrong:** the alarm resets once everyone is clear.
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

## 12. New mechanics the build needs

| Mechanic | First room | Notes |
|---|---|---|
| Downed heroes keep their weight; the aura works through walls | P3 | core rule |
| Cat flaps and passage types | P3 | the passage table above |
| Friendly NPC follow and avoid rules | 1-5 | Salmonela, Leena, ogres |
| Supplement dispenser, fountain, jump counter | 2-2 | an existing GDD flaw |
| Darkness, glow and salt | 2-1 | Pete |
| Skeleton rats and bone piles | 2-1 | immune to gas |
| Invisible ink and chalk reveal | 2-3 | |
| The swarm as one mass | 2-4 | |
| Grease (PowerPoint Slide) | 3-1 | a charge slides *through* its target |
| Spotter beams | 3-2 | Show Formulas draws them |
| Seesaw launch | 3-3 | |
| Light-dependent holds, falling boulder, winch | 4-1 | |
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
| Downed Uruk: Andead hauls him to an Uruk refill; "Restart room?" if both are down | P3 | replaces revision 5's "walk it off" |
| Heavy levers (SMASH only) | P1 | built in revision 5 |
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
