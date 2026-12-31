
# counterweight

counterweight/c1a: how codes arriving from lift controllers turn into jobs
1. (c1) The same code from the same lift within 30 minutes stays one job with a repeat count.
2. (c1) Codes sent while the lift is in inspection mode are stored but open no job.
3. (c1) Overspeed governor and safety gear codes open a priority one job every time, without grouping.

counterweight/c2a: what happens when a lift is switched off and later restarted
1. (c2) Taking a lift out of service requires a reason from a fixed list and an expected return time.
2. (c2) If the expected return time passes with the lift still off, the dispatcher is alerted.
3. (c2) A lift returns to service only after a recorded full trip top to bottom with the doors checked on every floor.

counterweight/c3a: how a call about a passenger stuck in a lift is dispatched
1. (c3) A trapped-passenger call goes to the top of the queue and pages the mechanic nearest by drive time.
2. (c3) If it is not accepted within five minutes, the next mechanic and the on-call supervisor are paged.
3. (c1) A trapped-passenger job cannot be closed without the time the person got out.
A. (c1, replaced) A trapped-passenger call pages the mechanic whose round the building is on.

counterweight/c3b: how keys to motor rooms are handed out and tracked
1. (c3) Keys are scanned out and in at the cabinet and are never passed between mechanics in the field.
2. (c3) A key not back shows red at 18:00, except for the on-call mechanic, who has until 07:00 the next morning.
3. (c3) A lost key is reported to the building manager the same day.

counterweight/c4a: how the planner places routine maintenance visits in buildings
1. (c1) All lifts in one building are planned for the same day.
2. (c4) Two lifts in a building are never worked on in the same hour, so one keeps running.
3. (c4) Residential blocks get no visits from 07:00 to 09:00 or from 16:00 to 18:00.
4. (c4) A single-lift building with flagged wheelchair users gets five days' notice.

counterweight/c4b: what is measured on suspension ropes and what follows from it
1. (c4) Each rope has its diameter taken at three points and broken wires counted in the worst lay length.
2. (c4) A diameter 6 percent under nominal on any rope means replacing every rope on that lift.
3. (c4) A new set of ropes is measured again after three months.

counterweight/c5a: how a mechanic working alone is checked on
1. (c5) A check-in is due every 20 minutes in the shaft or pit and every 60 minutes elsewhere.
2. (c2) A missed check-in buzzes the phone and goes to the dispatcher five minutes later.
3. (c5) A lone job cannot be started with the phone's battery below 20 percent.
A. (c2, replaced) A lone mechanic checks in every 45 minutes.

counterweight/c5b: what the system does about a lift that keeps failing
1. (c5) Three callouts for the same component of a lift within 30 days make it a repeat fault, not counting vandalism.
2. (c5) The next callout on a repeat fault goes to a senior mechanic.
3. (c5) The flag clears only after 60 quiet days, not when a job is closed.

counterweight/c5c: the rules the on-call rota has to satisfy
1. (c5) The rota cannot be published unless there is always exactly one primary and one backup.
2. (c5) Nobody is primary more than seven nights in a row.
3. (c5) After a night call running past 02:00 the mechanic does not start before 10:00.

counterweight/c6a: how the availability figure in the monthly report is worked out
1. (c3) Planned maintenance time does not count against availability.
2. (c6) Time waiting on the customer and power cuts to the building are also left out.
3. (c6) The excluded hours are shown on a separate line.
4. (c3) The percentage has one decimal and is never rounded up.
A. (c3, replaced) All time off other than planned maintenance counts against availability.

counterweight/c6b: what follows from a lift's statutory inspection and its certificate
1. (c6) The office is warned 60 days and again 30 days before the certificate expires.
2. (c6) A lift with an expired certificate is taken out of service and nobody can override it.
3. (c6) Each defect in the report becomes its own job with the inspector's deadline.

counterweight/c6c: which messages building managers receive and what is in them
1. (c6) Managers are told of a lift going out of service, coming back, a trapped person and a lost key, not of every code.
2. (c6) Between 22:00 and 06:00 only trapped-person notices are sent and the rest wait.
3. (c6) A notice never names the trapped person or their flat.

Notes from c1:
#1 Repeated fault codes from the same lift with the same code within 30 min are grouped into one job, and the repeats are counted on that job.
#2 The codes.raw NATS consumer reported slow-consumer errors during bursts because its pending limit was too low; the limit was raised and messages are handled in batches.
#3 Fault codes received while a mechanic has a lift in inspection mode are stored against that lift and open no job, because they are the mechanic's own work.
#4 Overspeed governor and safety gear fault codes each open a priority one job on every occurrence and are never grouped.
#6 A trapped-passenger job cannot be closed without the time the person actually got out, because customers ask for that time.
#7 Maintenance visits are planned so that all lifts in one building are serviced on the same day as one trip, rather than spread through the last week of the month.
#8 The Go version in the Dockerfile is 1.25.

Notes from c2:
#121 Taking lift 2 at Mill Court out of service requires a reason chosen from a fixed list and an expected return time, and a blank return time is not allowed, because the lift was once off for a whole day without staff knowing.
#122 A lift that is still out of service after its expected return time raises an alert on the dispatcher's screen.
#123 A lift cannot be returned to service until the mechanic records a full-travel test run from top to bottom with the doors checked on every floor.
#124 The Gradle sync error 'Unsupported class file major version 65' came from a Gradle version older than the JDK in use, and updating the Gradle wrapper fixed it.
#125 The app APK reached 90 MB because debug symbols and three unused icon sets were packed into it, and with shrinking on it is 31 MB.
#126 Shrinking is enabled for release builds of the app.
#128 Newer Android versions need the exact alarm permission declared for the check-in alarms, and the app prompts for it on first use.
#129 When a check-in alert escalates, the dispatcher phones the mechanic first and someone is sent to the site only after that call.
#130 The dispatcher's alert screen shows the mechanic's phone number first, and the 'send someone' option is enabled only after a call has been logged.
#131 ktlint rejects wildcard imports in the app's Kotlin code, so they are written out in full.

Notes from c3:
#154 When a passenger is trapped, the call goes to the top of the queue, ahead of other callouts that are ordered by arrival time, and pages the nearest mechanic instead of the mechanic whose round the building is on, because a trapped passenger at quayside waited 1h10 behind a noisy door job. Until 2026-08-05: the mechanic whose round the building is on was paged.
#155 If the mechanic paged for a trapped passenger does not accept within 5 minutes, the next nearest mechanic is paged together with the on-call supervisor.
#156 The nearest mechanic for a trapped-passenger call is chosen by drive time rather than straight-line distance, because a river makes straight-line distance wrong.
#157 The nearest-mechanic calculation falls back to straight-line distance when the routing service is down.
#158 Two mechanics at equal drive time are ordered by mechanic id, because iterating over a map made their order random and TestPageOrder failed about 1 in 10 runs.
#159 Calls to the routing service give up after 3 seconds, after which the distance fallback is used, because the calls previously had no timeout.
#160 Keys are signed out and back in by scanning a tag on each key ring, and a key is never handed directly between mechanics in the field; it goes through the cabinet.
#161 Continuous autofocus is enabled in the key-tag scanner, because with it off the scanner would not focus on the small tags.
#162 A key not returned by 18:00 shows red to the office, except for on-call mechanics, who keep their keys until 07:00 the next morning.
#163 The protoc version is pinned in the tools file so that the developer and CI use the same version.
#164 The monthly report must include an uptime number, which the people the developer reports to asked for.
#166 The monthly report takes month boundaries in local time rather than UTC.
#167 Availability percentages in the monthly report are shown to one decimal and truncated, not rounded, so 99.96 shows as 99.9.
#168 The paging tests are run with `go test ./dispatch -run Page`.

Notes from c4:
#169 Residential blocks are never visited between 07:00 and 09:00 or between 16:00 and 18:00, because of people with prams.
#170 The visit planner was slow, taking 50 s for one month, because it queried the building once per slot; loading each building once brings a month to about 3 s.
#171 Two lifts in one building are never serviced in the same visit hour; they stay on the same day but are planned one after the other, because one of them has to run.
#172 In a building with one lift and wheelchair users flagged, tenants need five days' notice, so its visit is fixed at least five days ahead and a notice is sent to the manager.
#173 The 'http: TLS handshake error from 10.x: EOF' log lines come from the load balancer's health check opening and closing the port and are harmless.
#174 Each rope on a lift is measured on the visit form at three diameter points, plus a count of broken wires in the worst lay length, because rope wear was only on paper and the trend could not be seen.
#175 If a rope's diameter is 6% below nominal, all ropes on that lift are replaced, never just the one rope.
#176 New ropes are re-measured three months after fitting, because they bed in.
#177 The visit form stacks the three rope diameter fields vertically on screens narrower than 360 dp, because the form looked bad on small phones.

Notes from c5:
#365 While someone is on a job alone on site, the app requires a check-in every 20 minutes in the shaft or pit and every 60 minutes anywhere else, because check-ins every 45 minutes were annoying everyone and a mechanic was buzzed mid brake adjustment. Until 2026-11-19: a check-in every 45 minutes.
#366 A lone job cannot be started on a phone whose battery is below 20 percent.
#367 The CI build cache is keyed on go.sum instead of the commit hash, because the commit-hash key made every build download everything.
#368 The two packages that share a test database each have their own schema, so their tests run in parallel.
#369 Three callouts on the same lift for the same component within 30 days mark a repeat fault, and callouts closed as misuse or vandalism do not count, because children jamming doors is not a real fault pattern.
#370 The next callout on a component flagged as a repeat fault is assigned to a senior mechanic, not to the mechanic whose round the building is on.
#371 A repeat-fault flag stays on a lift component until 60 days pass with no callout for that component, and closing the job does not clear it.
#372 The on-call rota can only be published if every hour has exactly one primary and one backup mechanic.
#373 No one may be primary on the on-call rota for more than 7 nights in a row.
#374 A primary on a night call that ends after 02:00 cannot start planned visits before 10:00 the next day, and the planner must account for this.

Notes from c6:
#399 The monthly lift availability figure excludes time awaiting customer approval and building power failures as well as planned maintenance, because Quayside disputed the figure after a lift was off for two days waiting for them to approve a repair. Until 2026-11-30: excluded only planned maintenance and counted all other out-of-service time per lift.
#400 The monthly report lists excluded hours per lift by cause under the availability percentage.
#401 The PDF report's embedded font subset lacked the letter å, so street names lost it; the full Latin character set is embedded instead.
#402 The report job ran twice because two instances each run its cron, so the job takes a database lock before it runs.
#403 The office is warned 60 days and again 30 days before a lift's statutory inspection certificate expires, because one certificate expired in June while the lift kept running.
#404 An expired statutory inspection certificate sets the lift out of service and disables the return action for every role, with no override, not even for a supervisor.
#405 Booking a statutory inspection reserves a mechanic for the same slot, because the mechanic has to attend the inspector.
#406 Each defect from an inspection report becomes its own job carrying the inspector's deadline, rather than one job for the whole report.
#407 Building managers receive notices only for four events: a lift taken out of service, a lift back in service, a trapped person, and a lost key, because they disliked a message for every fault code.
#408 Notice sends sometimes fail with 'context deadline exceeded' because the provider is slow, so sends retry twice with a longer timeout.
#409 Building manager notices other than trapped-person ones are held between 22:00 and 06:00 and sent at 06:00.
#410 Held notices are stored in the notices table with a send-after time, so a restart loses nothing.
#411 A notice to building managers never includes the trapped person's name or flat, and carries only the lift, the building and the times.

# fader

fader/c1a: time kept free in a room between one session and the next
1. (c1) A room is kept free for 15 minutes after every session.
2. (c1) After a session with drums the room is kept free for 30 minutes.
3. (c1) There is no gap between back-to-back bookings of the same band.
4. (c1) The gap is not drawn as a booked block in the app; its start times are simply not offered.

fader/c2a: keeping a slot for a band that has not yet confirmed
1. (c2) A hold expires after 36 hours.
2. (c2) A band can have at most two holds at once.
3. (c2) A session starting in less than 72 hours cannot be held.
4. (c2) When another band wants a held slot, the holder has 2 hours to confirm or loses it.

fader/c2b: adding microphones, amps and other equipment to a booking
1. (c2) The ribbon microphones can only be booked when an engineer is booked.
2. (c2) Equipment added less than 24 hours before the session needs a yes from staff.
3. (c2) A broken item stays on the booking crossed out, and the band gets a push notice suggesting a similar one.

fader/c3a: what follows when a band calls off a booked session
1. (c3) Cancelling is free up to 24 hours before the start.
2. (c1) A band with three strikes within 90 days needs staff approval for its bookings.
3. (c3) The strike is dropped if another band books the slot anyway.
A. (c1, replaced) Cancelling is free only up to 48 hours before the start.

fader/c3b: who gets a slot that becomes free again
1. (c3) Waiting bands are offered the slot one at a time in the order they joined.
2. (c3) Each band has 20 minutes to take the offer.
3. (c3) No offers are sent between 23:00 and 08:00.
4. (c3) If the slot starts in less than 3 hours, everyone on the list is told at once and the first to accept gets it.

fader/c4a: how musicians get through the studio door for their session
1. (c1) Every booking gets its own door code.
2. (c1) The code starts working 10 minutes before the session.
3. (c4) The code keeps working until 20 minutes after the session ends.
4. (c4) When the lock is offline the app shows the staff phone number and there is no backup or master code.
A. (c1, replaced) The code stops working when the session ends.

fader/c4b: bookings made by or for young musicians
1. (c4) Under 16s need a named adult on the booking who will be there.
2. (c4) Those aged 16 and 17 may come alone, but their session must be over by 20:00.
3. (c4) Parental consent is asked for again every 12 months.
4. (c4) Nobody is shown a musician's age, only an 'adult required' mark.

fader/c4c: when and where loud instruments may be played
1. (c4) At Harbour Street there are no drums after 21:00.
2. (c4) Someone trying to book late drums there is offered the basement room.
3. (c4) Drums are never allowed in the vocal booths at any site.
4. (c4) At Harbour Street no amps are used before noon on Sundays.

fader/c5a: what happens to the recordings left on the studio computers
1. (c5) Recordings are deleted after 90 days.
2. (c2) The band is warned 5 days before deletion.
3. (c2) Only the person who made the booking can download the recordings.
4. (c5) Nothing is deleted while a mixing session for it is booked.
A. (c2, replaced) Recordings are deleted after 30 days.

fader/c5b: bands that want the same room every week
1. (c5) A weekly series can be booked at most 12 weeks ahead.
2. (c5) A week falling on a bank holiday is left out and the band is asked about another time, never moved automatically.
3. (c5) If the band misses two weeks in a row, the rest of the series is released.

fader/c6a: booking a studio engineer along with a room
1. (c2) Bands can ask for a particular engineer by name.
2. (c6) A booking with an engineer is at least 3 hours long.
3. (c6) An engineer is booked for no more than 8 hours in a day.
4. (c6) An ill engineer is never silently replaced; the band chooses another engineer or a new date.
A. (c2, replaced) A booking with an engineer is at least 2 hours long.

fader/c6b: a session that is about to run past its end
1. (c6) The room tablet warns the band 10 minutes before the end.
2. (c6) If the room is free afterwards, the band can extend on the tablet in 30-minute steps.
3. (c6) The system never cuts power in the room.
4. (c6) Overruns are not recorded automatically, only when staff note them.

Notes from c1:
#39 Rooms stay closed for 15 minutes after every booking, because bands arrive while the previous band is still packing up, as Rosa reported.
#40 Bookings where drums were used keep the room closed for 30 minutes after the session instead of 15.
#41 In models.py a Slot is a bookable stretch of one room's calendar, and a Booking is a band's claim on one or more Slots.
#42 Back-to-back bookings by the same band join up with no gap between them.
#43 The app formats times on one screen with the built-in Intl formatter, and the deprecated date library was removed because only that screen used it.
#44 The gap between bookings is not drawn as a grey 'booked' block, because people thought someone was in the room; instead start times inside a gap are not offered.
#46 A band with 3 strikes within 90 days has its new bookings wait for staff approval.
#47 The API base URL for the app is kept in src/config.ts, with one value per build profile.
#49 The Python version in the Dockerfile and in CI is 3.13.

Notes from c2:
#61 A hold lets a band pencil in a slot while it asks its drummer, expires after 36 hours, and a band may have at most 2 holds at a time.
#62 A slot starting in under 72 hours cannot be held and can only be booked outright.
#63 When another band wants a held slot, the holder gets a push and two hours to confirm, otherwise the hold is lost.
#64 API tests run background tasks eagerly, because a test that waited on a real background task took 9 seconds.
#65 Ribbon microphones can only be selected on bookings that include an engineer, because someone took both ribbon mics to mic a kick drum alone and one came back dented.
#66 The equipment model is named Gear, because it is short and matches what the screens say.
#67 Gear added less than 24 hours before a session shows as pending until a staff member accepts it, because it might not be dug out in time.
#68 A broken item stays in bookings struck through, and the band is pushed a suggestion of a similar item the studio has.
#70 The deletion of old studio recordings runs as a nightly job.
#71 The recording cleanup job logs how many GB it freed, with one line per run.
#72 Recording download links are limited to the account that made the booking, not every band member, because the band once had a fight over who could download.
#74 The dev server reloader ignores the log folder, because it was restarting the server whenever logs were written.

Notes from c3:
#145 A band may cancel a booking for free up to 24 hours before it starts, because singers often only learn they have a cold the night before. Until 2026-08-03: free cancellation up to 48 hours before the start.
#146 A late cancellation strike is lifted automatically when another band books the freed slot.
#147 When a slot frees up it is offered to the waiting list one band at a time in the order they joined, not to whoever happens to be looking, and the next band gets it only if the previous one passes.
#148 A waiting-list offer for a freed slot lapses after 20 minutes.
#149 The Celery worker runs with --without-gossip, because a worker too busy to answer its peers filled the log with 'missed heartbeat' messages.
#150 No push goes out between 23:00 and 08:00, so an offer freed in that window waits until 08:00.
#151 For a freed slot starting in under 3 hours the waiting-list order is ignored, the whole list is notified at once, and the first band to accept gets the slot.
#152 The send_test_push command sends a test push to a single user, identified by their user id.
#153 Whether a migration has run on staging is shown in the staging deploy log under 'Applying bookings'.

Notes from c4:
#209 Door codes stay valid until 20 minutes after the session ends, so a drummer who was locked out after a session with cymbals still inside can get back in. Until 2026-09-06: valid until the booked end.
#210 The team wants no backup or master code shown to bands at any time, even when the lock is offline.
#211 When the lock is offline, the app shows the staff phone number after a few seconds instead of spinning.
#212 An iOS build on the CI runner failed with 'provisioning profile expired', and the fix is for someone with access to renew the profile in the Apple developer account.
#213 The Android CI build was slow because Gradle was not caching between runs, and a cache step was added to fix it.
#214 16- and 17-year-olds can book and come alone but must finish by 20:00.
#215 Parental consent expires after 12 months and must be asked again.
#216 Nobody sees anyone's age; only an 'adult required' mark is shown.
#217 A musician's age is calculated in a property on the Musician model from the birth date.
#218 Drum bookings at Harbour Street must end by 21:00, because a neighbour complained about drums at 22:30; other sites are not affected.
#219 Room.site is a foreign key to a Site model rather than a text field.
#220 When someone tries to book late drums at Harbour Street, the app suggests the basement room, because nobody hears drums from there.
#221 The seed script crashed after the Site migration because it still set site as a string, and it now creates Site rows first.
#222 Drums are refused in the vocal booths at every site.
#223 Harbour Street refuses amps before noon on Sundays.

Notes from c5:
#243 Recordings on the studio Macs are kept 90 days, because a band that recorded in March came back in May to mix and found its files gone. Until 2026-09-19: recordings on the studio Macs deleted after 30 days.
#244 The recording cleanup job deletes files outright, so deleted studio recordings cannot be recovered from the app.
#245 The studio Macs have no backup drive of their own.
#246 Most of the server's disk use was old application logs.
#247 Log rotation is on for the server's application logs, keeping one week of logs.
#248 Bands can book weekly repeats up to 12 weeks ahead and no further.
#249 The Thursday jazz slot was rebooked by hand every week before weekly repeat bookings existed.
#250 Weekly repeat bookings are computed by adding seven days in local time rather than using rrule, because that is enough for plain weekly repeats and keeps the hour right across clock changes.
#251 A weekly repeat that falls on a bank holiday is left out and the band is asked whether they want another time; the booking is not moved for them.
#252 The bank holiday dates come from a small table that an admin fills in.
#253 If a band misses two weeks running in a weekly repeat series, the remaining dates of the series are released.
#254 The booking series start date is required, because the type once allowed a series without one, which made weekday possibly undefined under tsc.

Notes from c6:
#333 Bookings with an engineer must be at least three hours, because a 2 hour booking with a new band was spent entirely on setup. Until 2026-11-07: bookings with an engineer must be at least two hours.
#334 An engineer who has 8 hours booked on a day no longer appears for that day, because one engineer once worked 13 hours on a Saturday.
#335 When an engineer is marked ill, someone else must not be swapped in for the band; each affected band is asked to choose another engineer or move the date, and nothing changes until the band answers, because the band picked that engineer.
#336 The room tablet warns the band 10 minutes before the booked end, because bands keep running over.
#337 Bands can extend a session on the room tablet in 30 minute steps when the following time in the room is free.
#338 The proxy closes idle websocket connections after 60 seconds, so the room tablet's connection dropped every minute until a ping every 30 seconds kept it open.
#339 The room tablet must never cut power to the amps, because cutting power mid-take risks the recording and the gear; the tablet only warns.
#340 Overruns are never recorded automatically; an overrun is recorded only when a staff member enters it.
#341 The room tablet stays awake while a session is running.
#342 The app's version is 2.4, set in app.json and package.json. Until 2026-11-07: the app's version was 0.9.2.

# sillage

sillage/c1a: handling materials that are kept on the shelf already diluted
1. (c1) Each dilution is its own material and is never swapped for another strength automatically.
2. (c1) The solvent counts toward total weight but not toward the concentrate percentage.
3. (c1) Strength and solvent are shown next to the material's name everywhere.

sillage/c1b: turning a formula written in parts into gram amounts
1. (c1) The rounding remainder goes onto the solvent or alcohol line and never onto an aroma material.
2. (c1) A line that comes out under 0.05 g stops the scaling and is not rounded to zero.
3. (c1) For a line too small to weigh, the user is told to use a dilution.

sillage/c2a: choosing which delivery of a natural material goes into a blend
1. (c2) The app never chooses a lot; the person weighing picks it and sees which lot the formula used last.
2. (c2) Picking a different lot than last time requires a confirmed blotter test before going on.
3. (c2) Citrus lots older than two years are not offered at all.

sillage/c3a: what the printed bottle label says about ingredients
1. (c3) Allergens are listed by their INCI names in alphabetical order.
2. (c3) An allergen is listed when it is above 0.0005% of the finished product.
3. (c3) If the text does not fit, the font is not shrunk and printing is refused in favour of the bigger label.

sillage/c3b: keeping track of the denatured alcohol for the authorities
1. (c3) Amounts are recorded in litres at 20 °C, converted from weight and rounded up to the next 10 ml.
2. (c3) Entries are never edited or deleted; a mistake gets a counter entry that a second person confirms.
3. (c3) Spills and cleaning use are recorded as well as batch use.

sillage/c4a: checking formulas against the safety limits for restricted substances
1. (c4) Every formula is checked for both category 4 and category 5A, with each result shown.
2. (c1) Constituents inside natural materials are counted toward the limits.
3. (c1) Limits are judged as if the concentrate were used at 20%.
4. (c4) The assessor may release an over-limit formula only for a lab sample under 30 g, under her name.
5. (c4) Where a supplier gives a range for a constituent, the upper value is used.
A. (c1, replaced) The block on an over-limit formula cannot be overridden.

sillage/c4b: working out what a bottle of fragrance costs to make
1. (c4) Materials are priced at their highest purchase price of the last twelve months.
2. (c4) A loss of 4% is added to the juice but not to the packaging.
3. (c4) Interns see only the total per 100 ml and no material prices.

sillage/c5a: how blended batches rest before they may be bottled
1. (c5) Maceration time is set per formula, six weeks by default and two for colognes.
2. (c2) The reminders to swirl the jars all fall on Mondays.
3. (c5) A batch cannot be bottled until someone has smelled it and signed it off.
4. (c5) A failed smell check adds two weeks and then asks again.
A. (c2, replaced) Every batch macerates for four weeks.

sillage/c5b: how the panel compares trial versions by smell
1. (c3) Trial samples are coded with random bird names, not letters or numbers.
2. (c5) Formulas are revealed only when the perfumer closes the trial with at least three scores.
3. (c5) Everyone smells the current house version first and the other samples in their own shuffled order.
4. (c5) A sitting has at most four samples.
A. (c3, replaced) Formulas are revealed once every listed panellist has scored.

sillage/c5c: the clarifying step between resting and bottling
1. (c5) A batch is chilled for 48 hours before it may be filtered.
2. (c5) A jar out of the freezer for more than 20 minutes goes back for another 24 hours.
3. (c5) Formulas with vanilla absolute are not chilled and are only paper filtered.

sillage/c6a: taking weights from the balance and dealing with misses
1. (c2) A weight is taken only when print is pressed on the balance, never automatically.
2. (c6) The carrier line has a tolerance of 0.5% while aroma lines have 0.02 g.
3. (c6) An aroma overshoot under 5% may be rescued by scaling up the other lines, otherwise the batch is discarded.
4. (c6) After rescaling, the safety check is run again.

sillage/c6b: identifying and tracing each batch that is made
1. (c6) A batch code is a year letter, the day of the year and the batch of that day.
2. (c6) The letters I and O are skipped as year letters.
3. (c6) No batch is bottled before a 10 ml retain sample is logged.

Notes from c1:
#9 Some materials are stored already diluted, such as rose absolute at 10% in DPG.
#10 Each dilution of a material, such as rose at 10 and rose at 100, is its own separate material entry.
#11 The app must never convert one strength of a material into another on its own; if a bottle is empty, the perfumer decides.
#12 In a dilution, the solvent counts toward total weight but not toward the concentrate percentage.
#13 A dilution's strength and solvent, such as 10% DPG, must be shown next to its name everywhere, because someone once grabbed the neat material.
#14 The pnpm lockfile kept changing on every install because two different pnpm versions were in use, and the project now pins one version in the packageManager field.
#15 The pnpm lockfile is committed so that the developer's laptop and the workshop PC use identical versions.
#16 Formulas are written in parts per thousand, and batches are blended at 250 g or 2 kg.
#17 When a formula is scaled to a batch weight, each line is multiplied by the batch weight and rounded to two decimals, which is the balance's precision.
#18 The rounding remainder from scaling goes onto the solvent or alcohol line and never onto an aroma material.
#19 When scaling produces any line under 0.05 g, which cannot be weighed, scaling must stop, name the material and suggest a diluted form instead of rounding it to zero.
#21 The IFRA check counts restricted constituents inside naturals, such as eugenol in clove, together with those in other materials.
#23 IFRA limits are judged at 20% concentrate, because that is the strongest extrait the company makes.

Notes from c2:
#91 Each delivery of a natural material is tracked as its own lot with its own analysis and notes, because naturals vary by harvest.
#92 A formula never picks a lot by itself; the person weighing chooses the lot, and the app shows which lot the formula's previous batch used.
#93 When the weigher picks a lot different from the one the formula's last batch used, a blotter strip test must be confirmed before weighing can continue.
#94 Citrus lots received more than two years ago must not be listed in the lot picker.
#95 Material search ignores accents on both sides, because nobody types the é in names such as absolue.
#97 Maceration jars are swirled once a week and the team wants a reminder for it.
#98 The weekly swirl reminders for all macerating batches fall on Mondays together, not seven days after each batch, because the team won't walk down there five times a week.
#99 Typing weights by hand is where the weighing mistakes happen, which is why the balance is read directly.
#100 The balance bridge must never take a weight by itself, only when print is pressed on the balance, because a stable reading is not enough since people pause mid-pour.
#101 The balance bridge code lives in a `bridge` folder next to the web app, with its own Cargo file.
#103 A cargo build on the Pi is too slow, so the bridge is cross compiled on the developer's laptop and the binary copied over, using a script.

Notes from c3:
#132 Bottle labels are printed on the small thermal printer using the 40x60 label.
#133 Allergens on bottle labels are named by their Latin or INCI names.
#134 Allergens on bottle labels are listed alphabetically, as the labelling person wants, not by amount as is normal.
#135 An allergen is listed on a bottle label only when it is above 0.0005% of the finished product, because the assessor wants a margin.
#136 When bottle label text does not fit, the font must not be shrunk; printing is refused and the bigger label is used instead.
#137 The excise people want every ml of denatured ethanol used to be recorded.
#138 Denatured ethanol is recorded in litres at 20 degrees, converted from the weighed amount using the density.
#139 Denatured ethanol amounts are always rounded up to the next 10 ml.
#140 Entries in the alcohol register are never edited or deleted; a wrong entry is corrected by a counter entry that a second person must confirm.
#141 Spills and cleaning use of denatured ethanol are recorded in the alcohol register too, not only batch withdrawals.
#142 Perfume trials compare modifications (mods) against each other.
#143 Trial samples are given random bird names as codes, not letters or numbers, because people take A as the favourite and numbers get mixed up with scores.
#144 The project's Node version is 22, as given in .nvmrc.

Notes from c4:
#198 The IFRA safety check lives in safety/check.ts and runs from the formula page and at batch start.
#199 The IFRA check covers both category 4 and category 5A, which applies to body oil and has lower limits, and each result is shown separately because a formula can pass for spray and fail for oil. Until 2026-08-27: formulas checked against category 4 limits only.
#200 When a formula is over the IFRA limit for one product type, only that product type is blocked and the others stay open.
#201 The assessor can release a formula that is over its IFRA limit for a lab sample under 30 g, recorded under her name, while larger batches stay blocked. Until 2026-08-27: over-limit formula blocks batch production with no override.
#202 When a supplier sheet gives a range for a natural's constituent, the IFRA check counts the upper value of the range, not the middle.
#203 Tailwind only applies classes to folders listed in its content paths.
#204 Each material is costed at its highest purchase price in the past twelve months, because oud's price jumps around and the team got burnt before.
#205 Money amounts in the app, including the purchase list, always show two decimals, such as 12.30 and not 12.3.
#206 A 4% loss for material left in the beaker and filter is added to the juice cost and never to bottles or packaging.
#207 Users with the intern role must not see material prices and see only the total cost per 100 ml.
#208 The costing CSV export starts with a byte order mark because Excel did not detect UTF-8 and showed weird characters.

Notes from c5:
#224 A 4-week maceration is too short for resinous formulas, because the incense formula was still harsh after 4 weeks and had already been bottled.
#225 Each formula has its own maceration duration, defaulting to 42 days, with citrus colognes using 14 days. Until 2026-09-07: every macerating batch is ready 28 days (4 weeks) after blending.
#226 A macerating batch cannot be bottled until someone records a smell check and signs it off, even after its ready date.
#227 A batch that fails the smell check has its ready date moved 14 days later and must be checked again then.
#228 The batch list Playwright test was flaky because it clicked before the list had loaded, and waiting for the first row fixed it.
#229 CI runs the unit and browser tests on every push.
#230 Camille was on leave as of 2026-09-07, and trial reveals were stalled at that time.
#231 Trial results are revealed only when the perfumer closes the trial, and only once at least three panellists have scored.
#232 In each trial every panellist starts with the current house version as the yardstick, followed by the other samples in their own shuffled order.
#233 A trial is split into sittings of at most four samples, because the nose is dead after that.
#234 Dependabot minor updates are grouped into one weekly pull request instead of many separate pull requests.
#235 Filtering unlocks 48 hours after the chill is started, and the app does not let a batch be filtered earlier.
#236 A jar taken out of the freezer must be filtered within 20 minutes, otherwise it goes back in the freezer for another 24 hours.
#237 Formulas containing vanilla absolute are never chilled, because chilling pulls the whole note out, and they go straight to paper filtering.

Notes from c6:
#387 The alcohol or solvent line on the weighing screen is red only when it is more than 0.5% from its target, because the 0.02 g tolerance was always red on a 1.6 kg alcohol line, while aroma lines keep the 0.02 g tolerance. Until 2026-11-27: a weighed line more than 0.02 g from its target is shown in red, for every line.
#388 When an aroma line overshoots on the weighing screen, the other lines are offered a rescale only if the overshoot is under 5%; at 5% or more the batch must be marked as discarded.
#389 After a batch is rescaled, the IFRA safety check must run again on the rescaled amounts before weighing continues.
#390 The developer does not want values such as weighing tolerances buried in the code.
#391 The two weighing tolerances are named constants at the top of the weighing module.
#392 The balance bridge stopped after a serial read timeout because its port was closed and never reopened; it now retries until the balance is back.
#393 The balance bridge does not need to run as root; its service user needs only membership in the dialout group for serial port access.
#394 The balance bridge's logs are read with journalctl -u bridge.
#395 Batch codes are a year letter (A is 2024), then the day of year, then the batch counter for that day, for example C112-2.
#396 Batch year letters skip I and O because they look like numbers.
#397 A discarded batch keeps its batch code.
#398 Every batch keeps a 10 ml retain sample, and bottling is blocked until a retain is logged.

# soundboard

soundboard/c1a: what the tuner's app does when a piano is found well below pitch
1. (c1) A piano whose A4 is more than 8 cents flat gets a pitch raise instead of a fine tuning.
2. (c1) Closing a pitch raise books a second visit for the fine tuning three weeks later.
3. (c1) A piano built before 1900 is not raised; the tuner tunes it at its current pitch and flags it for Marit.

soundboard/c2a: how a replaced string is measured and recorded on the job
1. (c2) The job sheet records the gauge measured off the old string with a micrometer, not the gauge in the maker's chart.
2. (c2) If the old string is missing, its neighbour in the same unison is measured and the value is marked as taken from the neighbour.
3. (c2) For a copper wound bass string the old string is sent to the winder and the job stays open until the new one is fitted.

soundboard/c3a: how the room's humidity is noted at a customer visit
1. (c3) A visit cannot be closed without a humidity reading taken near the piano after ten minutes.
2. (c3) A reading below 35 or above 65 percent attaches the humidity leaflet to the visit sheet.
3. (c3) A reading is never overwritten; a correction is added as a second reading with a note.

soundboard/c3b: the timer on the bench screen for glued repairs
1. (c3) The timer starts when the clamps go on and runs 24 hours for hide glue and 12 hours for epoxy.
2. (c3) Below 15 degrees in the workshop the time is doubled.
3. (c3) Only Marit can end a timer early.

soundboard/c4a: when a customer is reminded that their piano is due again
1. (c1) The interval counts from the last tuning, and repair visits do not reset it.
2. (c4) A new piano is due every six months during its first year.
3. (c4) Other homes get the interval they chose at the visit, and twelve months if they chose none.
4. (c4) A school reminder falling in July or August moves to the second week of August.
5. (c4) A record with no tuning date gets no reminder and is listed for the office to phone.
A. (c1, replaced) Every home piano is due again after twelve months.

soundboard/c4b: how parts are labelled when an instrument is taken apart
1. (c4) Every tag carries both the job number and the piano's serial number.
2. (c4) Keys, hammers and dampers are numbered one by one from the bass end.
3. (c4) Screws are bagged by section, never put together in one tin.

soundboard/c5a: which visits may be booked into a tuner's day
1. (c2) A tuner works in only one district a day, set by the first booking.
2. (c5) Only the office may mark a booking urgent; it may lie in another district and goes at the end of the day.
3. (c5) A day holds four points, a tuning counting one and a pitch raise two.
A. (c2, replaced) A tuner has at most four tunings a day.

soundboard/c5b: what the app does with sheets when the tuner has no signal
1. (c5) A sheet stays on the phone until the office server has confirmed receiving it.
2. (c5) If the office changed the same visit meanwhile, both versions are kept for Marit to choose.
3. (c5) Photos upload only over wifi, while sheets upload over any connection.

soundboard/c5c: how a tuning for a performance in the concert hall is arranged
1. (c5) The piano is tuned with the stage lights on, at least an hour after it is rolled into its concert position.
2. (c5) The target pitch is 442 Hz for orchestral concerts and 440 Hz for solo recitals.
3. (c5) The tuner is booked to stay until the interval for a touch-up.

soundboard/c6a: how estimates for repair work are made up and stay valid
1. (c2) Labour is summed over all lines first and only the total is rounded up to a half hour.
2. (c6) An estimate expires 30 days after it is issued.
3. (c6) Extra work above ten percent of the accepted total stops the job until the customer agrees in writing.
A. (c2, replaced) An estimate is good for 60 days.

soundboard/c6b: lending a piano to a customer while theirs is in the workshop
1. (c3) A loan is offered only for a job lasting more than six weeks.
2. (c6) The customer always pays for the move in both directions.
3. (c6) Where there is more than one flight of stairs a digital piano is lent instead of an upright.
4. (c6) A lent acoustic piano gets a free tuning two weeks after delivery.

soundboard/c6c: how the condition of an instrument is documented in pictures
1. (c6) Before anything is touched or moved, photos of the front, lid, keyboard and both sides are required.
2. (c6) Existing damage gets a close-up and the customer initials it on the phone.
3. (c6) Photos are deleted five years after the job closes.

Notes from c1:
#112 The piano reminder counts from the last tuning visit, and repair visits do not reset it, because a repair does not retune the piano.
#114 When a piano's A4 is more than 8 cents flat, the tuner does a pitch raise first instead of a fine tuning.
#115 A pitch raise does not change the price line.
#116 After a pitch raise the app must book a follow-up fine tuning visit 3 weeks later, because the strings need to settle.
#117 In models.py an appointment is the planned slot and a visit is what actually happened.
#118 Pianos built before 1900 are never pitch-raised on the tuner's own initiative, because their frames crack.
#119 For a piano built before 1900 the tuner tunes it at its current pitch where it sits and flags it for Marit.
#120 Black's line length is set to 100 in pyproject.toml.

Notes from c2:
#178 A tuner is booked into one district per day, and the first booking of that day sets the district for that tuner and date.
#179 A tuner may do at most four tunings per day, because the ears tire, and repairs do not count toward this cap.
#180 The CI workflow runs the app on Node 20, because the CI image's Node 18 failed the app build.
#181 Estimate labour is summed across all lines and only the total is rounded up to the next half hour, because rounding each line up would overstate small jobs (six small jobs would count as three hours).
#183 When a string is replaced, the job sheet requires the gauge of the removed string measured with a micrometer, not the gauge from the maker's chart.
#184 Number parsing reads a comma as a decimal point, because the parser had stripped commas as thousands separators and saved 0,95 as 95.
#185 If the removed string is gone or lost, its gauge is measured on the neighbouring string on the same unison and marked as taken from neighbour.
#186 For copper-wound bass strings, the old string itself is sent to the winder, so the job stays open until the new string arrives.

Notes from c3:
#274 Tuners must record humidity at every visit, because the team keeps arguing with customers about cracked soundboards.
#275 A visit cannot be closed without a humidity reading, taken inside the room near the piano after 10 minutes so the meter settles.
#276 The humidity field uses a numeric input mode, because a plain text input did not bring up the number keyboard on Android.
#277 A humidity reading below 35 percent or above 65 percent attaches the humidity leaflet to the visit sheet for the customer.
#278 The humidity leaflet is the file static/leaflets/humidity.pdf.
#279 Marit is planned to rewrite the humidity leaflet; this is a plan and not yet done.
#280 Humidity readings are never overwritten; a mistyped reading is corrected by adding a second entry with a note, because the readings are evidence.
#281 Ruben unclamped a bridge repair too early and it opened up, which led to glue timers on the bench screen.
#282 The bench screen's glue timer starts when the clamps go on and runs 24 hours for hide glue and 12 hours for epoxy.
#283 The bench tablet goes to sleep after one minute, so the bench screen requests a wake lock while it is open.
#284 When the workshop is under 15 degrees, the glue timer time is doubled.
#285 The bench screen asks for the room temperature at clamping to decide whether the glue timer is doubled.
#286 Only Marit can end a glue timer early, and the app records when she does.
#287 The dev server reads its port from the PORT environment variable and falls back to 8000.
#288 A loan piano can be tied to a restoration job only when the job is estimated at more than 6 weeks.
#289 Only upright pianos go out on loan; no other piano types are offered for loan.

Notes from c4:
#299 The import of the old card index left many piano records with no last tuning date, and those records were first treated as overdue.
#300 Piano records with no last tuning date are left out of the reminder queue and put on a list for the office to phone once, because no date means no reminder.
#301 The list of piano records with no tuning date can be downloaded as CSV, with name, phone and street.
#302 The CSV of piano records with no tuning date starts with a UTF-8 byte order mark, because Excel guessed the encoding and showed Bjørn as BjÃ¸rn.
#303 A new piano gets a six-month reminder interval during its first year after delivery.
#304 For homes other than schools, the reminder interval is the one the customer chooses at the visit, defaulting to twelve months. Until 2026-10-28: other customers always get a 12-month interval.
#305 The SQLite visits table had no index on customer id, so each save scanned the whole table, and an index on customer id was added to make saving fast.
#306 School piano reminders that fall due in July or August move to the second week of August, because the schools are shut then.
#307 A customer who leaves two reminders unanswered gets no more reminders until a new tuning is booked, because more reminders would be rude.
#308 Parts tags printed from the restoration job screen carry the job number and the serial number, and keys, hammers and dampers are numbered individually starting from the bass end.
#309 The restoration parts tag printer uses 38 by 19 mm labels.
#310 Screws removed during dismantling go in one bag per section, each with its own tag, and never loose in one tin.
#311 The printer library version is pinned to the installed version in requirements.txt.

Notes from c5:
#319 Context sheets must never be deleted from the phone until the office has confirmed it received them, because eskil lost a whole day's sheets in the hill villages with no signal.
#320 Context sheets stay on the phone until the server sends back an acknowledgement for each one.
#321 The Jest tests failed with AsyncStorage being null because the test setup lacked its AsyncStorage mock, and adding the mock made the tests run.
#322 When the office has edited the same visit meanwhile, a phone upload is not merged but kept beside the office version and shown in Marit's queue for Marit to pick.
#323 Photos upload only over wifi, while context sheets upload over any connection.
#324 The three high npm audit findings were all in the test runner and not in the shipped app.
#325 Updating the test runner by one minor version cleared the three high npm audit findings.
#326 Only office staff may mark a booking urgent; an urgent booking may ignore the one-district-per-day rule, because a broken string before a recital across town could not be booked, and it goes after the last visit of the day so the round is not broken up.
#327 The booking date picker starts the week on Monday, set explicitly because the browser locale had given Sunday.
#328 A tuner's day holds four points, where a tuning counts one and a pitch raise counts two, because pitch raises are the heavy jobs.
#329 A grand piano tuned at 2pm had drifted out of tune by the concert because of the stage lights, so concert tunings are timed with the lights on.
#330 A concert tuning is done with the stage lights on and at least one hour after the piano was rolled to its concert spot.
#331 The target pitch is 442 for orchestral concerts and 440 for solo recitals.
#332 Each concert tuning booking blocks the tuner through the interval so he can do a touch-up.

Notes from c6:
#356 Additions to an accepted estimate that are over 10% of the accepted total stop the job until the customer's written yes is attached; smaller additions carry on.
#357 A repair estimate expires 30 days after issue, because the supplier changes prices monthly and 60 days was too long for ivory or felt from abroad. Until 2026-11-14: expired 60 days after issue.
#358 The customer always pays the move charge in both directions for a loan piano.
#359 A loan to an address with more than one flight of stairs gets a digital piano instead of a loan piano.
#360 A loan piano gets one free tuning 14 days after delivery, paid for by the business.
#361 Five condition photos (front, lid, keyboard and both sides) must be taken before anything on a piano is touched or moved, and the app will not start a job without them, because a customer claimed a scratched lid with no earlier photos.
#362 Each piece of existing damage on a piano gets a close-up photo, and the customer initials the damage list on the phone.
#363 The server keeps only the last three build folders, because older build folders had taken 14 GB of disk.
#364 Job photos are kept five years after the job closes, and a nightly task then deletes them.

# stepstone

stepstone/c1a: how the tool gets the lock it needs to alter a busy table
1. (c1) Each attempt to get the lock gives up after 800 milliseconds.
2. (c1) The tool never terminates other sessions to get the lock.
3. (c1) After six attempts, with waits doubling from 2 seconds, it gives up and leaves the table unchanged.
4. (c1) While an anti-wraparound vacuum runs on the table no attempt is made, and the tool says that this is why.

stepstone/c1b: how new indexes are built on tables that are in use
1. (c1) Indexes are always built concurrently, and only one at a time on the same table.
2. (c1) An invalid index left by a failed build is dropped and rebuilt once, and a second failure stops the run.
3. (c1) On a partitioned table the partitions are indexed newest first and then attached.

stepstone/c2a: what the dry run shows and does before a change is applied
1. (c2) The dry run prints every SQL statement in run order with the lock level it takes.
2. (c2) The dry run never touches the primary and reads table sizes from a replica.
3. (c2) Time estimates are always a range and never a single number.
4. (c2) For a table over 50 million rows the dry run exits with code 3 so that CI can stop the merge.

stepstone/c2b: how a backfill carries on after the process dies
1. (c2) Progress is kept in a table named stepstone_progress in the target database, not in a local file.
2. (c2) On restart the last finished batch is done again.
3. (c2) It does not resume if the table's columns were altered in between.
4. (c2) A checkpoint older than 7 days is only used with --resume-stale.

stepstone/c3a: how foreign keys are added to tables that already hold data
1. (c3) A foreign key is added as NOT VALID first and validated in a separate step.
2. (c3) Validation runs only between 01:00 and 05:00 by the database server's time.
3. (c3) When orphan rows are found the first 100 are listed and no data is ever deleted.

stepstone/c3b: what happens when several people want to run changes at once
1. (c3) Only one backfill runs per database cluster, and the others wait in a queue.
2. (c3) The queue is ordered by when each plan file was committed, not by when the command was started.
3. (c3) A plan marked urgent goes to the front of the queue but does not stop the running one.
4. (c3) A second change to a table that already has one queued is refused.

stepstone/c4a: how a backfill paces itself and goes through a table
1. (c1) The backfill walks the primary key from the highest id downwards, because recent rows are read most.
2. (c1) Between batches it pauses at least 100 milliseconds even when everything is healthy.
3. (c4) The batch size is adjusted so that a batch takes about 300 milliseconds.
4. (c4) A batch is never larger than 4000 rows.
A. (c1, replaced) Every backfill batch is a fixed 5000 rows.

stepstone/c4b: how a column gets a new name while applications keep running
1. (c4) RENAME COLUMN is never used; a new column is added and both are kept in step with triggers.
2. (c4) If one statement writes different values to both columns, the new column wins.
3. (c4) The tool's triggers are named with the prefix zz_stepstone_ so that they fire after the application's own.
4. (c4) If a view depends on the column the rename is refused and the views are listed.

stepstone/c5a: when and how the new table takes the place of the old
1. (c1) The swap only happens when a person runs stepstone swap.
2. (c5) The swap is refused from Thursday 18:00 to Monday 08:00.
3. (c5) The counts of rows from the last 24 hours must match exactly in both tables, or there is no swap.
A. (c1, replaced) The swap is refused on Fridays.

stepstone/c5b: how the tool reacts to replicas falling behind
1. (c2) The reporting replica is not counted in the lag check.
2. (c5) The backfill pauses when lag is above 4 seconds.
3. (c5) After a pause it resumes only once lag is below 1 second.
4. (c5) A replica that cannot be reached is treated as lagging.
A. (c2, replaced) The backfill pauses when lag is above 10 seconds.

stepstone/c6a: removing the old column once a change has gone live
1. (c2) An old column is not dropped until 14 days have passed.
2. (c2) The drop is refused while pg_stat_statements still has a query that names the column.
3. (c6) Before the drop, primary keys and values are copied into a side table in the schema stepstone_attic.
4. (c6) The saved copy is kept for 60 days.

stepstone/c6b: what happens when somebody calls off a migration halfway
1. (c6) Abort removes the triggers first, before anything else.
2. (c6) The half-filled new column or table is kept unless --purge is given.
3. (c6) Abort is refused after the swap.
4. (c6) Abort requires --reason, which goes into the audit log with the name of who ran it.

Notes from c1:
#50 Schema changes on the accounts table must never terminate other database sessions to get their lock, because a waiting alter on accounts queued every query behind it.
#51 Each lock attempt for a schema change on the accounts table waits at most 800ms before it is retried.
#52 A schema change is attempted six times with waits doubling from 2s, and after the last failed attempt it gives up and leaves the table as it was.
#53 A schema change must not be attempted while an anti-wraparound autovacuum is running, and the reason must be reported.
#54 A plain CREATE INDEX on events(account_id) locked writes for 4 minutes, which is why index creation must not be done that way.
#55 Index creation must always use CONCURRENTLY and run one index at a time per table.
#56 If a concurrent index build fails, the invalid index is dropped and rebuilt once, and a second failure stops the process.
#57 The events table is partitioned in production.
#58 Indexes on the production events partitions are built newest partition first, because the slow queries are on the newest partitions, and attached to the parent index afterwards.
#59 The region_code backfill walks the primary key from the highest id downwards in batches of 5000 rows, because recent rows are what gets read, with at least 100ms sleep between batches even when all is fine.
#60 The table swap never runs by itself: a person must run the command stepstone swap, and it refuses to run on a Friday.

Notes from c2:
#187 The plan command's dry run must never touch the primary database, so it reads row counts from a replica and fails if none is configured.
#188 The plan command's time estimates are always given as a range, never a single number, because people treat a single number as a promise.
#189 The plan command exits with code 3 for a table over 50 million rows, so CI can stop the merge.
#190 The project's Go lint rejects error strings that begin with a capital letter.
#191 Backfill progress is kept in a table named stepstone_progress in the target database rather than a local file, because someone else may restart the backfill.
#192 On restart the backfill redoes the last finished batch, because the developer does not trust the batch edge; this is harmless since the update is idempotent.
#193 The backfill must not resume from a checkpoint if the table's columns were altered after it was saved, and it detects this by comparing a hash of the column definitions.
#194 A backfill checkpoint older than 7 days is rejected unless the --resume-stale flag is given.
#195 Replicas tagged reporting are skipped by the lag check, because the reporting replica is always behind.
#197 After a column type change the old column is not dropped for 14 days, and the drop step then refuses while any query recorded in pg_stat_statements still names the column.

Notes from c3:
#255 The foreign key from shipment_items to shipments is added NOT VALID and validated as a separate step, because adding it in one step timed out in staging.
#256 The validation of the shipment_items foreign key should run only between 01:00 and 05:00 database server time, because the scan hurts performance.
#257 The orphan check on the shipment_items foreign key must never delete data; on failure it lists up to 100 orphaned rows and changes nothing, because that data belongs to someone.
#258 The team wants only one backfill running per cluster at a time, with others queued, because two backfills on the same cluster drove IO through the roof one morning.
#259 The one-backfill-per-cluster limit is enforced by a session advisory lock, and the other backfills wait until it is released.
#260 A backfill's session advisory lock is released when its session ends, and the runner notices on its next query and exits.
#261 The backfill queue is ordered by the git commit time of each plan file, not by when someone typed the command.
#262 A plan marked urgent: true is placed at the front of the backfill queue and starts when the currently running plan finishes, without stopping that plan.
#263 The commit time of each plan file is read by planCommitTime in queue.go, which calls git log -1 for the file.
#264 A plan that changes a table already in the queue is rejected when it tries to join, and the rejection names the plan already queued.

Notes from c4:
#265 The dashboard's chart library requires numeric values while the API returns strings, so the values are parsed to numbers where the API response is read; this caused a TS2345 build break in ProgressBar.tsx after a dependency bump.
#266 The audit_events backfill sizes its batches to take about 300ms each and never uses a batch above 4000 rows, because 5000-row batches took 9s each and held row locks everywhere.
#267 Generating the dashboard's API types from the Go structs was offered as an option costing one more build step and is not decided; the five API types are still hand written.
#268 Marketing wants the customers.fullname column renamed to display_name, and the team never uses a rename column for this; a new column is added and both columns are kept in step with triggers.
#269 A column rename is carried out as an added column, a backfill, and two-way sync triggers.
#270 The SQL for the sync triggers lives in templates/sync_trigger.sql and is filled in by the rename step.
#271 The sync triggers on customers are prefixed zz_stepstone_ because Postgres fires triggers of the same timing in name order, so they run after the app's own customers triggers that rewrite the name and see their result.
#272 The sync trigger SQL template is embedded with go:embed and is never read from disk.
#273 The integration tests pass on Postgres 17 as well as on Postgres 16.

Notes from c5:
#290 The stepstone swap command refuses to run from Thursday 18:00 to Monday 08:00, because a swap run on Thursday at 23:00 broke a report that nobody noticed until Monday.
#291 The stepstone swap block window is evaluated in the local time of the machine running the command.
#292 The stepstone swap counts rows from the last 24 hours on both the old and new side and aborts on any difference, because 200 rows once failed to cross and broke a report.
#293 Rows written with session_replication_role = replica skip ordinary triggers, which is why rows went missing in a swap, and the stepstone swap row count check catches this case.
#294 The backfill pauses when replication lag is above 4 seconds, because at 10 seconds the read API was already serving stale profiles. Until 2026-10-26: pauses when replication lag is above 10 seconds.
#295 The backfill resumes only when replication lag is under 1 second, because resuming at 4 seconds made it flap.
#296 The backfill reads replication lag from the replay_lag column of pg_stat_replication on the primary, with one row per replica.
#297 The backfill treats a replica it cannot reach as lagging and stays paused until that replica answers, because replica-2 was down for an hour during a run and the backfill ran at full speed.
#298 TestThrottle was flaky because it slept in real time and raced the ticker, and a fake clock fixed it.

Notes from c6:
#312 Before a column is dropped, its primary key and value are copied into a side table in the stepstone_attic schema, because support wanted accounts.legacy_ref back after it had been dropped.
#313 Copies kept in the stepstone_attic schema are removed after 60 days.
#314 The stepstone abort command removes the sync triggers first, before anything else, because the sync triggers are what slow writes.
#315 The stepstone abort command keeps the half-filled new column or table unless --purge is given, because hours of backfill can be in it.
#316 The stepstone abort command refuses to run after a swap, because the application is already writing to the new table.
#317 The stepstone abort command requires --reason, and the reason is recorded with the user who ran it in the audit log.
#318 The pgx library is not vendored: it comes from the Go module cache, and the project has no vendor directory.

# trowel

trowel/c1a: what gets printed for the bags of finds in the trench
1. (c1) The context number on a finds label is printed much larger than the rest.
2. (c1) Finds labels carry no QR code, because they get muddy and are not scanned.
3. (c1) Every finds label is printed twice, one for inside the bag and one for outside.
4. (c1) Finds labels carry no date at all, since bags are filled over several days.

trowel/c1b: how heights from the site level get into a record
1. (c1) Heights are never typed in; the app calculates them from the raw level readings.
2. (c1) A backsight is carried over to later points until the station is changed.
3. (c1) The carried backsight expires at 12:30, so afternoon readings need a fresh one.

trowel/c2a: loading the surveyor's instrument files in the site hut
1. (c2) Columns are matched by their header names and never by their order.
2. (c2) If any point lies outside the site grid, the whole file is rejected.
3. (c2) A point id that already exists is not overwritten; the new point is kept with the suffix _r.

trowel/c2b: registering individual objects such as coins and brooches
1. (c2) Small find numbers run in one series across the whole site, starting at 5000.
2. (c2) A small find may be saved without coordinates but shows red on the trench list until it has them.
3. (c2) Objects from a spoil heap are never small finds and go into the bulk finds of their context.

trowel/c3a: entering and drawing the stratigraphic relationships between contexts
1. (c3) A relationship that would make a loop is refused and the whole chain of the loop is shown.
2. (c3) Contexts marked as the same are drawn as one box with the lowest number large and the others small underneath.
3. (c3) Lines implied by other lines are left out of the drawing, except cuts, which are always drawn.

trowel/c4a: how context numbers are handed out to the tablets
1. (c4) Tablets receive context numbers in blocks of 20 and ask for the next block when 5 are left.
2. (c1) The number of a deleted context is never issued again.
3. (c4) A tablet with no numbers left and no signal gives temporary T numbers that are replaced at sync.
A. (c1, replaced) Each trench gets context numbers in blocks of 100.

trowel/c4b: signing off context sheets and editing them afterwards
1. (c4) Only a supervisor signs a sheet, and the director signs sheets the supervisor wrote.
2. (c4) Signing locks description and measurements but leaves the interpretation editable.
3. (c4) Changes to the interpretation are appended with name and date, and the old text stays visible.

trowel/c5a: how soil samples are taken and queued for processing
1. (c5) Pit and hearth fills are sampled whole, while ditch fills and layers default to 40 litres.
2. (c2) Each tub of a sample is marked as n of the total number of tubs.
3. (c5) Waterlogged samples never go to flotation and stay wet and sealed for the specialist.
4. (c5) The flotation queue puts contexts flagged for dating first and then the oldest samples.
A. (c2, replaced) Every sample has a standard volume of 40 litres unless the context is smaller.

trowel/c5b: naming and describing the photographs taken on site
1. (c5) Photo names are site code, trench, context and a five digit sequence that is unique across the site.
2. (c1) The facing direction is picked by hand, not taken from the compass, and is required to save.
3. (c5) The scale bar tick is optional, and only ticked photos go into the archive export.
A. (c1, replaced) Photo names are trench, context and a sequence number.

trowel/c5c: tallying the pottery from each context
1. (c5) Pottery cannot be weighed until 24 hours after it is marked as washed.
2. (c5) Pieces joined by a fresh break count as one sherd, except rim pieces, which are each counted.
3. (c5) Unstratified pottery is counted but never weighed.

trowel/c6a: what happens when two tablets changed the same sheet
1. (c3) Records are merged field by field and not as a whole.
2. (c3) A text field really changed on both sides keeps both values and is flagged for the supervisor.
3. (c6) Munsell colour and dimensions take the newer value without a flag.
4. (c6) Newer means the time of typing on the tablet, not the time of syncing.

trowel/c6b: recording a burial when one turns up
1. (c6) While a skeleton is still in the ground, no photo from its trench is sent to the public dig diary.
2. (c6) A skeleton record cannot be created without the burial licence number.
3. (c6) The bones of hands and feet are bagged separately for every finger and toe.

Notes from c1:
#24 The Gradle build error 'Duplicate class kotlin.collections.jdk8' came from two Kotlin stdlib versions on the classpath, and aligning them through the BOM in the app's build file fixed it.
#25 The supervisors want finds bag labels printed from the tablet in the trench, on a Bluetooth printer.
#26 Finds bag labels show the site code, context number and material, with the context number large enough to read across the finds tray.
#27 Finds bag labels carry no QR code, because the labels get muddy and nobody scans them.
#28 Every finds bag label is printed twice, one copy to go inside the bag and one to be stapled outside.
#29 Finds bag labels carry no date at all, because bags are filled over several days and a date confuses the finds team; the record itself keeps its timestamps.
#30 Level readings are entered only as raw readings (benchmark, backsight, foresight), and the reduced level is calculated, never typed in.
#31 A level backsight is reused until the station changes but expires at 12:30, because the tripod always gets kicked over lunch, so any reading after 12:30 needs a fresh backsight.
#32 On 4 July 2026 two trenches both created context 214, because each offline tablet took the next context number from its own local copy.
#34 Deleted contexts are kept as voided and their numbers are never issued again, because the numbers are already written on tags in the ground.
#36 Each photo records the direction the camera was facing, because the archive asks for it.
#37 The tablet compass is unreliable next to the metal shoring in the trench.
#38 Photo facing is picked by hand from the eight compass points (N, NE, E and so on), and a photo cannot be saved without it.

Notes from c2:
#75 The surveyor delivers total station CSV files on a USB stick, which is loaded in the hut.
#76 The surveyor's new total station gives northing before easting in its CSV files.
#77 The total station CSV importer must map columns by their header names and never assume a column order.
#78 If any point in a total station file lies outside the site grid, the whole file is rejected, because that means the surveyor set up on the wrong station.
#79 The function from_shape is imported from geoalchemy2.shape, not from geoalchemy2.
#80 The server writes its logs to standard output, where Docker keeps them and they are read with docker compose logs server.
#81 When a total station point id already exists, the existing point is never overwritten; the new one is stored with an _r suffix, because reshoots are normal and the team wants to compare them.
#82 The geometry columns in the project are declared with SRID 27700, the British National Grid in metres.
#83 Small finds such as coins and brooches need an exact spot, recorded as three coordinates.
#84 Small find numbers form one site-wide series starting at 5000, not one series per trench, so that nobody mistakes a small find number for a context number.
#85 A small find may be saved without coordinates, because the surveyor might not come until 4, and it shows red in the trench list until the coordinates are added.
#86 Anything from a spoil heap is never a small find, since it has no position, and it goes into bulk finds for its context instead.
#88 If a context is smaller than 40 litres, the whole context is taken as the sample and 'whole context' is ticked.
#89 Flotation sample tubs are numbered '1 of 3', '2 of 3' and so on, because otherwise they go astray.
#90 The Docker image is about 2 GB because the build tools and GDAL headers stay in the final layer; a two-stage build would reduce it to roughly a third, but this is only proposed and was postponed.

Notes from c3:
#104 On the Harris matrix page the graph places the latest context at the top.
#105 On the Harris matrix page a relationship that would close a loop between contexts is refused, and the message lists every link of the loop, because the wrong link is usually three steps back.
#106 On the Harris matrix page contexts marked 'same as' are drawn as one box headed by the lowest context number, with the others in small print underneath.
#107 On the Harris matrix page a line implied by other relationships is left out of the drawing, except cuts, which always get their line, and every recorded relationship stays stored in the database.
#108 ktlint is in the app's Kotlin build for formatting checks.
#109 The emulator error 'x86 emulation requires hardware acceleration' was caused by virtualisation being switched off in the firmware, and switching it on in the firmware setting fixes it.

Notes from c4:
#238 Context numbers are issued to tablets in blocks of 20, and a tablet requests the next block when 5 numbers remain and there is signal. Until 2026-09-07: blocks of 100 per trench, with a trench taking the next free hundred when its block ran out.
#239 When a tablet's number block is empty and there is no signal, new context sheets get a temporary T number that the server replaces with a real number at sync.
#240 Only the supervisor can sign a context sheet, and not a sheet they wrote themselves; where the supervisor is the author, the director signs.
#241 Once a context sheet is signed, its description and measurements are locked, while its interpretation stays editable because it is meant to change.
#242 Each change to a context sheet's interpretation is appended as a dated, named entry, and earlier text stays visible below it.

Notes from c5:
#343 The flotation sample default is 40 litres for ditch fills and layers, and the whole fill for pit and hearth fills. Until 2026-11-13: 40 litres for every context.
#344 ktlint is pinned to the same version locally and in CI, because CI used a newer version than the local plugin and failed.
#345 Waterlogged samples never go to flotation; they stay wet and sealed for the specialist, and are kept out of the flotation queue.
#346 In the flotation queue, samples from contexts flagged for dating go first because of the lab deadline, followed by the rest oldest first.
#347 The pillow pin was raised to the patched release because the pinned version had a known pip-audit advisory.
#348 Photos are renamed to sitecode_trench_context followed by a five digit sequence unique across the whole site, because the archive bounced a batch whose sequence restarted per context. Until 2026-11-13: renamed on import to trench_context_sequence with a running number restarting per context.
#349 Photos have an optional scale bar tick that is not required, because working shots have no scale, and the archive export includes only ticked photos.
#350 Portrait photo thumbnails appeared sideways because the thumbnailer ignored EXIF orientation, and it now applies that orientation.
#351 The finds team wants pottery counts and weights per context recorded in the app instead of the paper tally.
#352 Pottery counts are kept separately for rims, bases and body sherds.
#353 Pottery is weighed only after washing, and its weight stays disabled until 24 hours after the bag is marked washed, because it needs a night to dry.
#354 Pottery refits with a fresh break count as one sherd, except rims, where every rim piece is counted because the specialist works from them.
#355 Unstratified pottery is counted but never weighed, because weighing it wasted the finds team's time.

Notes from c6:
#375 Supervisors have about 30 sync flags to clear every evening, and most of them were 'soil colour' differences caused by trailing spaces.
#376 For the Munsell colour and dimensions fields, when both sides changed the field the newer edit is taken without a flag, because these values are remeasured all the time. Until 2026-11-19: a same-field change on both sides kept both values and flagged the record for the supervisor.
#377 Which edit is newer is judged by the time it was typed on the tablet, not the time it synced.
#378 The trench 4 tablet syncs only once a week.
#379 On the hut laptop Postgres failed with 'could not create lock file' because its socket directory was missing or owned by another user after a reboot, and recreating the directory owned by postgres fixed it.
#380 The Postgres service on the hut laptop is enabled to start at boot.
#381 The server container's Docker restart policy is set to unless-stopped.
#382 A burial was found in trench 3 on 19 November 2026.
#383 Skeletons are recorded in a separate record from the context, and each skeleton gets its own SK number.
#384 While a skeleton is still in the ground, no photo from its trench may go to the public dig diary, including photos that do not show the skeleton.
#385 A skeleton record cannot be opened without its burial licence number, and no skeleton may be lifted without one.
#386 The skeleton bone inventory has a tick for each element, and hands and feet get a separate bag for every finger and toe, because the specialist cannot sort them otherwise.
