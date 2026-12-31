
# apiary

apiary/c1a: who can see where members keep their colonies
1. (c1) Only the owner and the bee inspector liaison see an apiary's exact position.
2. (c1) Everyone else sees only a 1 km square with no pin.
3. (c1) Exports carry only the square, whoever downloads them.

apiary/c1b: what happens to people whose yearly subscription has not been paid
1. (c1) Unpaid members have until 30 April before anything is blocked.
2. (c1) After that they cannot make new bookings, but their hive records stay readable and cannot be edited.
3. (c1) They can always check borrowed kit back in.

apiary/c2a: when a colony's honey may be harvested after mite treatment
1. (c2) A hive's honey cannot enter a batch until 14 days after the treatment strips are taken out.
2. (c2) The check blocks the batch and does not merely warn.
3. (c2) A hive with no recorded removal date stays blocked, with no date guessed from the packet.

apiary/c2b: which honey is fit to be sold at the association's table
1. (c2) A batch with more than 19 percent water cannot go on the stall.
2. (c2) Heather honey is allowed up to 21 percent.
3. (c2) Two readings are taken from different buckets and the higher one counts.

apiary/c3a: what the system does when an inspection reports a notifiable brood disease
1. (c3) Only the inspector liaison is alerted, not the membership.
2. (c3) Moving frames or colonies into or out of that whole apiary is blocked.
3. (c3) Only the liaison can lift the block, not the owner.

apiary/c3b: how beginners are matched with experienced keepers
1. (c3) A mentor has at most two beginners.
2. (c3) A mentor needs three full seasons of beekeeping first.
3. (c3) People from the same household are not paired.

apiary/c4a: how a reported cluster of bees is passed to someone to fetch
1. (c1) The call goes to the nearest collector first, one person at a time.
2. (c4) Each collector has 10 minutes to accept before it moves on.
3. (c1) Anyone who has had a swarm in the last seven days is skipped.
4. (c4) Bees inside a chimney or wall are not dispatched, and the caller gets the removal message.
A. (c1, replaced) Each collector has 20 minutes to accept before it moves on.

apiary/c4b: records kept by the group that rears new queens
1. (c4) The mark colour is set from the year by the international code and cannot be chosen.
2. (c4) A colony scoring under 3 for temper in any of its last three inspections cannot be bred from.
3. (c4) Queen records are never deleted, so daughters keep their mother.

apiary/c5a: the terms on which the shared honey spinner is lent
1. (c5) A loan lasts five days, but only two from 15 July to the end of August.
2. (c2) A member holds only one future booking at a time.
3. (c5) One clear day is left between two loans.
A. (c2, replaced) A loan lasts three days.

apiary/c5b: swapping members' old beeswax for new sheets
1. (c5) A kilo of clean cappings earns 700 g of foundation.
2. (c5) A kilo of old brood comb earns only 300 g.
3. (c5) No wax is taken from a member whose apiary had foulbrood in the last two years.

apiary/c6a: warnings sent to owners from the weighing devices under colonies
1. (c3) Weight loss is judged from the 3 am readings only.
2. (c6) The loss over seven days must exceed 4 kg from October to February, and 2 kg in other months.
3. (c6) In May and June a drop of 1.5 kg or more between two nights sends a possible swarm text at once.
A. (c3, replaced) A loss of more than 2 kg over a week alerts the owner all year round.

apiary/c6b: what must happen before borrowed equipment goes to the next person
1. (c2) A returned item must be marked as cleaned by the borrower.
2. (c6) The quartermaster must pass it before it can go out again.
3. (c6) Kit that was at a diseased apiary is scorched or soda washed first, and which was done is recorded.

Notes from c1:
#37 Hex had to be installed on the developer's new laptop with mix local.hex before mix deps.get worked.
#38 Last year four people drove to the same swarm, which is why swarm calls now go to one collector at a time.
#40 The text message gateway takes Latin-1 while the app holds names in UTF-8, which garbled accented caller names in swarm texts.
#41 A collector who has collected a swarm in the last seven days is skipped when swarm calls go out, so swarms are shared round and newcomers get some.
#42 Only the owner and the bee inspector liaison see the exact apiary position; everyone else sees a 1 km square with no pin, because a member had two hives stolen after the map showed where everyone's apiary was.
#43 Exports, including the CSV the secretary downloads, carry only the 1 km square and never full coordinates, whoever downloads them.
#44 Subscriptions run out on 31 March and lapsed members get a grace period until 30 April; from 1 May an unpaid member can no longer make bookings, while their hive records stay visible but read-only.
#45 Returning kit always stays possible for every member, paid up or not, so nobody is locked out of checking kit back in.

Notes from c2:
#46 The site was down on Sunday 2026-07-19 because the disk filled up with old database copies and SQLite could not write.
#47 Half the members put honey supers back on while the varroa strips are still in.
#48 No honey batch may be made from a hive until 14 days after its varroa strips are recorded as removed, not from when they went in, because a warning gets ignored, so the rule is a block and not a warning.
#49 A hive stays blocked from honey batches when no strip removal is recorded, and the removal date is never guessed from the treatment packet dates.
#50 The mix format differences show up only when it is run by hand, because the developer's editor does not run it on save.
#51 Honey jars fermented on the stall table last year, which is why the stall now refuses wet honey.
#52 Honey reading over 19% water may not go on the stall, while heather honey may go up to 21% water.
#53 A honey batch needs two water readings from different buckets, and the higher of the two counts.
#54 The batch page should use bigger text and larger buttons, because half the members are 70.
#57 Reminder emails went out twice because two schedulers were running after a restart, and the reminder job is now set to run only once a day.

Notes from c3:
#189 Scale weight-loss alerts compare only the 3 am readings and ignore daytime weights, because daytime weights jump as foragers come and go.
#190 The scale graph page is in lib/apiary_web/live/scale_live.ex, and its chart data is built in Scales.series/2.
#191 A foulbrood tick on an inspection alerts only the inspector liaison, straight away, and not the whole membership, because rumours spread.
#192 A foulbrood tick freezes the whole apiary, so no frames or colonies can be moved in or out of it in the app.
#193 Only the inspector liaison can lift a foulbrood freeze, not the apiary owner.
#194 A beginner mentor needs three full seasons behind them before they can mentor.
#195 Each mentor takes at most two beginners.
#196 Mentor pairs never include two people from the same household, because the Hargreaves tried that and it ended badly.

Notes from c4:
#197 A swarm call goes first to the nearest collector on the list, who has 10 minutes to say yes before the call moves on to the next collector, because swarms do not wait. Until 2026-09-08: the collector had 20 minutes to say yes.
#198 A swarm call about a colony inside a chimney or wall is not sent to any collector, because it is a removal and not a swarm; the caller is given the pest people message instead.
#199 The phone number field on the swarm caller form is required.
#200 The beekeeping club is starting a queen rearing group, which needs queen records.
#201 A queen's mark colour follows the international colour for the year of emergence, and members must not be able to choose it.
#202 A colony that scored under 3 for temper on any of its last three inspections must not be used for grafting, because the group does not want to breed stingers.
#203 A queen that dies or is replaced stays in the family tree and is never deleted, because her daughters point at her.

Notes from c5:
#271 An extractor loan lasts five days, or two days from 15 July to 31 August, because everyone wants it then. Until 2026-09-29: an extractor loan lasted three days.
#272 One free day is kept after every extractor loan so the next member is not waiting on the drive to collect it.
#273 The wax exchange keeps a wax balance per member, because it had been done on paper and led to arguments.
#274 Clean cappings are credited 700 g of foundation per kilo, and old brood comb 300 g per kilo because it is mostly cocoons.
#275 Wax from a member whose apiary has had foulbrood in the last 2 years is refused at entry, for two years after the case.
#276 The wax balance page shows grams rather than whole kilos, because whole kilos looked odd.

Notes from c6:
#330 The scale upload sends readings in batches of 100, because a box sends a week of readings in one go after losing signal and the uploads timed out.
#331 From October to February the owner of a hive is texted when that hive's scale loses more than 4 kg in seven days, because the 2 kg alert went off for half the scales in October; the rest of the year keeps the 2 kg limit. Until 2026-11-16: texted when a hive's scale loses more than 2 kg in seven days at any time of year.
#332 In May and June a night-to-night drop of 1.5 kg or more sends a possible-swarm text at once, because such a drop is probably a swarm.
#333 Returned kit goes out again only after the quartermaster has passed it, in addition to the cleaned tick, because the cleaned tick was being ticked by everyone without checking. Until 2026-11-16: a cleaned tick alone let returned kit go to the next member.
#334 Kit returned from an apiary with disease must be scorched or soda washed before it goes out again, and the method used is written down.
#335 The backup runs at 02:30 every night.

# chisel

chisel/c1a: how the state of a surveyed stone is judged and recorded
1. (c1) A stone takes the grade of its worst face.
2. (c1) A stone that has not been surveyed is shown as not seen, never as sound.
3. (c1) A grade cannot be made better without a new photo.

chisel/c2a: how photographs are taken on site and kept safe
1. (c2) A photo stays on the tablet until the server confirms a matching checksum.
2. (c2) The stone must be selected before the shutter works.
3. (c2) The user confirms that the scale stick is in each photo, or retakes it.

chisel/c2b: what happens when tablets send their records to the server
1. (c2) Conflicting measurements of a stone are both kept and the foreman chooses.
2. (c2) Notes from different tablets are all kept, with the foreman's notes listed first.
3. (c2) Over mobile data only text is sent, and photos wait for wifi.

chisel/c3a: how each stone on a facade is named over its life
1. (c1) A stone is numbered by course from the ground up, then position left to right as seen from the street.
2. (c3) A replacement gets the old number with the suffix R, and the old record stays.
3. (c3) A split stone's halves are lettered a and b, and neighbours are never renumbered.
A. (c1, replaced) A replacement stone takes over the number of the stone it replaces.

chisel/c3b: how the app guards masons against heavy pieces
1. (c3) Weight is computed from the full sawn block, not the carved shape, times the stone's density.
2. (c3) A piece over 25 kg is marked as a two person lift.
3. (c3) A piece over 80 kg needs the hoist and cannot be put on a single mason's job list.

chisel/c4a: how the printed shapes for cutting stone are produced
1. (c1) Templates print at 1:1 with a 100 mm check bar on every sheet.
2. (c4) 3 mm is taken off the beds and perpends and nothing off the moulded face.
3. (c4) A moulded stone gets no template unless both ends have been measured.
A. (c1, replaced) A joint allowance of 5 mm is taken off every side.

chisel/c4b: who can be given which pieces of work
1. (c4) Carved ornament is given only to people marked as carvers.
2. (c4) An apprentice's job needs a named supervisor.
3. (c4) Nobody has more than two carvings open at once.

chisel/c4c: how new stone is requested from the quarries
1. (c4) 25 mm is added to every face of an ordered block.
2. (c4) Every block on an order has its bed direction marked.
3. (c4) Orders are collected into one per quarry every other Friday.

chisel/c5a: what permission is needed before original stone is replaced
1. (c2) No replacement stone goes to the saw without the conservation officer's approval on file.
2. (c5) Approval is given per stone and becomes void if the grade changes.
3. (c5) A loose stone may be removed without approval if it is logged with a photo the same day.
A. (c2, replaced) The officer approves a whole elevation at once.

chisel/c5b: what the monthly progress document for the client contains
1. (c5) Only stones that are finished and have passed the check are included.
2. (c5) No mason's name appears in it.
3. (c5) Before and after photos are paired only if taken from the same side.

chisel/c6a: how pointing work and its mortar are controlled and recorded
1. (c3) Each mortar batch records its mix and where the sand came from.
2. (c3) A pointing job done below 5 degrees is flagged.
3. (c6) A flagged job stays open until a cure check at least 7 days later.
4. (c6) Once the sample panel is accepted, its mix is locked for the whole facade.

chisel/c6b: what happens between a stone being worked and being accepted
1. (c6) Nobody may pass a stone they worked themselves.
2. (c6) A rejected stone goes back to the same mason at the top of their list.
3. (c6) The job sheet says to cut the mason's mark on the top bed only.

Notes from c1:
#15 Stones in the stone survey web app are labelled by course number counted up from the ground, then position counted left to right as seen from the street, so 07-03 is the seventh course, third from the left.
#17 The developer accepted the four stone condition grades sound, watch, repair and replace as the fixed set for the survey.
#18 A stone's condition grade is the worst grade among the faces surveyed on it, since each visible face is graded separately.
#19 A stone with the grade 'not seen' is never treated as sound, and on the elevation it is drawn hatched.
#20 Stone records saved before the faces field existed have no faces array, so the app fills in an empty one when loading them.
#21 The developer wants a stone's grade to go up only when a photo newer than the current grade is attached, while lowering a grade needs no photo.
#22 The team never calls these stones blocks, so the database table for them is named Stone.
#23 The Python template script reads the profile points for each stone from the JSON file that the web app exports for that stone.
#24 The developer wants the template PDFs printed at 1:1 with a 100 mm check bar on every sheet, because the office printer scaled the last one about 4% small.
#25 The reportlab package, which the template script needs, is listed in requirements.txt.

Notes from c2:
#158 The upload app keeps each original photo on the tablet until the server returns a matching checksum, because a dropped connection lost a whole afternoon of chapel job photos.
#159 A SocketTimeoutException in the upload log (E/Upload) means the upload connection dropped, and the upload app catches it and retries.
#160 The photo shutter stays disabled until a stone is picked, because photos had been attached to the wrong stone when they were assigned afterwards from memory.
#161 The app cannot detect the scale stick in a photo reliably, so the person confirms after each shot that the stick is in it.
#162 Every photo must show the scale stick, because it is needed for sizing, and a shot without a confirmed stick must be retaken.
#163 The app's Gradle build took 6 minutes because the configuration cache was off and annotation processing ran twice, so the developer chose to turn the configuration cache on.
#164 The app version is 2.3.
#165 When two people measure the same stone differently, both measurements are kept side by side and flagged for the foreman to pick, and a measurement is never silently overwritten.
#166 All notes from the sync are kept, and the foreman's notes are shown on top.
#167 On mobile data only text records sync and photos wait for wifi, because the lads pay for their own mobile data.

Notes from c3:
#169 A replacement stone takes the label of the stone it replaces with the suffix R, for example 04-11R, and the record of the replaced stone stays as it was. Until 2026-08-27: a replacement stone takes the label of the stone it replaces, with no suffix.
#170 The original record of a replaced stone is read-only.
#171 When a stone is split in two, the neighbouring stones are never renumbered, because drawings are already out, and the halves are named with the letters a and b.
#172 Stone 02-05 split in two becomes 02-05a and 02-05b, and no other stone's label changes.
#173 Bea's tablet drew the elevation view upside down because its older webview reports a flipped y axis, so the SVG transform is now set explicitly.
#174 A stone's estimated weight is its full sawn bounding block volume times the density of its stone type, not its carved shape, so the estimate errs on the heavy side.
#175 The stone types list once had Portland twice because one entry had a trailing space, and the two entries were merged.
#176 A stone over 25 kg is shown with a two-person lift badge.
#177 A stone over 80 kg is marked as hoist only and cannot be put on a single mason's job list.
#178 The drawing library is loaded lazily so that the main bundle stays under the 500 kB chunk size warning of vite build.
#179 Pointing logged below 5 °C is flagged on the job, because lime does not tolerate cold.
#180 The cold-weather pointing flag shows in the job list and on the job page in the office.

Notes from c4:
#236 Stone templates take 3 mm off the bed and perpend edges and leave the moulded face at full size, because the moulded face is the shape seen.
#237 Some points in the template outline carry a third curve value, which made offset.py fail with 'too many values to unpack'.
#238 A moulded stone cannot get a template until both end profiles are recorded, because old building walls are never true, so one end measurement cannot be trusted.
#239 Template PDF labels are printed at 11 pt, not 7 pt, because the 7 pt text was too tiny to read.
#240 Carved ornament pieces may be assigned only to people marked as carvers, because an apprentice was once given a capital to carve.
#241 An apprentice's job cannot be saved without the name of a supervisor on it, because every apprentice on any work needs a named person looking after them on that job.
#242 Each carver may have at most two carvings open at once, because otherwise everything is half done; a third open carving is refused.
#243 Quarry orders add 25 mm to every face, so each dimension on the order grows by 50 mm, because blocks arrive from the quarry at exact size with nothing left to work.
#244 Quarry order dates are printed as day, month, year, not American month-first.
#245 Every line on a quarry order must state the bed direction, and the order cannot be sent with one missing, because a block without a marked bed is sawn any way and spalls.
#246 Quarry requests are collected into one order per quarry every other Friday, because the quarry charges per delivery.

Notes from c5:
#277 Officer approval is now given per stone rather than per facade, because one signature for a whole elevation is no longer accepted, and any grade change on a stone voids its approval so it must be asked again. Until 2026-10-05: the officer's approval was given for a whole facade (elevation) at once.
#278 A loose stone may be removed without officer approval, but the removal must be logged with a photo the same day.
#279 The app has an emergency removal entry that requires a photo and is marked overdue if not logged by the same day.
#280 The office PC's npm install failed because its Node was older than the project requires, and updating Node to the version in .nvmrc fixed it.
#281 The EBADENGINE warning on the office PC came from one old package, and updating that package removed the warning.
#282 A monthly report goes to the church.
#283 The monthly church report counts and shows only stones that are finished and have passed the check.
#284 Mason names are removed from all monthly report pages, because the client was phoning Pawel directly.
#285 Before and after photos of a stone in the monthly report are paired only when taken from the same viewing side; otherwise the stone appears without pictures, because photos from different angles made it look like a different building.
#286 The monthly church report is generated by scripts/monthly_report.py.

Notes from c6:
#303 A job flagged for cold pointing stays open until a cure check dated 7 days later.
#304 Once a sample panel is accepted, its mix is locked for the whole facade, and batches using another mix are refused.
#305 Nobody may pass at the check a stone they worked themselves.
#306 A rejected stone returns to the mason who worked it, as the first item on their list.
#307 The team does not say QA, so the QA step is called Check in the code and on screen.
#308 The banker mark is cut on the top bed only, where it will not be seen, and the job sheet says so.
#309 In the code, a perpend is the perp field on the joint model, and V is the vertical dimension of a stone.

# downlink

downlink/c1a: protecting the dish and mast when the weather turns windy
1. (c1) A gust above 55 km/h stops tracking and parks the antenna.
2. (c1) Parking for wind means pointing the dish straight up, not driving to the home position.
3. (c1) Tracking resumes only after 10 full minutes without a gust above the limit.
4. (c1) An anemometer that gives no reading for 60 seconds counts as too windy.

downlink/c2a: compensating for the frequency moving as a satellite passes over
1. (c2) The Doppler correction is updated every 500 milliseconds.
2. (c2) The SDR is never retuned during a pass; the correction is shifted in software.
3. (c2) The SDR's centre frequency sits 25 kHz away from the nominal one to keep the DC spike off the signal.

downlink/c2b: what becomes of received frames that arrive damaged
1. (c2) Frames with a bad CRC are kept in a separate quarantine folder.
2. (c2) A frame with a bad CRC is never put into the telemetry database.
3. (c2) Quarantined frames are deleted after 90 days.
4. (c2) A quarantined copy is deleted at once when a good copy of the same frame arrives.

downlink/c3a: keeping the antenna cable from being twisted or overrun
1. (c3) The azimuth must stay between 0 and 400 degrees, although the rotator can reach 450.
2. (c3) An unavoidable unwind happens only below 10 degrees elevation, at the start or end of the pass.
3. (c3) After the last pass of the day the antenna returns to azimuth 180.

downlink/c3b: safeguards around sending commands up to a satellite
1. (c3) Transmitting is allowed only while the satellite is above 15 degrees elevation.
2. (c3) Commands go only to the club's own satellite, fixed in the code and not configurable.
3. (c3) A second member, not the one who typed the command, must confirm it in the dashboard.
4. (c3) A confirmation expires after 5 minutes.
5. (c3) A command without acknowledgement is never sent again automatically.

downlink/c4a: choosing between two satellites that are overhead at once
1. (c1) Where neither the priority list nor earlier skips decide, the pass with the higher maximum elevation wins.
2. (c4) A satellite on the priority list beats an unlisted one if it reaches more than 20 degrees.
3. (c4) A satellite skipped twice in a row for overlap gets its next overlapping pass regardless.
A. (c1, replaced) The higher pass always wins.

downlink/c4b: passing decoded telemetry on to a satellite's owners
1. (c4) Frames are sent as one batch after the pass, not as they arrive.
2. (c4) A failed delivery is retried every hour and given up after 3 days.
3. (c4) GPS position fields are stripped before anything is sent.
4. (c4) Batches are delivered strictly oldest first.

downlink/c4c: warning when the club satellite's power is running low
1. (c4) The warning is raised only after 3 consecutive frames below 6.8 V.
2. (c4) Frames sent while the satellite is not sunlit are ignored.
3. (c4) The warning clears only once the voltage is back above 7.1 V.

downlink/c5a: how old the orbit data may be before it isn't trusted
1. (c2) An established satellite is not scheduled once its elements are more than 14 days old.
2. (c5) Within 30 days of its launch a satellite needs elements no more than 3 days old.
3. (c2) A download that comes back empty or incomplete leaves the old element file in place.

downlink/c5b: telling the operators when passes bring in no data
1. (c1) An alert for one satellite is raised only after 3 empty passes in a row.
2. (c5) Empty passes in a row from 2 different satellites are alerted immediately, even at night.
3. (c1) Single-satellite alerts raised between 23:00 and 07:00 are held until morning.
4. (c5) Passes that peak below 10 degrees do not count towards any empty-pass alert.
A. (c1, replaced) No alert at all is posted between 23:00 and 07:00.

downlink/c5c: where the station gets its time and what a wrong clock does
1. (c5) The station clock takes its time from the GPS receiver, not from NTP.
2. (c5) A pass with a clock off by more than 1 second is still recorded, with its frames marked time-suspect.
3. (c5) The clock is never stepped while a pass is running.

downlink/c6a: clearing out raw radio recordings so the disk doesn't fill
1. (c3) IQ recordings of passes that decoded something are deleted after 14 days.
2. (c6) For passes that decoded nothing, only the newest 5 recordings per satellite are kept.
3. (c6) A recording with a .keep file beside it is never deleted.
4. (c6) With less than 50 GB free, a pass is decoded live without recording IQ.
A. (c3, replaced) Recordings of passes that decoded nothing are never deleted.

Notes from c1:
#58 Building the tracker on the station pc needs the libusb development headers, which the last system upgrade removed; the README lists this under build requirements.
#59 The tracker parks the antenna pointing straight up at 90 degrees elevation, not in the home position, when a gust exceeds 55 km/h, because the dish catches the least wind that way.
#60 After parking for wind, the tracker resumes only after 10 full minutes with no gust above 55 km/h, because otherwise the antenna flaps up and down all evening.
#61 The tracker's wind-protection module is named WindGuard, which replaced the earlier name WindThing.
#62 Cargo.lock of the tracker is committed to git, because the tracker is a deployed program and not a library.
#63 If the anemometer gives no reading for 60 seconds, the tracker treats it as too windy and parks the antenna, because a frozen or unplugged sensor must not leave the dish tracking in wind.
#65 The tracker's plan printout shows all times in UTC, each followed by a Z.
#66 The developer dislikes vague function names such as do_it.
#67 The tracker has no Makefile or justfile; it is built and tested with plain cargo build and cargo test.
#68 The tracker posts an operator channel alert only after the third empty pass in a row for the same satellite, and the count resets on any decoded frame, because one empty pass is normal.

Notes from c2:
#88 The Doppler correction on the UHF satellites is updated every 500 ms as a digital shift in software, and the SDR is not retuned during a pass, because retuning leaves a gap and loses the frame.
#89 The SDR centre frequency sits 25 kHz above the nominal frequency, so the DC spike does not lie on the signal.
#90 Some club satellites have weak transmitters, so a few bad bytes in their frames are still useful, and the decoder keeps frames with a bad CRC.
#91 Frames with a bad CRC go to a separate quarantine folder and never into the telemetry database, because a flipped bit in a voltage looks like a dead satellite.
#92 Quarantined frames are kept for 90 days and then deleted by a daily cleanup.
#93 When a good frame arrives with the same satellite and sequence number as a quarantined frame, the quarantined copy is deleted at once.
#94 The decoder expects raw IQ samples and cannot read a WAV file directly, so the test helper in tests/common converts a two-channel WAV into those samples.
#95 The orbit elements are downloaded by ops/fetch_tle.py, and the tracker reads whatever file is there.
#96 A satellite whose orbit elements are more than 14 days old is not scheduled and is listed as stale in the plan, because the element fetch once failed silently for a week in October.
#97 The TLE fetch script runs every 6 hours from the timer, not once a day.
#98 When a TLE download comes back empty or partial, the old element file is kept, because a bad download caused a problem before.
#99 The TLE fetch script writes to a temporary file, checks that every entry has both lines with valid checksums, and replaces the old file only after that check passes.

Notes from c3:
#100 The antenna rotator travels from 0 to 450 degrees, but the coax cable only tolerates 0 to 400 degrees, so the tracker keeps the azimuth between 0 and 400 degrees.
#101 When a pass cannot be done in one sweep, the rotator unwinds only while the satellite is below 10 degrees elevation, at the start or end of the pass, so the part of the pass lost during the unwind is at the low end and the high part is never interrupted.
#102 After the last scheduled pass of the day, the rotator drives to azimuth 180 so the cable hangs relaxed overnight.
#103 The ops CI job runs ruff check before pytest.
#104 The club has obtained the licence to send commands to the club cubesat.
#105 send_cmd.py transmits only when the satellite is above 15 degrees elevation.
#106 send_cmd.py sends commands only to the club's own cubesat, whose NORAD ID is a constant hardcoded in the code and never a setting, and no other NORAD ID is ever allowed.
#107 A command to the club cubesat must be confirmed in the dashboard by a different member than the one who typed it.
#108 A command approval in the dashboard expires after 5 minutes.
#109 When a command to the club cubesat gets no acknowledgement, it is only reported and never retransmitted automatically, because a double reboot command would be bad.
#110 Each IQ recording of a satellite pass takes about 2 GB on the station pc.
#111 A nightly job deletes IQ recordings older than 14 days.

Notes from c4:
#113 A satellite on the priority list in the config beats an unlisted satellite when two passes overlap, as long as the listed satellite peaks over 20 degrees; otherwise the pass with the higher maximum elevation wins. Until 2026-08-11: the scheduler keeps the pass with the higher maximum elevation and drops the lower one.
#114 After a satellite has been skipped for overlap twice in a row, its next overlapping pass is taken regardless of the other pass.
#115 The scheduler's plan file holds only the next 48 hours, and older passes are appended to a history file, because the plan file had grown to 3 MB by keeping every past pass.
#116 The history file is in JSON lines format with one pass per line, so appending is cheap and it can still be grepped.
#117 The university students receive the decoded telemetry of their satellites pushed to their own HTTP endpoint.
#118 Telemetry is sent to the students' endpoint once after each pass ends, as one batch.
#119 The students' telemetry server is a Raspberry Pi under someone's desk.
#120 Failed telemetry batches for the students' endpoint are queued on disk, retried hourly, and dropped after 3 days.
#121 The telemetry forwarder uses the requests library, which is already a dependency of the ops scripts.
#122 The GPS position fields are removed from telemetry before it is sent to the students, because their launch contract says position must not be shared raw.
#123 Each student group receives only the frames of its own satellite in the telemetry forwarder.
#124 Telemetry batches go to the students' endpoint strictly oldest first, so a newer batch waits behind a failing one, because their system cannot handle batches out of order.
#125 The station runs Python 3.11, and the Python project's pyproject sets requires-python to 3.10 because the match statement needs 3.10.
#126 The beacon frame layout is defined in decoder/src/beacon.rs as one struct, with the byte offsets given in comments.
#127 A battery warning is raised after 3 consecutive beacon frames below 6.8 V, because single voltage readings are sometimes junk.
#128 Beacon frames with the sunlit flag off are left out of the battery check, because the cubesat's voltage is always low in eclipse and recovers.
#129 The battery warning stays active until the voltage is back over 7.1 V, not cleared at 6.8 V.

Notes from c5:
#130 A satellite launched less than 30 days ago is not scheduled when its orbit elements are more than 3 days old, because freshly launched satellites drift quickly; all other satellites keep the 14 day limit.
#131 The dashboard's charts are drawn with Chart.js, through a small wrapper component.
#132 An operator alert for two empty passes in a row from different satellites is posted at once at any hour, because it points to the station's own hardware; a single-satellite alert still waits until 07:00. Until 2026-08-18: every alert between 23:00 and 07:00 was queued until 07:00.
#133 Passes peaking below 10 degrees do not count towards the empty-pass alert or the two-satellite alert, because the team never hears those passes anyway.
#134 The frame parser's first version was committed under the developer's name in March, and most later lines were changed in a reformat commit.
#135 The frame parser's reformat commit is listed in .git-blame-ignore-revs, which git blame skips once blame.ignoreRevsFile is set to that file.
#136 The station PC rebooted without network and started recording before its clock was set, which dated two frames to 1970.
#137 The station PC takes its clock from the GPS receiver rather than NTP, because the uplink drops too often.
#138 If the station PC clock is more than 1 second off, the pass is still recorded and every frame from it is marked time-suspect.
#139 The station PC never steps its clock during a pass, because a step wrecks the Doppler correction, so clock corrections that would step the time wait until no pass is running.
#140 The project's code uses the chrono crate for time throughout, and the time crate appears only as an indirect dependency.
#141 The station has a GPS receiver with its own serial port, which supplies the station PC's clock.

Notes from c6:
#324 The IQ recording cleanup keeps only the 5 newest empty-pass recordings per satellite and deletes older ones. Until 2026-11-15: the cleanup skipped every recording of a pass with zero decoded frames, so they piled up to 310 GB.
#325 The dead satellite from spring produces one empty-pass recording every pass.
#326 A recording with a .keep file beside it is never deleted by the IQ cleanup, whatever its age, so that a specific recording such as the first signal of a new satellite can be kept.
#327 If free disk space is below 50 GB before a pass, that pass is decoded live without recording IQ, and the pass log says so.
#328 The downlink systemd unit has a 10 second restart delay, because it restarted in a tight loop when the SDR was unplugged (from deploy/downlink.service)
#329 The systemd unit file for the downlink service is deploy/downlink.service in the repository.

# hemline

hemline/c1a: how the import sorter orders and moves the imports at the top of files
1. (c1) A bare import with side effects is never moved, and no import is sorted across it.
2. (c1) Imports are grouped as standard library first, then third party, then the project's own.
3. (c1) A comment directly above an import, with no blank line between, moves together with that import.

hemline/c2a: which configuration file applies and how mistakes in it are treated
1. (c2) The nearest hemline.toml is used as a whole, and settings from parent files are not merged in.
2. (c2) The search for a configuration file does not go above the repository root.
3. (c2) An unknown key is a hard error that suggests the closest known key.

hemline/c2b: how automatic fixing changes files without damaging them
1. (c2) Plain --fix applies only safe fixes, and any fix that could change behaviour is unsafe.
2. (c2) If the reparsed tree differs in an unintended way, all fixes for that file are discarded.
3. (c2) A fixed file is written to a temporary file and renamed over the original, keeping its permissions.

hemline/c3a: what happens with lines that are too long because of text in them
1. (c1) A string literal is never split into pieces.
2. (c3) A line that is too long only because of a URL is not reported at all.
3. (c3) A long string that is a call's only argument goes on its own line, indented once, with the closing parenthesis below.
A. (c1, replaced) A line that is over the limit because of a URL is reported as a warning.

hemline/c3b: how a file's invisible bytes and line breaks are written back
1. (c3) A file is written with the line ending that most of its lines already use.
2. (c3) When both line endings are equally frequent, LF is written.
3. (c3) A byte order mark is kept in TypeScript files and removed from Python files.

hemline/c4a: what a comment that silences a finding does and covers
1. (c1) A suppression that names no rule code is itself an error.
2. (c4) A suppression covers only the one statement that follows it.
3. (c4) An unused suppression is reported but never removed by automatic fixing.
A. (c1, replaced) A suppression with a rule code covers the whole block that follows it.

hemline/c4b: which findings show up when only a branch's changes are checked
1. (c4) Changes are measured against the merge base with main, not its tip.
2. (c4) Untracked files are checked in full.
3. (c4) A finding caused by the change is reported even if it points at an unchanged line.

hemline/c4c: when stored results from earlier runs may be reused
1. (c4) A stored result older than 7 days is not reused.
2. (c4) The cache is never read during a run that fixes files.
3. (c4) A damaged cache file is deleted without a warning, with only a line in the debug log.

hemline/c5a: what status the command returns to the pipeline that ran it
1. (c2) Status 2 means that hemline itself could not run, for instance because of a bad configuration.
2. (c5) Warnings alone give status 0, and give 1 only with --strict.
3. (c5) A file that cannot be parsed does not stop the others, and the run ends with status 3.
A. (c2, replaced) Warnings count as findings and give status 1.

hemline/c5b: what the editor plugin does when a file is saved
1. (c5) A file with a syntax error is left completely unchanged.
2. (c5) Saving only formats and applies no lint fixes.
3. (c5) After 2 seconds the plugin gives up and saves the file unformatted.

hemline/c6a: how files that nobody writes by hand are treated
1. (c3) A file with @generated in its first five lines is skipped.
2. (c3) A generated file named on the command line is checked but never rewritten.
3. (c6) Everything under a directory called vendor counts as generated.
4. (c6) The run prints at the end how many files were skipped as generated.

hemline/c6b: how old findings are set aside when a team adopts the tool
1. (c6) A baseline entry is matched by rule and a hash of the line's text, not by line number.
2. (c6) The baseline shrinks automatically but grows only with --accept-new.
3. (c6) The baseline file is sorted by path.

Notes from c1:
#181 The import sorter never moves a bare import, because it has side effects, and never sorts imports across one, so each bare import splits the list into separately sorted runs.
#182 The import sorter groups imports in this order: standard library, then third party, then the project's own imports, with one blank line between groups.
#183 A comment placed directly above an import with no blank line between them moves together with that import when the import sorter reorders imports.
#184 A licence header at the top of a file stays at the top when imports are sorted, because a blank line follows it.
#185 The line wrapper never splits a string literal, even when it is wider than the line limit, because people grep for error messages.
#186 A suppression comment with no rule code is itself an error, HL000, because a bare ignore once silenced every rule in a file for good.

Notes from c2:
#247 The hemline config loader does not merge settings across hemline.toml files; the closest hemline.toml is used alone, and any key it leaves out takes the built-in default.
#248 The hemline config search stops at the directory containing .git and never walks up past the repository root, because a hemline.toml in the home directory leaked into every project.
#249 An unknown key in a hemline config is a hard error that suggests the closest real key name, because a silently ignored misspelt key like line_lenght went unnoticed.
#250 Hemline's dev profile sets debug = 1 for dependencies in Cargo.toml, because most of the slow debug build link time was debug info for the parser crates.
#251 Hemline uses the plain toml crate and not toml_edit, because it only reads config files and never writes them back with comments intact.
#252 Hemline's --fix applies only fixes tagged safe, and any fix that can change behaviour is tagged unsafe and is not applied by --fix.
#253 Hemline removing an unused binding whose right-hand side is a function call is tagged unsafe and only reported, because removing it deleted the call and its side effects.
#254 Hemline reparses a file after applying fixes and discards all fixes for that file if the syntax tree changed in any way the fix did not intend.
#255 Hemline writes a fixed file to a temporary file, copies the original's permissions onto it, and renames it over the original, because a plain new file lost the executable bit on a script.

Notes from c3:
#257 Hemline does not report a line as too long when the only reason it is too long is a URL, because 300 such warnings in one repo could not be acted on.
#258 When a call's only argument is a string literal too wide for the line, Hemline puts the string on its own line indented once and closes the parenthesis on a separate line, because it never splits string literals.
#259 Hemline writes the line ending used by most lines of a file, falling back to LF on a tie, because Windows users saw every line show as changed after formatting.
#260 Hemline no longer depends on one of its two yaml crates, because the test helper that pulled it in was rewritten to use the other crate.
#261 Hemline keeps the byte order mark on TypeScript files, because an old tool choked on resx-like files without it, and writes Python files without one, because the Python loaders choke on it.
#262 Hemline declares a minimum supported Rust version of 1.80 in Cargo.toml, and CI builds against that version.
#263 Hemline skips any file with @generated in its first five lines, because about 2000 protobuf output files carry the marker, and a marker further down does not count because the team mentions it in its own code.

Notes from c4:
#336 A suppression comment with a rule code applies only to the single statement right after it, not to the whole block that follows, because one class-level ignore of HL104 silenced 40 findings. Until 2026-11-23: covers the whole block that follows it.
#337 HL104 is the Python rule that checks for mutable default arguments.
#338 Unused suppressions are reported as HL001 and --fix must not delete them, because some are kept for an upcoming branch.
#339 In the PR check's changed-lines mode, new untracked files are checked in full.
#340 In changed-lines mode a finding caused by the developer's change is reported even when it points at an old line, because findings are compared with the base version of the file.
#341 The developer keeps the git2 library for the diff and merge base rather than shelling out to git, which would require git on the path.
#342 The cache key includes the tool version and the config hash, and cache entries older than 7 days are recomputed, because the team patches the tool locally without bumping its version.
#343 Fix runs never read the cache and always parse from source, because the developer does not trust the cache for writing.
#344 A cache file that cannot be read is deleted quietly and rebuilt, with one line in the debug log, instead of stopping hemline with an error.

Notes from c5:
#345 Hemline exits 1 only for errors by default, so warnings alone exit 0, and with --strict warnings also give exit 1. Until 2026-11-24: exit 1 for any findings, warnings included.
#346 Hemline keeps checking the other files when one cannot be parsed and exits 3 at the end if any file could not be parsed.
#347 Hemline exits 2 only when it does not run at all.
#348 The VS Code plugin's npm run compile fails with tsc not found until npm ci has installed its dependencies.
#349 The VS Code plugin leaves the buffer unchanged on save when the file has a syntax error, because the parser recovers from errors and a recovered tree scrambled a half-typed function.
#350 The VS Code plugin runs only the formatter on save and no lint fixes, because a safe fix deleted an import the developer had just typed before writing the code using it.
#351 The VS Code plugin bundle was 4 MB because a date library was used for one log timestamp, so the library was removed in favour of toISOString, leaving the bundle well under 1 MB.
#352 The VS Code plugin is at version 0.9.1, and the tag 0.9.1 was created locally.
#353 The VS Code plugin gives the formatter two seconds on save and, on timeout, saves the file as typed, because a huge generated-looking schema file made save hang.

Notes from c6:
#354 Hemline treats any file under a directory named vendor as generated and skips it, the same as files carrying the @generated marker.
#355 Hemline's run summary ends with the number of files skipped as generated, because the developer could not tell from the output whether any file had been skipped.
#356 A big team wants to adopt Hemline but has 5000 existing findings, so a baseline file is planned to let them adopt it; the baseline file is only partly built.
#357 Hemline's baseline matches each recorded finding by its rule and a hash of the offending line, not by path and line number as the first draft did, because an edit above a finding would otherwise revive it.
#358 Hemline's baseline hashes use the blake3 crate, which was already a dependency.
#359 The developer wants the Hemline baseline file to shrink by itself as findings are fixed, but never to grow by itself.
#360 Hemline's baseline drops entries for fixed findings on each run, and adds new findings only when run with --accept-new.
#361 The Hemline baseline file is written sorted by path, then rule, with one entry per line, so that the teams adopting it get fewer merge conflicts.

# penstock

penstock/c1a: clearing weed and debris from the screen in front of the pumps
1. (c1) The rake starts only when the level difference across the screen is at least 15 cm for 2 minutes.
2. (c1) While the rake moves, the pumps keep running at half speed instead of stopping.
3. (c1) If the difference remains after 3 rake cycles, the rake is locked out and someone is called.

penstock/c2a: what to believe when the level sensors in a well are wrong
1. (c2) When the two sensors differ by more than 8 cm, the higher reading is used.
2. (c2) A disagreement lasting over an hour opens a maintenance ticket.
3. (c2) A sensor reporting exactly the same value for 6 hours is treated as stuck and left out.

penstock/c2b: when someone takes over the pumps by hand at a station
1. (c2) While the cabinet selector is in manual, the box ignores pump commands from the server.
2. (c2) Manual falls back to automatic after 8 hours, even if the selector is still in manual.
3. (c2) The dry-run cutoff stays active in manual.

penstock/c3a: when the outfall sluice to the river may open and must shut
1. (c3) The sluice opens only when the outside water is at least 6 cm below the inside.
2. (c1) It closes as soon as the difference falls under 3 cm.
3. (c1) It stays shut when the river gauge gives no reading.
4. (c3) After closing it does not reopen for 20 minutes, while closing is never delayed.
A. (c1, replaced) The sluice opens only when the outside water is at least 10 cm below the inside.

penstock/c3b: how a pump station behaves when it loses the central server
1. (c3) After 5 minutes without the server the box controls the level itself.
2. (c3) On its own the box uses the last target received from the server, not the built-in one.
3. (c3) On its own the box runs only one pump.
4. (c3) On reconnecting, the box uploads everything that happened while it was offline.

penstock/c4a: which of a station's two pumps runs first and when both run
1. (c4) The lead pump changes only when it has more than 50 running hours over the other.
2. (c1) The second pump starts only if the level is still above target 10 minutes after the first.
3. (c4) When a pump trips, the other starts at once without the waiting time.
4. (c4) A pump flagged as out of service is left out of the rotation.
A. (c1, replaced) At every start the pump with fewer running hours goes first.

penstock/c4b: how alarms reach the people on duty
1. (c4) The same alarm from the same station is sent at most once every 2 hours.
2. (c4) A high water alarm repeats every 15 minutes until acknowledged.
3. (c4) A high water alarm not acknowledged within 30 minutes leads to a phone call to the deputy, not a text.

penstock/c5a: making use of cheap electricity by pumping during the night
1. (c2) From 23:00 to 06:00 the target level is 10 cm below normal.
2. (c2) Station 4 is excluded and keeps its normal target, because it stands on peat.
3. (c5) The night lowering applies only if more than 5 mm of rain fell in the last 3 days.
4. (c5) Stations start their night pumping 5 minutes apart.

penstock/c5b: getting the polder ready before a large downpour arrives
1. (c5) A forecast of 25 mm or more in 24 hours lowers the target by 15 cm, starting 12 hours ahead.
2. (c5) This lowering is not added to the night one; the deeper of the two applies.
3. (c5) A forecast older than 6 hours is ignored.

penstock/c5c: letting river water in during dry months without harming crops
1. (c5) The inlet closes when conductivity is above 1.8 mS/cm.
2. (c5) It reopens only after 13 hours continuously below 1.5 mS/cm.
3. (c5) A probe that gives no reading keeps the inlet closed.

penstock/c6a: what the pumps do while fish are migrating
1. (c6) The season starts on 1 September and ends once the water has been below 8 degrees for 5 days in a row.
2. (c3) In the season the pumps run at no more than 60% speed between 20:00 and 06:00.
3. (c3) The speed cap is lifted when the level is 20 cm or more above target.
4. (c6) In the season the pumps ramp up over 2 minutes.
A. (c3, replaced) The fish season runs from 1 September to 30 November.

penstock/c6b: changing over between the summer and winter water levels
1. (c6) The target moves toward the new seasonal level by only 2 cm a day.
2. (c6) The spring changeover date is chosen in the panel between 15 March and 15 April.
3. (c6) If nobody has chosen a spring date, 15 April is used.
4. (c6) The autumn changeover is fixed on 1 October.

Notes from c1:
#1 Station 3 has a rake on its weed screen.
#2 The rake on station 3's weed screen starts only when the level difference in front of and behind the screen is at least 15 cm for 2 minutes, because a boat wash is not weed.
#3 Identifiers with the RK_ prefix in the box code are the constants and functions of the rake driver.
#4 While a station's rake runs, its pumps keep running at half speed, because stopping them lets the weed float off and come straight back.
#5 If the level difference is still there after 3 rake cycles, the rake is locked out and an alarm is raised for someone to check, because it then means a branch or dead sheep and the rake would break.
#6 The box Makefile is pinned to the cross compiler version the boxes were built with, because the system cross compiler was upgraded and its warnings changed.
#7 Pump A at every station has twice the running hours of pump B.
#9 The second pump at a station waits 10 minutes after the first one starts, to see whether the first copes.
#10 The panel's hours column is headed 'Hours', not 'Uren'.
#11 In the week before 2026-06-25 the outfall sluice at the river opened while the river was higher than the polder, and water came in.
#13 The outfall sluice closes as soon as the difference between the polder and the river falls under 3 cm, without waiting for the flow to reverse.
#14 If the river gauge gives no reading, the outfall sluice stays shut.

Notes from c2:
#70 Station 5 has two level sensors in the same well.
#71 When the two level sensors in one well disagree by more than 8 cm, the box uses the higher reading, because pumping a bit too much is better than a flooded cellar.
#72 A maintenance ticket is opened in the panel when two level sensors in one well disagree for longer than 1 hour.
#73 The box log prints water levels in metres with three decimals, the same as the panel.
#74 Water levels are kept on the box as an integer number of millimetres.
#75 A level sensor whose reading stays exactly unchanged for 6 hours is marked stuck, and the box then uses the other sensor alone.
#76 On the panel, level Raw is the last sample from the box, and level Smoothed is a one minute moving median used for control and graphs.
#77 Smoothed is a median rather than a mean because a median ignores a single wild sample, which a mean would drag along.
#78 The server sends its desired pump state to each box every minute, which undoes a pump switch made at the cabinet.
#79 While a station's cabinet selector is in manual, the box ignores all pump commands from the server.
#80 A station's cabinet selector left in manual falls back to automatic after 8 hours, because people forget it in manual for weeks.
#81 The low-level cutoff (dry run protection) stops the pumps even when the cabinet selector is in manual, because a keeper once burned a pump by running it dry in manual.
#82 The panel's station tile shows a red MANUAL badge with the time the station was switched to manual.
#83 On narrow screens the MANUAL badge sits under the station name, because beside it the name wrapped onto two lines.
#84 Moving the panel from Svelte 4 to Svelte 5 is only a proposal, not decided: it is not required, touches most components, and would be done as its own job.
#85 The energy contract changed so that night hours are now cheap.
#87 Station 4 is excluded from the lowered night target and keeps its normal target all night, because its peat means lowering the level cracks the houses.

Notes from c3:
#142 The outfall sluice chattered open and closed about 30 times on Saturday 2026-08-15, because wind pushed the river level around the opening threshold.
#143 After the outfall sluice closes, it stays shut for at least 20 minutes, to stop the chattering from wind-driven river level changes.
#144 Closing the outfall sluice for safety is never delayed; the 20-minute wait only holds back the next opening.
#145 The outfall sluice opening threshold is in the server's config file under the sluice block, next to the gauge ids.
#146 The outfall sluice opens when the outside water is 6 cm below the inside, lowered from 10 cm because at neap tides 10 cm made the team miss whole tides. Until 2026-08-20: opens only when the river is at least 10 cm below the polder level.
#147 A station's box only acts on server commands and keeps the last one when the radio link drops, which is why station 6 stopped pumping overnight.
#148 A station's box switches to local level control after 5 minutes without contact from the server.
#149 The file net.c is the team's own code, and only the files under vendor/ come from the modem maker.
#150 While a box runs alone, it uses the last level target the server sent, saved in flash, and not the built-in target because the built-in targets are years old.
#151 In local mode a station's box may run only one pump, because two pumps at once tripped the mains at station 6.
#152 A station's box buffers levels and pump switches while offline and uploads the whole buffer when the link is back.
#153 The offline buffer of a station's box holds about 9 days at one sample per minute, after which the oldest samples are overwritten.
#154 The CI test job runs go test with the -race flag, which makes it about twice as slow.
#156 The eel-season pump speed cap is lifted when the level is 20 cm or more above target, because people come before eels.
#157 The eel-season pump speed cap is named FishPassage in the server, the box code and the panel label, formerly EelMode.

Notes from c4:
#217 When a pump at a station trips, the other pump at that station starts immediately instead of waiting 10 minutes.
#218 A pump flagged as out of service in the panel is no longer chosen to run at its station.
#219 The lead pump at each station stays the same until the running hours of pump A and pump B differ by more than 50 hours, and then the pump with fewer hours leads. Until 2026-09-10: whichever pump had fewer running hours led at every start.
#220 The panel graph queries a station by its station number, not by its name, because renaming a station broke the graph.
#221 The database has an index on station number and time, added by a migration because the station graph query was sluggish.
#222 Repeats of the same alarm from the same station are sent at most once every 2 hours.
#223 High water alarms are the exception to the 2-hour repeat limit and repeat every 15 minutes until someone acknowledges them.
#224 The alarm texts are sent by internal/notify/sms.go, which wraps the SMS provider's API.
#225 If a high water alarm is not acknowledged within 30 minutes, the deputy gets a phone call rather than a text, because the deputy sleeps through texts.
#226 The config loader imports the old yaml library directly, and nothing else depends on it.

Notes from c5:
#287 The 10 cm lower night target applies only when more than 5 mm of rain fell in the last 3 days, because after a dry spell it lowers water nobody needs gone. Until 2026-10-07: the lower night target applied every night from 23:00 to 06:00 regardless of rain.
#288 The rain figures come from the gauge at the main station, which the server stores hourly.
#289 The developer wants the rainfall package called rain, not precip.
#290 Night pumping starts station by station, 5 minutes apart in station order, because the grid company complained when all stations started at 23:00 sharp.
#291 The panel tests run on their own with npm test from the web folder.
#292 A forecast of 25 mm or more in 24 hours lowers the targets by 15 cm, starting 12 hours before the rain.
#293 A sample forecast response is saved in testdata/forecast.json, and the parser test reads it.
#294 The forecast feed's field names are mapped to readable names in one place, so the rest of the code never sees the raw names.
#295 The forecast lowering and the night lowering are not added together; the deeper of the two applies, because 25 cm would leave the boats on the mud.
#296 A forecast issued more than 6 hours ago is ignored and the targets stay normal, because a stale forecast is worse than none.
#297 The forecast API client has a 20 second timeout and retries once.
#298 Farmers want the inlet open to let river water into the ditches when they get low.
#299 The river turns salty in dry months, so the inlet needs a salt limit.
#300 The inlet closes when conductivity goes above 1.8 mS/cm, read from the conductivity probe at the inlet.
#301 The inlet reopens only after conductivity has been under 1.5 mS/cm continuously for 13 hours, a whole tide, because the salt comes back with the flood.
#302 With no reading from the inlet conductivity probe, the inlet stays closed, because salt in the ditches kills the bulbs for years.

Notes from c6:
#316 Eels still came through in early December in a warm year.
#317 From 1 September the pumps are capped at 60% speed between 20:00 and 06:00 during eel season, and the cap ends once the water has been below 8 degrees for 5 days in a row, because eels were still coming through in early December when it was warm. Until 2026-11-07: the cap ran until 30 November.
#318 During the eel season the pumps ramp up to speed over 2 minutes at each start rather than jumping to speed, because the fish people want it gradual.
#319 The water level target moves 2 cm per day from one seasonal level to the other, not all at once, because the banks slump if the level drops fast.
#320 The server runs on the local time zone, and its scheduler loads that zone explicitly.
#321 The database stores times in UTC and the panel converts them for display.
#322 The spring level switch date is set by the board between 15 March and 15 April and entered in the panel, and 15 April is used if no date is entered.
#323 The autumn level switch stays fixed on 1 October.

# worktop

worktop/c1a: how cabinets that take built-in appliances are sized and listed
1. (c1) An oven niche is cut 4 mm wider than the width the maker gives.
2. (c1) The niche height stays exactly as the appliance sheet says.
3. (c1) A housing with no appliance model entered is left off the cut list and named, with no default width assumed.

worktop/c1b: what the printed stickers for cut parts show in the workshop
1. (c1) A label leads with the customer's surname in large type, then the drawing's cabinet number and the part name.
2. (c1) Every carcass part label has an arrow pointing to the front edge.
3. (c1) Back panels get no label.

worktop/c2a: how edge tape affects the sizes parts are cut to
1. (c2) Each edge with 2 mm tape takes 2 mm off the cut size.
2. (c2) Tape of 0.4 mm is ignored in the cut size.
3. (c2) Drawings and labels show the finished size; only the saw file carries the reduced one.

worktop/c2b: how the packer lays parts on boards with regard to grain
1. (c2) Veneered parts are never rotated.
2. (c2) The drawer fronts of one bank come from the same sheet, stacked top to bottom so the grain runs through.
3. (c2) Painted MDF may still be rotated.

worktop/c3a: what can be altered once the customer has signed off a design
1. (c3) An approved drawing is frozen, and any change makes a new version.
2. (c3) The cut list does not run until the newest version is approved.
3. (c3) Handles and knobs may change without new approval until the hardware is ordered.

worktop/c3b: when and how fittings like hinges are bought from the supplier
1. (c3) Hardware goes out as one combined order on Tuesdays.
2. (c3) The order covers only jobs that are fitted within the next three weeks.
3. (c3) Hinges are rounded up to boxes of 50.
4. (c3) Drawer runners are ordered in the exact number of pairs.

worktop/c4a: how the width of a room's side is taken from site readings
1. (c1) Each wall is measured three times: at the floor, at 900 mm and at 2100 mm.
2. (c4) The drawing uses the smallest reading, leaving out any ticked as taken over skirting that will come off.
3. (c4) A wall whose counted readings differ by more than 15 mm is flagged for a scribe panel.
A. (c1, replaced) The drawing uses the smallest of all three readings.

worktop/c4b: when the mason's visit to template a top can be arranged
1. (c4) A stone templating visit needs the fitter's sign-off that the base units are level.
2. (c4) The sink and hob must be physically on site before templating is booked.
3. (c4) Laminate and timber worktops are not held back by these checks.

worktop/c5a: which leftover pieces of board are held on to for reuse
1. (c5) Only leftovers of at least 400 by 800 mm are kept.
2. (c2) Stored leftovers are tried before a new sheet is used.
3. (c5) A piece held for six months is listed to be thrown out.
4. (c5) Veneer leftovers are reused only on the job they were cut from.
A. (c2, replaced) Leftovers of at least 300 by 600 mm are kept.

worktop/c5b: how faults found after installation are tracked and finished off
1. (c5) A fault is closed only with a photo of the fix.
2. (c5) The person who logged a fault cannot be the one who closes it.
3. (c5) Open faults hold back the final bill, except those waiting on the supplier.

worktop/c6a: which dates an installation is allowed to be booked on
1. (c6) A painted job is fitted no sooner than seven working days after spraying from October to March, and four otherwise.
2. (c3) Jobs do not start on a Friday.
3. (c6) A job that only swaps a worktop may start on a Friday.
A. (c3, replaced) A painted job is fitted no sooner than five working days after spraying.

worktop/c6b: where the boring machine puts the cups on cabinet doors
1. (c2) The top and bottom hinge cups sit 80 mm from the ends of the door.
2. (c2) Doors over 1400 mm get a third hinge.
3. (c6) Doors over 2000 mm get four hinges.
4. (c6) A cup within 30 mm of a shelf is moved toward the middle of the door.

Notes from c1:
#26 Fitters take three laser readings of each wall, at the floor, at 900 and at 2100, because old house walls are never straight.
#28 A built-in oven would not slide into its niche on the Hendry job.
#29 The oven niche width on the cut list is the maker's figure plus 4 mm, while the height stays as the appliance sheet gives it, because a changed height would show trim gaps.
#30 A housing whose appliance model has not been entered is never given a guessed width of 600; it is left off the cut list and named at the top of the list.
#31 The cabinet body type is named Carcass, since the developer renamed CabThing to Carcass everywhere because they disliked the name CabThing.
#32 Printed part labels show no uuid for the makers to read, because the uuid was useless in the workshop; it is only inside the barcode.
#33 Printed part labels lead with the customer's surname in large type, then the cabinet number as it is on the drawing, then the part name.
#34 Part labels are printed on 29 mm label stock, and a 62 mm page height made the printer spit out two blank labels between each label.
#35 Every carcass part label carries an arrow pointing to the front edge, because the makers kept assembling sides backwards.
#36 Back panels get no part label, because they are cut straight into the carcass pile and the sticker shows through the glass doors; back panels stay on the cut list.

Notes from c2:
#204 The nesting service's MemoryError in pack_sheets came from keeping every trial layout in a list until the run ended, so it now keeps only the best layout so far.
#205 Veneered parts are never rotated by the nesting packer.
#206 All drawer fronts in one bank are cut from the same sheet, arranged top to bottom so the grain runs through.
#207 Plain painted MDF may be rotated freely by the nesting packer.
#208 The nesting service writes its log timestamps in UTC, and its formatter shows local time with the offset.
#209 Each edge banded with 2 mm tape takes 2 mm off the saw cut size, because the tape is added on top of the cut size.
#210 Edges banded with 0.4 mm tape take nothing off the cut size, because the premill removes it.
#211 Only the saw file carries the reduced cut size; the drawing and label show the finished size.
#212 The kerf=4.4 setting in config is the width the saw blade removes, in millimetres, and it is added between parts when nesting.
#213 The nesting service prints its git commit on startup and at `/health`.
#215 Hinge cups on doors are drilled 80 mm from the top and bottom.
#216 Doors over 1400 mm get a third hinge cup at mid height.

Notes from c3:
#227 An approved drawing is frozen, so any change creates a new version, and the cut list will not run until that new version is approved.
#228 Handle and knob changes on an approved drawing do not need a new approval, until the hardware order is sent.
#229 Sam orders hinges job by job, and the team pays carriage on every one of those orders.
#230 The team wants all hardware ordered in one combined order each Tuesday instead of job by job.
#231 The Tuesday hardware order covers only jobs with a fitting date in the next three weeks, because the team has no room to store more hardware.
#232 Hinges are rounded up to full boxes of 50 in the hardware order.
#233 Drawer runners are ordered in the exact number of pairs needed, because they come as pairs and are not rounded up.
#235 Friday cannot be chosen as the first fitting day, because nobody wants a kitchen half fitted over the weekend.

Notes from c4:
#264 A floor reading taken on a chimney breast was 30 short because of a skirting board nobody was keeping.
#265 Fitters tick a floor reading as taken over skirting when skirting is coming off, and a ticked reading is ignored when the smallest of a wall's three readings is chosen. Until 2026-09-23: the smallest of the three laser readings taken for that wall.
#266 A wall whose readings differ by more than 15 mm is flagged for a scribe panel on the drawing, not quietly given the smallest reading.
#267 Site photos are stored in the site_photos folder on the office server, in one subfolder per job number.
#268 The templater was sent too early on two jobs, and the team paid twice for those jobs.
#269 A stone worktop templating visit may be booked only once the fitter has fixed and signed the base units level and the sink and hob are physically on site, because the mason will not cut off a data sheet.
#270 Laminate and timber worktops need none of the stone templating preconditions, because the team cuts those itself, so the check applies to stone only.

Notes from c5:
#310 Offcuts are kept for reuse only if they are at least 400 by 800 mm, and smaller ones are not kept. Until 2026-10-15: minimum offcut size was 300 by 600 mm.
#311 Offcuts kept for six months or more appear on a discard list to be thrown away.
#312 A veneer offcut is never reused for another customer, because the colour never matches, and is offered only to the job it was cut from.
#313 The birch ply sheet price in the database is 68.50 for 18 mm, last changed in March.
#314 A snag can be closed only with a photo of the fixed item, and never by the fitter who logged it; someone else must check it.
#315 A job cannot be marked ready to bill while any snag is open, unless each open snag is marked as waiting on the supplier, because a replacement door can take 8 weeks.

Notes from c6:
#362 The npm cache in the CI pipeline is keyed on the lock file, because a key that included the date meant the cache was never restored.
#363 The new lacquer used on painted jobs is water based and cures slower in winter and faster in summer.
#364 A painted job cannot be booked for fitting less than seven working days after its spray date from October to March, and less than four working days after it otherwise, because the water based lacquer cures slower in winter. Until 2026-11-30: five working days after the spray date.
#365 Doors over 2000 mm get four hinge cups, because a tall larder door twisted with three hinges.
#366 A hinge cup is kept at least 30 mm clear of a shelf, and if it clashes the hinge is slid toward the middle of the door.
#367 The boring machine takes the drill-file CSV without a header row, and the exporter leaves the header out.
