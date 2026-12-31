
# canopy

canopy/c1a: how the server works out when a tree must be inspected next
1. (c1) Vitality class 0 or 1 gives 24 months, class 2 gives 12 and class 3 gives 6.
2. (c1) Trees under 15 years old get 36 months unless they are in class 3.
3. (c1) A beech is always due between June and August, so that it is seen in leaf.
4. (c1) A beech's date is only ever moved earlier into that season, never later.

canopy/c2a: what happens when two tablets hold different records of one tree
1. (c2) Both visits are kept and neither record is overwritten.
2. (c2) The current record is the one with the later visit time on the tablet, not the later upload.
3. (c2) If the two differ in vitality class, the worse class applies until the office chooses.

canopy/c2b: how pictures taken in the field are stored and passed on
1. (c2) Photos are shrunk to 2000 pixels on the long side.
2. (c2) Photos of fungus or cracks stay at full size.
3. (c2) A photo is deleted from the tablet only after the server has confirmed its checksum.
4. (c2) Copies sent to the town have the GPS metadata removed.

canopy/c3a: how the town is told about a dangerous tree
1. (c3) A danger over a road, pavement or playground is phoned through by the office within 30 minutes, after which the call task turns red.
2. (c3) A call task can only be closed with the name of the person who answered.
3. (c3) All other danger records go to the town in one mail at 4 pm.
4. (c1) A record marked as immediate danger cannot be saved without a photo.
A. (c1, replaced) Every record marked as immediate danger is mailed to the parks contact right away.

canopy/c3b: how the planner puts jobs together into a crew's day
1. (c3) A visit to a street pulls in the other jobs on that street that are due within 8 weeks.
2. (c3) Jobs in school streets are only pulled in during school holidays.
3. (c3) A crew's day is filled with no more than 6.5 hours of work.

canopy/c3c: planning work that needs a street to be closed
1. (c3) A closure is applied for at least 10 working days ahead, 15 on a bus route.
2. (c3) The crew cannot start the job without entering the permit number.
3. (c3) A task to put up no-parking signs is made 72 hours before and goes to the nearest crew.

canopy/c4a: which people the planner may send to a climbing job
1. (c4) A climbing job needs two certified climbers, one of them able to rescue the other.
2. (c4) A trainee never counts towards the two, however far along.
3. (c4) Certificates and first aid must be valid on the day of the job, not the day of planning.

canopy/c4b: how the weather decides whether a job may go ahead
1. (c4) Platform jobs cannot start with gusts over 45 km/h and rope jobs with gusts over 40 km/h.
2. (c4) A foreman's reading from the handheld meter overrides the forecast.
3. (c2) Ground work is not blocked by wind.
A. (c2, replaced) Climbing jobs cannot start when gusts are over 50 km/h.

canopy/c5a: how trees are labelled so that crews find the right one
1. (c1) A tree's number is a street code and a running number counted from the town hall end.
2. (c1) The number of a felled tree is never given to another tree.
3. (c5) A tree planted between two others gets the lower neighbour's number with a letter, such as LIN-014A.
A. (c1, replaced) A newly planted tree gets the next free running number of its street.

canopy/c5b: handling work on a tree that carries an infection or pest
1. (c5) With a notifiable disease or pest nothing is chipped on site and the cuttings go covered to the incineration yard.
2. (c5) The next job does not open until the crew has ticked that the saws were disinfected.
3. (c5) Jobs on diseased trees are put at the end of the crew's day.

canopy/c6a: the permission needed before a tree is cut down
1. (c5) Only office staff can mark a felling as approved, and must enter the reference from the town's letter.
2. (c6) In an emergency a tree may be felled when the foreman and one other person confirm on site.
3. (c6) After an emergency felling the town gets the papers within 2 working days.
4. (c6) An approval lapses if the tree is not felled within 12 months.

canopy/c6b: how the thickness of a trunk is measured and recorded
1. (c6) Girth is measured at 1 m height, not 1.3 m.
2. (c6) On a slope it is measured from the uphill side.
3. (c6) A trunk that forks below 1 m has every stem recorded separately.
4. (c6) A value smaller than the previous one has to be confirmed.

Notes from c1:
#1 The next inspection date is the last visit's date plus 24 months for vitality class 0 or 1, 12 months for class 2, and 6 months for class 3.
#2 Trees under 15 years old always get a 36-month inspection interval, except vitality class 3, which stays at 6 months.
#3 Plane and oak trees are fine with an inspection due date between May and September.
#4 Beech trees have to be inspected in leaf, so a beech due date outside the leaf season has to be moved.
#5 A beech whose due date falls outside the leaf season is moved back into the previous June to August and never pushed later, because the town is liable if an inspection is late.
#7 A record ticked as 'immediate danger' is uploaded at once, separately from the normal evening sync, so the office sees it without waiting.
#8 A record ticked as 'immediate danger' must carry its GPS point and at least one photo, and the form does not save it without a photo.
#9 Trees on the Lindgate avenue are given field numbers made of the street code plus a running number, such as LIN-014, counted along the street from the town hall end.

Notes from c2:
#37 When two offline visits to the same tree conflict, both visits are kept, and the one with the later visit time recorded on the tablet, not the upload time, counts as current.
#38 When two visits to the same tree disagree on vitality class, the worse class is used and the tree is flagged for the office until the office picks the class.
#39 Tablet photos are scaled to 2000 px on the long side, except defect photos tagged fungus or crack, which stay full size because the expert zooms in on them.
#40 A photo's local copy on the tablet is deleted only after the server has confirmed a matching checksum, because some photos were lost in March.
#41 Copies of photos exported to the town have their GPS metadata stripped, because residents' windows are visible in the images, while the stored originals keep the metadata.
#43 The wind block applies only to rope and platform jobs; ground work is not affected.

Notes from c3:
#57 A tree limb over a road, pavement or playground requires a phone call to the town's parks contact, not only a mail.
#58 The office must call the parks contact within 30 minutes of a call task being created, the task turns red after that, and it can only be closed with the name of the person who answered.
#59 Danger records ticked as 'immediate danger' that do not need a phone call are collected into a single mail to the parks contact at 16:00. Until 2026-08-16: a mail to the town's parks contact sent right away for each ticked record.
#60 School streets are bundled into a visit only when the planned day falls in a school holiday.
#61 A crew's day sheet is capped at 6.5 hours of estimated work, because the rest of the day is travel and chipping.
#62 The project runs on Python 3.12, as stated in the project file.
#63 The town needs a street closure application 10 working days ahead, and 15 days ahead on bus routes, so a job needing a closure cannot be scheduled sooner than that.
#64 The app will not let a crew start a job that needs a street closure until the permit number has been typed in.
#65 No parking signs for a job go up 72 hours before the job, and a sign task is created 72 hours ahead and given to the crew working closest to that place that day.
#66 The app and the server are at version 2.4.

Notes from c4:
#77 Every climbing job needs two certified climbers, one working up the tree and one able to rescue, and a trainee does not count toward either role even if nearly finished.
#78 First aid on a climbing job must be valid on the day of the job, not on the day the job is planned.
#79 The wind limit for platform jobs is 45 km/h, as the hire firm specifies, not 50 km/h. Until 2026-08-21: climbing jobs blocked when forecast gusts exceed 50 km/h.
#80 The wind limit for rope jobs is 40 km/h, the level the team had already been stopping work at.
#81 A wind reading the foreman enters from the handheld meter overrides the forecast for that job, because the forecast proved far off on a recent Friday.
#82 The server log on the test box is followed with journalctl -u canopy -f.

Notes from c5:
#135 A tree planted between two existing trees on the Lindgate avenue gets the lower neighbour's street number with a letter suffix, such as LIN-014A, instead of the next free number for the street. Until 2026-09-08: a replanted tree gets the next free number for that street.
#136 The tree's field number is printed in big type on the crew day sheet, as the first column at 16 pt, so crews can find the trees.
#137 A Compose preview went blank after an update because of a stale build cache, and a clean rebuild brought it back.
#138 For trees with a notifiable disease or pest, nothing is chipped on site; the material goes covered to the incineration yard.
#139 Crews must disinfect their saws before the next tree, and the next job stays locked until the disinfection box is ticked.
#140 Trees with disease are ordered last in a crew's day.
#141 make lint runs ruff, ktlint and eslint.
#142 The town requires approval before any felling, so a felling job stays in 'waiting for town' until an office user marks it approved with the reference from the town's letter.

Notes from c6:
#205 An emergency felling skips the town's approval when the foreman and one other person both confirm it on site, and the papers go to the town within 2 working days.
#206 A felling approval from the town lapses if the tree has not been felled within 12 months, and then it must be asked for again.
#207 The office wants dates shown as 3 Nov 2026 rather than 2026-11-03.
#208 The town's tree ordinance measures girth at 1 m, not 1.3 m.
#209 On a slope, girth is measured from the uphill side of the tree.
#210 A tree that forks below 1 m has every stem recorded separately, each with its own girth.
#211 A new girth value smaller than the previous one must be confirmed before it is saved.

# decibel

decibel/c1a: how a terminal decides that a noise event has happened
1. (c1) An event needs a level 10 dB above the terminal's own background, taken as the L95 of the last 15 minutes.
2. (c1) Anything above the threshold for less than 8 seconds is thrown away.
3. (c1) A dip below the threshold of less than 6 seconds does not split an event.
4. (c1) Merging never goes past 120 seconds in total; a longer one is flagged as stuck.

decibel/c1b: how a noise event is linked to the aircraft that caused it
1. (c1) A flight qualifies only if its slant distance to the terminal is at most 2.5 km.
2. (c1) The closest approach must lie within 30 seconds of the event's loudest second.
3. (c1) If two flights qualify, the event is left unassigned and marked ambiguous.

decibel/c2a: what follows from a terminal's automatic self-check of its microphone
1. (c2) The check runs at 03:30, when there are no flights.
2. (c2) A terminal more than 0.7 dB from its last lab value is suspect.
3. (c2) The suspect mark reaches back to the last check that passed.
4. (c2) The software never corrects levels by the offset; a technician decides.

decibel/c2b: how the flights of the night are counted for the council
1. (c2) Night runs from 23:00 to 06:00 by actual runway time.
2. (c2) A night movement is filed under the date on which the night began.
3. (c2) Medical and police flights have their own column and are not counted against the cap.

decibel/c3a: which measurements are set aside because of the weather
1. (c3) A gust over 10 m/s in the 10 minute window flags the event.
2. (c3) A 10 minute mean wind over 7 m/s flags the event.
3. (c3) Rain at the mast flags events while it falls and for 20 minutes afterwards.
4. (c1) Measurements set aside for weather are flagged and kept, never deleted.
A. (c1, replaced) An event is excluded when the mean wind is over 5 m/s.

decibel/c3b: what a terminal does with its data when the connection is gone
1. (c3) A terminal keeps 45 days of unsent data on its card.
2. (c3) When the card fills up, audio is dropped first and level data never.
3. (c3) After reconnecting, live data is sent first and the backlog afterwards, oldest first.

decibel/c4a: what the public may see of flights on the web map
1. (c4) The public map runs 30 minutes behind.
2. (c4) State and military flights are not shown on the map.
3. (c4) Noise events of state and military flights stay on the terminal graphs without callsign or type.
4. (c4) For private aircraft the type is shown and never the registration.

decibel/c4b: how repeated complaints from residents are gathered and answered
1. (c4) Complaints from the same address about the same flight form one case.
2. (c4) Only complaints that match no flight are grouped by time, within 15 minutes.
3. (c2) Every single complaint is kept, and the annual report counts them raw.
4. (c4) An address gets at most one automatic acknowledgement a day.
A. (c2, replaced) Complaints from the same address within 30 minutes of each other form one case.
B. (c2, replaced) Each case gets one automatic reply when it is received.

decibel/c5a: how engine tests on the ground are recorded and treated
1. (c5) Events on terminals 11 and 12 between an entry's start and stop are labelled run-up.
2. (c5) Run-ups are left out of the flight averages and get their own line in the report.
3. (c5) A run after 22:00 without a clearance number is still saved, but flagged red.

decibel/c5b: how average noise levels appear in the published periodic reports
1. (c3) Averages are taken over measured time only.
2. (c3) A month with less than 75 percent valid time shows insufficient data instead of a figure.
3. (c5) A second figure without runway works periods is printed after the official one.
4. (c5) A published month is never changed; late data makes a new revision with a change note.

decibel/c6a: what happens to the history when a terminal is relocated
1. (c6) A move of more than 20 metres creates a new site with a letter suffix, and old data stays with the old one.
2. (c6) The yearly trend never joins the old and new site into one line.
3. (c6) A new site is hidden from the public for its first 14 days.

decibel/c6b: how sound recordings of events are made, kept and listened to
1. (c4) A clip of 20 seconds around the peak is made only for events over 75 dB LAmax.
2. (c4) Clips are low-pass filtered at 1 kHz before storing so speech cannot be made out.
3. (c6) A clip is deleted after 7 days unless a complaint or investigation is linked, which holds it until the case closes.
4. (c6) Every playback is logged with who and when.
A. (c4, replaced) Clips are kept 14 days and then deleted.

Notes from c1:
#44 The detector opens an event when a terminal's level is 10 db above that terminal's own background, which is the L95 of the last 15 minutes.
#45 Events shorter than 8 seconds above the threshold are dropped because they are doors or trucks.
#46 Each terminal's sample rate comes from its hello message, which the loader reads, and it is not hardcoded.
#47 A dip below the threshold lasting less than 6 s is merged into the same event.
#48 Merged events are never allowed to exceed 120 s in total; anything longer is flagged stuck because something is sitting there.
#49 Flights are matched to events by slant distance from the radar track's closest point to the terminal, with a maximum of 2.5 km.
#50 A flight matches an event only if its closest approach is within 30 s of the event's loudest second.
#51 When two flights both qualify for an event, the event is left unassigned and marked ambiguous, because the lawyers hate guesses.
#52 The database column for the terminal is still named nmt_id, while the matcher code uses terminal_id.
#53 The radar feed gives altitude in feet, and the loader converts it to metres on input.
#55 The team never deletes a measurement from the database.
#56 High-wind events stay stored in the database with a weather flag and are only left out of the figures.

Notes from c2:
#67 The nightly charge injection check runs at 03:30, when no flights operate, and a terminal's data is marked suspect when its result differs from the last lab value by more than 0.7 dB.
#68 Suspect marking runs back to the last passing charge injection check, so all data since that check is marked suspect, not only data from the time of failure.
#69 The software must never correct terminal levels by the charge injection offset; a technician decides any correction.
#70 The charge injection offset is only displayed on the terminal's page.
#71 Docker builds were slow (about 6 minutes) because the Go modules were downloaded after the source was copied, so every change invalidated that layer; moving the download step earlier fixed it.
#72 The Docker base image is pinned to a digest, with its tag kept in a comment.
#73 The council's night movement count covers actual runway times from 23:00 to 06:00, and a movement belongs to the date on which its night started.
#74 Medical and police flights are counted in a separate column and do not count against the night movement cap.

Notes from c3:
#102 A 10 minute mean hides gusts, so the Saturday 2026-08-22 afternoon with a mean around 4 m/s and gusts to 13 m/s was not flagged.
#103 An event is flagged when its 10 minute window has a gust over 10 m/s or a mean over 7 m/s at the airport mast, because a 5 m/s mean limit is too strict at the coast. Until 2026-08-27: events with a 10 minute mean wind above 5 m/s were left out.
#104 Rain at the mast flags events while it falls and for 20 minutes afterwards, because the foam windscreens stay wet.
#105 The terminal agent keeps unsent data on the card for 45 days, because terminal 9 lost everything during a two day modem outage, and when the card fills it drops audio before any level data.
#106 When a terminal agent reconnects it sends live data first and the backlog after, oldest first, so the wall screen does not freeze on old data.
#107 A go.sum merge conflict was resolved by keeping both sets of lines and running go mod tidy, after which the project resolved and built.
#108 Flashing a test board is done with make flash, with BOARD set to the board's serial device.
#109 The monthly report's Lden average uses measured time only, because missing periods had been averaged in as silence and made terminal 9's March Lden too low.
#110 A monthly report figure is replaced by 'insufficient data' when less than 75% of the month is valid time.
#111 Every monthly report figure is printed with its coverage percentage.
#112 The monthly report PDF uses the full font file, because the embedded font lacked the glyph for an umlaut in a village name.

Notes from c4:
#126 The public map shows all flights 30 minutes behind live radar positions and does not show state or military flights at all.
#127 Noise events from state and military flights still appear on the terminal graphs, but without callsign or aircraft type.
#128 On the public map, private jets must show their aircraft type and never their registration.
#129 The server strips the registration from private aircraft, so the public map page data contains only their type.
#130 A complaint case groups complaints from the same address and the same flight, and only complaints that match no flight are grouped by address within a 15 minute window. Until 2026-09-04: complaints from the same address within 30 minutes formed one case.
#131 Automatic complaint acknowledgements are capped at one per address per day, because one address received 40 of them in a single day. Until 2026-09-04: each complaint case got one automatic reply, sent when the case opened.
#133 The audio clip recording code lives in the terminal agent's audio package, and the server only stores and serves the clip files.
#134 Audio clips are low-pass filtered at 1 kHz on the terminal before storing, so speech cannot be made out, because microphones near homes may catch voices, and unfiltered audio is never written.

Notes from c5:
#264 Engine test runs at the maintenance hangar are logged as run-ups because neighbours complained and there was nothing on file.
#265 Ground run-ups have no radar track, so they show up as unassigned or stuck events.
#266 Ops enters the start and stop of a run-up, and events on terminals 11 and 12 in that window are labelled run-up, not flight.
#267 Run-up energy must not be in the flight averages and is reported on its own line in the report.
#268 A run after 22:00 without a tower clearance number is saved and flagged red, because otherwise ops would not enter it at all.
#269 The run-up date picker must use day-month-year order rather than the American month-first order.
#270 The run-up list should sort newest first.
#271 CI failed because package-lock.json was out of step with package.json, and regenerating the lock file fixed it.
#272 The council's yearly figure jumps because of the closed runway weeks in May, which left some terminals with almost no traffic and lowered their averages; the data itself is valid.
#273 The yearly report keeps the official figure first and prints beside it a second figure that leaves out the works period; the official figure is not removed.
#274 A published monthly report never changes; late backfill goes in as a new revision with a note of what changed.
#275 The revision number of a published report is a suffix in the filename, such as -r2.

Notes from c6:
#317 Terminal 3 is planned to move 300 m east because the school roof is being renovated; the move is not yet done.
#318 A terminal moved more than 20 metres becomes a new site with a letter suffix (3a, 3b and so on), and its old data stays with the old site.
#319 The yearly trend must not join data from different sites of one terminal into one line.
#320 The yearly trend query took 9 seconds because it scanned every one-second sample, and pointing it at the existing hourly table brought it under one second.
#321 A new site stays hidden from the public for its first 14 days, so staff can see its background first.
#322 The audio clip type is called Clip, which is the team's name for it, not AudioBlob.
#323 Unlinked audio clips are deleted after 7 days, because the privacy officer wants 7 rather than 14. Until 2026-12-09: audio clips kept 14 days before deletion.
#324 An audio clip linked to a complaint or investigation is held until that case is closed.
#325 Each playback of an audio clip is written to an access log with the user and the time.
#326 Audio clips cannot be downloaded; the clip endpoint only streams to the in-page player.

# escapement

escapement/c1a: checking a case for leaks before the watch goes back
1. (c1) A water-resistant watch whose back was opened cannot be marked ready without a pressure test.
2. (c1) The test pressure is 80 percent of the rating on the dial.
3. (c1) If the test fails or is waived, the ticket prints 'not water resistant' in bold.

escapement/c2a: what is recorded when a customer hands over a watch
1. (c2) A job cannot be saved without four photos: front, back and both sides.
2. (c2) The customer signs on the tablet under the photos.
3. (c2) The watch is never opened at the counter, so the inside serial number is added later at the bench.

escapement/c2b: keeping track of the lubricants used at the bench
1. (c2) A bottle of oil expires 18 months after it was opened, whatever its type.
2. (c2) An expired bottle cannot be selected.
3. (c2) Each service records which bottle was used, so the watches can be traced.

escapement/c3a: what happens when a repair costs more than was quoted
1. (c3) Work stops only when the cost is over the estimate by both more than 10 percent and more than 25.
2. (c3) The customer's new agreement must be in writing and attached to the job.
3. (c1) The estimate fee of 35 is taken off the bill if the customer goes ahead.
A. (c1, replaced) Any cost more than 10 percent over the estimate stops the job.

escapement/c3b: what becomes of components taken out during a repair
1. (c3) Replaced parts are bagged with the job number and returned to the customer by default.
2. (c3) Parts the supplier takes in exchange are not returned, and the estimate says so beforehand.
3. (c3) Batteries are not returned but recycled.

escapement/c3c: what cover the workshop promises after its work
1. (c3) A full service is guaranteed for 24 months.
2. (c3) A repair is guaranteed for 12 months and only on the parts that were worked on.
3. (c3) A battery change has no guarantee.
4. (c3) Water damage is covered only if the watch passed a pressure test at the workshop.

escapement/c4a: how the timing tool judges a watch after service
1. (c4) The rate is averaged over five positions: dial up, dial down, crown down, crown left and crown up.
2. (c4) Watches made before 1970 pass within 30 seconds a day, newer ones within 10.
3. (c4) Measuring waits until 24 hours after a full wind.
4. (c2) An amplitude under 250 degrees fails the watch even if the rate is good.
A. (c2, replaced) The rate is averaged over three positions: dial up, crown down and crown left.

escapement/c4b: dealing with old dials and hands that give off radiation
1. (c4) A watch flagged for radium is opened only in the fume cabinet.
2. (c4) Only the master watchmaker works on it, never the apprentice.
3. (c4) The old luminous paint is never brushed or renewed, and the customer is told.

escapement/c5a: what is done about finished jobs that nobody comes for
1. (c1) Customers are texted 2 weeks and 2 months after the job is ready.
2. (c5) After 3 months a letter is printed to be sent by post.
3. (c5) After 12 months without an answer to the letter the job goes on a list for the master watchmaker to decide.
4. (c5) The software never sells or discards anything on its own.
A. (c1, replaced) After 6 months a storage charge of 3 a month is made.

escapement/c5b: collecting and returning large clocks from people's homes
1. (c5) Pendulum and weights are taken off and packed separately before the clock is moved.
2. (c5) A longcase clock is always handled by two people.
3. (c5) A visit to check the beat is booked 3 days after the clock is returned.

escapement/c6a: keeping and using old movements as a source of spares
1. (c3) A part taken off a donor movement is struck from that donor's list.
2. (c6) A donor part is reserved for a job when the estimate is accepted, not before.
3. (c6) A reservation lapses after 60 days if the part has not been used.
4. (c6) No part is taken from a complete running donor without the master watchmaker's approval.

escapement/c6b: the order in which the bench takes up work
1. (c6) Guarantee returns come first, then jobs with a date the customer needs, then the oldest.
2. (c6) Battery and strap jobs are done at the counter and stay out of the queue.
3. (c6) No more than 3 movements may be taken apart at once.

Notes from c1:
#20 A watch that came in as water resistant and had its back opened cannot be marked ready without a pressure test entry.
#21 The pressure test target is 80% of the dial rating, not 1.25 times it, because the developer's mum only tests old seals and old cases to that level.
#22 A watch that fails its pressure test, or that the tester will not test (such as vintage watches), must have 'not water resistant' printed in bold on its collection ticket.
#24 The estimate fee is 35, deducted from the final bill if the customer goes ahead with the work.
#25 Customers whose watch is ready but not collected are texted reminders 2 weeks and 2 months after the ready date.

Notes from c2:
#91 The intake form requires four photos of a watch (front, back and both sides) and does not save the job without all four.
#92 At intake the customer signs on the tablet under the four photos.
#93 The serial number inside the back of a watch is entered in a bench field after the watch is opened, so intake does not ask for it.
#94 Watches are never opened at the counter.
#96 Lubricant bottles expire 18 months after their opening date, not the date printed on the box, whatever their type.
#97 Expired lubricant bottles cannot be selected in the bottle picker.
#98 Every service records which lubricant bottle it used, so that if a bottle turns out bad the affected watches can be found.
#100 A watch fails timing after service if its amplitude is under 250, even when its rate passes.
#101 The timing machine can send empty lines, and the parser panicked on them because it assumed every line had fields, so the parser must skip blank lines.

Notes from c3:
#113 A job is put on hold only when parts plus labour exceed the estimate by more than 10% and by more than 25, because a 40 quid strap pin job that went 5 over was locked by the percentage rule alone. Until 2026-08-31: put on hold when parts plus labour pass the estimate by more than 10%.
#114 A job on hold is released only when the customer's written reply by text or mail is attached to the job, not by a phone yes, because a customer once denied saying yes on the phone.
#115 Every replaced part is put in a little bag labelled with the job number and returned to the customer by default.
#116 A replaced part is not returned to the customer when the supplier wants it back as an exchange, which some suppliers ask for with movements, and the estimate must say so beforehand.
#117 Replaced batteries are kept and sent to recycling, and they are not put in the bag.
#118 The bundle lock file lacked the Linux platform, which made CI fail with 'Your bundle only supports platforms arm64-darwin'; adding the Linux platform with bundle lock fixed it.
#119 The guarantee printed on a ticket is 24 months for a full service, 12 months on the touched part for a repair, and none for a battery change.
#120 Water damage voids the guarantee unless the pressure test was done and passed.
#121 The developer's mum buys dead watches for their parts and then forgets what is in them.
#122 Old calibres have no spare parts made for them, so their parts come from donor watches.
#123 Donor watch movements are kept in stock listed by calibre and can be searched by calibre.
#124 When a part is taken off a donor movement, it is struck from that donor's record.
#125 A part taken from a donor movement is recorded with the job number that used it.

Notes from c4:
#180 Watches made before 1970 pass timing after service within ±30 seconds a day, and newer watches within ±10 seconds a day, because a 1950s watch cannot meet the 10 second limit. Until 2026-09-25: within ±10 seconds a day for every watch.
#181 The timing tool averages five positions (dial up, crown down, crown left, dial down, crown up), because three positions missed a watch that ran fast with the crown up.
#182 The timing tool refuses a reading until 24 hours after the recorded full wind, because a freshly wound watch's rate lies.
#183 The timing tool builds on Rust edition 2021, and moving it to edition 2024 is deferred to a quiet day.
#184 A watch with radium paint gets a radium flag at intake, and a flagged job may only be opened in the fume cabinet and only by mum, never by the apprentice.
#185 The old radium paint on a watch is never brushed or relumed; it is left as it is even if flaking, and the customer is told.
#186 The label printer can print a small warning triangle image, which is put on the labels of radium-flagged jobs.

Notes from c5:
#221 About half of the customers' numbers for uncollected-watch texts are landlines, which cannot receive them.
#222 Customers with an uncollected watch get a printed letter by post three months after the ready date, which the app queues for printing.
#223 Reminder texts for uncollected watches go only to mobile numbers.
#224 The storage fee for uncollected watches has been scrapped, because nobody paid it and it kept customers away. Until 2026-10-08: storage fee of 3 per month after six months.
#225 An uncollected watch whose letter is unanswered 12 months after the ready date goes on a review list for mum to decide, and nothing changes its status without her.
#226 The app never sells or disposes of anything itself.
#227 The Rubocop line length limit is 120 characters.
#228 A clock's pendulum and weights are taken off and packed separately before the clock is moved, because a longcase's suspension spring snapped in the van.
#229 A clock pickup cannot be marked collected until its checklist is ticked.
#230 Longcase clocks always need two people.
#231 After a longcase clock is brought back, a visit is booked three days later to check the beat, because it settles.

Notes from c6:
#293 A donor part is reserved for a job when its estimate is accepted, not before, and the reservation lapses after 60 days if the job has not used the part.
#294 A test was flaky because it relied on records coming back in insert order, and adding an explicit order fixed it.
#295 A donor movement that is still complete and running is never stripped without asking mum first, because it might be worth more whole.
#296 New donor records require a movement, because a donor saved without one crashed the donor page.
#297 The job queue always puts guarantee returns first, then jobs with a date the customer needs, like a wedding, then the oldest jobs.
#298 Battery and strap jobs are kept off the bench queue and shown as counter jobs, because they are done while the customer waits.
#299 Mum never has more than 3 movements stripped down at once, so a fourth stripped-down job is blocked until one is reassembled.
#300 The timing tool is at version 0.6.2 (from Cargo.toml)

# platen

platen/c1a: what happens to artwork that arrives without room around the trim
1. (c1) A file without bleed is not refused; 2 mm of bleed is made by mirroring its edges.
2. (c1) If there is text within 4 mm of the edge, the page is scaled up by 2 percent instead of mirrored.
3. (c1) The job ticket says in words what was done to the file, so the counter can tell the customer.

platen/c2a: how a customer's named special colour gets turned into printed ink
1. (c2) Named spot colours are converted using a per-customer table of values matched by eye, not a generic profile.
2. (c2) A job with a spot name that is not in the table is held for a question at the counter and never guessed.
3. (c2) Only the owner can add to or edit the spot colour table.

platen/c3a: how plain black in artwork is treated before it goes to print
1. (c3) Text under 18 pt stays black ink only.
2. (c3) Larger black areas are converted to a rich black of C40 M30 Y30 K100 and no heavier.
3. (c3) Barcodes and QR codes stay black ink only at any size.

platen/c3b: what is done when pictures in a file are too coarse
1. (c3) For A2 and larger, pictures under 100 dpi are flagged.
2. (c3) For sizes below A2, pictures under 200 dpi are flagged.
3. (c3) The job waits until the customer ticks that they have seen the warning.
4. (c3) The counter screen shows the worst picture at real print size.

platen/c4a: how booklets whose page count does not suit the binding are handled
1. (c1) Pages added to reach a multiple of four go before the back cover, not at the end.
2. (c4) The added pages are printed with the heading Notes.
3. (c4) Booklets over 40 pages are glue bound and not saddle stitched.

platen/c4b: putting several small label orders together on one printed sheet
1. (c4) Ganged labels are placed with a 3 mm gap.
2. (c4) No sheet carries orders from more than four customers.
3. (c4) Food labels are never ganged with other orders.

platen/c5a: the order in which waiting work goes through the wide printer
1. (c2) Within a material group, banners that need eyelets are printed last.
2. (c5) A job due within 45 minutes goes first regardless of its material.
3. (c5) After 16:00 there are no roll changes, even for urgent jobs.
A. (c2, replaced) A job due within 2 hours goes first regardless of its material.

platen/c5b: what an order for labels on a reel has to settle
1. (c5) Every roll order must have a winding direction chosen, with no default.
2. (c5) An arrow strip is printed on the first metre of the reel.
3. (c5) The core is 40 mm unless the customer says otherwise.

platen/c5c: putting the protective film on finished prints
1. (c5) Solvent prints on vinyl wait 24 hours before they can be marked laminated.
2. (c5) The ticket shows the earliest time at which lamination may start.
3. (c5) Prints from the latex printer have no waiting time.

platen/c6a: how a customer's sign-off before a print run works
1. (c3) Runs over 250 copies are not printed until a proof is signed at the counter.
2. (c6) After any new file, however small the change, a phoned ok does not count and the proof is signed again.
3. (c6) The scan of the signed proof is kept with the job for a year.

platen/c6b: working out the date a customer is told to collect
1. (c4) The ready date is computed from the queued work plus half a day of margin.
2. (c6) On Fridays the margin is a full day.
3. (c6) Orders taken after noon count as the next day's work.
A. (c4, replaced) Orders taken after 14:00 count as the next day's work.

platen/c6c: doing a job again after something went wrong with it
1. (c6) A reprint that is the shop's fault goes to the front of its printer's queue.
2. (c6) Such a reprint needs a reason picked from a list.
3. (c6) A reprint for the customer's own mistake is a normal new order without priority.

Notes from c1:
#83 The preflight must never refuse a file that has no bleed; it adds 2 mm of bleed by mirroring the edge pixels and the job carries on, because customers walk out when a job is refused.
#84 For files with text closer than 4 mm to the edge, the preflight does not mirror the edges, because mirrored letters show up in the bleed, and instead scales the page up by 2 percent so the edge is covered.
#85 The job ticket states in words whether the preflight mirrored the edges or scaled the page up, so counter staff can tell the customer.
#86 A pytest run failing with ModuleNotFoundError for fitz happened because the virtualenv was built before PyMuPDF was added to requirements, and reinstalling from the requirements file fixed it.
#87 The counter screen dev server runs on port 5173, which is Vite's default, because nothing in its config overrides it.
#88 Booklets are padded with blank pages up to the next multiple of four, because saddle stitching needs a page count that is a multiple of four.
#90 The go.mod file targets the Go version installed on the shop machine, which is older.

Notes from c2:
#173 Spot colours such as Bakery Red in a customer's file are converted through a generic CMYK profile on export, which makes them look dull.
#174 A per-customer spot colour table, keyed by customer and spot name, holds the CMYK values that were matched by eye for spot colours.
#175 A job with a spot colour name missing from the table is stopped and the question is asked at the counter; a spot colour is never guessed.
#176 Only the owner adds or edits rows in the spot colour table, because a Saturday helper once typed cyan 100 for every spot colour.
#178 Log lines from the large format queue and the preflight start with the job number, because the developer could not follow the logs without it.
#179 Banners that need eyelets go last within their material group while the finisher only arrives after lunch.

Notes from c3:
#187 Gig poster black printed as dark grey because the files had black as 100 percent K only, which looks thin over large areas.
#188 Text under 18 pt stays pure K, because the old press is not tight enough for rich black, and larger solid areas are converted to a rich black.
#189 The rich black mix is C40 M30 Y30 K100 and must not carry more ink than that, because matt stock stays wet and marks.
#190 Barcodes and QR codes stay pure K at any size, because scanners fail when the plates are off.
#191 Dates on the ticket PDF should be written day, month, year, not month first.
#192 Low-resolution image warnings use 100 dpi at print size for A2 and larger and 200 dpi for smaller work, not 300 dpi, because people look at posters from across the street.
#193 A low-resolution image warning is not enough on its own: the customer must tick that they saw it, with the worst picture shown at real size on the counter screen.
#194 The preflight was slow because it rendered every page at full resolution just to read image sizes; reading them from the file's objects brings a booklet to about 6 seconds.
#195 The dist folder holds the built counter screen, which is regenerated on every build, and it is excluded in .gitignore.
#196 The shop sends no proofs by email; customers come in to the counter to see them.
#197 Print jobs over 250 copies cannot be printed until the customer signs the proof at the counter.

Notes from c4:
#212 Booklets over 40 pages go to glue (perfect) binding instead of saddle stitching, because the stitcher springs open above 40 pages.
#213 Booklet padding pages go before the back cover, each headed Notes instead of left blank, because a blank page facing the thank-yous looked like a mistake. Until 2026-10-05: blank pages for padding placed in front of the last page.
#214 Small label orders can be ganged on one sheet only when they share material and finish.
#215 Ganged label sheets use a 3mm gap and never hold more than 4 customers, because sorting customers after cutting is where mix-ups happen.
#216 Food labels are never ganged and are always imposed on their own sheets, because one wrong allergen label in a stack would be a serious problem.
#217 The imposer test was flaky because it compared a list built from a map, whose order varied, so the list is now sorted before comparing.
#218 The developer wants the public functions in imposer.py to have type hints, because they keep guessing what arguments the functions take.
#220 The ready date is computed by the ReadyBy function in jobs/schedule.go.

Notes from c5:
#248 The large format queue puts jobs due within 45 minutes first, whatever material they use, because a two hour window made most morning jobs count as urgent. Until 2026-11-02: jobs due within 2 hours first, whatever material they use.
#249 After 16:00 the large format queue offers only jobs for the material already loaded, because changing rolls at the end of the day made the operator crease the new roll.
#250 After 16:00 urgent jobs on other material are shown with a warning in the large format queue but are not moved up.
#251 A go test run hung on the queue package because one test started the refresh ticker and never stopped it.
#252 Winding direction is asked on every roll order with no default preselected, because a reel sent back by the dairy went on the wrong way round and their applicator could not use it.
#253 Roll labels print an arrow strip on the first metre so the customer can check the winding direction before loading.
#254 Roll orders default the core size to 40 mm unless the customer says otherwise, because the small hand applicators in the area all take that core.
#255 Vinyl jobs printed with solvent ink need 24 hours before lamination, so the ticket shows the earliest lamination time and the job cannot be marked laminated before it, because uncured prints bubbled.
#256 Latex printer jobs skip the lamination wait because their prints are dry as they come out of the machine.

Notes from c6:
#276 Uploading any new file to a job clears the customer's proof approval, even for a tiny change, and the job is released again only by a newly signed proof at the counter, never by a phone OK.
#277 Signed proof scans are kept with the job for 12 months, including superseded ones, so that disputes over an approved proof can be settled.
#278 Ready dates for Friday orders allow a full day of margin instead of half a day, because customers want their work for the weekend. Until 2026-11-18: the ready date is queued work time plus half a day, on every day.
#279 The cutoff for counting an order as the same day's work in ready dates is 12:00 instead of 14:00, because the shop lost its afternoon person.
#280 Prettier reformatted whole files on save because the editor and the repo had different tab settings, and a prettier config in the repo makes them agree.
#281 Reprints caused by the shop's own fault go to the front of the printer queue and must have a reason picked from a list, so the shop can see what keeps breaking.
#282 A reprint needed because of a customer's own mistake, such as a typo in their file, is entered as a normal new order with no priority.

# squeegee

squeegee/c1a: telling customers ahead of time that a cleaner is coming
1. (c1) The reminder texts are sent at 17:00 the day before.
2. (c1) After a late change to the round no text goes out later than 19:00.
3. (c1) Customers with only a landline are put on a list for the office to ring.

squeegee/c2a: working on cold mornings with the water equipment
1. (c2) Pole work is blocked when it is below 3 degrees.
2. (c2) Inside and hand squeegee work stay on the list when pole work is blocked.
3. (c2) The temperature is checked again at 10:00 and the block is lifted if it has warmed up.

squeegee/c2b: what happens when a cleaner finds something broken at a house
1. (c2) A photo is taken before the damaged window is touched.
2. (c2) A house with damage ticked cannot be marked done without a photo.
3. (c2) The customer is told of the damage the same day.

squeegee/c3a: what becomes of the houses left when weather stops a round
1. (c3) Rained off houses are moved to Friday afternoon of the same week.
2. (c3) Houses that do not fit on Friday wait for their next regular visit.
3. (c3) Shops are done the next morning regardless.
4. (c1) Only the lead cleaner on the van can declare a round rained off.
A. (c1, replaced) Unvisited houses move to the next working day.

squeegee/c3b: bringing a new address into an existing round
1. (c3) The office picks which house the new one comes after, not the map distance.
2. (c3) The first visit is planned at double the normal time.
3. (c3) A house is refused if it would take the round over six hours of work.

squeegee/c4a: when a cleaner cannot reach the rear of a property
1. (c2) The front is still cleaned and the customer is texted a photo of the locked gate, with no card left.
2. (c4) The office rings and books the back for a day that week when a round is nearby.
3. (c4) After three locked gates in a row the backs are stopped until the customer sorts it.
A. (c2, replaced) The back is tried again on the next round.

squeegee/c4b: safety limits on reaching high windows and roofs
1. (c4) Ladder work above the first floor needs two people.
2. (c4) With one person on the van the high windows are skipped and the app says why.
3. (c4) A ladder is never used on a conservatory roof; it is done by pole only.

squeegee/c5a: a customer asking for visits to stop for a while
1. (c3) A pause must have an end date.
2. (c3) A paused house keeps its place in the round order.
3. (c5) No visit is made until three clear days after the pause ends.
4. (c5) A third pause within a year is flagged so that the customer gets a call.

squeegee/c5b: how often the glass roof extra is done
1. (c5) A conservatory roof is cleaned every third visit.
2. (c5) Roofs are only cleaned from April to October.
3. (c5) The reminder text asks the customer to move garden furniture when the roof is due.

squeegee/c5c: putting right a clean the customer is unhappy with
1. (c5) The redo is done by the same cleaner who did the visit.
2. (c5) The redo happens within two working days and is free.
3. (c5) A redo is only given if the complaint comes within 48 hours of the visit.

squeegee/c6a: covering the houses of a cleaner who is off ill
1. (c4) Shops and houses that complained last time are covered first.
2. (c6) The houses go to whichever working van is nearest.
3. (c6) No van goes over seven hours, and what does not fit waits for the next cycle.
4. (c6) Customers who are dropped get a text telling them.
A. (c4, replaced) The round is shared evenly between the vans out that day.

squeegee/c6b: recording work in places where the phone has no connection
1. (c6) A count of unsent ticks is shown at the top of the screen.
2. (c6) On a clash the cleaner's record of whether the house was done wins.
3. (c6) On a clash the office's price and notes win.

Notes from c1:
#169 Customers without a mobile number appear on a call list on the office page each afternoon, so they are not silently dropped from the day-before texts.
#171 Only the lead cleaner on a van may press the rained off button, because otherwise the new lad would press it at the first drop.
#172 The Gradle configuration cache and parallel builds are switched on, which made a second build on the developer's laptop much quicker.

Notes from c2:
#198 Pole work is blocked when the temperature at the start of the day is below 3 degrees, not 0, because the steps are colder than the forecast.
#199 On a cold day only the pole visits are blocked, and inside and hand work such as squeegee with a warm bucket stay on the list.
#200 The cold-weather pole block is rechecked at 10:00 and lifted if the temperature has reached 3 degrees, because it often warms up by then.
#201 When a cleaner ticks damage on a house, they must take a photo before touching that window, and the house cannot be marked done without that photo, because customers claim the cleaners caused damage that was already there.
#202 A damage report raises a same-day task for the office to tell the customer, not wait until the customer notices the damage later.
#203 Cleaning app photos are scaled down to 1600 px on the long edge before saving, because full camera size made the app crawl.

Notes from c3:
#239 Rained off houses on a round go to Friday afternoon of the same week instead of the next working day, because pushing them to the next day overloaded every following day and kept the whole week a day late, and Friday afternoons are kept light for them. Until 2026-10-24: every unvisited house on the round moved to the next working day.
#240 Rained off houses that do not fit on Friday afternoon miss that cycle and wait for their next regular visit, with no chasing.
#241 Shopfronts that are rained off are done at the start of the next working day regardless of the Friday afternoon rule, because shops pay weekly and notice missed visits.
#242 When a new house signs up, the office picks which existing house it goes after in the round, not the nearest house by map, because the railway cuts the estate in half.
#243 A new house's first visit is planned at twice its normal minutes, because new houses are always filthy.
#244 A round's planned work may not go over six hours, so adding a house that would take it over six hours is refused.
#245 The map screen crashed on rotation because the marker list was lost when the screen was recreated, and the marker list is now held in the view model.
#246 A customer pause must have an end date, and open-ended pauses are never allowed.
#247 A paused house keeps its place in the round order and is only hidden on the day it is paused.

Notes from c4:
#257 When a side gate is locked, the office rings the customer and books the back for a day that same week when a round is nearby, rather than waiting for the next round, because waiting eight weeks left back windows dirty and customers cancelled. Until 2026-11-13: the back is tried again on the next round.
#258 After three locked-gate visits in a row, a house is set to front only, with a note on why.
#259 The text sender logged {:error, :timeout} about 40 times in one night because the provider was slow and each retry fired at once, so retries now wait a growing delay between attempts.
#260 The office page was slow to list round 2 because it ran one query per house for the last visit, and it now loads all of those visits in one query.
#261 Ladder work above the first floor needs two people, so when only one person is on the van the app hides those houses and shows the reason on the house.
#262 Dates on the report should read like Tue 4 May rather than yyyy-mm-dd, because the boss hates the yyyy-mm-dd format.

Notes from c5:
#283 No visit is scheduled until three clear days after a customer's pause ends, because Mr Ashdown was not unpacked and was furious when the crew arrived the day after his pause ended.
#284 A third pause within twelve months puts the customer on the office call list, because it usually means they are about to leave and the developer wants to ring them.
#285 Credo flags modules that lack module docs.
#286 The first dialyzer run is slow because it builds lookup tables, and later runs reuse them.
#287 Most conservatory customers only want the roof cleaned now and then, not at every visit.
#288 Conservatory roof cleaning is due every third visit and only between April and October, because it is lethal and pointless in winter.
#289 The night-before reminder text tells conservatory customers when the roof is due so they can move their garden furniture.
#290 Durations of an hour or more are shown as hours and minutes, such as 1h 30, rather than as minutes such as 90m.
#291 A complaint books a free redo visit with the same cleaner who did the original visit, within two working days.
#292 Redo visits are only offered for complaints logged within 48 hours of the visit, because after a week a complaint is just rain and birds.

Notes from c6:
#310 Sick-cover houses go to the nearest working van rather than being split evenly between the vans out that day, because an even split sent the hill van's houses right across town. Until 2026-12-04: sick-cover rounds shared evenly between the vans out that day.
#311 On sick cover no van is given more than seven hours of houses, and whatever does not fit waits for the next cycle.
#312 Customers dropped from sick cover because their house did not fit get a text saying we will be there next time, so they are not left waiting.
#313 House-done ticks are stored on the phone and sent when signal returns, with a count of unsent ticks shown at the top of the screen, because there is no signal in the valley and ticks were vanishing.
#314 Debug logging from the map screen of the crew app runs only in debug builds, because it was flooding logcat.
#315 When the same house is changed in both the phone and the office, the cleaner's done status wins because they were there, while price and notes come from the office.
#316 The migration for house ticks adds a table of received tick ids, so a tick sent twice is counted only once.

# tailboard

tailboard/c1a: how the space needed for a move is worked out from the survey
1. (c1) A margin of 15 percent is added for in-person surveys and 25 percent for video surveys.
2. (c1) A loft or shed the surveyor could not see counts as 3 cubic metres.
3. (c1) A van is never planned over 90 percent of its capacity, margin included.

tailboard/c1b: how packing materials get to the customer before moving day
1. (c1) Materials are dropped 10 days before the move, or the next working day if booked later.
2. (c1) The customer gets the surveyed number of boxes plus 10 spare.
3. (c1) One roll of tape goes with every 8 boxes.
4. (c1) Materials are never left on a doorstep; with nobody in, the driver brings them back.

tailboard/c2a: when and how a report of damaged belongings is accepted
1. (c2) Claims later than 7 days after delivery are logged as out of time, and a manager can override.
2. (c2) A claim cannot be made without a photo of the whole item, not only a close up.
3. (c2) Contents the customer packed are accepted only if the box was visibly crushed.
4. (c2) Nobody who worked the job may assess its claim.

tailboard/c3a: how long a price offer to a customer stays good
1. (c3) A quote stands for 21 days.
2. (c3) A quote for a move in June, July or August stands for only 14 days.
3. (c3) An accepted quote is never repriced.
4. (c1) A lapsed quote's accept link tells the customer to call.
A. (c1, replaced) A quote stands for 30 days.

tailboard/c3b: how moves involving unusually heavy items are planned and confirmed
1. (c3) An item over 120 kg needs at least 3 people on the job, and the planner refuses 2.
2. (c3) A piano or safe with no weight entered is assumed to be over 120 kg.
3. (c3) An upright piano on stairs with a bend needs a stair photo before the job is confirmed.

tailboard/c3c: how labelled boxes are tracked between loading and unloading
1. (c3) A job cannot be closed while loaded and unloaded counts differ, unless the customer signs against the missing label numbers.
2. (c3) A label number may be typed by hand and is then noted as typed.
3. (c3) Without a signal a job closes on the phone's own count and syncs later, with no wait for the office.

tailboard/c4a: how keys and entry details of a customer's property are handled
1. (c4) Every key is logged with who took it, and a job cannot close while one is out.
2. (c4) A key goes back only to the customer or agent by name, never through a letterbox.
3. (c4) Door codes show in the crew app only on the day of the job.

tailboard/c4b: what a customer pays on calling off or shifting a move
1. (c4) Cancelling with less than 7 days' notice costs 20 percent of the quote.
2. (c2) Cancelling with less than 48 hours' notice costs 60 percent of the quote.
3. (c2) One date change is free if made at least 5 days before.
4. (c4) A manager can waive the fee with a written reason.
5. (c4) A house sale that fell through, shown by a solicitor's letter, carries no fee.
A. (c2, replaced) Cancelling with less than 7 days' notice costs 30 percent of the quote.

tailboard/c5a: how the planner handles moves over very long distances
1. (c5) The planner itself splits a job over two days when loading plus driving exceeds 11 hours.
2. (c5) The loaded van must spend the night in a booked locked yard.
3. (c5) Each crew member gets a 35 pound night allowance added to the timesheet automatically.

tailboard/c5b: what customers are told about when the crew will arrive
1. (c3) A two hour arrival window is texted at 5pm the day before.
2. (c5) A new time is texted when the ETA is more than 30 minutes past the window.
3. (c5) Only one update is texted; after that the office phones.
4. (c5) No text goes out before 7am or after 8pm.

tailboard/c6a: goods that the firm will not put on a van
1. (c6) The survey warns the customer and the crew tick the banned list at the door before loading.
2. (c6) Plants are carried only on same-day jobs.
3. (c6) A banned item is photographed and left with the customer, never disposed of by the crew.

tailboard/c6b: how the working time of crews is counted for pay
1. (c4) The day runs from clocking in at the yard until the van is back.
2. (c4) A 30 minute break is deducted from any day over 6 hours.
3. (c4) Times are rounded up to the quarter hour.
4. (c6) Overtime starts after 10 hours in a day.
5. (c6) The foreman approves each day's hours before payroll sees them.
A. (c4, replaced) Overtime starts after 9 hours in a day.

Notes from c1:
#11 The estimate adds a 15% margin on top of the item volumes when the survey was done in person, and 25% when the survey was done by video call.
#12 A loft or shed the surveyor could not get into counts as a flat 3 m³ in the estimate, and zero is not accepted for it.
#13 The item volume table is seeded from db/seeds/items.yml into the items table, and the office cannot edit it from the app.
#14 On the new laptop, bundle install failed because the pg gem could not find the Postgres headers, and installing the Postgres client library package fixed it.
#15 A van is never planned above 90% of its capacity, measured after the margin is added, and planning suggests a second van beyond that.
#16 A materials drop for a move is booked 10 days before the move, or on the next working day if the customer booked later than that.
#17 The number of boxes in a materials drop is the surveyed count plus 10 spare, and it includes one roll of tape per 8 boxes.
#18 Materials drops are never left on a doorstep; if nobody is in, the driver brings them back.

Notes from c2:
#27 A claim is accepted only if it is reported within 7 days of delivery; later claims are still logged but marked out of time, and a manager can override that.
#28 A claim requires a photo of the whole item, because close-up photos alone show nothing useful.
#29 Claims for contents the customer packed themselves are accepted only when the box is visibly crushed.
#30 The crew member named on a job cannot be the person who assesses a claim for that job.
#31 A Sidekiq queue got stuck because one PDF job kept retrying forever on a missing logo file, and restoring the logo file path cleared the queue.
#32 Dead Sidekiq jobs post an entry to the error tracker.
#33 To rerun a single dead Sidekiq job, open the Sidekiq dashboard, go to the Dead tab and press retry on that job.
#35 Moving a booking's date is not treated as a cancellation.
#36 The first date change on a booking is free when the customer gives at least five days' notice.

Notes from c3:
#143 Quotes stand for 21 days, or 14 days when the move date is in June, July or August, because those dates fill up. Until 2026-09-11: quotes lapse after 30 days.
#144 Accepted quotes are never repriced, even when fuel prices change; repricing applies only to new quotes.
#145 The quote PDF uses the SVG version of the logo, because the small PNG came out blurry when scaled up.
#146 Any item over 120 kg needs three people on the job, so the planner refuses plans with fewer than three, and a piano or safe with no weight entered is treated as over 120 kg.
#147 The heavy-item crew check is a validation in app/models/job_plan.rb, next to the van capacity validation.
#148 An upright piano going up stairs with a bend cannot be confirmed until a stair photo is attached, because one got stuck the week before.
#149 The crew app crashed when rotating the job screen because the job id was lost when the activity was recreated; keeping it in saved state fixed it.
#150 A debug build of the crew app is put on a phone by plugging the phone in with USB debugging on and running ./gradlew installDebug.
#151 The Gradle build cache is enabled in gradle.properties, which made the crew app's Gradle sync much quicker.
#152 The crew app scans box labels at loading and unloading and compares the counts; a job cannot be closed while they differ unless the customer signs on screen against the missing label numbers.
#153 Box label numbers can be typed in when the camera scan fails in dark vans, and typed entries are recorded as typed.
#154 Without a signal, a job closes on the counts held on the phone and syncs when the connection returns, so crews do not wait for the office.
#155 Customers are texted at 17:00 the day before a job with a two hour arrival window.

Notes from c4:
#156 Every key is logged with the person who took it, and a job cannot be closed while a key is still out.
#157 A key is never returned through a letterbox; a return needs the name of the customer or agent who received it.
#158 The strings for the job screen are kept in res/values/strings.xml.
#159 The key_returned_at migration skips adding its column when the column already exists, because an earlier branch had already added it on staging.
#160 The key_returned_at migration adds its column on the live database, which does not have the column yet.
#161 A manager can waive a cancellation fee if they give a written reason.
#162 No cancellation fee applies when the customer's house sale fell through and they have a solicitor's letter, because it is not their fault.
#163 A cancellation fee of 20% of the quote applies when the customer cancels with under 7 days' notice, because 30% was putting people off, and 60% when under 48 hours' notice. Until 2026-09-14: a 30% fee when the customer cancels with under 7 days' notice.
#164 Crew working hours run from clocking in at the yard to the van's return, not until the job is done.
#165 A 30-minute break is deducted automatically from any crew day over 6 hours.
#167 The crew clock-in button spans the full screen width and is twice as tall, because crews wear gloves.

Notes from c5:
#232 The planner splits any job whose loading plus driving goes over 11 hours into two days, not the dispatcher.
#233 A split job's overnight stop must be a booked secure locked yard, not a layby, because the loaded van goes into the locked yard.
#234 Each crew member gets a £35 night allowance for each night away, added to the timesheet automatically.
#235 The Rails system specs share one browser across all spec files, because starting a real browser for each file made the rspec run slow. Until 2026-10-12: a browser was started each time a system test ran.
#236 The dispatcher spec was flaky because it depended on the order of two jobs with the same date, and a second sort key on the query fixed it.
#237 A customer gets one updated text when the crew's ETA runs more than 30 minutes past the end of the arrival window; any later slip creates a call task for the office instead of another text.
#238 Customers get no text before 07:00 or after 20:00, so texts due outside that window are held until it opens. Until 2026-10-12: no customer text goes out later than 19:00.

Notes from c6:
#301 Gas bottles, fuel, paint thinners, ammo and live animals are banned goods; the survey warns the customer about them, and the crew ticks at the door before loading.
#302 The survey email lists the banned goods, and the crew app requires the banned-goods tick before loading starts.
#303 The crew Android app has minSdk 26, which is Android 8.
#304 Plants are accepted on single-day jobs and refused on split or overnight jobs.
#305 Crew never dispose of items they find; they photograph each one and leave it with the customer.
#306 Waits for keys over one hour are logged separately so the customer can be billed for them.
#307 Crew are paid for the whole key wait, including the part over one hour that is billed to the customer.
#308 Overtime starts after ten hours in a day under the new contracts from December 2026, replacing nine hours. Until 2026-12-01: overtime starts after nine hours in a day.
#309 Timesheets reach payroll only after the foreman approves each day's hours in the app.
