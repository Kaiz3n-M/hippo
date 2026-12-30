
## cuecard/c1

cuecard/c1a: how fast a subtitle may ask the viewer to read
1. Dutch and German allow 17 characters per second and other languages 15.
2. Children's programmes are limited to 13 in every language.
3. Spaces and punctuation are not counted.

cuecard/c1b: how the editor splits a long subtitle over two lines
1. A line holds at most 39 characters.
2. Articles stay with their nouns, and titles and first names stay with surnames.
3. When the lines are uneven the top one is the shorter.

cuecard/c1c: aligning subtitle in and out times with picture cuts
1. An out time within half a second of a cut moves to two frames before it.
2. An in time within that window moves onto the cut itself.
3. An in time is never pushed later than the start of the speech.

cuecard/c1d: how passages that are sung in the film are subtitled
1. Song cues are italic with a note sign at the start only.
2. Lyrics are not translated unless the job asks; the original title is shown.
3. Where speech overlaps a song, the song cue is dropped.

Notes:
#56 The subtitle reading-speed limit for Dutch and German is 17 characters per second, while other languages stay at 15.
#57 Children's programmes have a subtitle reading-speed limit of 13 characters per second in every language.
#58 The subtitle reading-speed counter counts only letters and digits, not spaces or punctuation, because the style guide says so.
#59 When a subtitle's line break has to be uneven, the top line should always be the shorter one.
#60 Subtitle lines are limited to 39 characters, not 42, because the client's old projector crops longer lines.
#61 A subtitle out time within half a second of a shot cut snaps to 2 frames before the cut, and an in time snaps exactly onto the cut.
#62 A subtitle in time should never be delayed when speech starts before the cut and the line runs over, because speech takes priority.
#63 A song subtitle cue is shown in italics with a ♪ at the start only, never at the end.
#64 Song lyrics are not translated by default; the song cue shows ♪ and the song title in the original language, and a job option turns on lyric translation.
#65 When speech overlaps a song, the song cue is dropped completely, because talking wins.

## cuecard/c2

cuecard/c2a: who the job server gives a new translation to
1. The translator with the fewest open video minutes is chosen.
2. Nobody is given more than 180 open minutes; if no one fits, the job waits and Marit is told.
3. The translator of the previous episode of a series is preferred even if busier.
4. The proofreader is never the job's own translator.

Notes:
#50 Job assignment picks the translator with the least total open video minutes first.
#51 Job assignment caps each translator at 180 open video minutes, and anyone who would go over 180 is skipped.
#52 A job that no translator can take under the 180-minute cap stays unassigned in the queue and is not forced onto anyone, and Marit gets a notification.
#53 Episodes of the same series should go to the translator who did the previous episode.
#54 Series continuity takes priority over workload, but the 180-minute cap still applies to the previous episode's translator.
#55 A proofreader can never be the same person as the translator of the same job, because this happened before.

## cuecard/c3

cuecard/c3a: the subtitle files sent to the broadcaster Northlight
1. Northlight files carry a byte order mark and CRLF line ends.
2. All cue times are offset to start at 10:00:00:00.
3. The file name is programme code, language and version, with no title.
4. Each redelivery gets a new version number and nothing sent is overwritten.

Notes:
#173 The streaming jobs' importer chokes on a byte order mark, so the BOM is added only to Northlight broadcaster jobs.
#174 Northlight wants SRT files with CRLF line endings.
#175 Northlight's timecode starts at 10:00:00:00 rather than zero, so all their cues need a ten-hour offset.
#176 Northlight subtitle filenames are the programme code, language and v-number joined by underscores, with no titles.
#177 For Northlight, the version number goes up on every redelivery, and a version already sent is never overwritten.

## cuecard/c4

cuecard/c4a: how agreed terms and species names are handled across a series
1. A series shares one glossary.
2. Translators only suggest terms and the lead approves them.
3. Suggested terms are not highlighted in the editor.
4. A species gets common and Latin name the first time in each episode, then the common name only, with Latin in italics.

cuecard/c4b: subtitling signs and captions that appear in the footage
1. Only on-screen text the narrator does not already say is subtitled.
2. It moves to the top of the screen when a lower third is burned in.
3. It is written in capitals.
4. Dates on signs keep their original format.

Notes:
#281 All jobs in a series share one glossary, not each job having its own.
#282 Translators can suggest glossary terms, but new entries start as suggestions and only the lead role, Marit, can approve them.
#283 A species name is shown as the common name plus the Latin name at its first use in each episode, then as the common name alone, and the Latin name is always italic.
#284 On-screen text in the footage is subtitled only when the narrator does not already say it, so shop signs and similar text are not translated by default.
#285 The editor warns when a forced-narrative cue repeats words from a neighbouring dialogue cue, as agreed by the developer.
#286 Forced-narrative cues are moved to the top of the screen where the analysis finds a burned-in lower third.
#287 Forced-narrative cues are upper-cased on export, so viewers know they are not someone talking.
#288 Dates on signs keep their original format and are not localised.
#289 The localiser skips dates inside forced-narrative cues.

## cuecard/c5

cuecard/c5a: how the editor guards unsaved work against crashes
1. Autosave runs every thirty seconds into a sidecar file, never over the project file.
2. If the autosave is newer on reopening, the user chooses; nothing is restored silently.
3. The last five autosaves are kept.
4. They are not deleted on a clean close but only after a week.

Notes:
#205 Cuecard autosave is turned on for everyone, every 30 seconds, instead of being off unless the preference is ticked.
#206 Cuecard autosave writes to a sidecar file and never over the real project file, because Sanne was burned by autosave writing a half-deleted thing.
#207 The cuecard crash 'RuntimeError: wrapped C/C++ object of type QGraphicsTextItem has been deleted' happened because the preview kept a reference to a cue item after the scene was cleared.
#208 When cuecard is reopened and the autosave file is newer, it shows both versions and lets the user choose, with no silent restore.
#209 Cuecard keeps the last five autosave sidecar files rather than only one.
#210 Cuecard logs go to ~/Library/Logs/cuecard/ on Sanne's Mac, with one file per day.
#211 Sanne's cuecard autosave sidecar files are kept after a clean close and pruned once they are seven days old.

## cuecard/c6

cuecard/c6a: what the quality check shows and when it blocks a job
1. Errors are listed first and warnings stay hidden until opened.
2. A job cannot be marked done with open errors.
3. The lead can dismiss an error only with a note.
4. A gap of less than four frames between cues counts as an error.

cuecard/c6b: carrying subtitles over when the client recuts a video
1. Old and new audio are matched and each block of cues is shifted by its own offset.
2. Cues from removed footage are parked, not deleted.
3. Only cues that moved need proofreading again.
4. The retime is made on a new version and the old one is kept.

cuecard/c6c: the page showing how much each translator has done
1. A translator sees only their own figures and the lead sees all.
2. People are listed alphabetically and never ranked.
3. A film counts in the month of its first delivery, and redeliveries do not count.

Notes:
#231 The QC report lists errors first and hides warnings until they are clicked.
#232 A job cannot be marked done while any QC error remains open, so its done button is disabled until then.
#233 Marit, the lead, can dismiss a QC error by writing a note, and the note appears in the QC report.
#234 A gap of less than 4 frames between cues is a QC error, not a warning.
#235 Python 3.9 was dropped from the project's classifiers and CI matrix because nothing on the job server or the build machines uses it.
#236 When a client recut removes material, cue timings are retimed by matching the old and new audio and shifting each block of cues by its own offset, because a single offset is not enough after scene cuts.
#237 Cues that fall inside material removed by a retime are parked in a parked list beside the timeline and are not deleted.
#238 When a retime moves a cue, that cue goes back to 'needs proofread', while cues that did not move keep their proofread tick.
#239 Retiming must never be applied on top of an old version; it creates a new project version and leaves the old one intact, because the client changes their mind constantly.
#240 The job stats page shows a table of delivered minutes per translator by month.
#241 On the job stats page, translators see only their own row, while Marit, the lead, sees all rows.
#242 The job stats page lists translators alphabetically by name and must not rank them, because it is not a leaderboard.
#243 On the job stats page, a film counts in the month it was delivered, not the month it was assigned.

## kerbside/c1

kerbside/c1a: whether a lorry is sent back when a resident reports a miss
1. No return visit if the crew logged the bin as not put out, with a photo.
2. Without a photo the resident is believed and the lorry goes back.
3. A report about today is refused until 4 pm.
4. Reports more than two working days late are turned down.

Notes:
#148 A missed-bin report for an address where the crew tapped 'not presented' gets an automatic reply to the resident instead of a return job.
#149 A 'not presented' tap counts only when a photo is attached; without a photo, the resident's word is taken and a return job is sent.
#150 The missed-bin report form refuses reports for today before 16:00 and tells the resident to come back after 4, because the lorry might still be coming.
#151 Missed-bin reports older than two working days are turned down, and the resident is given the next collection date.

## kerbside/c2

kerbside/c2a: what happens to a recycling bin with the wrong things in it
1. Serious contamination leaves the bin unemptied; minor contamination is emptied with a warning.
2. The third minor tag within ninety days counts as serious.
3. Shared bins at flats never escalate.

kerbside/c2b: limits and terms on booking large items for collection
1. A booking holds at most three items and a fridge or freezer counts as two.
2. The resident must confirm the items are on the kerb or in the front garden.
3. A collection we fail to make is rebooked free with no refund.
4. No free rebooking if the item was not put out.

Notes:
#131 Glass in the paper bin is severe contamination, so that bin is left unemptied.
#132 A bit of plastic in a bin is minor contamination, so the bin is emptied and the household is warned.
#133 The third minor contamination tag within ninety days counts as severe, so a household gets two warnings before a bin is left unemptied.
#134 Communal bins at flats are excluded from contamination escalation, because the household that caused the tag cannot be identified.
#135 The tablet build's Gradle sync fails with 'Unsupported class file major version 65' when the Gradle version is older than JDK 21.
#136 A bulky collection booking is limited to three items, because one booking of nine items took a whole morning.
#137 Each fridge or freezer in a bulky booking counts as two of the three items, because it needs the separate cage.
#138 Bulky collections take nothing from inside the property, because crews will not go in.
#139 The bulky booking form requires the resident to confirm that the item is on the kerb or in the front garden.
#140 Bulky collections are paid at booking, and if the crew fails to collect, the resident is rebooked free of charge with no refunds.
#141 A bulky collection that fails because the item was not put out is the resident's fault and gets no free rebooking; the booking is closed.

## kerbside/c3

kerbside/c3a: how a filling lorry gets sent off to unload
1. The crew is warned at 80 percent of payload and a tip run is added at 92.
2. The tip run goes in only after the current street is finished.
3. If the lorry cannot reach the tip by 15:15 it is parked loaded and tips first thing.
4. Food waste lorries are never parked loaded and go to the digester.

Notes:
#197 The crew tablet shows a warning banner when a lorry's load reaches 80% of its payload.
#198 When a lorry's load reaches 92% of its payload, a tip run is added to its route automatically.
#199 The automatic tip run is only inserted at the end of a street, because lorries turning round mid street leave half done roads, which draws complaints.
#200 The tip closes at 15:30.
#201 If a lorry cannot reach the tip by 15:15, it is not sent there; it parks loaded at the depot and tips first thing the next morning.
#202 The food waste lorry is never parked loaded overnight, because food waste stinks.
#203 Food waste goes to the digester instead of the tip, and the digester is open until 6.
#204 The crew tablet app sends about 3 MB of mobile data per shift, according to the team's logs.

## kerbside/c4

kerbside/c4a: how the crew app copes with losing signal on a round
1. Stops the crew completed override office route changes made meanwhile.
2. A stop the office cancelled that the crew also touched is put to the driver as a question.
3. Photos wait for depot wifi.
4. Hazard photos such as asbestos are sent at once over mobile data.

kerbside/c4b: how the collection calendar works around Christmas
1. In Christmas week there is no recycling collection and other rounds do not shift.
2. Rounds falling on Christmas Day run on the Saturday before.
3. The first recycling collection after Christmas takes extra waste in clear sacks.

kerbside/c4c: the text messages that remind residents about collection
1. Texts go only between 5 and 8 pm, and one that misses the window is dropped.
2. A household gets one text even with several bins.
3. A text is sent only when the day differs from the usual one.

Notes:
#11 A tap's time on the record is the time the crew tapped, not the time the tap reached the server.
#12 The crew app stores each tap's time on the device and sends it with the tap.
#13 If office changes the route while crews are offline and the crew has already done that street, the crew's version wins at sync.
#14 When office cancels a stop, for example after a house move, the app shows it to the driver as a question and applies neither version automatically.
#15 Photos upload only on the depot wifi, to avoid crews running up the mobile data bill.
#16 Hazard photos, such as asbestos, upload over mobile data immediately instead of waiting for depot wifi.
#17 After a bank holiday Monday, every collection round shifts by one day through to Saturday.
#18 Christmas week does not shift the collection rounds.
#19 In Christmas week recycling is not collected at all, and only general and food waste are collected.
#20 Rounds falling on 25 December run on the Saturday before.
#21 The first recycling pickup after Christmas takes side waste in clear sacks beside the bin, though side waste is normally never taken.
#22 A resident got a 2am text because the send job retried failed messages whenever the gateway recovered, at any hour.
#23 Each household gets one text per message, and when it has several bins the bins are listed in that single text.
#24 Residents get a text only when their collection day differs from their usual day, not on a normal week, to save SMS cost.

## kerbside/c5

kerbside/c5a: looking after households whose bins the crew fetch for them
1. A street cannot be closed until every assisted stop is ticked or given a reason.
2. The gate code is never shown on the list screen.
3. After a year the household is put on a list for the office to phone and the service carries on.

Notes:
#244 A street cannot be closed until every assisted stop on it has been ticked, so its Done button stays disabled until then.
#245 Skipping an assisted stop requires picking a reason.
#246 Assisted stops are shown as full-width yellow rows on the list screen.
#247 Each assisted stop row shows where the bin lives, such as behind side gate.
#248 The gate code is never shown on the list screen, because people film the tablets.
#249 The gate code on an assisted stop shows only after the row is tapped and hides after 10 seconds.
#250 Assisted status does not expire; instead, twelve months after approval the stop is flagged for the office to phone, because an 80-year-old should not be dropped over a form.

## kerbside/c6

kerbside/c6a: the terms of the paid garden waste service
1. There is no refund after the first fourteen days.
2. A mover keeps the subscription at a new address within the district.
3. A bin without this year's sticker is left, except in April when last year's counts.

kerbside/c6b: how the planner shares out streets among crews
1. Crews are balanced on minutes, using each street's median over four weeks.
2. A shift is capped at 8.5 hours including tip trips.
3. Overflow goes to a floating crew the same day, not to tomorrow.
4. School streets are never collected between 8:15 and 9.

kerbside/c6c: how crews sign in on the shared tablets
1. The tablet logs out when the route is closed and never on an idle timer.
2. Crews sign in with a four-digit PIN that works only on council tablets.
3. Every crew member signs in before the route starts.

kerbside/c6d: what crews do when they come across illegally dumped rubbish
1. A report needs a photo that shows the lamp post number.
2. Needles or a spot next to a school mean ringing the office at once.
3. Other reports go on a Friday list for enforcement.
4. Crews never load dumped rubbish, because it is evidence.

Notes:
#305 Garden waste subscriptions are refunded only within the first 14 days, with no refunds after that.
#306 When a garden waste subscriber moves house, the subscription transfers to the new address if that address is in the district.
#307 A garden waste bin is emptied only if its lid sticker is this year's colour, so a bin with no sticker is not emptied.
#308 April is a grace month for garden waste lid stickers because the post is slow, so last year's sticker colour is accepted in April.
#309 The round planner balances crews on minutes, using each street's actual durations from the last four weeks.
#310 The round planner uses the median of each street's durations rather than the average, because one roadworks day would distort an average.
#311 A crew's round has a hard cap of 8.5 hours, including tip trips.
#312 Work that would take a crew over its 8.5-hour cap goes to a floater crew on the same day, not the next day.
#313 The round planner never schedules streets by schools between 8:15 and 9.
#314 Crew members share the crew tablets.
#315 The crew app logs a crew out only when the route is closed, never on a timer, because crews sit in the cab for long periods. Until 2026-12-10: session timeout was 20 minutes, set by IdleTimeout in Program.cs.
#316 Crew app login uses a four-digit PIN, because crews will not type passwords while wearing gloves.
#317 The crew app PIN login works only on council tablets, not on anyone's personal phone.
#318 The driver and every loader must each sign in before a crew sets off, so injury claims can show who was on.
#319 Crews currently ring the developer about fly tips, and the developer writes each location on their hand.
#320 A fly tip report in the crew app must include a photo and the lamp post number, because without the lamp post number enforcement drops the case.
#321 Fly tip reports about needles or tips next to a school are phoned straight to the office, and all other fly tip reports go on a Friday list.
#322 Crews never load fly tips, not even one bag, because fly tips are evidence, so the fly tip report has no collected button and tells the crew to leave the tip where it is.
#323 The fly tip report feature is planned for release on Friday 2026-12-11, not on Thursday 2026-12-10.

## lychgate/c1

lychgate/c1a: how grave reservations that have run past their term get handled
1. The nightly sweep never frees a plot itself; it only puts it on a list for the registrar.
2. A reservation appears on that list only a full year after its end date.
3. The release button stays disabled until two warning letters at least three months apart are logged.
4. A plot that already has a burial in it never goes on the list.

Notes:
#178 The ReservationSweep must never free a plot on its own; it can only put the plot on a list for the registrar.
#179 The holder surname at PlotMapper line 88 can be null for plots bought by a parish.
#180 A plot appears on the release list only a full year after its reservation end date, because families are slow to respond.
#181 Before a plot is released, its holder must have been written to twice, at least three months apart, and the release button stays disabled until both letters are logged.
#182 A plot with at least one interment is excluded from the release list altogether, because the rest of the grave stays with the holder.

## lychgate/c2

lychgate/c2a: how close together burials may be booked for the grounds crew
1. A booking is refused if it starts within three hours of another burial's start.
2. The gap applies across all three cemeteries, because they share one excavator.
3. Ash interments are dug by hand and are left out of the gap check.

lychgate/c2b: checks applied when a mason applies to put up a headstone
1. In section C no headstone may be higher than 60 cm.
2. An application over the height limit is not rejected but set to referred, and only the committee chair can approve it.
3. No permit can be submitted until nine months after the latest burial in the grave.
4. Permits already approved are left as they are.

lychgate/c2c: what members of the public can find through the online burial search
1. Burials less than two years old are hidden from the public search.
2. For anyone under eighteen the public sees only name and year of death, never age or birth date.
3. The public sees the section only, never the plot number.

Notes:
#324 St Brannock's has only one mini excavator for digging graves, so two burials on the same morning there can't both be dug.
#325 Two burials on the same day at one cemetery are allowed only when they are at least three hours apart.
#326 The mini excavator is the same machine for all three cemeteries and is trailered between them, so the three-hour gap applies across all three cemeteries.
#327 Ash interments are dug by hand, so they are left out of the excavator gap check.
#328 Section C is the old lawn section of the cemetery, where headstones must not be over 60 cm high because the mowers need to see across it.
#329 A new headstone permit application over the height limit is not rejected outright but sits as Referred, and only the chair of the committee can waive the limit.
#330 Headstone permits that were already approved stay approved and are not changed by the new over-height referral rule.
#331 No headstone permit is given for any grave until nine months after the burial, because the ground has to settle or the stone leans.
#332 The public search hides interments less than two years old, while the office sees all interments.
#333 The public view never shows the age or birth date of a person who was under eighteen, only the name and year of death.
#334 The public view shows only the section letter and never the plot number, for everyone, and people ask the office for the exact spot.

## lychgate/c3

lychgate/c3a: moving a grave deed to a new person after the holder dies
1. A deed passes to one holder only, never to joint holders.
2. Every other next of kin must have a signed renunciation uploaded before the transfer can be saved.
3. A statutory declaration can stand in for a missing relative, which makes the deed provisional for six months.
4. A provisional deed allows burial but no sale or further transfer.

Notes:
#275 The deed transfer form for a deceased holder requires a scan of the death certificate before it can be saved.
#276 A deed transfer names a single new holder and never joint holders, because joint holding was tried and nobody could sign anything.
#277 A deed transfer needs a signed renunciation from each other listed next of kin, uploaded before the transfer saves.
#278 When a next of kin's renunciation cannot be obtained, a statutory declaration may be used instead, and the deed then becomes provisional for six months.
#279 While a deed is provisional, burials may still take place in it, but it cannot be sold or handed on.
#280 The development database filled up because its log file grew to 14 GB, and switching it to simple recovery and shrinking the log fixed it.

## lychgate/c4

lychgate/c4a: which rate a burial is charged at
1. The residence rate follows the address of the person who died, not of whoever pays.
2. Non-residents pay three times the resident fee.
3. Anyone who lived in town at any time in the two years before death counts as a resident.
4. Under eighteens pay no interment fee wherever they lived.

lychgate/c4b: how many sets of ashes a plot can take
1. An ash plot takes up to four sets of ashes.
2. A coffin grave takes up to six sets of ashes without using up any coffin space.
3. Adding ashes needs the deed holder's written consent, even for close family.

lychgate/c4c: how the grave map warns groundsmen about ground to keep off
1. Unsafe graves are shown hatched rather than by colour.
2. A grave dug in the last six weeks and the two on either side in its row are marked.
3. The mark stays until a groundsman confirms on site that it is safe.

lychgate/c4d: when the system raises orders for cutting the grass
1. General mowing orders are raised every two weeks from April to September only.
2. The war graves row gets its own weekly order all year round.
3. A section with a burial that day has its mowing moved to the next day.

Notes:
#251 Fee rates follow the deceased's address, and non-residents pay triple the resident rate rather than double.
#252 A deceased person who lived in town at any time in the two years before death counts as a resident for fees, so someone who moved to a care home is not penalised.
#253 The interment fee is zero when the deceased is under eighteen, wherever they lived.
#254 Ash plots take up to 4 sets of ashes, and ashes can also go into a full coffin grave, up to 6 sets, which do not use up a coffin space.
#255 Ashes can only be added to a plot with the deed holder's written consent, even when the deceased is the deed holder's mother.
#256 Unsafe graves on the cemetery map are shown with diagonal hatching rather than a colour, because Marek is colour blind.
#257 Marek is colour blind.
#258 A grave counts as unsafe, and is hatched on the map, if it was dug within the last six weeks, along with the two graves on each side of it in the same row.
#259 A hatched unsafe grave stays hatched until a groundsman ticks it off on site; the passage of time alone does not clear it.
#260 Grass-cutting orders for the whole cemetery are generated every other Monday from April to September only, with none in the rest of the year.
#261 The war graves row gets its own grass-cutting order every week all year, separate from the cemetery-wide order.
#262 A mowing order is never made for a section on a day it has a burial; it is pushed to the next day.

## lychgate/c5

lychgate/c5a: bringing the typed-up old burial ledgers into the database
1. The old grave number is kept exactly as written on every record.
2. Approximate dates are stored and shown as written, never turned into a made-up day; only the year is used for sorting.
3. Rows with the same name and year are both imported and flagged, never merged.
4. Imported burials do not count towards a grave's capacity until someone verifies them.

Notes:
#212 Volunteers have typed the 1880-1920 cemetery ledgers into CSV files, and the importer reads those files.
#213 The old grave numbering was redone in 1931, so many ledger rows do not match any current plot.
#214 The old grave number is kept exactly as written in the ledger on every imported record, whether matched to a plot or not.
#215 Approximate ledger dates such as 'abt 1887' are stored as the text as written, with a separate year used only for sorting and searching, and no day is invented, because invented days gave bad headstone replicas before.
#216 CsvHelper was updated to its latest minor version on 13 October 2026, and no code needed changing.
#217 Ledger rows with the same name and year are not merged, because babies often got the name of a dead sibling, so the pair is flagged for a person to check and both rows are imported.
#218 Imported interment records do not count towards a grave being full until someone has verified them, because otherwise half of section A would lock.

## lychgate/c6

lychgate/c6a: what the visitor kiosk hands to someone looking for a grave
1. It prints a narrow text-only slip with no drawn map.
2. Directions always start from the main gate.
3. Distances are given in paces.
4. Only one slip can be printed in a visitor's session.

lychgate/c6b: safeguards on letters sent out to grave holders
1. A letter is held and the registrar told when the holder appears in the burial records.
2. No letter goes out in the fortnight before Christmas; it waits until January.
3. Each letter is signed by the duty registrar by name, not by a team.

Notes:
#86 The kiosk in the chapel porch prints a map to a grave for visitors.
#87 The chapel porch kiosk prints its grave-finding slips on a 58mm receipt printer that the cemetery bought.
#88 The kiosk slip is text only with no map drawing, because a drawing is unreadable at receipt size.
#89 Directions on the kiosk slip always start from the main gate, because visitors do not know where the kiosk is relative to anything.
#90 Row distances on the kiosk slip are counted in paces, not metres.
#91 The kiosk prints one slip per visitor session, and a second tap does nothing.
#93 The letter mail merge takes the deed holder's address without checking the burial records, which caused a renewal letter to reach a daughter after the deed holder died in 2021.
#94 A letter whose deed holder appears in the cemetery's own burial records is held and the registrar is told.
#95 The check of deed holders against the burial records matches on name and birth date.
#96 Letters are always signed by a named person, the registrar on duty, never by 'the cemeteries team'.
#97 Letter generation fails if no duty registrar's name is set.
#98 The letter templates live in the repo under Templates/Letters, and the database only stores which template was sent.
#99 Letters to families go by second class post, and that is noted in the print batch header.

## tidepool/c1

tidepool/c1a: when a water temperature reading is bad enough to alarm
1. Both probes in a tank must be over the limit.
2. A difference of more than 1 degree between probes raises its own warning, in daytime only.
3. The excess must last five minutes, or fifteen for the big ocean tank.

tidepool/c1b: rules the dosing pumps follow when something goes wrong
1. A missed dose is skipped and never made up.
2. Each tank has a daily ceiling that only the vet can change.
3. No dosing while the return pump is off.

tidepool/c1c: handling of animals held apart after arriving
1. Quarantine tanks always come last on the rounds.
2. The stay is at least thirty days and restarts when a new animal joins the tank.
3. Release also needs the vet's sign-off.

Notes:
#263 Each reef tank has 2 temperature probes, and its temperature alarm should fire only when both probes are over the limit.
#264 When the two probes of a tank disagree by more than 1 °C, a low-priority warning is raised so someone can go look, but only between 08:00 and 18:00.
#265 Temperature alarms need the limit exceeded for five minutes sustained before they fire.
#266 The alkalinity pump ran twice on a Monday because the daemon restarted at 10:02 and replayed the 10:00 dose, since completed doses were only kept in memory.
#267 Dose records are written to the database before the pump starts and checked on startup, so a daemon restart does not replay a dose.
#268 A missed dose is never caught up later; a dose whose time has passed is logged as skipped.
#269 Each tank has a daily maximum dosing limit that applies whatever the schedule says; only the vet sets it and keepers cannot edit it.
#270 Dosing must stop while the return pump is off, because otherwise the dose pools in the sump and hits the fish all at once.
#271 The wall-screen kiosk browser lacks the web font, so the dashboard falls back to another font and renders oddly; the font is bundled with the app.
#272 The rounds list always puts quarantine tanks last, even when it is feeding time, because someone moved a net from Q2 into the seahorses.
#273 A quarantine tank must stay in quarantine for at least 30 days, and the clock restarts whenever anyone new is added to that tank.
#274 Releasing a quarantine tank needs the vet's sign-off as well as the 30 days, because days alone are not enough.

## tidepool/c2

tidepool/c2a: how keepers record meals and poor appetite gets noticed
1. A single button records a meal as planned, except for the octopus and rays, whose eaten food must be weighed.
2. Two refusals in a row put an animal on the vet's list.
3. Sharks are flagged only after ten days without eating.
4. Sunday is a fast day and never counts as a refusal.

Notes:
#225 The feeding log has one large 'fed as planned' button per tank, which records the tank's planned food and weight with the current time, because keepers say the log takes too long with wet hands.
#226 The octopus and ray tanks must record the weight actually eaten, not the planned amount, so the 'fed as planned' button does not apply to them.
#227 The SQLite database is backed up nightly with `.backup` to the second disk, and a copy off the machine is wanted but not yet arranged.
#228 An animal that refuses food two times in a row is added to the vet's morning list.
#229 Sharks skip meals normally, so they are flagged for the vet only after ten days without eating, not after two refusals.
#230 Sunday is a fast day and is excluded from the refusal counts.

## tidepool/c3

tidepool/c3a: how much water gets changed in a tank and when
1. No change while nitrate is under 20 mg per litre.
2. No single change is larger than 15 percent.
3. At least two days separate changes.
4. The fill valve stays shut unless new water is within half a degree of the tank.

tidepool/c3b: behaviour of the lamps over the tanks outside opening times
1. Sunrise and sunset ramp over forty minutes.
2. The hall switch does not affect tank lights at night.
3. A keeper's emergency button gives red light at 20 percent for fifteen minutes.

Notes:
#66 No water change is scheduled while the tank's nitrate is below 20 mg/l.
#67 Above 20 mg/l nitrate a water change is scheduled, and no single change is more than 15%, so larger needs are split over several days.
#68 Split water changes need at least two days between them, because the corals sulk otherwise.
#69 The fill valve only opens when the mixing vat temperature is within half a degree of the tank temperature.
#70 Sunrise and sunset lighting ramps over forty minutes instead of switching from off to full at 08:00, because the moray panicked at 8am.
#71 The keeper emergency button is the exception to the hall-switch rule and gives dim red light at 20% for fifteen minutes.

## tidepool/c4

tidepool/c4a: who gets rung at night and what makes it stop
1. A shift swap counts only once the other person accepts.
2. Alerts go one person at a time: on call, then second after ten minutes, then head keeper.
3. A life support pump failure rings the first and second together.
4. That pump alarm stops only when the pump runs again or the pump room button is pressed.

Notes:
#219 The on-call rota is kept in the dashboard, where people swap shifts themselves.
#220 A shift swap in the on-call rota takes effect only once the other person has accepted it, and stays pending until then.
#221 An on-call page goes to the on-call person first, then to the second person after 10 minutes without acknowledgement, then to the head keeper.
#222 Pages are never sent as group messages.
#223 When the life support pump stops, the first and second on-call people are rung at the same moment.
#224 For the life support pump alarm, a phone acknowledgement does not silence it; it keeps ringing until the pump reports running again or someone presses the button in the pump room.

## tidepool/c5

tidepool/c5a: what an overdue or failed salinity probe may still do
1. After sixty days without calibration a reading is greyed and controls nothing.
2. It can still raise alarms.
3. A calibration differing from the hand reading by more than 2 ppt marks the probe dead.

tidepool/c5b: safety limits on automatic topping up with fresh water
1. A top-off run lasts at most three minutes.
2. Hitting the limit locks top-off until a person resets it.
3. The reset can only be done at the tank, not from the dashboard.

tidepool/c5c: what the system does while a tank is being treated
1. Copper is never allowed in a tank with invertebrates, with no override.
2. The UV steriliser and skimmer switch off during treatment.
3. They come back on 48 hours after it ends.

tidepool/c5d: recording an animal being moved from one tank to another
1. Two different keepers confirm, one taking out and one putting in.
2. An unconfirmed move shows as in transit and pages after thirty minutes.
3. A group count that does not match is logged and does not block the move.

Notes:
#290 A salinity probe whose calibration is more than 60 days old has its reading shown in grey and stops controlling anything.
#291 A salinity probe past 60 days since calibration keeps raising alarms, because a wrong alarm is considered better than none.
#292 Salinity probe calibration requires the hand refractometer reading to be typed in, and if it differs from the probe by more than 2 ppt the calibration is rejected and the probe is marked dead.
#293 A top-off run is limited to 3 minutes, after which top-off locks until a human resets it, because an earlier run pumped fresh water into tank 4 for an hour.
#294 A locked top-off is reset only with the button on the tank's panel, not from the dashboard, because keepers need to look at the tank first.
#295 The vet wants a medication treatment record kept for each tank.
#296 A copper treatment killed a shrimp last year.
#297 Copper treatment is never allowed in a tank with any invertebrate on its stock list, with no override, not even by the vet.
#298 While a tank is under treatment, its UV steriliser and skimmer switch off automatically.
#299 The UV steriliser and skimmer of a tank switch back on 48 hours after its treatment ends, not straight away.
#300 Animal transfers between tanks are recorded as transfer actions because the team keeps losing track of which animal is in which tank.
#301 A transfer needs two keepers, one who takes the animal out and one who puts it in, and it completes only after both confirm.
#302 A transfer waiting for its second confirmation shows as 'in transit' and pages the developer after 30 minutes.
#303 Transfers of groups such as the anchovies are recorded by count rather than by names, and a group transfer asks for a number that can never go below zero.
#304 If a group transfer's number does not match the count in either tank's log, the mismatch is logged and the transfer is not blocked.

## tidepool/c6

tidepool/c6a: what the public screens beside each tank display
1. Temperature is rounded to whole degrees.
2. During an alarm only the species information is shown.
3. Animals in quarantine are left off.
4. A dead animal is removed at the next opening, not at once.

Notes:
#30 The daemon already exposes live tank temperature readings that the visitor screens next to the tanks can use.
#31 Visitor screens show tank temperature rounded to whole degrees to match the sign at the tank, because visitors asked why the screen said 25.3 when the sign said 25.
#32 During an alarm the visitor screens must show no alarm, no red and no numbers, and show only the species panel.
#33 The visitor screens' species list comes from the stock list, with anything in quarantine left out.
#34 The Svelte dev server reloaded itself repeatedly because it watched the SQLite file in the project folder, and excluding that file stops the reloads.
#35 A dead animal is removed from the visitor screens at the next morning's opening rather than instantly, because a child watched a name vanish.

## touchline/c1

touchline/c1a: which referee can be put on a given match
1. A referee is excluded from any club where they or family are registered.
2. The same referee does not get the same team again within four weeks.
3. Referees under eighteen only take youth games at least two years below their own age.
4. An unfilled game is left empty and flagged to the secretary on Tuesday.

Notes:
#152 A referee is excluded from appointment to a game if he or a listed relative is registered with any club, not just the club playing that game.
#153 A referee must not be appointed to the same team again within 4 weeks, because clubs complain about favourites.
#154 A referee under 18 may only referee youth games, and only age groups at least 2 yrs younger than the referee.
#155 When no referee fits a game, the game is left empty rather than bending the rules, and it is flagged on Tuesday so the secretary has time to act.

## touchline/c2

touchline/c2a: how a club gets a fixture called off
1. Inside 48 hours of kick-off only a pitch problem is accepted.
2. The other club must agree or the request goes to the organiser.
3. Not having enough players is a 3-0 forfeit, not a postponement.

touchline/c2b: what the referee is owed when a match is off
1. A referee who has arrived gets half the fee.
2. Called off more than three hours ahead pays nothing, and later but before arrival pays £5.
3. The home club pays these whoever caused it.

touchline/c2c: bans that follow from cards shown to players
1. A red card bans for one match, or three for violent conduct.
2. Five yellows ban for one match and the count resets on 1 January.
3. A ban is served only by matches actually played, not postponed or forfeited ones.

touchline/c2d: how scores are reported and published after the weekend
1. Both clubs enter the score and it publishes only if they agree.
2. If only one has entered by Monday 8 pm it is accepted and the other club is fined £10.
3. Under-12s and younger have no scores or scorers published.

Notes:
#118 A postponement request cannot be made less than 48 hours before kick-off unless its reason is pitch.
#119 A postponement request needs the other club to agree, and if that club refuses or does not answer, the request goes to the developer.
#120 'Not enough players' is never a valid reason for a postponement; choosing it records a 3-0 forfeit loss for that club.
#121 When the referee has already arrived at a called-off match, the referee is paid half the fee.
#122 When a match is called off more than 3 hours before kick-off, the referee is paid no fee.
#123 When a match is called off less than 3 hours before kick-off and the referee has not yet arrived, the referee is paid a £5 travel-only fee.
#124 The home club pays all referee call-off fees, even when the away club caused the call-off.
#125 A red card automatically gives a one-match ban, and a red card for violent conduct gives a three-match ban.
#126 Five yellow cards give a one-match ban, and the yellow card count resets on 1 January.
#127 A ban is served only in the team's next matches that are actually played; postponed and forfeited matches do not count toward it, because clubs were postponing and forfeiting on purpose to avoid bans.
#128 Both clubs enter a match result, and it is published only when the two entries match; otherwise it stays hidden until the developer sorts it out.
#129 If only one club has entered a result by Monday 8pm, that entry is taken and the other club is fined £10.
#130 Scorers are not shown for under-12s and younger, or when the scores are even, because these games are meant to be development.

## touchline/c3

touchline/c3a: how the league table orders and corrects the teams
1. Teams level on points are split by the games between them first.
2. Next comes fewest disciplinary points, with a yellow as 1 and a red as 5.
3. Then goals scored, counting no more than five a match.
4. A team folding before 1 March has its results wiped; after that they stand.

Notes:
#1 The league table breaks ties on head-to-head results before anything else, and does not use goal difference, because goal difference rewards thrashing weak sides.
#2 After head-to-head results, the league table breaks ties on fewest disciplinary points.
#3 In the league table, a red card counts as 5 disciplinary points for a team.
#4 After disciplinary points, the league table breaks ties on goals scored, with each match counting at most 5 goals towards the total.
#5 If a team withdraws before 1 March, all its results are removed from the league table as if it never played; withdrawals after 1 March leave its results standing.

## touchline/c4

touchline/c4a: deciding on the morning whether a pitch can be used
1. Inspectors set each pitch's status by 7:30, and no status means the game is on.
2. Youth games get first claim on another open pitch at the ground.
3. The referee can still call the game off on arrival, overriding the inspector.
4. Doing so needs a photo of the centre circle, not the goalmouth.

Notes:
#25 Whoever inspects a council pitch sets its open or closed status by 07:30 on the day, for every pitch.
#26 A pitch with no status set by 07:30 is assumed open, because closing pitches by default caused more grief.
#27 When one pitch at a ground is closed, youth games move to another pitch at that ground before adult games do.
#28 A referee can call off a match on arrival even when the inspector has marked the pitch open, and the referee's word is final.
#29 A referee's call-off needs a photo of the centre circle, not of the goalmouth, because goalmouth photos always look awful.

## touchline/c5

touchline/c5a: when a player may move to another club
1. He cannot play for the new club until seven days after approval.
2. No transfers after 28 February, except a goalkeeper to a club that has none.
3. Unpaid fines block the move.

touchline/c5b: filling in and seeing the list of players for a game
1. The sheet locks at kick-off, but substitutes can be added until half time.
2. The bench holds at most five.
3. The referee sees both sheets thirty minutes before.
4. A team does not see the other's sheet until kick-off.

Notes:
#36 A player's previous club registration is ended when a new registration is approved.
#37 A player cannot play for a new club until seven days after the new registration is approved.
#38 New transfers are refused from 1 March to the end of the season.
#39 A goalkeeper may still transfer from 1 March if the receiving club has no registered goalkeeper.
#40 A player who owes fines cannot transfer and must clear the fines with his old club.
#41 Unpaid fines on a player block the transfer, and the old club's secretary is notified.
#42 Club logo files over PHP's 2 MB upload limit caused a 500 error because the error was unhandled, so a validation message is shown instead.
#43 Managers fill in team sheets on their phones pitchside.
#44 Team sheets lock at kick-off.
#45 Substitutes can be added to a team sheet until half time, which is 45 minutes after kick-off, because players turn up late.
#46 The bench on a team sheet is limited to five players.
#47 The referee sees both team sheets from 30 minutes before kick-off.
#48 Each side sees the other side's team sheet only at kick-off.
#49 The same team sheet rules apply to youth games as to adult games.

## touchline/c6

touchline/c6a: how clubs are billed and chased for money owed
1. Charges go on one statement per club on the first of each month.
2. After 21 days unpaid a club cannot register players but still plays.
3. A disputed item is held off the bill until the organiser has looked.

touchline/c6b: how the knockout competition is drawn and played
1. Teams from one division cannot meet in the first round.
2. The lower division team is always at home.
3. There are no redraws; a withdrawal gives the opponent a bye.
4. A level tie goes straight to penalties.

touchline/c6c: checking that youth coaches are cleared to be there
1. A reminder goes sixty days before a check expires.
2. A youth sheet needs at least one coach with a valid check, and expired coaches cannot be named.
3. Only the welfare officer sees certificate numbers.

Notes:
#183 The treasurer wants one bill per club for fines and fees, not one email per fine.
#184 Club fine and fee statements are sent monthly, on the 1st of each month.
#185 A club has 21 days to pay overdue fees, after which it cannot register new players, but it is still allowed to play games because blocking games would punish the children.
#186 Disputed items are taken off a club's bill until the developer has looked at them.
#187 The queue worker on the server kept dying because it hit the memory limit while building statements, so it is set to restart after every 100 jobs and the statement query is chunked.
#188 Two teams from the same division cannot be drawn against each other in round 1 of the cup.
#189 In every cup round the team from the lower division always gets home advantage.
#190 When both cup teams are in the same division, home advantage is decided by a random pick.
#191 The cup draw can never be redone, and if a team withdraws its opponent gets a bye.
#192 A level cup tie goes straight to penalties with no extra time.
#193 Coaches are emailed 60 days before their DBS check expires.
#194 A coach whose DBS check has expired cannot be named on a youth team sheet.
#195 A youth game cannot be submitted unless at least one named coach has a valid DBS check.
#196 Only the welfare officer can see coaches' DBS certificate numbers; the developer and the clubs cannot, and they see only valid or expired.

## whiteout/c1

whiteout/c1a: conditions under which a snow gun is allowed to start
1. Starting is judged on wet-bulb temperature from the gun's own sensor, not the weather mast.
2. Fan guns need -2.5 or colder and lances need -4 or colder.
3. The temperature must stay below the threshold for twenty minutes before a start.

whiteout/c1b: protecting the water level in the reservoir during a run
1. Below 35 percent no new gun may start.
2. Running guns are stopped once the level reaches 30 percent.
3. They are closed one at a time starting from the top of the hill.
4. Ninety seconds pass between one closing and the next.

Notes:
#156 Dry air temperature is no guide to whether snowmaking is safe, because at 91% humidity the wet bulb can be close to zero when dry air reads -1.5, and guns then made soup.
#157 Gun start decisions are based on wet bulb temperature, not dry air temperature.
#158 The weather mast is in a sun trap by the lodge, so gun start decisions use each gun's own sensor and not the mast.
#159 A gun with no reading from its own sensor does not start.
#160 The wet bulb start threshold is -2.5 for fan guns and -4 for lances.
#161 A gun start needs twenty continuous minutes below its wet bulb threshold, because without this the guns flapped on and off at dusk.
#162 The fire brigade has a claim on reservoir water, so no new guns start while the reservoir is below 35%.
#163 Running guns carry on until the reservoir falls to 30%, and then they shut down.
#164 When the reservoir reaches 30% and guns shut down, they close one at a time from the highest hydrant downwards, because closing them together hammered the pipe and cracked a flange.
#165 The fitter says ninety seconds should pass between each gun shutdown in the sequence, so the pressure can settle.

## whiteout/c2

whiteout/c2a: which compressor gets started when more air is needed
1. The electric unit with the fewest running hours starts first.
2. The diesel unit starts only when both electrics run and pressure has been under 7 bar for five minutes.
3. The diesel unit never starts between 22:00 and 06:00, even if pressure drops.
4. A stopped unit may not restart for fifteen minutes.

Notes:
#166 The pump house compressors are started in order of running hours, with the unit that has the fewest hours going first, instead of by lowest number.
#167 A compressor that is already running is never swapped out, and the start order applies only when another unit is needed.
#168 The pump house gateway client timeout was raised from 1 s to 3 s, because modbus exception 11 (gateway target device failed to respond) comes from a slave timing out.
#169 Compressor unit 3 is the old diesel unit.
#170 Compressor unit 3 starts only when both electric compressors are running and pressure is still under 7 bar for 5 minutes.
#171 Compressor unit 3 never starts between 22 and 6 because of the neighbours, and if pressure drops then the guns are simply lost.
#172 A compressor unit that stops needs 15 minutes before it can restart, for motor protection, because the VFD does not enforce this itself.

## whiteout/c3

whiteout/c3a: which pistes get water when there is not enough for all
1. The nursery slope is served first.
2. Next come the pistes that lead from the lift top stations down to the car park.
3. The rest follow thinnest snow first, using depth from the groomer GPS.
4. A piste with 60 cm or more gets no water at all.

whiteout/c3b: what guns beside the lifts do in wind
1. A lift-side gun reacts when wind over 10 km/h blows towards the lift within sixty degrees either side.
2. Fan guns turn their head away first and stop only if they cannot turn far enough.
3. A stopped gun restarts only after ten calm minutes.

whiteout/c3c: how snowmaking makes way for the grooming machines
1. Guns on a piste stop six hours before its grooming slot.
2. On the nursery slope two hours is enough.
3. A piste with no booked slot is treated as groomed at 6 am.

whiteout/c3d: how the on-duty operator is told about faults
1. Ordinary faults are gathered into one message every fifteen minutes.
2. A burst pipe or a gun frozen open triggers an immediate phone call.
3. An unanswered call after three minutes goes to the pump house landline.

Notes:
#100 The nursery slope is always first in the snowmaking gun queue.
#101 After the nursery slope, the routes linking the lift top stations to the car park come next, so people can get down.
#102 All other slopes are queued after those routes, thinnest snow first.
#103 Snow depth for the queue comes from the groomers' GPS readings, not the depth stakes, because the stakes have drifted.
#104 A slope that already has 60 cm of snow gets no snowmaking water, however much water is available.
#105 Lance 14 painted the chairlift cables with ice in the wind, which led to the lift-side wind rule.
#106 Guns next to a lift stop when the wind blows toward that lift at over 10 kmh.
#107 The wind check for lift-side guns covers 60 degrees either side of the bearing to the lift, because the lift tops are gusty.
#108 A gun stopped for wind does not restart until the wind has been calm for 10 minutes.
#109 Fan guns turn their head away from the lift before stopping, and stop only if the head has no room to swing.
#110 The piston bully groomer went out at 5am into a wet fresh pile and got stuck.
#111 Guns on a piste stop six hours before its booked grooming slot, because the snow has to sit and drain.
#112 The nursery slope's guns stop two hours before its booked grooming slot, because the nursery is flat.
#113 A piste with no grooming slot booked is assumed to be groomed at 06:00.
#114 Hydrant fault SMS alerts sent the developer's phone 40 messages on a Sunday, which led to batching the alerts.
#115 Hydrant faults are collected into one digest message every 15 minutes, listing all current faults.
#116 A burst pipe or a gun frozen open skips the digest and places a voice call straight away, not an SMS.
#117 If nobody picks up the voice call within 3 minutes, the pump house landline is rung.

## whiteout/c4

whiteout/c4a: the valve sequence when a lance is shut down
1. Water closes first and air keeps blowing to clear the lance.
2. The air purge lasts two minutes, or six when wet bulb is below -8.
3. If air pressure is lost during the purge, the hydrant drain is opened.
4. Such a lance cannot be started remotely until someone resets it at the hydrant.

Notes:
#6 Stop closes the water and air valves in the same write, which caused lance 9 to freeze solid after stop.
#7 A lance shutdown closes the water valve first and keeps the air valve open to clear the water out before the air is closed.
#8 The air purge after a lance stop runs for two minutes normally and for six minutes when the wet bulb is under -8.
#9 If air pressure is lost during a purge, the lance opens the hydrant drain, is marked Check by hand, and refuses remote starts until the local reset input at the hydrant is seen.
#10 The Postgres container is mapped to host port 5433 in the override file because a local Postgres already holds port 5432.

## whiteout/c5

whiteout/c5a: when the system may refill the reservoir
1. No refilling between 17:00 and 20:00 on weekdays.
2. Under 40 percent it refills even in the expensive hours.
3. Water is taken from the stream only while it flows above 80 litres a second.
4. A dead or stale weir gauge counts as too low.

whiteout/c5b: what happens when an operator forces a gun by hand
1. A forced state returns to automatic after two hours.
2. Forcing a gun between midnight and 5 am sends the operations manager a text.
3. Reservoir and freeze safety stops still win over a forced on.

whiteout/c5c: the summary the operations manager gets each morning
1. It is sent by 6:30 with water used, hours per piste and overrides.
2. It fits on one page.
3. Volumes are in cubic metres.
4. On nights with no snowmaking it is still sent, saying none was made.

Notes:
#72 The electricity contract was changed by the tariff people, and the expensive hours are 17-20.
#73 The refill pumps must not fill the reservoir between 17-20, the expensive hours.
#74 The refill pumps may fill the reservoir between 17-20 when the reservoir level is under 40%.
#75 Saturday and Sunday have no expensive-hours window, so the reservoir can be filled at any time on weekends.
#76 The stream intake may only take water when the stream flows above 80 l/s, because of the permit.
#77 A dead weir gauge is treated as flow below 80 l/s, so the stream intake stays closed.
#78 An operator override of a gun expires after two hours and returns to automatic control, because kev forced gun 22 on Tuesday and it ran until Thursday.
#79 The safety stops for the reservoir and for freezing take priority over a forced-on gun.
#80 The ops manager wants the morning report by 6:30.
#81 The morning report covers water used, hours per piste, and anything overridden.
#82 The morning report is limited to one page, because the ops manager reads it on the lift.
#83 The morning report gives water volumes in cubic metres, not litres.
#84 The morning report cuts off long override lists and states how many overrides it left out.
#85 The morning report is sent even on nights with no run, as a single line saying no snow was made, because otherwise the ops manager rings.

## whiteout/c6

whiteout/c6a: making snow on pistes while skiers are on the hill
1. Between 8:30 and 16:30 no gun starts on an open piste unless ski patrol grants it gun by gun.
2. A grant requires patrol to confirm that padding and net are on the gun.
3. The gun does not start unless the hydrant's orange beacon is flashing.
4. A grant ends at closing time the same day.

Notes:
#142 During opening hours no gun should run on an open piste, except in the closed part of the piste at night.
#143 Gun starts on an open piste are blocked between 8:30 and 16:30.
#144 Ski patrol can grant an exception that lets a gun start on an open piste during the blocked hours, because early in the season patrol sometimes want it.
#145 A ski patrol exception applies to one gun at a time and is granted only after patrol confirm that the padding and the net are on it.
#146 A gun starts only while the orange beacon on its hydrant is flashing, and if the beacon output fails the gun does not start.
#147 A ski patrol exception expires at closing, 16:30 the same day, and does not carry over to the next day.
