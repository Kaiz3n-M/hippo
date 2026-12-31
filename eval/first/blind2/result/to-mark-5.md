
# belay

belay/c1a: how the position from a caller's phone reaches the base
1. (c1) The first position from the caller's phone is sent at once, without waiting for a better one.
2. (c1) A position with accuracy worse than 50 metres is marked as rough.
3. (c1) The pin moves only for a fix with better accuracy than the one it shows.
4. (c1) The caller's page stops listening for positions after three minutes to save battery.

belay/c1b: two calls that may be about one and the same accident
1. (c1) Incidents are never joined automatically; the duty officer is only warned and chooses.
2. (c1) The warning appears for a new call within 500 metres of any incident still open, however old.
3. (c1) When two are joined the older incident number survives.
4. (c1) The other number is never reused and shows which incident it was joined to.

belay/c2a: the medical record kept on an injured person
1. (c2) Only the medics on that incident and the medical officer can read the casualty record.
2. (c2) Entries are never edited; a correction is added and the wrong entry stays, struck through.
3. (c2) Name and date of birth are wiped 90 days after the incident is closed.
4. (c2) The vital signs are kept without a name for training.

belay/c2b: what goes into a request for a helicopter
1. (c2) A request cannot be sent without grid reference, number of casualties, whether they can walk, and hazards.
2. (c2) A blank hazards field is not accepted; 'no hazards seen' must be ticked on purpose.
3. (c2) The grid reference is prefilled from the team leader's position, not from the caller's.

belay/c3a: chasing team members after a call-out page goes out
1. (c3) The page is repeated once, after 6 minutes, only to those who have not replied.
2. (c3) A reply of no counts as a reply, so no repeat goes to that person.
3. (c3) For a crag rescue the duty officer is alerted if fewer than 6 have accepted by the repeat.
4. (c1) For other incidents the duty officer is alerted if fewer than 4 have accepted by the repeat.
A. (c1, replaced) The page is repeated after 10 minutes to those who have not replied.

belay/c3b: how a member marks that they cannot be called
1. (c3) Marking oneself away requires an end date at most 6 weeks ahead.
2. (c3) Away members get no pages unless the incident is tagged major.
3. (c3) A notice is sent the day before the end date so the member can extend it.

belay/c4a: the working life of ropes and when they may be used
1. (c1) Any team member can flag a shock-loaded rope, which takes it out of use at once.
2. (c4) Only the equipment officer can clear the flag, with a written inspection note.
3. (c4) A rope is retired 7 years after first use, not after purchase.
4. (c4) A retired rope can never be brought back, by anyone.

belay/c4b: recording where rescuers go during a job
1. (c4) A position is logged once a minute.
2. (c4) Below 20% battery a position is logged only every 5 minutes.
3. (c4) Logging stops by itself when the member is stood down.
4. (c4) Without signal the points are kept on the phone and uploaded later with their original times.

belay/c5a: keeping watch that teams on the hill report in
1. (c5) In daylight a team is due to check in every 45 minutes.
2. (c5) After dark a team is due to check in every 20 minutes.
3. (c5) A team can put the timer on hold, but after 15 minutes it starts again by itself.
4. (c2) An overdue team is shown in red on the base board.
A. (c2, replaced) Teams check in every 30 minutes.

belay/c5b: the yearly spreadsheet of incidents for the trustees
1. (c5) The export holds no names of casualties or rescuers.
2. (c5) Locations are given only to the 1 km square.
3. (c5) The outcome of a fatal incident is written as 'closed'.

belay/c6a: rescuers' tiredness after long jobs and the next call-out
1. (c3) More than 8 hours on the hill blocks a member from accepting a page.
2. (c6) The rest period during which accepting is blocked is 10 hours.
3. (c6) Hours between midnight and 6 count one and a half toward the 8.
4. (c6) Only the duty officer can override the block, per person and incident, with a typed reason.
A. (c3, replaced) The rest period during which accepting is blocked is 12 hours.

belay/c6b: handing a team vehicle back after use
1. (c6) A vehicle cannot be closed off without the driver entering the fuel level.
2. (c6) Below half a tank it shows 'needs fuel' but can still be taken.
3. (c6) A reported defect is texted to the vehicle officer immediately.

Notes from c1:
#46 The location link sends the first position a phone reports straight away, without waiting for a better one, because that first fix is often from cell masts.
#47 A location fix with an accuracy worse than 50 m is marked rough in the location link.
#48 The location link keeps listening for better position fixes from the phone after it has sent the first one.
#49 A later, less accurate position fix never overwrites a good one in the location link; the pin moves only when a fix has better accuracy.
#50 The location link stops listening for a phone's position after 3 minutes, because the caller's battery matters more than a few extra metres of accuracy.
#51 The place-name lookup for the geocoder has a 2 s timeout, and when it expires only the place-name label next to the pin is affected, not the coordinates.
#52 Possibly duplicate incidents are only flagged as a warning to the duty officer, and are never merged automatically, because two parties can be in trouble on the same crag.
#53 A new incident is flagged as possibly the same as an open incident when it is within 500 m of that incident, regardless of the time between them.
#54 When the duty officer joins two incidents, the older incident number always survives, the other number is never reused, and it shows 'joined to' so the police log stays readable.
#57 A rope that has taken a big fall has to be taken out of use straight away, and any team member can set the 'shock loaded' flag on it in the app, which then shows the rope as unavailable.

Notes from c2:
#58 On the hut PC the Docker build took 9 minutes because the Dockerfile copied the whole repo before downloading Go modules, so every edit invalidated the cache; go.mod is copied and fetched first to avoid this.
#59 Casualty notes on an incident are readable only by the medics on that incident and the medical officer, not by the duty officer or the rest of the team.
#60 Casualty entries are never edited: a mistyped entry stays visible struck through, and a correction is added underneath, because a coroner may want to see the original.
#61 The name and date of birth on casualty records are wiped 90 days after the incident is closed, while the vitals stay, nameless, for training.
#62 The heli request form requires the grid ref, number of casualties, whether casualties can walk, and hazards near the site (wires especially) before it can be sent, because the coordination centre rang back twice for things left out of the old free-text box.
#63 The hazards field on the heli request cannot be left blank; the sender must tick 'no hazards seen' on purpose, because a blank field is not an answer.
#64 The grid ref on the heli request is prefilled from the team leader's position, not the caller's, because the team leader is usually standing where the aircraft needs to come; it can be changed by hand.
#65 A websocket test was flagged by the race detector because it read a slice while the handler was still appending to it, and the test was fixed by waiting for the handler to finish.
#66 The Go server no longer uses the pkg/errors package, because the standard library's error wrapping covers all its uses.

Notes from c3:
#139 After a Studio update the Kotlin build failed on a JVM target mismatch of 17 against 21, and setting the Java toolchain to 17 in build.gradle.kts fixed it.
#140 A 'no' counts as a reply, so the repeat callout does not go to members who have already said no.
#142 The duty officer is alerted when fewer than six members have accepted a callout on an incident tagged crag, because crag rescue needs six, and when fewer than four have accepted on any other incident. Until 2026-09-04: alert when fewer than four accepted, for every incident.
#143 The CI pipeline builds the Go server with the Go version named in go.mod.
#144 CI was downloading Gradle dependencies on every run because the dependency cache was not being saved, and a cache step keyed on the Gradle files fixed it.
#145 The Android app calls getParcelableExtra through the compat helper so that older phones keep working.
#146 A member marking themselves away must give an end date, open-ended away is not allowed, and the longest away period is 6 weeks.
#148 A member marked away is sent a notice one day before their away end date so they can extend it.
#149 The web board flickered because the whole list re-rendered on every poll, and keying the rows by incident id means only changed rows redraw.
#150 The pre-commit hook runs ktlint on changed Kotlin files only, calling the ktlint binary directly, because starting Gradle each time made it slow.

Notes from c4:
#163 The Docker container on the hut PC takes its timezone from TZ in the compose file, so it shows local time like the host rather than UTC.
#164 Only the equipment officer may clear the shock loaded flag on a rope, and only after inspecting the rope in hand and writing down what they found.
#165 A rope retires 7 years after its first use rather than after purchase, because some ropes sit in the bag for a year before being used.
#166 A retired rope can never return to use, not even by the equipment officer, and there is no undo.
#167 The Docker logs on the hut PC are rotated by the compose file, keeping three files of 10 MB each.
#168 The tracking app samples a member's position once a minute, and once every 5 minutes when the phone battery is under 20%, because of battery complaints.
#169 Position logging for a team member ends automatically at that member's stand-down, because someone was once tracked to the chip shop after being stood down.
#170 Positions recorded without signal are queued on the phone and uploaded in order with their original times once signal returns.

Notes from c5:
#207 The radio-check interval on the hill is 45 minutes by day and 20 minutes after dark, with the sunset time taken for the incident's location, because teams were marked red when merely busy in the day and the developer worries most after dark. Until 2026-09-26: a 30 minute radio-check interval for every team.
#208 A team on the hill that is mid-lower on a rope can press a hold that stops its radio-check clock, but the hold lasts at most 15 minutes before the clock starts again by itself, because a forgotten hold is worse than none.
#209 The Go logs are written as JSON, with time, level, message and incident id on each line.
#210 The Go app reads the log level from the LOG_LEVEL environment variable at startup, defaulting to info.
#211 The annual report CSV of incidents for the trustees has the columns date, type, hours, number of rescuers and outcome.
#212 The annual report incident export must never contain any names, neither casualties nor team members.
#213 Locations in the annual report incident export are cut to the 1 km square, because a precise spot plus a date would let people work out which incident it was.
#214 In the annual report incident export, fatal incidents show 'closed' in the outcome column, because the families read this report.
#215 A CI failure of 'missing go.sum entry' happens when a Go dependency is added without its checksum, and running go mod tidy fixes it.
#216 The incident CSV export starts with a byte order mark, because Excel needs one to read UTF-8 and otherwise shows accents garbled.

Notes from c6:
#250 The duty officer can override the rest block for a given person on a given incident, with a typed reason, and a member can never override their own rest block.
#251 A team member who has been out on the hill for more than 8 hours cannot accept a page for 10 hours from their stand-down, because 12 hours was too much. Until 2026-10-14: 12 hours from stand-down.
#252 Hours between midnight and 6 a.m. count as one and a half hours toward the 8-hour limit for a team member out on the hill, because night jobs should count heavier.
#253 In October 2026 the Android app was 48 MB, mostly native map libraries for four processor types, and splitting the build by architecture, which would roughly halve each download, was proposed but put off.
#254 Minification (ProGuard) stays off for release builds, because the JSON classes are read by reflection and turning it on would need testing.
#255 A driver cannot close off a vehicle after a callout without entering its fuel level, which is asked for when the vehicle is returned.
#256 A vehicle with less than half a tank shows as 'needs fuel' on the board but stays selectable, and a vehicle is never blocked from a callout for low fuel.
#257 When a driver reports a vehicle defect, the vehicle officer is texted immediately.

# chaff

chaff/c1a: when the tablet tells the roaster the drum is ready for beans
1. (c1) The drum counts as ready only after staying within 3 degrees of the charge temperature for 4 minutes without a break.
2. (c1) The first batch after the roaster has been off needs 15 minutes in that band.
3. (c1) A reading outside the band restarts the waiting time from zero.

chaff/c1b: how the moment of first crack is marked during a roast
1. (c1) First crack is set only by two presses of the button, the first of which merely arms it.
2. (c1) If the second press does not come within 30 seconds, the first is forgotten.
3. (c1) The stored time of first crack is that of the first press, not of the confirming one.

chaff/c2a: how the controller behaves when the bean temperature probe misreads
1. (c2) While readings are bad the burner holds its last setting instead of reacting to them.
2. (c2) After 10 seconds without a good reading the burner is shut off and an alarm sounds for the roaster to take over.
3. (c2) Bad samples are not drawn in the roast curve, which shows a gap there.

chaff/c3a: how a lot gets its score from the tasting sheets
1. (c3) The score of a lot is the median of the tasters' totals, not their average.
2. (c3) No score is shown until at least 3 people have scored; before that the lot reads as pending.
3. (c3) A taster cannot see the others' scores before saving their own.

chaff/c3b: when the cooling tray may be stopped and reused after a roast
1. (c3) The stirrer cannot be stopped until the tray probe reads under 40 degrees, however long that takes.
2. (c3) If the beans are not under 40 degrees after 6 minutes, the screen beeps to have the fan checked.
3. (c3) No new batch can be charged while beans are still cooling in the tray.

chaff/c4a: which green coffee lot the batch screen proposes to roast next
1. (c4) Of one origin, the lot with the earliest harvest is proposed first.
2. (c4) A lot without a harvest date is ranked as harvested 4 months before it arrived.
3. (c4) A lot that cannot fill a whole batch is skipped, never split, and kept for sample roasts.
4. (c1) The proposal is made separately for each origin.
A. (c1, replaced) The lot that arrived first is the one proposed.

chaff/c4b: how the software makes sure the chaff collector gets emptied
1. (c4) The collector must be emptied after every 30 kg of green coffee.
2. (c4) Batches dropped above 225 degrees count double towards that weight.
3. (c4) At the limit no new batch can be charged, but a running roast is never stopped.
4. (c4) Confirming that it was emptied requires the person's name.

chaff/c5a: how long roasted coffee waits before it goes out to cafés
1. (c5) Espresso rests 9 days before it can go on a café delivery.
2. (c5) Decaf rests only 3 days, even when it is an espresso.
3. (c5) Filter coffee rests 5 days before it can go on a café delivery.
4. (c2) The rest time holds back café deliveries only, not sales from the shop shelf.
A. (c2, replaced) All coffee for cafés rests 5 days before delivery.

chaff/c5b: what the printed bag label shows about origin and dates
1. (c5) A long origin name wraps onto a second line and the font is never made smaller.
2. (c5) Best before is 4 months after the roast date, which is printed large.
3. (c5) A blend is dated by the roast date of its oldest component.

chaff/c6a: what happens when a coffee in a blend has run out
1. (c6) A substitute must have the same processing method, and its country does not matter.
2. (c3) A substitute's cup score must be within 2 points of the coffee that ran out.
3. (c6) A substitute is only proposed and is used only after someone taps it.
A. (c3, replaced) A substitute must come from the same country as the coffee that ran out.

chaff/c6b: how café standing orders turn into the weekly roast plan
1. (c2) Green weight is worked out from the ordered roasted kilos assuming a 16 percent roasting loss.
2. (c6) A batch is never under 4 kg green; it is rounded up and the surplus goes to the shop shelf.
3. (c6) Within each day the plan runs from the lightest roast to the darkest.

chaff/c6c: what happens when somebody changes a saved roast profile
1. (c6) Saving makes a new version and never overwrites an old one.
2. (c6) A new version becomes the default only after it has been cupped with a score of 82 or more.
3. (c6) A version cannot be saved without a written reason.

Notes from c1:
#37 The roaster's ready signal requires the drum probe to stay within 3 degrees of the charge temperature for 4 minutes straight before it turns on.
#38 Any drum probe reading outside the 3 degree band around the charge temperature restarts the 4 minute wait before ready, and the screen shows the time still to wait.
#39 The controller is installed from pyproject.toml, and nothing reads requirements.txt.
#40 Tom often presses the first-crack button at a single pop that turns out to be one stray bean, which is why the first-crack mark needs a confirming second press.
#41 At the drum, Tom marks first crack with two presses: the first press means he heard something and only arms the button, and a second press within 30 seconds sets the mark, otherwise the first press is forgotten.
#42 The first crack time recorded should be the time of the first press, because that is when the crack started, once the second press confirms it.
#43 The ror column is the rate of rise: the change in bean temperature over the last 30 seconds, expressed per minute.
#44 The batch screen listed coffee lots alphabetically, so the roaster took the top one, which let older sacks sit going papery while newer ones were used.

Notes from c2:
#126 Zero readings from the bean probe made the roaster controller read a very cold drum and open the burner, which caused the roast 3 run to go out of control.
#127 A bean probe reading of zero, or a jump of more than 20 degrees between two samples, counts as a bad reading, and the burner holds its last setting.
#128 After bad bean probe readings persist, Tom takes over the roast by hand.
#129 After 10 seconds without a good bean probe reading, the roaster shuts the burner and sounds the alarm until someone acknowledges it.
#130 The developer wants bad bean probe samples left as a gap in the graph and not drawn as zeros, so nobody thinks a real drop happened.
#131 Bad bean probe samples are left out of the roast curve, shown as a gap, and their raw values still go to the debug log.
#132 The roast PC's debug log is rotated at 50 MB with five files kept.
#133 The controller/ directory talks to the roaster hardware in real time, while service/ serves the tablet and reads and writes the database.
#134 The developer wants answers to recurring questions about the code written into the README so they stop asking.
#136 The shop shelf is not held back by the 5-day rest rule, because walk-in customers can buy beans fresh and are told to wait.
#137 Café standing orders are in roasted kilos, and with a 16% roast loss the green kilos needed are the roasted kilos divided by 0.84.
#138 The ruff line length is set to 100 in pyproject.toml.

Notes from c3:
#265 A coffee lot's cupping score is the median of the tasters' totals, not the average, so that one bad morning does not sink a lot.
#266 A coffee lot's cupping score is shown only once at least 3 people have scored it; until then the lot shows 'pending' and no number.
#267 Tasters should not see the other tasters' numbers before saving their own sheet, because Nadia says Tom copies.
#268 The roaster's stirrer stop button stays locked until the tray probe reads under 40 degrees, not after a timer, because summer and winter cooling times differ too much.
#269 If the tray probe is still not under 40 degrees 6 minutes after the drop, a beep sounds and a 'check cooling fan' banner appears, while the stirrer keeps running.
#270 The roaster's next charge button stays disabled until the tray is under 40 degrees and the stirrer has been stopped, because two batches were mixed once.
#271 The house espresso blend recipe is 60 Brazil and 40 Colombia.

Notes from c4:
#273 The websocket between the tablet and the controller closes after 60 quiet seconds, so the client needs a ping to keep it open and an automatic reconnect after it closes.
#274 A roasting batch is 6 kg of green coffee.
#275 A coffee lot with less than one full batch left is skipped for batches and never split across two lots, and its leftovers are used for sample roasts.
#276 The batch screen orders coffee lots by harvest month rather than arrival date, because a lot can arrive later yet be harvested earlier and fade sooner. Until 2026-10-27: the batch screen proposed the lot that arrived first.
#277 Where a coffee lot has no harvest date, its harvest month is taken as its arrival date minus four months.
#278 The SQLite database runs in WAL mode, because the service holds a write transaction open during a roast, which otherwise locked the file for the browser tool.
#279 The roaster's chaff collector smouldered on 2026-10-26 because nobody had emptied it for an unknown time.
#280 The roaster's chaff collector must be emptied every 30 kg of green coffee roasted, counted in kilos rather than roasts because small batches make less chaff.
#281 At the chaff collector limit the roaster's charge button is blocked until someone confirms, and a roast already running is never stopped.
#282 Confirming that the chaff collector was emptied requires picking the confirmer's name, which is stored with the time, so it is known who says they did it.
#283 A batch dropped above 225 degrees counts twice its green weight toward the 30 kg chaff collector limit, because darker roasts are oily and smoke more.
#284 The roast PC runs Python 3.11, which matches the version pyproject.toml asks for.

Notes from c5:
#302 Espresso batches are offered for delivery to cafés only after 9 days' rest from roasting, because espresso customers say it is still lively and cafés pull shots with it. Until 2026-11-17: 5 days' rest from roasting for every batch before café delivery.
#303 Filter batches are offered for delivery only after 5 days' rest from roasting.
#304 Decaf batches are offered for delivery only after 3 days' rest from roasting, whether they are espresso or filter decaf, because decaf goes stale fast; this overrides the espresso and filter rest times.
#305 The tablet app can run without the roaster attached by starting the service with --sim, which feeds a recorded roaster curve.
#306 Coffee labels must never shrink the text to fit a long origin name; a long origin wraps onto a second line at the same size, because older customers cannot read small print.
#307 Coffee labels print the roast date in large type and a best-before date four months after the roast date.
#308 A blend's label uses the roast date of its oldest component, because the blend is made after roasting, and its best-before date is counted from that roast date.
#309 The label printer stays on its USB connection rather than a network host, though its driver supports both.

Notes from c6:
#310 A blend's substitute for a lot that has run out must have the same processing method as that lot, and the country does not matter, because a natural Brazil tasted totally different from a washed one. Until 2026-11-20: substitute came from the same country, within 2 points of the cup score that ran out, closest first.
#311 The blend screen must not swap in a substitute by itself, because one was seen prefilled; the substitute is shown beside the empty slot and is used only once someone taps it.
#312 The blend tests took 40 seconds because each test rebuilt the whole database, and a session-wide fixture with a rollback per test brings them to 4 seconds.
#313 The smallest batch the drum roasts well is 4 kg of green coffee, so a plan batch under 4 kg is rounded up to 4 kg and the surplus is booked to the shop shelf, because the drum hates small batches such as 2.3 kg of espresso.
#314 The week's roast plan runs from the lowest drop temperature to the highest within each day, so light roasts do not taste of the dark roast before them.
#315 Roast profiles are never overwritten: each save creates a numbered version and every batch records the version it ran, because Tom tweaked the Kenya profile and the spring roasts could no longer be told apart.
#316 A new roast profile version is marked trial, and the previous default keeps loading until a batch from the trial scores 82 or more.
#317 Saving a roast profile version requires a short reason, which is shown in the version list, so that it is clear later why the profile changed.
#318 The dist folder holds built tablet files that npm run build recreates, so it can be deleted safely.

# fairlead

fairlead/c1a: putting visiting boats side by side along the wall
1. (c1) At most three boats lie alongside one another.
2. (c1) An outer boat is never longer than the boat it is tied to.
3. (c1) The boat that leaves first is placed outermost.
4. (c1) A boat is rafted only if its owner has ticked that they are happy to raft.

fairlead/c1b: a booked visitor who has not yet arrived
1. (c1) The skipper is texted at 17:00 to ask whether they are still coming.
2. (c1) The berth is released at 19:00.
3. (c1) A skipper who has answered that they are late keeps the berth.
4. (c1) A release does not cancel the booking; the boat gets another berth if it turns up.

fairlead/c2a: gate keys handed to visiting boats
1. (c2) A visitor's fob stops working at noon on the departure day.
2. (c2) A visiting boat gets no more than two fobs.
3. (c2) A fob reported lost is disabled at once, while the boat's other fob keeps working.

fairlead/c2b: boats that come in while the office is shut
1. (c2) Self check-in assigns only berths marked as easy.
2. (c2) If no easy berth is free the boat is sent to the reception pontoon and never told there is no room.
3. (c2) The harbour master gets the list of night arrivals at 07:00 and is not alerted during the night.

fairlead/c3a: which berths a boat is offered given its size and shape
1. (c3) The depth at lowest water must be at least the boat's draught plus 50 cm.
2. (c1) The boat's beam plus 40 cm must fit the finger gap.
3. (c3) Multihulls are offered only hammerhead berths.
A. (c1, replaced) The depth at lowest water must be at least the boat's draught plus 30 cm.

fairlead/c3b: boats still in the marina after their stay has ended
1. (c3) A stay is flagged on the office tablet from 14:00 on the departure day, with nothing done to the boat automatically.
2. (c3) On a day with a gale warning no stay is flagged.
3. (c3) If the berth is booked by another that evening, the newcomer is moved and not the boat already there.

fairlead/c4a: who is offered an annual berth when one falls free
1. (c1) Offers go by the date of joining the list, oldest first.
2. (c4) A boat more than 2 m shorter than the free berth is skipped.
3. (c4) An offer lapses after 10 days.
4. (c4) After the first refusal or lapse the applicant keeps their place.
5. (c4) After the second refusal or lapse the applicant goes to the bottom of the list.
A. (c1, replaced) An offer lapses after 14 days.

fairlead/c4b: people who live on their boats in the marina
1. (c4) No more than 12 boats may be liveaboards.
2. (c4) Further requests wait in their own queue by the date asked.
3. (c4) No liveaboard is placed on pontoon A.
4. (c4) Sleeping aboard more than 3 nights a week over the winter makes someone a liveaboard.

fairlead/c5a: letting an annual holder's berth while they are away
1. (c2) A visitor in a holder's berth must leave the day before the holder is due back.
2. (c5) A holder returning early with less than 48 hours' notice is given a spare berth and the visitor stays.
3. (c5) A berth is let only if the holder is away at least three nights.
4. (c5) A berth is never let unless its holder has opted in.

fairlead/c5b: closing berths while pontoon work is done
1. (c5) Visitors in closed berths are moved automatically, but annual holders are only listed to be phoned.
2. (c5) When the work barge is used the facing berths are closed too.
3. (c5) A closure lasts until someone marks the berth inspected, even past its end date.

fairlead/c6a: booking the crane to lift boats out
1. (c6) From November to February the first lift is at 09:00 and the last at 14:00, otherwise 08:00 and 15:00.
2. (c3) No boat is lifted unless the owner or someone for them is there.
3. (c6) A boat over 10 tonnes takes two consecutive one-hour slots.
4. (c6) Lifts stopped by wind over 20 knots go to the front of the next free day and are not cancelled.
A. (c3, replaced) All year the first lift is at 08:00 and the last at 15:00.

fairlead/c6b: the racks where small tenders are stored
1. (c6) Every rack space runs out on 31 March, whenever it started.
2. (c6) Only berth contract holders get a space, one per contract.
3. (c6) An unrenewed dinghy is tagged and moved to the compound after 60 days.
4. (c6) A dinghy is never scrapped.

Notes from c1:
#68 On the new laptop, the pg gem fails to build until the Postgres client library is installed and bundler is pointed at its pg_config.
#70 A berth is offered only if the boat's beam plus 40 cm fits the finger gap, for fenders.
#71 At most three boats may be rafted deep on a wall berth.
#72 A rafted outer boat is never longer than the boat it is tied to.
#73 A boat is rafted on a wall berth only if its owner has ticked that they are happy to raft.
#74 Rafted boats are ordered by departure day, so whichever boat leaves first goes on the outside.
#75 On the new laptop, a newer Postgres writes one extra line into schema.rb, which is left out of commits.
#76 Visitors with a berth booking who have not arrived are texted at 17:00 asking whether they are still coming.
#77 A visitor berth is released at 19:00 if the visitor has not arrived and has not said they are running late.
#78 A visitor berth is held and not released when the visitor has said they are running late, because late arrival from tide and wind is normal.
#79 When a visitor berth has been released and the visitor then arrives, the booking is kept and they are given another berth, never cancelled.
#80 The new laptop has no Chrome installed, so the system tests run on headless Firefox.

Notes from c2:
#118 The office tablet's browser cached the arrivals page and showed yesterday's arrivals; the page is set not to store that view.
#119 Visitor gate fobs are tied to their boat's stay and expire at 12:00 on the departure day, not at the minute the stay ends, because people shower first.
#120 A visiting boat can have at most two gate fobs.
#121 A gate fob reported lost is disabled immediately, but the other fob on that boat is never switched off, because the people from that boat are still on the pontoon.
#122 When no berth is free for a self check-in at night, the visitor is sent to the reception pontoon, and nobody is told there is no room.
#123 The harbour master receives the night's arrivals as a list at 07:00, not as an alert during the night.
#124 The team wants annual holders' berths that sit empty while they are cruising for weeks to be let to visitors.
#125 A visitor's let of an annual holder's berth must end at least one day before the holder's return date, so the visitor is out the day before the holder is due back, not on the same day.

Notes from c3:
#193 The arrival-date-in-the-past tests failed about one run in five because the factory used today's date in UTC while the model compared in local time, so they failed just after midnight UTC; the fix was to use Date.current in both.
#194 Multihulls are offered hammerhead berths only and are never put in a finger berth, even where beam plus clearance looks like it fits, because their beam plus clearance is wider than any finger gap.
#195 A berth is offered only if its lowest-water depth is at least the boat's draught plus 50 cm, raised from 30 cm because of silt. Until 2026-09-20: lowest-water depth at least draught plus 30 cm.
#196 Berth codes are sorted by pontoon letter and then by the number as an integer, so A2 comes before A10.
#197 A Brakeman mass assignment warning came from one controller that permitted every parameter, and it was fixed by listing the fields that controller accepts.
#198 The app keeps importmap rather than adding a bundler or build step, because it has little JavaScript.
#199 Overstaying boats are flagged on the office tablet from 14:00 on their departure day, and nothing happens to the boat automatically, such as charging or reassigning.
#200 No overstay flags are shown on a day with a gale warning, and the office can set that per day with a switch, because nobody should be pushed out in a gale.
#201 When a berth is booked by someone else that evening, the incoming booking is given a different berth and the boat already in place is never asked to move.
#202 The boat form's turbo frame reloaded the whole page because the frame ids did not match between the two views.
#203 Crane slots are one hour each, the first starting at 08:00 and the last at 15:00.
#204 Each crane slot holds one boat.
#205 A boat is lifted by crane only if its owner or someone for them is there, so a crane booking must name who will attend.
#206 The crane booking requires the name of who will attend.

Notes from c4:
#217 The nightly plan export on the server used 2 GB because it loaded every stay ever into memory, so it now works through the stays in batches.
#218 Offers from the annual berth waiting list go to the longest-waiting boat that fits, and a boat more than 2 m shorter than the berth is skipped, because the committee found strict join-date order offered a 12 m berth to a 7 m boat. Until 2026-10-06: offers went to the oldest join date first, regardless of boat size.
#219 Someone offered an annual berth from the waiting list has 10 days to say yes before the offer lapses, because 14 days left the berth empty too long. Until 2026-10-06: 14 days to say yes.
#220 A lapsed waiting list offer counts the same as a refusal.
#221 A second refusal or lapse of a waiting list offer moves that boat's join date to today, which puts it at the bottom of the list.
#222 A waiting list member who turns down an offer keeps their place the first time.
#223 The rubocop method length limit is 20 lines, raised from 10 at the team's request (from .rubocop.yml)
#224 The council requires liveaboards to be limited in number.
#225 Liveaboard annual contracts are capped at 12 boats, which is the planning condition.
#226 Requests beyond the 12 liveaboard boats go into their own liveaboard queue, ordered by date asked.
#227 Liveaboards are never placed on pontoon A, because it is in view of the houses and the neighbours complain.
#228 A person counts as a liveaboard if they sleep aboard more than 3 nights a week over the winter.

Notes from c5:
#239 Staging's database was copied from live but its uploaded files were not, so boat photos fail there with ActiveStorage::FileNotFoundError.
#240 A holder returning early must give 48 hours' notice; with less notice the holder is given a spare berth until the let ends and the visitor stays put.
#241 An annual holder's berth is offered to visitors only when the holder is away for at least 3 nights, because shorter absences are not worth the hassle.
#242 Subletting of an annual holder's berth is off by default and is allowed only when the holder opts in.
#243 A Stimulus controller registered both by hand and by the automatic loader makes the JavaScript console report it as registered twice, so only the loader registration is kept.
#244 ERB templates are linted with erb_lint, which is in the Gemfile with its own small config.
#245 Pontoon C is getting new planks in November 2026, so parts of it need to be closed.
#246 When a berth is closed, visitors in it are moved automatically, but annual holders are never moved and are listed for the developer to phone one by one.
#247 When the work barge is to pass, closing a berth also closes the berths opposite it on the same fairway, because the work barge is 4 m wide and nothing gets past.
#248 A berth closure does not end on its end date by itself; it stays closed until someone marks it inspected, because planks have been late before.
#249 The Ruby version is set in .ruby-version, which the Gemfile reads.

Notes from c6:
#348 Deprecation warnings are silenced in the test environment only, so they still show in development.
#349 From November to February the first crane lift is at 09:00 and the last at 14:00, because nobody can see the slings in December; the rest of the year runs 08:00 to 15:00.
#350 Boats over 10 tonnes take two consecutive crane slots, because otherwise their lifts get rushed.
#351 Crane lifts do not happen when wind is over 20 knots, and those bookings move to the top of the next free day rather than being cancelled.
#352 The health check endpoint returned 500 after the merge because it queried the old table name.
#353 The server's Puma runs two workers, set by WEB_CONCURRENCY=2 in the service file, because WEB_CONCURRENCY was unset and so defaulted to one.
#354 The server has comfortable memory room for the second Puma worker.
#355 Dinghy rack space renewals run for a year and all end on 31 March, whenever the space was started.
#356 Dinghy rack spaces are only for people with a berth contract, and each contract gets one space.
#357 An unrenewed dinghy on a rack is tagged, and it is moved to the compound after 60 days.
#358 Unrenewed dinghies are never scrapped, because someone always turns up to claim them.

# standpipe

standpipe/c1a: how members answer an alarm and how the officer sees the answers
1. (c1) A member answers coming with one of exactly three arrival choices: under 5 minutes, under 10 minutes or later.
2. (c1) Members who answer later are not counted as coming and are shown greyed at the bottom of the officer's list.
3. (c1) When a member changes from coming to no, the officer's phone buzzes.

standpipe/c1b: when a breathing apparatus set may go back onto the truck
1. (c1) A 300 bar cylinder below 270 bar is not ready and is put on the refill list automatically.
2. (c1) The cylinder check needs two different logins, one that reads the gauge and one that confirms.
3. (c1) A set used on an incident stays off the truck until the mask wash is logged, even if the pressure is fine.

standpipe/c2a: how the testing of fire hoses is recorded and judged
1. (c2) Each hose test is entered singly after its tag number is scanned or typed, with no ticking of many at once.
2. (c2) A repaired hose counts as untested regardless of its last test date.
3. (c2) A hose that fails two tests in a row is scrapped and cannot be put back into service.

standpipe/c2b: finishing an incident report and what may happen to it afterwards
1. (c2) Once the officer in charge signs a report, the original text stays and only dated, named additions are possible.
2. (c2) A report cannot be signed while any attendee has no time out.
3. (c2) Casualty names are left out of the PDF sent to the council and appear only in the brigade's copy.

standpipe/c3a: what the system does when too few members answer an alarm
1. (c3) Structure fires and road accidents need 9 coming and all other alarm types need 4.
2. (c3) The second page goes out after 3 minutes for structure fires and road accidents and after 4 minutes for other types.
3. (c1) The second page goes only to members who have not answered, so nobody who declined is paged again.
4. (c3) For structure fires and road accidents still short 3 minutes after the second page, the neighbouring brigade is paged.
A. (c1, replaced) The second page goes out after 4 minutes if fewer than 6 members have said coming, whatever the alarm type.

standpipe/c3b: the attendance certificate a member can give to their employer
1. (c3) The certificate shows name, date and times but not the kind or place of the incident.
2. (c3) The end time on the certificate is the time out plus 30 minutes.
3. (c3) Certificates are given only for callouts on weekdays between 06:00 and 18:00, never for drills.

standpipe/c4a: which members may be assigned to wear breathing apparatus
1. (c1) A member whose yearly medical is out of date is blocked from being assigned as a wearer, not merely warned.
2. (c4) An overdue medical has 28 days of grace only if a new appointment date has been entered.
3. (c4) A wearer without a smoke house run in the last 12 months is blocked, with no grace.

standpipe/c4b: how members of the youth section are treated by the software
1. (c4) Members under 18 are never paged, not even with test pages.
2. (c4) Youth members' phone numbers are visible only to the two youth leaders, not even to the chief.
3. (c4) A youth member who turns 18 is treated as youth until the chief admits them.

standpipe/c5a: how often hydrants are inspected and what an inspection allows
1. (c5) Hydrants in the industrial estate are due every 6 months and all others yearly.
2. (c2) The due list is grouped by street so that a crew can walk it.
3. (c5) A hydrant that was not accessible does not count as inspected and returns to the list after 14 days.
4. (c5) Flushing is blocked only when the forecast low is under 2 degrees.
A. (c2, replaced) No hydrant is flushed from November to March.

standpipe/c5b: keeping track of the handheld radios around a callout
1. (c5) Each radio is assigned to a seat in the truck, not to a person.
2. (c5) A truck cannot be set to ready until all its radios are ticked back in.
3. (c5) A spare replacing a broken radio takes over the broken radio's number.

standpipe/c6a: knowing whether enough people are around in the daytime
1. (c3) Availability is shown only as in or out, without any reason.
2. (c6) The officer is warned on a weekday daytime only when no driver licensed for the big truck is in.
3. (c6) A member who has not confirmed their pattern for 8 weeks counts as out, after a reminder a week before.
4. (c3) A member who never filled in availability counts as out.
A. (c3, replaced) The officer is warned when a weekday daytime has fewer than 2 drivers in.

standpipe/c6b: how seats on the truck are filled when it leaves
1. (c6) The driver and commander seats are filled first by qualification and the rest in order of arrival.
2. (c6) A probationer never sits in a breathing apparatus seat and always has an experienced member next to them.
3. (c6) A missing commander does not stop the truck; the most senior person is shown as acting.

Notes from c1:
#25 The Gradle build of the app failed with 'duplicate class kotlin.collections.jdk8' because two versions of the Kotlin standard library were pulled in, one through the old push library, and aligning both on the Kotlin plugin version fixed it.
#26 The Go server is on Go 1.22, as stated in go.mod, and the Dockerfile builds with the same version.
#28 Members who have declined a callout must never be paged again.
#29 Callout replies are limited to three buttons, under 5, under 10 and later, instead of typed text, because typing with boots in one hand does not work.
#30 A 'later' reply does not count towards the number of members coming and is shown greyed at the bottom of the officers' list.
#31 When a member changes a reply from coming to no, the officer's phone vibrates and the name is marked in red, because a silently updated list once left the team short.
#32 BA cylinders are 300 bar, and any cylinder under 270 bar is not ready and goes onto the refill list automatically.
#33 The text of the BA check form is in res/values/strings.xml.
#34 The BA cylinder check needs two people, one who reads the gauge and one who confirms, and the two must use different logins.
#35 A BA set used on an incident cannot go back on the truck, whatever its pressure, until its mask has been washed and the wash logged.

Notes from c2:
#83 The server log viewer shows timestamps in local time, while stored values stay in UTC so that the clock change causes no gaps, because UTC confused the secretary.
#84 The hose test screen has no select-all, and each hose must be tested individually by its own tag number, scanned or typed, because a burst hose once showed as tested when someone ticked the whole rack.
#85 The hose scanner screen stayed black on a phone because the camera permission was declared but never requested at runtime, so the screen now asks for it before opening the preview.
#86 A hose that has been repaired, such as with a new coupling, counts as untested whatever its test date says.
#87 A hose that fails two consecutive tests is marked scrapped, and nobody may change its status back to in service.
#88 The docker compose setup maps the Postgres container to host port 5433 instead of 5432, because a local Postgres already uses 5432 on the developer's machine.
#89 An incident report is locked when the officer in charge signs it, after which only dated and named additions may be made and the original text stays, because the chief once found a report edited three weeks after the insurer had it.
#90 An incident report cannot be signed while any attendee has no time out, and the refusal names who is missing, because hours were being lost that way.
#91 Casualty names must not appear in the PDF sent to the council, though the brigade's own copy keeps them.
#92 The built-in PDF font lacks the character ü and shows a box for it, so the PDF export uses an embedded font with the full Latin range.
#93 Each hydrant inspection records whether the hydrant was opened (yes or no), whether its cap is ok, and whether it was flushed.
#95 Hydrants must not be flushed from November to March, because the water freezes on the road, so the flushed field is disabled in those months.
#96 A hydrant found defective must show in red on the map as soon as its inspection is saved.

Notes from c3:
#171 The offline map tiles keep the two highest zoom levels only for the village, not the whole district, so the download is about 90 MB, because 400 MB is too much for old phones.
#172 The second page of a callout goes out only when fewer than 9 members have said coming for structure fires and road accidents, and fewer than 4 for all other alarm types.
#173 The second page goes out 3 minutes after the first page for structure fires and road accidents, and 4 minutes after the first page for all other alarm types. Until 2026-09-12: second page sent 6 minutes after the first page for every alarm type. Until 2026-09-04: repeat sent 10 minutes after the first page. Until 2026-07-24: second page sent 4 minutes after the first if fewer than 6 had said coming.
#174 For structure fires and road accidents, if there is still a shortfall 3 minutes after the second page, the neighbouring brigade is paged; this does not apply to other alarm types.
#175 The gateway's Python test was flaky because it slept for a fixed second hoping the serial mock had answered, and waiting on the reply instead of sleeping made it pass.
#176 The certificate of attendance for callout members shows only name, date, and from and to times, and never the type or place of the incident, because the members' employers have no business knowing it.
#177 The end time on the attendance certificate is the member's time out plus 30 minutes, to allow for washing and changing.
#178 The attendance certificate is offered only for callouts on weekdays between 06:00 and 18:00, and never for drills.
#179 Other members see only whether a member is in or out, never the reason for being away, and a member who never filled in availability counts as out.

Notes from c4:
#258 A member whose yearly medical is overdue gets 28 more days as a breathing apparatus wearer only if a new medical appointment date is entered; with no appointment there is no grace. Until 2026-10-18: a member with an out-of-date yearly medical was blocked from wearer assignment at once, with no grace.
#259 A breathing apparatus wearer needs a smoke house run within every 12 months, and a missing or overdue run blocks assignment as a wearer with no grace period.
#260 Members under 18 are never paged, not even by test pages, so they are removed from every page. Until 2026-10-18: every member, away or not, gets pages for an incident tagged major.
#261 The phone numbers of youth members are visible only to the two youth leaders, not to anyone else, not even the chief.
#262 The developer's Mac has no x86 accelerator, so the Android emulator needs an arm64 image.
#263 A youth member who turns 18 stays treated as a youth member until the chief admits them; turning 18 changes nothing by itself.
#264 The app version shown in the footer is 1.3, read from the build config and not hard coded.

Notes from c5:
#329 During the yearly hydrant walk, six hydrants under parked cars or snow were wrongly marked as checked.
#330 A hydrant recorded as 'not accessible' does not count as inspected and returns to the due list after 14 days.
#331 Hydrants in the industrial estate are due every 6 months because the insurer wants that, and the other hydrants stay yearly. Until 2026-11-24: each hydrant inspected once a year.
#332 The database connection pool size is fixed at 10, and a TODO in db.go asks for it to be made configurable.
#333 Flushing is blocked when the forecast low is below 2 °C in any month, not by calendar season, because a 12 degree week in winter was wrongly blocked by the old winter rule.
#334 The forecast low used for the flushing block comes from the forecast the server already fetches for the officer's dashboard.
#335 Three handheld radios have been missing since the barn fire, and nobody knows who had them.
#336 Each radio belongs to a seat rather than a person, so whoever sits in that seat holds the radio; for example radio 1 lives with the driver seat.
#337 A truck stays not ready until every one of its radios has been ticked back in.
#338 A spare radio that stands in for a broken radio takes over the broken radio's number so call signs stay the same.
#339 The linter check that requires a comment on every exported function is turned off.

Notes from c6:
#340 The duty officer gets a warning for a weekday daytime slot only when no driver licensed for the large truck is available, because one such driver is enough and a van licence does not count. Until 2026-11-28: fewer than 2 drivers available on a weekday daytime slot.
#341 The Android app's Android Gradle Plugin was upgraded to the version Android Studio suggested, after the build passed on a trial branch.
#342 A member's availability pattern counts as out after 8 weeks without confirming, and the member is reminded one week before that.
#343 The Android app kept location updates running after its map screen was left, which drained batteries, so they now stop when that screen closes.
#344 The seating logic fills the driver seat and the commander seat first from qualified arrivals, then the remaining seats in order of arrival at the station.
#345 A probationer is never seated in either of the two BA seats, and is seated on the truck only beside an experienced member.
#346 If there is no qualified commander the truck still departs, and the most senior person aboard is shown as acting commander rather than blocking departure.
#347 The seating tests took 40 seconds because one test started a real database, and they run in about 3 seconds with an in-memory store.

# theodolite

theodolite/c1a: which satellite observations may be used to establish a point
1. (c1) Float solutions are never used in computations but are kept and shown greyed.
2. (c1) A boundary point needs two fixed sessions at least 30 minutes apart.
3. (c1) Sessions that differ by more than 3 cm are not averaged, and the point must be observed again.

theodolite/c1b: how new and repeat jobs are numbered
1. (c1) Job numbers are the year and a four-digit number, restarting each January.
2. (c1) A cancelled job keeps its number, which is never reused.
3. (c1) A follow-up job on the same parcel takes the old number with /2, /3 and so on.

theodolite/c2a: how codes typed in the field are treated on import
1. (c2) A code not on the fixed list stops the import and asks, and nothing goes to a miscellaneous layer.
2. (c2) Codes for found boundary marks end in F and for marks set by the office in S, never interchanged.
3. (c2) The code as typed in the field stays on the point alongside the mapped code.

theodolite/c2b: what happens when a total station is due for servicing
1. (c2) Data from an overdue instrument is imported but stamped uncalibrated and cannot go on a signed plan.
2. (c2) Calibration lasts 12 months, but a dropped instrument is overdue from that moment.
3. (c2) The warning appears 45 days before calibration is due.

theodolite/c3a: what the coordinate file handed to clients contains
1. (c1) Coordinates are exported in the national grid, never as latitude and longitude.
2. (c3) The council planning department gets three decimals and every other client two.
3. (c1) Heights are included only if the client ordered a height survey.
4. (c3) Only points approved by a second person are exported.
5. (c3) The file starts with a line giving the job number and the date measured, not the date exported.
A. (c1, replaced) Every client export is rounded to two decimals.

theodolite/c3b: how changes to issued plans are tracked and shown
1. (c3) Revisions are lettered, skipping I and O.
2. (c3) An issued revision is frozen, and even a typo fix gets a new letter.
3. (c3) An older revision reprinted from the archive carries SUPERSEDED across it.

theodolite/c4a: when the program accepts a traverse for adjustment
1. (c4) The linear misclosure limit is 1:10000 for boundary work and 1:5000 for topographic work.
2. (c2) Only traverses that start and end on known points are adjusted.
3. (c4) An angular misclosure above 10 seconds times the root of the number of stations is refused.
4. (c4) A refusal names the leg most likely to hold the blunder.
A. (c2, replaced) Any traverse with a misclosure worse than 1:10000 is not adjusted.

theodolite/c4b: bringing the office's old paper plans into the map
1. (c4) Each scan needs a year and a surveyor, with unknown typed out rather than left blank.
2. (c4) Nobody can snap to a scan or take coordinates from it.
3. (c4) The original TIFF is kept untouched and a smaller copy is shown on screen.

theodolite/c5a: how the condition of control points affects their use
1. (c3) Destroyed points stay in the register but cannot be picked for new work.
2. (c5) Without a visit, pillars become doubtful after 5 years and nails and pegs after 1 year.
3. (c5) A doubtful point is usable only after a check against a second control point with the difference typed in.
4. (c5) A visit cannot be recorded without a photo.
A. (c3, replaced) Any control point not visited for 2 years shows as doubtful.

theodolite/c5b: how field crews record the time spent on jobs
1. (c5) A day sheet can be entered until 10:00 the next morning, after which Stefan has to unlock it.
2. (c5) Travel time is counted from the office even when the crew drives from home.
3. (c5) Time is rounded up to quarter hours once per job, not for each entry.

theodolite/c6a: inviting neighbouring owners to a boundary meeting
1. (c6) Owners with an address abroad get 28 days' notice and all others 14.
2. (c4) Owners of parcels across a road are invited as well as those of touching parcels.
3. (c6) No invitations are made from owner data older than 30 days.
4. (c6) Each co-owner gets a separate invitation, even at the same address.
A. (c4, replaced) Every neighbour can be given a meeting date 14 days after the invitation, wherever they live.

theodolite/c6b: preparing drone point clouds for viewing and export
1. (c6) The cloud is thinned to one point per 10 cm except within 2 m of a boundary line.
2. (c6) Thinning keeps the lowest point of each cell, not an average.
3. (c6) Anything exported from a flight without ground control is marked NOT SURVEY GRADE in red.

Notes from c1:
#15 The GNSS importer rejects float-solution observations and never deletes them, keeping them greyed out so the team can see where rhea stood, after rhea staked a corner from a float solution 40cm out, and float observations must not be used in any computation.
#16 The GNSS receiver writes an invisible marker at the start of each file, which is harmless.
#17 A boundary point needs two fixed sessions at least 30 minutes apart, with different satellites overhead, to count as measured.
#18 When the two fixed sessions of a boundary point differ by more than 3cm, neither is used and no average is taken, so someone has to observe the point again.
#19 Internal jobs can have no client, so job.Client may be null for them.
#20 Job numbers take the form year-number, such as 26-0214, and restart each January.
#21 A cancelled job keeps its job number and that number must never be reused, because paper folders carry it written on.
#22 A follow-up job on the same parcel takes the old job number with /2, /3 and so on, so that the history can be found.
#24 Heights go into client exports only when the client ordered a height survey, because otherwise people build off them.

Notes from c2:
#107 Field codes are mapped to a fixed code list.
#108 An unknown field code must stop the import and ask which listed code is meant, and must never go into a silent miscellaneous layer, because items disappear there.
#109 The fixed field code list is kept in a database table, filled by a seed script in the repository.
#110 Field codes for found boundary marks end in F and codes for marks the team set end in S, and the two must never be mixed up because the difference is legal.
#111 The raw field code as typed is kept on the point even after mapping, stored beside the mapped code and never overwritten.
#112 The old total station was used for 2 months while out of calibration, which is why the import rules for overdue instruments were set.
#113 Data from a total station past its calibration date is imported with every point stamped uncalibrated, and such points cannot go on a signed plan, because blocking the import would lose a day's work.
#114 Total stations need calibration every 12 months, and an instrument that has been dropped or knocked is overdue from that moment.
#115 The calibration-due warning appears 45 days before a total station's calibration is due, because the service place is slow.
#117 A traverse must start and end on known points to be adjusted, and open traverses may be viewed but are never adjusted.

Notes from c3:
#181 The council planning department receives coordinates with three decimals in its export, while all other clients keep two decimals. Until 2026-09-14: all client exports give national grid coordinates to two decimals.
#182 Every export begins with a header line giving the job number and the survey date measured, not the date the export was made.
#183 Unchecked points must never leave the office, and only points approved by a second person may be exported.
#184 A point with no layer is written to DXF layer 0 with a warning in the log, so the DXF writer does not crash.
#185 Drawing revisions are lettered A, B, C and so on, skipping I and O because they look like numbers.
#186 The PDF library used is PDFsharp, referenced from the drawing project only.
#187 An issued drawing revision is frozen, and any change, even a typo, requires a new revision letter.
#188 When an earlier revision is reprinted from the archive, SUPERSEDED is printed diagonally across it.
#189 PDFsharp is not upgraded to its newer version, because the newer version changes the licence.
#190 The control point the team keeps using is the nail by the post office, which has since been tarmacked over.
#191 A destroyed control point stays in the register but cannot be selected for new jobs.

Notes from c4:
#285 Boundary traverses are refused adjustment when their linear misclosure is worse than 1:10000, while topographic traverses are accepted up to 1:5000, because rough ground and short legs on the quarry job made 1:10000 unreachable. Until 2026-10-31: all traverses were refused adjustment when linear misclosure was worse than 1:10000.
#286 Geometry calculations use double rather than decimal, because double's error is far below anything measurable and decimal would only slow them down.
#287 A traverse whose angular misclosure is more than 10 seconds times the square root of the number of stations is refused adjustment, and angular misclosure is checked separately from linear misclosure.
#288 When a traverse adjustment is refused, the refusal names the leg whose bearing best matches the direction of the misclosure, rather than giving a bare refusal.
#289 Scanned old paper plans must record the year of the plan and the surveyor's name, and where either is unknown the user must type 'unknown' explicitly, because blank fields are not allowed.
#290 Scanned plans are for looking only: nobody may snap to them or take coordinates from them, because the paper shrank.
#291 The original TIFF of each scanned plan is kept unmodified, and the map shows a smaller copy on screen.
#292 Neighbours invited to a boundary meeting must get 14 days' notice, so the program must not allow a meeting date less than 14 days after the invitations are sent.
#293 ST_Touches in PostGIS uses the spatial index, applying the bounding box test first.
#294 The boundary meeting invitation list includes owners of parcels directly across a road as well as owners of touching parcels.
#295 The database backup was about 3.1 GB on 2026-10-31, most of it the new scans.

Notes from c5:
#319 The plot job hung on big sheets because it rendered the whole page to a bitmap at 1200 dpi before sending, and sending it as vectors avoids that.
#320 A control point of the concrete pillar kind is automatically marked doubtful after five years without a visit, and a nail or peg after one year, because a two-year limit for all marks marked half the village doubtful. Until 2026-11-22: every control point marked doubtful after two years without a visit.
#321 A doubtful control point can be selected for use only after it has been checked against a second control point and the difference typed in and recorded.
#322 A control point visit can only be saved with a photo of the mark, because otherwise people click visited from the van.
#323 The command dotnet ef migrations list shows the migrations in order, with the newest on the last line.
#324 Crews write their day sheets on Friday from memory.
#325 Day sheet entries can be made on the same day or until 10:00 the next morning, and after that Stefan must unlock the day.
#326 The XAML designer showing 'type not found' while the project builds is caused by a stale assembly, and cleaning the solution and reopening the view clears it.
#327 Day sheet travel time is counted from the office to the site even when the crew drives from home, because that is what the client contracts say.
#328 Day sheet times are summed per job and day and rounded up once to the next quarter hour, not rounded per entry, so four short visits do not count as one hour.

Notes from c6:
#359 Invitations are refused unless the owner data was fetched within the last 30 days, because an invitation once went to a man who had died in 2024.
#360 Owner names for boundary invitations come from a cached copy of the land register.
#361 Owners with an address abroad need 28 days' notice before a boundary meeting, because 14 days was too short for people living abroad, while other owners keep 14 days.
#362 Every co-owner of a parcel gets a separate boundary meeting invitation, even when they share an address, because a court once threw one out.
#363 The date unit test failed only on the 31st because the next-month-same-day date was built by hand; it was replaced with AddMonths and passes.
#364 The laspy library is pinned at version 2.5 in requirements.txt.
#365 The display copy of drone point clouds is thinned to one point per 10 cm, but every point within 2 m of any boundary line is kept.
#366 The point cloud script raised a MemoryError on a large drone cloud because it read the whole cloud at once, so it now processes the cloud in chunks of a million points.
#367 When thinning drone point clouds, each cell keeps its lowest point rather than an average, so the result shows ground rather than grass.
#368 Any export from a drone flight without ground control is marked NOT SURVEY GRADE in large red letters.

# welt

welt/c1a: how shoes are tagged at intake and matched at handover
1. (c1) Each shoe gets its own tag made of the ticket number and L or R.
2. (c1) A ticket cannot be closed at handover unless the scanned tags match it.
3. (c1) A job counts as a single shoe only if the clerk ticks that at intake.

welt/c1b: how heel raise heights are entered for orthopaedic work
1. (c1) Raise heights are entered in millimetres only, never centimetres.
2. (c1) A raise over 30 mm needs a master's countersignature before it goes to the bench.
3. (c1) Left and right are both required, and zero is allowed but blank is not.

welt/c2a: when glued work may be handed back to the customer
1. (c2) Glued work cannot be handed out until 24 hours after the gluing step.
2. (c2) Stitched work without a glued sole is not held.
3. (c2) The clerk has no way to override the hold.

welt/c3a: which foot scans are accepted for making a pair of lasts
1. (c3) A scan whose feet differ in length by more than 6 mm is rejected for a rescan.
2. (c3) That check is skipped when the ticket says the difference is known.
3. (c3) A scan taken sitting cannot be used to make a last.

welt/c3b: the order in which jobs are put before the bench
1. (c3) Orthopaedic jobs always come before ordinary repairs.
2. (c3) While-you-wait jobs go ahead of everything else.
3. (c3) No more than 2 while-you-wait jobs may be queued, and a third is offered the next day.

welt/c4a: what happens to finished shoes that nobody comes to collect
1. (c4) Reminders are sent 2 weeks and 6 weeks after the shoes are ready.
2. (c4) After 6 months shoes go to charity only once a person confirms it.
3. (c4) Orthopaedic footwear is never given to charity.
4. (c1) No reminder is sent to a customer who has another job still open with the workshop.
A. (c1, replaced) One reminder is sent 4 weeks after the shoes are ready.

welt/c4b: what happens when a repair turns out to need more work
1. (c4) Extra work of up to 10 euro above the estimate is done without asking.
2. (c4) Above that the job is parked until the customer agrees, and who agreed and when is noted.
3. (c4) With no answer in 5 working days the shoe is closed up and no opening fee is charged.

welt/c5a: how fitting appointments are booked for orthopaedic customers
1. (c5) A first fitting takes 75 minutes and a follow-up 45.
2. (c5) A first fitting cannot start after 16:00.
3. (c2) Only Petra or Jonas can be booked for fittings.
A. (c2, replaced) Every fitting slot is 45 minutes long.

welt/c5b: which doctor's prescriptions the counter accepts for new work
1. (c5) A prescription dated more than 28 days before intake is refused.
2. (c5) Its age is counted to the day of intake, not to when work starts.
3. (c5) No work order is created without an image of the prescription attached.

welt/c6a: how a repair that comes back again is handled and priced
1. (c3) A redo can be free only if the shoe comes back within 3 months.
2. (c6) Only a fault in the workshop's work is free, and normal wear is charged.
3. (c6) Petra or Jonas, never the counter, judges whether it is fault or wear.
4. (c6) The redo is assigned to whoever did the original job.
A. (c3, replaced) Every repair that comes back within 3 months is redone for free.

welt/c6b: what to do when the chosen sole material is not there
1. (c6) A substitute sole must match in material as well as thickness and colour.
2. (c6) If nothing matches, the customer is rung and no sole is picked for them.
3. (c6) Orthopaedic jobs allow no substitute at all.
4. (c2) A changed sole is printed on the pickup slip so that the counter tells the customer.
A. (c2, replaced) Any sole of the same thickness and colour may be used as a substitute.

welt/c6c: how long a customer's lasts are kept and when reused
1. (c6) Lasts are kept for 5 years after the customer's latest order.
2. (c6) A last whose scan is older than 2 years is not reused without a new scan.
3. (c6) For customers under 16 the scan is too old after 6 months.

Notes from c1:
#1 A customer was once handed one boot of theirs and one belonging to someone else, both brown and the same size.
#2 Each shoe gets its own tag made of the ticket number plus L or R, instead of one tag for the whole job.
#3 Intake prints two tags per pair, for example 2041-L and 2041-R.
#4 At handover both shoe tags are scanned, and a mismatch stops the ticket from being closed.
#5 For single shoes, such as after an amputation or when only one heel broke, one tag is used only when the clerk ticks 'single' at intake, and it is never assumed.
#6 A heel raise was once typed as 15 instead of 1.5, and petra nearly built it.
#7 Heel raise measurements are in millimetres only, with no centimetres anywhere in the app.
#8 The heel raise field is labelled mm, accepts whole numbers, and old centimetre entries were converted to millimetres.
#9 A heel raise over 30 mm must be countersigned by petra or a master before the job goes to the bench.
#10 Left and right heel raises are two separate fields that must both be filled in, with 0 accepted and blank not accepted.
#12 The shelf reminder is skipped for any customer who has another open ticket, because they will be in anyway and the reminder looks daft.
#13 The SMS sender has a test mode, Sms:DryRun, which when set to true writes messages to the log instead of sending them.
#14 Sms:DryRun is set to true in the development settings, so real people are not texted from the developer's machine.

Notes from c2:
#97 A ticket with a glued sole cannot be marked ready until 24 hours after the gluing step is logged, because a customer walked off with a resole whose sole came loose at the bus stop.
#98 Jobs with stitched welts and no glued sole are not held for the 24-hour gluing wait.
#99 The clerk cannot override the 24-hour gluing hold, because customers were arguing and giving in.
#100 The screen for a held ticket shows the time the hold ends, so the clerk can quote it to the customer.
#101 The label printer driver throws error 0x80004005 every Monday because the port handle goes stale over the weekend, so the app reopens the port and retries once before showing an error.
#102 Orthopaedic customers need a fitting, which until now was booked in a paper diary.
#104 The database migration runs on startup in debug builds only, so on the counter machine the database update command has to be run once by hand.
#106 The pickup slip prints a 'sole changed' line with what was fitted, so the counter staff tell the customer about a sole swap.

Notes from c3:
#152 A scan is rejected and must be taken again when the left and right foot lengths differ by more than 6 mm.
#153 A ticket marked with a known left-right length difference skips the 6 mm check, because some people just have a difference.
#154 Foot scans must be taken standing, the operator picks the posture before saving, and a sitting scan is refused for making lasts because sitting scans are useless.
#155 On the scanner laptop, the numpy conflict is avoided by pinning in requirements.txt the same numpy version the mesh library uses, because the mesh library pins an older numpy.
#156 The scan tool logs at INFO by default, and the --verbose switch shows the debug lines.
#157 Jonas does the easy heel jobs first on the bench.
#158 Orthopaedic jobs always go before repair jobs on the bench, because customers cannot walk without them.
#159 Heel tip jobs flagged 'while you wait' go to the very top of the bench queue, because they take 10 minutes.
#160 No more than 2 'while you wait' jobs may be in the bench queue at once, and a third is offered for the next day at the counter.
#162 The sample scan sample_left.stl was excluded by the ignore file, which made CI fail with 'file not found', so an exception for the test data was added.

Notes from c4:
#229 Postgres refused connections with 'too many clients already' because the scan tool opened one connection per file and never closed it, and the fix was a single pooled connection.
#230 The pickup reminder texts go out 2 weeks and then 6 weeks after the ticket is ready, replacing the single text at 4 weeks. Until 2026-10-08: one text sent 4 weeks after the ticket is ready.
#231 Tickets left on the shelf for 6 months go to the charity box only when a person confirms it, never automatically.
#232 Orthopaedic tickets are never sent to charity, however old they are, because someone may be in hospital needing them.
#233 The EF migration reported pending model changes on every build because a default value used the current time, so the default was moved into the database.
#234 The EF migration that moved the created default into the database is called FixCreatedDefault.
#235 Extra work that raises the ticket price by up to 10 euro over the estimate goes ahead without asking the customer.
#236 Extra work that raises the price by more than 10 euro parks the job until the customer agrees, a text being enough, and the clerk records who agreed and when.
#237 A parked job with no customer answer after 5 working days is closed up as it was, with the shoe reassembled and no opening fee charged.
#238 The parked status for jobs waiting on customer consent is 'awaiting_consent' in the ticket status column.

Notes from c5:
#296 First fittings are booked for 75 minutes and follow-up fittings for 45 minutes, because Petra ran over on fittings all week. Until 2026-11-13: a fitting takes 45 minutes.
#297 A first fitting may not start after 16:00, because feet are swollen by then and the shoe ends up loose; follow-up fittings are not restricted.
#298 The app hung for a few seconds on close because a background timer was never cancelled, and cancelling it on exit fixes this.
#299 A prescription is refused at intake when more than 28 days have passed from the doctor's date to the intake day, the age being counted at intake and not when work starts, because a backlog is not the customer's fault.
#300 A work order must never be created without an image of the paper prescription attached.
#301 Images attached to prescriptions are stored in the documents folder on the server, with the path kept on the ticket row.

Notes from c6:
#369 The CI runner has no printer port, so a dotnet test that waited for one hung on CI; that test uses a fake printer instead.
#370 A redo within 3 months of handover is free only when Petra or Jonas judge it a fault in the work; normal wear is charged, and the counter does not decide. Until 2026-12-14: any warranty redo within 3 months of handover was priced at zero.
#371 A new redo starts with the status 'to be judged', and only Petra or Jonas can mark it as a fault or as wear.
#372 A redo is assigned to the person who did the original job, so that person sees it.
#373 The solution has three projects: Core holds the domain types, Data the database access, and App the windows.
#374 The Data project must not reference App; the one enum it used from App was moved into Core and the reference removed.
#375 A replacement sole must match the sole chosen at intake in material, thickness and colour, and when no matching sole exists the customer is rung rather than a substitute being picked. Until 2026-12-14: a replacement sole needed only the same thickness and colour as the intake sole.
#376 Orthopaedic jobs never take a substitute sole, because the prescription names the sole.
#377 A pair of lasts is kept for 5 years after that customer's latest order, not after the lasts were made, because the shop threw out Mrs Lindgren's lasts and she ordered a second pair a week later.
#378 A new order on lasts whose scan is older than 2 years needs a rescan before the work order is released, because feet change.
#379 For customers under 16 the rescan is required once the scan is older than 6 months.
