
# bevel

bevel/c1a: how the shape of a customer's frame is captured for a job
1. (c1) Both sides of the frame are always traced, never mirrored from one.
2. (c1) If the two sides differ by more than 0.5 mm in width the job stops so the frame can be reshaped.
3. (c1) A trace from an earlier visit is never reused.

bevel/c1b: what is printed on the labels that identify a job
1. (c1) The label shows a large tray number, the surname and the birth year.
2. (c1) The full birth date is never printed, since customers can see the trays.
3. (c1) The right lens label carries a red stripe and the left none.

bevel/c2a: which size of uncut lens the software proposes for a job
1. (c2) The blank must cover the effective diameter including decentration plus 2 mm.
2. (c2) Of the blanks that are large enough the smallest is chosen.
3. (c2) If that size would have to be ordered, the next size in stock is used instead of waiting.

bevel/c2b: how the workshop is made to keep the grinding wheel in shape
1. (c2) Dressing is due every 200 lenses, with a glass lens counting as five.
2. (c2) When it is due the pair in progress is finished first.
3. (c2) The edger then stays locked until someone enters their initials.

bevel/c3a: how the edger is run for the different lens materials
1. (c3) 1.74 lenses are edged at a third of the normal feed speed.
2. (c1) 1.67 lenses are edged at half the normal feed speed.
3. (c1) Polycarbonate is cut dry, without water.
4. (c3) Both 1.67 and 1.74 are held with low chuck pressure.
A. (c1, replaced) 1.74 lenses are edged at half the normal feed speed.

bevel/c3b: what is required of glasses made for protection at work
1. (c3) The centre thickness of a safety lens is never under 2.0 mm.
2. (c3) Safety lenses are only polycarbonate or Trivex, even if the customer asks otherwise.
3. (c3) Safety lenses go only into a certified safety frame.

bevel/c4a: in what order waiting jobs are taken up in the workshop
1. (c1) A job for someone with no spare pair goes to the front.
2. (c4) Only the optician can set the no-spare-pair flag.
3. (c4) Jobs for children under 12 come after the no-spare jobs and before all others.

bevel/c4b: how lenses are sent out to the outside lab for treatment
1. (c4) Coating and tinting come before edging, and edging is blocked while the lens is away.
2. (c4) One order file is made per courier pickup, not one per job.
3. (c4) The order file holds tray numbers and no customer names.

bevel/c5a: what a finished pair must pass before it is handed over
1. (c5) Cylinders under 0.50 allow an axis error of 5 degrees.
2. (c2) Cylinders of 0.50 and up allow an axis error of 3 degrees.
3. (c2) The person who edged the lenses cannot sign the check.
4. (c5) Horizontal centration may be off 1 mm per eye, or 0.5 mm above 6 dioptres.
A. (c2, replaced) Cylinders under 0.50 allow an axis error of 7 degrees.

bevel/c5b: how the edge of a strong short-sight lens is shaped and finished
1. (c5) Above -4 dioptres the bevel sits 1 mm behind the front face and follows the front curve.
2. (c5) The edges of lenses stronger than -4 dioptres are polished.
3. (c5) Edges are not polished for metal frames, since it shows as a white ring.

bevel/c6a: how holes are placed and allowed in frameless mounts
1. (c6) A template is used only if checked against a demo lens within the last six months.
2. (c6) Without a demo lens the positions are measured from the customer's old lenses.
3. (c4) CR-39 is never drilled.
4. (c4) The lens must be at least 1.5 mm thick where a hole goes.
A. (c4, replaced) Drill positions are measured from the demo lens every time and templates are not trusted.

bevel/c6b: what happens when a lens has to be made again
1. (c6) A remake is a new job linked to the old one, with a reason picked from a fixed list.
2. (c6) A remake is queued by the date of the first job.
3. (c6) Only the faulty eye is remade when the other is right.

Notes from c1:
#61 Polycarbonate lenses are cut dry with coolant switched off, because water smears polycarbonate.
#62 The CS8602 possible-null warning in JobView.cs came from the selected job being empty just after a delete.
#63 The project runs on Python 3.12, as set in the pyproject file, and the bench PC runs the same version.
#64 Both rims of every frame are always traced, and if the widths differ by more than 0.5 mm the job stops and asks for the frame to be reshaped, because the software mirrors one traced side and old bent frames make that go wrong.
#65 The tracer sends its measurements in hundredths of a millimetre, and the driver converts them on read.
#66 A trace from a previous visit is never reused for a new job, because frames get bent in people's bags.
#67 Tray labels show the tray number large, then the surname and birth year, and never the full birth date, because customers can see the trays and two Mr Hansens were mixed up the day before.
#68 The label printing code is in LabelPrinter.cs, which was formerly named LabelThingy.cs.
#69 Labels for right-lens bags carry a red stripe, and labels for left-lens bags have none.
#70 Jobs for a customer who has only one pair of glasses are flagged 'no spare pair' and go to the front of the queue ahead of the other jobs, because such a job once waited behind nine sunglasses jobs.

Notes from c2:
#93 The minimum blank diameter is the effective diameter including decentration plus 2 mm spare, because of edge chipping.
#94 ED means effective diameter, which is twice the longest radius from the frame's centre.
#95 The blank proposal picks the smallest blank that is large enough, because that gives the thinnest lens at the end.
#96 If the best blank size is not in the drawer and would need ordering, the next size up that is in the drawer is proposed instead, without waiting for the order.
#98 The final check rejects a signature from the person who edged the job, because the check needs a second pair of eyes.
#99 The final check code is named FinalCheck, formerly VerifyThing.
#100 The edger's grinding wheel must be dressed every 200 lenses, and each glass lens counts as 5 lenses toward that limit because glass wears the wheel much more; bevels come out rough when it is not dressed.
#101 When the edger reaches the 200-lens dressing limit, the current pair is finished and then the edger is locked until someone enters their initials, because operators would otherwise just click the prompt away.
#102 The edger's dressing lens counter is stored in the local SQLite file, in table edger_state.

Notes from c3:
#103 The edger runs 1.74 high index lenses at a third of the normal feed, because half feed still gave a star crack on a rimless lens. Until 2026-08-14: 1.74 high index lenses ran at half the normal feed.
#104 The edger runs 1.67 and 1.74 high index lenses at low chuck pressure.
#105 Safety jobs must never have a centre thickness under 2.0 mm, because a minus lens went out with 1.4 mm in the middle.
#106 Safety jobs may use only polycarbonate or Trivex lenses, and never CR-39 even if the customer asks.
#107 Safety lens jobs need a frame certified as safety, and safety lenses must never be put in a fashion frame.

Notes from c4:
#186 Only the optician's role can set the 'no spare pair' flag at intake, not counter staff, because everyone ticking it had flagged half the queue.
#187 Jobs for customers under 12 are queued ahead of all other jobs except 'no spare pair' jobs, which stay first.
#188 A customer's age for the under-12 queue rule is worked out from the birth date on the customer record on the day of intake.
#189 Coating and tint must always come before edging, so a job waiting on coating or tint cannot be edged until its lens is booked back in, because the coating lab cannot coat a lens that is already edged.
#190 The courier collects the lab bag on Tuesdays and Fridays at 14:00.
#191 The lab order file is made once per courier pickup, not once per job, because the courier charges per file.
#192 The lab order file never contains customer names and identifies each job by tray number only.
#194 A job file made before the 'bridge' field existed makes the driver fail with KeyError 'bridge'; the reader now treats the field as missing and asks for it.
#195 CR-39 lenses must never be drilled, because they crack around the holes, so CR-39 is refused for drilled mounts.
#196 A drilled lens must be at least 1.5 mm thick where the hole goes, and a job is stopped if the thickness at a hole would be under 1.5 mm.

Notes from c5:
#266 The final check requires each eye's optical centre to be within 1 mm horizontally, tightened to 0.5 mm on lenses over 6 dioptres, because a pair that passed the final check gave a customer headaches.
#267 The axis tolerance is 5 degrees for lenses under 0.50 cylinder and 3 degrees from 0.50 cylinder up, because a 7 degree tolerance on weak cylinders was too loose and people noticed. Until 2026-10-11: 7 degrees for lenses under 0.50 cylinder.
#268 The job app was slow to open on the bench PC because it loaded every past job at start, and loading only open jobs brings the start to about two seconds.
#269 For lenses stronger than -4 the bevel sits 1 mm behind the front face and follows the front curve, because a bevel centred on strong minus lenses made the edge stick out at the front like a jam jar (from edger/bevel.py)
#270 The edges of lenses stronger than -4 are polished, but never where the frame is metal, because polishing shows as a white ring there.

Notes from c6:
#345 A customer who brings their own old frame has no demo lens.
#346 A frame template is used for drill positions only if it was checked against a demo lens within the last 6 months; otherwise the positions are measured from the demo lens, or from the customer's old lenses when there is no demo lens. Until 2026-12-03: drill positions for rimless frames always measured from the demo lens, and frame templates never trusted.
#347 The number parser reads with the invariant culture, because the developer's laptop uses a comma as decimal mark and a unit test failed there only, on '1,5' versus '1.5'.
#348 The tracer import had two more number parsers, and both were fixed to read with the invariant culture.
#349 A remake is a new job linked to the original job, and its reason must be picked from a fixed list with no free text, so the reasons can be counted.
#350 A remake goes back into the queue with the intake date of the original job, because the customer has already waited once.
#351 A remake lets the user choose right lens, left lens or both, and only the chosen lens is made, because sometimes only one eye is wrong.

# breadboard

breadboard/c1a: how boards are reset between tests during a run
1. (c1) Power is cut between test files and not between single test cases.
2. (c1) Power stays off for 4 seconds so that the carrier's capacitors drain.
3. (c1) Boards on the same USB hub are powered on 500 milliseconds apart.

breadboard/c1b: what the runner does with writing the image to a board
1. (c1) Flashing is verified by reading the build id back over serial.
2. (c1) A failed flash is tried once more after a power cycle.
3. (c1) If the second flash fails too, the tests are marked as not run and never as failed.

breadboard/c2a: how the output from a board's serial port is recorded
1. (c2) Capture runs from before power-on until 10 seconds after the test ends.
2. (c2) Lines are stamped with host time counted from power-on, not with the board's clock.
3. (c2) A log over 20 MB keeps its beginning and end and drops the middle.

breadboard/c3a: how the result of a failing test is decided
1. (c3) A failed test is retried only once.
2. (c1) The retry runs on the same board, and a pass on retry is shown as yellow flaky and not green.
3. (c3) A test that is flaky on three of the last seven nights counts as failed.
4. (c3) Tests tagged as timing tests are never retried.
A. (c1, replaced) A failed test is rerun up to two times.

breadboard/c3b: which build of the firmware the nightly run tests
1. (c3) The night tests the last commit of main whose build was green before 22:00.
2. (c3) All boards keep that same commit for the whole night.
3. (c3) Without a new commit only the tests that were red or yellow are run again.

breadboard/c3c: what the summary sent in the morning contains
1. (c3) It lists only what changed since the previous night, new failures first and then fixed ones.
2. (c3) Identical failures on several boards are one line with the list of boards.
3. (c3) Infrastructure problems are in a separate section at the bottom.

breadboard/c4a: how the nightly run is kept from running into the working day
1. (c4) No new test starts after 08:15.
2. (c2) A test that is already running at the deadline is allowed to finish.
3. (c4) The queue is ordered by time since each test last ran, the oldest first.
4. (c4) The smoke set always runs first.
A. (c2, replaced) The night stops hard at 07:30.

breadboard/c4b: how a developer keeps a board for their own debugging
1. (c4) A reservation lasts at most 48 hours and expires by itself.
2. (c4) No more than two boards of one type can be reserved at once.
3. (c4) A released board is flashed back to the nightly image before it is used.

breadboard/c5a: when a troublesome board is taken out of the rotation
1. (c5) A board is quarantined after five flash, serial or power errors in one night, and test failures do not count.
2. (c2) A quarantined board comes back only when a person releases it in the dashboard.
3. (c5) When three or more boards of one hub fail at the same time, the hub is blamed and none are quarantined.
A. (c2, replaced) Three infrastructure errors in one night take a board out.

breadboard/c5b: checking how close the firmware comes to running out of memory
1. (c5) The figure for free stack is the lowest seen over the whole run on a board, not an average.
2. (c5) The limits are set per task in a YAML file in the firmware repository.
3. (c5) Builds with debug logging are not measured and are reported as not measured.

breadboard/c6a: how the software on the debug probes is kept and changed
1. (c6) Probes never update themselves and stay at the versions listed in probes.lock.
2. (c6) A board whose probe has another version is not used that night, and the probe is not fixed automatically.
3. (c6) An upgrade goes to one probe first and to the others only after three good nights.

breadboard/c6b: noticing that the firmware has become slower
1. (c4) A benchmark is flagged when it is more than 8 percent slower than the median of the last ten nights.
2. (c4) A slowdown is only a warning and does not turn the run red.
3. (c6) The history starts over with a new toolchain version, with no warnings before there are five samples.
4. (c6) Each physical board is compared only with its own history.

Notes from c1:
#48 On board nrf-07, tests run back to back with only a soft reset between them let the first failure hang the USB and corrupt every later result, so a power cycle between test files isolates failures.
#49 The test runner power cycles each board at every test file boundary, not between every test case, because cycling between every test case is too slow.
#50 The power-off period when cycling a board must be 4 seconds, because with less the big capacitors on the carrier keep the MCU alive.
#51 Boards on the same USB hub must not be powered on at the same moment, because inrush trips the hub, so power-on is serialised per hub with a 500 ms gap while different hubs stay parallel.
#52 Board power cycling drives relays on the supply rail rather than using uhubctl, because uhubctl switches USB port power through the hub and relays on the supply rail also work for boards with external power.
#53 The relay helper is written in C because the relay board's vendor header only ships for C.
#54 After flashing, the test runner verifies the board by reading back its build id over serial, because the flasher reports ok when the flash has not worked; on a mismatch or error it power cycles the board and flashes once more.
#55 If the second flash also fails, every test on that board is reported as not_run with the flash error attached, not as failed, because developers get blamed for infrastructure faults.
#56 The Makefile target that rebuilds the helpers ran on every make because it had no file as output, so it now depends on its sources.
#57 The Go version in go.mod is 1.25.

Notes from c2:
#108 The serial port of a board is opened before the board is powered on and closed ten seconds after the last test finishes, so the log captures the boot.
#109 Only the serial reader thread closes the port, because the reader and the teardown both closing it raised OSError errno 9 in pyserial.
#110 Each serial log line is stamped with the host's monotonic time counted from power-on, because the boards' own clocks are unreliable.
#111 Serial log files are capped at 20 MB, and when a log overflows the first and last parts are kept and the middle is dropped, because a printf loop once filled the disk.
#112 Board esp-02 has a flaky USB connector that poisons the nightly results.
#114 A quarantined board comes back into rotation only when a person releases it with the Release button in the dashboard.
#116 A test that is already running is allowed to finish at the nightly hard stop, and only queued tests are dropped, because killing a board mid-flash bricks it.
#117 The metrics endpoint port is set by the metrics_listen key in scheduler.yaml.

Notes from c3:
#197 A race condition passed only on the third try for two weeks, and the automatic retries hid it.
#198 A failed test is rerun only once on the same board, and a test flaky on 3 of the last 7 nights is reported as failed (red), because retries hid real bugs. Until 2026-09-16: rerun up to two times, and any passing rerun recorded it as flaky (yellow).
#199 Tests tagged with the timing marker are never retried and keep their first result, because a retry would launder their outcome.
#200 Black and ruff both use a line length of 100.
#201 The nightly test run uses only main, taking the last commit on main whose build was green before 22:00.
#202 All boards in a nightly run get the same commit, even if a newer commit appears during the night, and the chosen commit is stored with the run.
#203 If there is no new commit since the previous night, the nightly run reruns only the tests that were red or yellow instead of the whole suite.
#204 The build artifact is cached locally by commit, because downloading it for every job took 2 minutes per board.
#205 Cached build artifacts that have not been used for a month are deleted.
#206 Each cache cleanup logs the number of files and the size it freed.
#207 The morning report lists only what changed since the night before, with newly failing tests first and newly passing ones after, because the full report of about 400 lines was not read.
#208 In the morning report, failures with the same test and assertion message are merged into one line that lists the boards.
#209 Flash, power and serial problems are listed in their own section at the bottom of the morning report, not mixed with test results.
#210 The morning report subject line includes the short hash of the commit under test.

Notes from c4:
#311 The nightly test run has a hard stop at 08:15, after which nothing new starts and queued jobs are skipped, because the first standup is at 9. Until 2026-11-25: hard stop at 07:30.
#312 The nightly queue is ordered by time since each test's last completed run, oldest first, with never-run tests first, so no test starves.
#313 The scheduler's 'database is locked' errors came from two writers colliding on its SQLite database, and WAL mode with a busy timeout fixed them.
#314 The scheduler stays on SQLite rather than moving to Postgres, because one host writing a few rows per job is well within SQLite's capacity.
#315 The smoke test set always goes first in the nightly queue, ahead of all other tests.
#316 A board can be reserved from the CLI with `bb reserve <board>` for at most 48 hours and then expires by itself, so the nightly run does not reflash a board someone is debugging on.
#317 A third reservation of the same board type is refused by the scheduler.
#318 A released board is reflashed with the current nightly image before it takes any jobs, because people leave junk on boards.
#319 The bb command prints shell completion scripts through `bb completion zsh` and `bb completion bash`.
#320 Board-name shell completion returns nothing instead of hanging when the scheduler is down.
#321 Crypto benchmark cycle counts are compared against the median of the last 10 nights, not against the previous night, and flagged if more than 8% slower.
#322 A benchmark slowdown flag is a warning only and does not change the status of the nightly run.
#323 Nightly benchmark results are stored in the bench_samples table with board, commit and cycle count.

Notes from c5:
#324 The cdc_acm lines in the host's dmesg, showing serial devices attaching and detaching, are expected when boards lose power.
#325 When three or more boards on the same hub error at the same time, the errors are recorded against the hub, so none of those boards is quarantined.
#326 A board is quarantined after five infrastructure errors in one night. Until 2026-11-28: three flash, serial or power errors in one night.
#327 The quarantine threshold is one global value that applies to all boards, not only the old STM boards.
#328 The nightly run measures stack headroom per task because a customer unit crashed with a stack overflow while all tests were green.
#329 The nightly run keeps the lowest free stack value per task across all tests on a board, not an average, because an average hides the one bad path.
#330 uxTaskGetStackHighWaterMark returns words on stock FreeRTOS and bytes on ESP-IDF, so the nightly run converts both to bytes.
#331 Per-task stack limits are kept in stack_limits.yaml in the firmware repo and read at the tested commit, so developers change them together with their code.
#332 The stack_limits.yaml loader rejects tab indentation, because YAML allows only spaces, and its error names the file and line.
#333 Stack is not measured on builds with debug logging, because those builds use much more stack, and they report not_measured.

Notes from c6:
#334 Probe firmware is pinned to the versions listed in probes.lock, and the vendor tool's automatic probe update on connect is turned off.
#335 A probe whose firmware does not match probes.lock makes its board unavailable for that night, and the probe must not be fixed automatically.
#336 The openocd command hla_serial was renamed to adapter serial, so the openocd config files use adapter serial.
#337 The udev rules list probe product ids, and the new probe's id was added because without it the probe shows up as root only; the rules take effect after the probe is replugged.
#338 After a toolchain bump, benchmark warnings appeared on every board because the baseline median still came from the old compiler.
#339 As of 1 December 2026, the last nightly benchmark run recorded arm-none-eabi-gcc 14.2 as the toolchain.
#340 The benchmark baseline starts over whenever the toolchain version changes, and no slowdown warnings are given until a baseline has five samples.
#341 The bench table test used a hardcoded date that would have failed at the new year, so it now builds its date from a fixed clock.
#342 No other test has the hardcoded-date pattern that the bench table test had.
#343 Benchmark baselines are kept per physical board rather than per board type, because two of the nRF boards have different crystals.
#344 The old bench rows are kept and not deleted, because deleting them would lose the history graphs.

# burner

burner/c1a: whether and how children can be booked onto a flight
1. (c1) A child must be at least 8 years old and at least 130 cm tall.
2. (c1) Every passenger under 16 needs an adult on the same booking, with at most two children per adult.
3. (c1) No flight takes more than four children, however many adults are booked.

burner/c2a: who stands where in the basket
1. (c2) The two sides of the basket may differ by no more than 60 kg.
2. (c2) Passengers of one booking are kept in the same compartment where they fit.
3. (c2) A passenger with mobility trouble is always placed in the compartment with the door.

burner/c2b: working out how much propane to take on a flight
1. (c2) Fuel is planned for 90 minutes of burning, although flights last an hour.
2. (c2) One full cylinder is kept on top as reserve and not counted as usable.
3. (c2) When the field is colder than 5 degrees, 15 percent more fuel is planned.

burner/c3a: how passenger weights are taken and used for the load
1. (c3) A declared weight is increased by 7 percent in the load calculation.
2. (c3) A weight taken on the field scales replaces the declared one, with nothing added.
3. (c1) Anyone over 120 kg cannot book online and must phone so that the pilot can approve.
4. (c3) Weights are shown only to the pilot and never printed on the manifest.
A. (c1, replaced) Every declared weight is increased by a flat 5 kg.

burner/c3b: limits on how much a pilot may be put on the roster
1. (c3) A pilot has at least 10 hours between pack-up and the next briefing.
2. (c3) A pilot flies no more than 5 flights in any 7 days.
3. (c3) The office cannot override these roster limits.

burner/c4a: how a flight is confirmed or called off beforehand
1. (c4) Morning flights are called by 20:00 the evening before and evening flights by 11:00 the same day.
2. (c1) Only the pilot assigned to the flight can make the call.
3. (c4) A pilot may set standby, which must be resolved by 05:00 for a morning flight.
4. (c4) A standby that is not resolved in time becomes no-go, never go.
A. (c1, replaced) The call for a morning flight must be in by 18:00 the evening before.

burner/c4b: filling a seat that has become free from the waiting list
1. (c4) Seats are offered in the order people joined, skipping anyone who would put the load over.
2. (c4) An offer lapses after 2 hours and goes to the next person.
3. (c4) No offers go out between 21:00 and 07:00, and the offer clock does not run then.

burner/c5a: how passengers of a called-off flight get a new date
1. (c2) Passengers of a scrubbed flight are sent a link to pick a new date.
2. (c5) They have 48 hours of priority before the seats open to the public.
3. (c5) Priority rebookings take at most half the seats of any one flight.
4. (c5) Someone scrubbed more often gets to choose before someone scrubbed fewer times.
A. (c2, replaced) Scrubbed passengers have 72 hours of priority on new dates.

burner/c5b: recording heat on the balloon fabric and what follows from it
1. (c5) A flight cannot be closed until the pilot enters the maximum envelope temperature.
2. (c5) A temperature over 110 degrees grounds that envelope until it is inspected.
3. (c5) Only the inspector can clear a grounding, and must add a note.

burner/c5c: how long a gift voucher stays usable
1. (c5) Each flight scrubbed by the company extends the voucher by 3 months.
2. (c5) A passenger's own cancellation or failure to turn up does not extend it.
3. (c5) The office can revive an expired voucher only once, for 6 months.

burner/c6a: marking fields and landowners that pilots need to watch out for
1. (c2) Banned fields show red, with a warning when the predicted track ends within 500 metres.
2. (c6) Livestock fields show amber and can apply only in certain months.
3. (c6) Every landing is logged with the owner's reaction, and an angry owner is phoned by the office the same day.

burner/c6b: letting the ground crew find where the balloon is
1. (c6) The position is shared every 30 seconds, only from launch until the pilot marks the field cleared.
2. (c6) Without a data connection the coordinates are sent by SMS every 5 minutes.
3. (c6) Passengers and their families are never given the tracking link.

Notes from c1:
#1 Children must be 8 or older and at least 130cm tall to fly, because they have to see over the basket.
#2 Every booking with children under 16 needs an adult on the same booking, with no more than two children per adult.
#3 No flight may carry more than four children, however many adults are booked, because more would make it a school trip.
#4 The date picker on the booking page starts the week on Monday.
#5 Dates on the booking page are shown as day month year, British style, not the server's locale format.
#7 Passengers over 120kg cannot be booked online; they must phone the office so the pilot can approve them, and the website shows the office number instead of completing the booking.
#8 The Passenger struct in the manifest is a copy taken when the flight is closed.
#11 Only the pilot assigned to a flight can make its go/no-go call; the office and the owner cannot.
#12 The office can only view the go/no-go call, not make it.
#13 Per-request log lines are at debug level, while errors and flight calls are logged at info level.

Notes from c2:
#118 The big basket has 4 compartments.
#119 Jonah wants the app to show which passenger goes in which basket compartment, not just list names.
#120 The two sides of the basket must not differ by more than 60 kg.
#121 People from one booking should stay in the same compartment where they fit, after the 60 kg balance limit, because couples get upset when they are split.
#122 Passengers who ticked mobility trouble always go in the compartment with the door.
#123 A simulator that showed a black screen on boot had corrupt stored state, and erasing that one device with simctl fixed it.
#124 Propane to load is planned for 90 minutes of burn even though flights last an hour, plus one full cylinder kept as reserve that is not counted as usable.
#125 When the field temperature is below 5 degrees, the propane burn estimate is increased by 15 percent, because the burn goes up and the pressure drops in the cold.
#126 The database table trip is an old name that nothing writes to; the table flight is the live one.
#128 Some farmers never want us landing on their fields again, and Otto is the only one who knows which farmers and fields these are.
#129 Banned landing fields are drawn in red on the pilot app's map, and the app warns the pilot when the predicted track ends within 500 metres of a banned field.

Notes from c3:
#211 The load calculation adds 7 percent of each passenger's declared weight for clothes and boots, not a flat 5 kg, because a flat 5 kg is too much padding for children. Until 2026-09-25: adds a flat 5 kg to each passenger's declared weight for clothes and boots.
#212 Passengers are weighed at the field on scales the team bought, and a scale weight entered in the pilot app replaces the declared weight with nothing added.
#213 The swiftlint line length limit is 140, because the team considers 100 too strict for Swift files.
#214 Passenger weights are shown only in the pilot's view and are never shown to other passengers or printed on the manifest, because passengers are touchy about their weight.
#215 A pilot needs at least 10 hours between being packed up after one flight and the next briefing, and the roster refuses any assignment with less, because Amara flew an evening and then a dawn flight with about 6 hours between.
#216 A pilot may fly no more than 5 flights in any rolling 7-day period.
#217 Neither the 10-hour rest between pack-up and briefing nor the limit of 5 flights in any 7 days can be overridden by the office, and the assignment is refused instead.

Notes from c4:
#226 The go/no-go call for a morning flight must be made by 20:00 the day before, moved from 18:00 because the forecast updates at 7 and Jonah kept having to reverse himself. Until 2026-10-06: 18:00 the day before.
#227 The office is alerted when a morning flight's go/no-go call is missing by 20:00 the day before. Until 2026-10-06: alerted when missing by 18:00 the day before.
#228 The go/no-go call for an evening flight must be made by 11:00 on the day of the flight.
#229 A pilot can set a go/no-go call to standby, which must be turned into go or no-go by 05:00 for morning flights.
#230 An unresolved standby turns into no-go by itself at its cutoff, and the team never goes by default.
#231 When a standby is still unresolved at its cutoff and turns into no-go, the passengers are told.
#232 The Makefile's integration test target is named test-integration, because a second target called test silently overrode the first one.
#233 The CI workflow runs both the test and the test-integration Makefile targets.
#234 SMS texts were sent twice because the sender retried after a timeout even though the provider had already accepted the message, so each message now carries an idempotency key.
#235 Freed flight seats are offered to the waiting list in order of joining, skipping anyone whose weight would put the load over the limit.
#236 A waiting-list offer gives the person 2 hours to say yes, after which it goes to the next person on the list.
#237 No waiting-list offers are sent between 21:00 and 07:00, because nobody wants a text at 3 in the morning, and the 2-hour offer clock pauses during that window.
#238 The SMS sender calls version v2 of the SMS provider's API, because the provider shows a deprecation notice for v1.
#239 The Dockerfile pins Go 1.24, and the developer chose to leave it at that version. Until 2026-10-06: The CI Dockerfile uses Go 1.25, the same version as go.mod.

Notes from c5:
#271 Passengers of a scrubbed flight are sent a rebooking link giving them first pick of new dates for 48 hours before those seats open to the public. Until 2026-10-29: 72 hours before those seats open to the public.
#272 Priority rebookings for passengers of a scrubbed flight can take at most half the seats of any one flight, and the rest stay open to the public.
#273 Passengers whose booking has been scrubbed more often get their rebooking link earlier, so someone scrubbed twice goes ahead of someone scrubbed once.
#274 A pilot cannot close a balloon flight without entering the maximum envelope temperature, because a panel inspection was once lost when nobody logged the top temperature.
#275 A maximum envelope temperature above 110 degrees grounds the balloon until it is inspected, and no new flights can be started on it.
#276 Only Otto, the inspector, can clear a grounding, and his sign-off needs a note.
#277 Each scrubbed flight extends the voucher of every passenger booked on it by 3 months, because vouchers ran out when people were never flown.
#278 Passenger cancellations and no-shows do not extend a voucher; only scrubs by the company do.
#279 The office can revive an expired voucher once, extending it by 6 months.

Notes from c6:
#357 Mrs Pellings keeps horses in a paddock next to a landing field, and on 2026-12-14 she was furious about a landing there, although the field was not banned.
#358 Livestock fields are drawn in amber on the pilot app's map, and a lambing field counts as a problem only from March to May.
#359 When a pilot lands on any field they must log whether the owner was ok with it, and an angry owner creates a task for the office to phone them the same day.
#360 The manifest print stylesheet is set to A4, because the office printer cut off the right side of Letter-sized manifests.
#361 The Docker build context leaves out the Swift project and local build folders through a .dockerignore, which brought it down from about 2 GB to 14 MB.
#362 Tom drove 20 minutes the wrong way on Sunday 2026-12-13 because he was following the last radio call, which is why retrieve crews needed a live position.
#363 The pilot app sends the pilot's GPS position to the retrieve driver every 30 seconds from launch until the pilot marks everyone off the field.
#364 When the pilot app has no data connection, it texts the coordinates by SMS every 5 minutes, because signal is poor in the valley.
#365 Passengers must never be given the live tracking link, because families turned up in the field before we'd deflated last time.
#366 The live position is visible to the retrieve driver and the office only, and no public or passenger link exists.

# clutch

clutch/c1a: how much an instructor can be booked on a single day
1. (c1) An instructor can be booked for at most 495 minutes of driving in one day, counted in minutes and not in lessons.
2. (c1) Time spent teaching theory counts at half its length towards the daily limit.
3. (c1) Nobody, not even a branch manager, can override the daily limit.

clutch/c2a: which car a student gets for the practical exam
1. (c2) The exam car is the one the student drove most in their last six lessons.
2. (c2) A substitute car must have the same gearbox, and if there is none no car is assigned and the office is told.
3. (c2) The exam car is blocked for other lessons from 60 minutes before the exam.

clutch/c2b: when a student counts as present at a theory class
1. (c2) A student counts as present only with both a check-in at the start and a check-out at the end.
2. (c2) Check-in is refused more than 10 minutes after the class has started.
3. (c2) Only the branch manager can enter attendance by hand, and has to type a reason.

clutch/c3a: how the learner permit's validity affects a student's lessons
1. (c3) No driving lesson can be booked for a date after the permit expires, while theory classes are not affected.
2. (c3) The student is warned 45 days before the permit expires.
3. (c3) Already booked lessons of a student whose permit is no longer valid are held for five days and not deleted.

clutch/c3b: where students can be picked up and dropped off
1. (c3) A pickup point is chosen from the branch's own list and free text addresses are not allowed.
2. (c3) A lesson ends where it started unless the drop-off is the pickup point of the instructor's next student.
3. (c3) Lessons of 45 minutes have no pickup and start at the branch.

clutch/c4a: what happens when a student cancels a driving lesson
1. (c4) A cancellation is free only if it comes in by 17:00 on the last working day before the lesson.
2. (c1) A lesson cancelled too late is counted as used from the student's package.
3. (c1) The office can give a lesson back when the student has a doctor's note.
4. (c4) Each student has one late cancellation forgiven in the whole course.
A. (c1, replaced) A cancellation is free if it comes at least 24 hours before the lesson starts.

clutch/c4b: the text message reminders about upcoming lessons
1. (c4) Reminders are all sent at 18:30 on the day before the lesson.
2. (c4) For students under 18 the parent gets the reminder too, and for adults the parent never does.
3. (c4) A lesson booked after 18:30 for the next day gets no reminder.

clutch/c4c: the compulsory special drives that are part of a student's training
1. (c4) Three night and four motorway units of 45 minutes are required, with a double lesson counting as two.
2. (c4) A night drive counts only if it starts at least 30 minutes after sunset.
3. (c4) Night and motorway drives cannot be booked before the student has done ten ordinary units.

clutch/c5a: what happens when an instructor reports a fault on a car
1. (c2) A serious defect takes the car out of booking at once, and only the workshop can put it back.
2. (c2) Defects of brakes and tyres are always serious.
3. (c5) A light defect is serious only if the light does not work, and a cracked but working one is minor.
4. (c5) A minor defect still open after 14 days becomes serious.
5. (c5) A serious report cannot be sent without a photo.
A. (c2, replaced) Every defect of the lights is serious and cannot be reported as minor.

clutch/c5b: how students practise with mock theory tests
1. (c5) A student can take at most two mock tests a day.
2. (c5) A correctly answered question stays away for three attempts and a wrong one returns in the next.
3. (c5) After a wrong answer only the topic is shown, never the right answer.

clutch/c6a: when a student may be put forward for the practical exam
1. (c3) The theory exam must have been passed no more than nine months before registration.
2. (c3) An instructor who knows the student has to mark them ready in the app.
3. (c6) After a failed exam the student waits 21 days and needs at least four more units.
4. (c6) A failed exam removes the ready mark, which the instructor has to give again.

clutch/c6b: what moves along when a student changes to another branch
1. (c1) Past lessons stay with the branch where they were driven.
2. (c6) Lessons in the next seven days are kept and driven by the old branch, and only later ones are cancelled.
3. (c6) A student cannot be transferred while registered for an exam.
A. (c1, replaced) All upcoming lessons are cancelled when a student is transferred.

Notes from c1:
#14 An instructor may drive at most 495 minutes per calendar day, counted in minutes rather than lessons, because lessons are 45 or 90 minutes long.
#15 Classroom theory time counts at half its length toward an instructor's 495-minute daily limit, so one hour of classroom teaching uses 30 minutes of the limit.
#16 No role may override the 495-minute daily instructor limit, not even the office, because an override button that everyone clicks defeats the limit.
#18 Office staff can give back a lesson credit for a late cancellation only when a doctor's note has been received.
#19 Past lessons stay with the branch where they were driven when a student changes branch, so reports do not move old lessons to the new branch.

Notes from c2:
#130 An exam is assigned the car the student drove most in their last six completed lessons, so the student takes the exam in the car they learned in.
#131 If the usual exam car is taken or in the workshop, the exam gets another car with the same gearbox, and a manual student is never given an automatic or the other way round; if none is free, the exam gets no car and the office is told.
#132 An exam car is blocked for normal lessons from 60 minutes before the exam start, so the instructor can warm it up and fuel it.
#133 Gradle sync was slow because the configuration cache was off; it is now enabled in gradle.properties, so a second sync takes a few seconds.
#134 Theory attendance needs both a check-in at the start and a check-out at the end of the session, and a session with no check-out counts as not attended.
#135 The tablet does not let a student into a theory session that they reach more than 10 minutes after it starts.
#136 Only the branch manager can set theory attendance by hand, and must type a reason; teachers cannot.
#137 test_attendance was flaky on CI because it compared against the real clock and failed around midnight; freezing the time in the test fixed it.
#138 Instructors report car defects on a report screen at two levels, minor and serious, added because a car with a broken brake light was driven for a week after the fault was only mentioned in a hallway; a serious report takes the car out of booking immediately.
#139 A minor car defect report does not block the car and appears only on the office's list.
#141 Only the workshop role can clear a serious defect report and put the car back into booking; the office cannot.

Notes from c3:
#142 Driving lessons dated after a student's learner permit expiry date are refused, while theory classes do not need a permit.
#143 A learner permit expiry warning goes to the student and shows on their record 45 days ahead, because renewing takes a very long time at the downtown office.
#144 When a learner permit is shortened or revoked and driving lessons are already booked, the lessons are put on hold rather than deleted so the slot stays with the student, and they are released after five days if no valid permit has been entered.
#145 A local Postgres on the developer's machine already listens on port 5432, so the Docker Postgres container is mapped to port 5433 in the override file.
#146 Students choose a pickup point from a list of each branch's pickup points and cannot type a free-text address, because instructors were driving across town to fetch people.
#147 A lesson's drop-off defaults to its pickup point, and another drop-off point is offered only when the same instructor's next student is picked up there.
#148 Pickup is not offered for 45-minute lessons, which start at the branch, because by the time an instructor reached a student the lesson would be half over; pickup is only for 90-minute lessons.
#149 The lessons list page ran one extra query per row for instructor names, giving 61 queries on a full page, and select_related brings it to three queries, which a test asserts.
#150 A student can be put forward for driving exam registration only with a theory exam passed no more than nine months earlier and a ready mark from an instructor who has taught them, because the office once registered a student with only 9 lessons in total, wasting the fee and the exam slot.

Notes from c4:
#151 A student's lesson cancellation is free only if made by 17:00 on the last working day before the lesson, counting only working hours, because students who notice only on Sunday lose a Monday morning lesson. Until 2026-09-02: free only if made at least 24 hours before the lesson starts.
#152 Public holidays are skipped when counting working days for the late cancellation cutoff.
#153 Each student gets one late cancellation forgiven, applied to the first late cancellation, and this happens only once in the whole course.
#154 SMS lesson reminders are sent in one daily job at 18:30 the day before for all of the next day's lessons, not 24 hours before each lesson, because a mum got a reminder at 05:12.
#155 The cron jobs, including the SMS reminder job, are defined in ops/schedule.py and registered with Celery beat.
#156 The deploy script restarts the Celery beat service as well as the workers, because beat did not restart after the previous deploy.
#157 An SMS reminder for a student under 18 goes to the student and the parent, while for a student 18 or over it never goes to the parent even if the parent's number is held; age is taken on the day of sending.
#158 A lesson booked after the 18:30 reminder job has run for the next day gets no SMS reminder.
#159 The SMS provider library renamed send_message to send, and the code now calls send.
#160 Exam registration requires three night and four motorway units of 45 minutes each, so a double lesson counts as two units.
#161 A night drive counts toward the exam requirement only if it starts at least 30 minutes after sunset at the branch's location, because students booked 19:00 in June and called it night.
#162 Night and motorway bookings are refused until the student has completed ten ordinary units, so beginners cannot book the motorway.
#163 The app version is 2.7.0, shown on the app's settings screen so Goran can check whether he has the new version.

Notes from c5:
#164 A car light defect is serious only when its bulb does not work, so a cracked light that still works is minor, because a cracked tail light lens had taken a car off for 3 days; brakes and tyres stay always serious. Until 2026-09-03: lights were always serious, like brakes and tyres.
#165 The car defect report asks for lights whether the light still works, and only a light that does not work blocks the car.
#166 An open minor car defect report turns serious after 14 days and then blocks the car, because otherwise nobody ever fixes minor defects.
#167 A serious car defect report requires a photo before it can be submitted.
#168 The nginx request body limit, previously 1 MB, was raised, and the app downscales photos before upload because Goran's phone failed with PayloadTooLargeError 413.
#169 The nginx configuration is in ops/nginx.conf in the repo, and changes to it go through the normal deploy.
#170 Access logging is turned off for the health check path, because health checks made up most of the nginx access log.
#171 logrotate is installed on the nginx access log, rotates it daily and keeps two weeks of logs.
#172 Mock theory test attempts are limited to two per student per day, because students ground the same test 30 times and memorised the answers.
#173 The mock test timer rerendered the whole page every second because its state sat in the page component, and moving the state into the timer stopped that.
#174 In mock tests, a question answered correctly is left out for three attempts, while wrong questions come back in the very next attempt.
#175 The mock test results page never shows the right answer after a wrong one, only the topic of each wrong question, so students go and read that topic.
#176 Question images were served at half resolution and looked blurry on the iPad, so 2x versions were added to the srcset.
#177 The question history query took about 300 ms, and an index on student and attempt date brought it down to 8 ms.

Notes from c6:
#280 The office student page returned a 500 error for students without a phone number, because the template formatted None, and a fallback dash fixed it.
#281 Sentry groups template errors by template name and exception type into one issue, because the office student page template errors had produced 200 alerts.
#282 Sentry alerts are off for staging, but errors are still recorded there.
#283 A student who failed an exam can be re-registered only 21 days after the failed exam and after four completed units taken since then.
#284 The instructor's ready mark is cleared when a failed exam result is recorded, so the instructor has to give it again.
#285 A failed exam is recorded in the office site under Exams, using the Result dropdown on each exam registration.
#286 Dates on the office exams page are shown day month year with the same formatter as the other office pages, not the browser's US default.
#287 When a student moves to another branch, lessons within seven days of the transfer stay with the old branch, and only later upcoming lessons are cancelled, because a student lost her exam week lessons. Until 2026-11-07: all upcoming lessons were cancelled on transfer.
#288 A student cannot be transferred to another branch while an exam registration is open, because the exam is tied to the branch.

# fairway

fairway/c1a: how the software decides that a buoy's battery needs replacing
1. (c1) Only the voltage reading taken at noon is used to judge a battery.
2. (c1) A battery is flagged when the noon reading is below 12.1 V on five days in a row.
3. (c1) Lithium packs are not judged by voltage but flagged at four years of age.

fairway/c1b: how warnings to mariners about lights are drafted and sent out
1. (c1) A notice is released only by the duty officer and never sent automatically.
2. (c1) Positions in notices are written in degrees and decimal minutes with three decimals.
3. (c1) A repair produces a cancellation notice that quotes the number of the original notice.

fairway/c2a: the guards on sending a new flash pattern to a lantern
1. (c2) An upload is refused if the colour or period differs from the station's light list entry.
2. (c2) The lantern keeps running the old pattern until the new one has been read back and matches.
3. (c2) No pattern is uploaded between sunset and sunrise.

fairway/c2b: what a crew must do to complete an inspection on the tablet
1. (c2) A photo is required for the lantern lens and for the topmark.
2. (c2) There is no button that marks everything ok; each line is ticked by itself.
3. (c2) A line marked bad needs a written remark.

fairway/c3a: what happens to records when a buoy is exchanged for another
1. (c3) Inspection and fault history stays with the station, not the hull.
2. (c3) Chain and battery records go with the physical equipment.
3. (c3) A swap cannot be saved without the serial numbers of both the lifted and the set buoy.

fairway/c3b: how the tender's day of visits is put together
1. (c3) Shallow stations are visited only within two hours either side of high water.
2. (c3) When forecast waves exceed 1.2 m, landings are moved to another day.
3. (c3) Stations with an open lamp fault come before routine visits, even if the day gets longer.

fairway/c4a: when a buoy that has left its place raises an alarm
1. (c1) The allowed circle has a radius of the mooring's chain length plus 10 m.
2. (c1) In ordinary weather three fixes in a row outside the circle are needed for an alarm.
3. (c4) When the wind is over 15 m/s a single fix outside the circle raises the alarm.
4. (c4) A fix more than 100 m out raises the alarm at once in any weather.

fairway/c4b: how the fog signal is switched on and off automatically
1. (c4) The horn starts below 2000 m visibility and stops only above 2500 m.
2. (c4) A sensor giving the exact same value for 30 minutes is treated as broken.
3. (c4) With a broken sensor the horn stays in its current state and the duty officer is told.

fairway/c5a: when someone is phoned because a lamp has failed
1. (c5) The call is repeated every 20 minutes until somebody acknowledges it.
2. (c5) Leading and entrance lights call after 3 minutes of fault.
3. (c2) Other lights call only after the fault has lasted 15 minutes.
4. (c2) Daytime faults on ordinary lights go to the morning list without a call.
5. (c5) Leading and entrance lights call in daylight too when it is foggy.
A. (c2, replaced) Exactly one call is made for each fault.

fairway/c5b: keeping track of people who go out to work at a lighthouse
1. (c5) The duty officer is called 30 minutes after the expected leaving time if there is no check-out.
2. (c5) A lone visitor cannot check in for gallery work when the wind is over 12 m/s.
3. (c5) Only the visitor can check themselves out, nobody in the office.

fairway/c6a: when the wear of a mooring chain is flagged
1. (c2) Wear is measured as link diameter at the thrash zone.
2. (c6) At exposed stations a chain is flagged at 15 percent loss of nominal diameter.
3. (c2) At other stations a chain is flagged at 20 percent loss of nominal diameter.
4. (c6) A loss of more than 2 mm since the previous year's measurement flags the chain regardless of total.

fairway/c6b: how tablet reports reach the server when the signal is poor
1. (c3) Forms stay queued on the tablet until the server confirms it has them.
2. (c6) Two reports on the same buoy are both kept and the office picks one.
3. (c6) The tablet's front screen shows how many forms are still unsent.
A. (c3, replaced) When two tablets send the same buoy, the newest report wins.

Notes from c1:
#21 A go test failure with 'undefined: tidal.Offset' comes from a stale generated file in internal/tidal, and running go generate there fixes it.
#23 A buoy's drift circle radius is its mooring chain length plus 10 m.
#24 TypeScript files in the repo are indented with two spaces, not tabs.
#25 Battery voltage is judged only from the reading taken at noon, because averaging over a day is dragged down by night readings.
#26 A buoy battery is flagged when its noon reading is below 12.1 V on five days in a row, because one bad day is just cloud.
#27 New lithium battery packs are flagged for replacement four years after fitting and not by voltage, because their voltage curve stays flat until they fail.
#28 The Docker build took 6 minutes because the Go module download ran after copying all the source, so the download is now placed before the source copy to stay cached.
#29 Notices to mariners are held as drafts, and only the duty officer may release one, not anyone else, not even the developer.
#30 Positions in notice texts are printed in degrees and decimal minutes to three decimal places, because skippers type them into old plotters.
#31 When a light is fixed, a cancellation notice must be drafted that quotes the number of the original notice, because two orphan warnings occurred the previous spring.

Notes from c2:
#32 A fault on the north pier light lantern must last 15 minutes before the night crew is called, because the controller sometimes resets itself.
#34 A lantern fault between sunrise and sunset does not call the night crew and goes on the morning list instead.
#35 In the week before 2026-07-16, a green flash pattern was uploaded by mistake to a red buoy's lantern.
#36 The server refuses a lantern pattern upload whose colour or period differs from the light list entry for that station, after a green pattern was uploaded to a red buoy.
#37 Lantern pattern uploads are refused between sunset and sunrise, because a skipper seeing the light change in the middle of a watch is bad.
#38 The Makefile takes the serial port for make flash from the PORT environment variable, because it no longer has a fixed Mac device path.
#39 A lantern keeps its old flash pattern until the new pattern has been read back and matches, so the light is never dark during an upload.
#40 The 0xA5 byte at the top of a lantern packet is FRAME_START, marking the start of a frame so the lantern can resync after line noise.
#41 Inspectors tick every item of the tablet inspection checklist as ok in about 20 seconds from the boat.
#42 The inspection checklist requires a photo for the lantern lens and the topmark, because those are the items inspectors skip.
#43 The inspection checklist has no all-ok button, so each line is ticked individually.
#44 A checklist line marked bad requires a written remark.
#45 The tender crew measures mooring chain links.
#46 Mooring chain links are measured for diameter in millimetres at the thrash zone, because that is where they wear.

Notes from c3:
#250 The inspection app on the tablet keeps each submitted form in a local queue until the server acknowledges it, so forms survive a lost signal at the skerries.
#251 The inspection app uses the SQLite library that ships with Expo, and nothing else in the project pulls in a second SQLite library.
#252 The deprecated-feature warning in the Android build comes from a Gradle plugin, not the project's own code, and updating that plugin silences it.
#253 When two tablets submit the same buoy, the server keeps the record with the later submit time.
#254 The npm audit alert comes from a development-only dependency of the test runner, and a patch update of that dependency clears it.
#255 Buoy 7 was swapped for the spare hull in May, which split its history in two.
#256 Buoy history follows the station, while chain and battery records follow the physical hardware because they go ashore with it.
#257 Inspections and faults belong to the station, while chain and battery records move with the hardware.
#258 The buoy swap form requires both serial numbers, the one lifted and the one set, so a swap cannot be saved without them.
#259 Health check requests are not logged unless they fail, because the health check printed every 2 seconds and made the log noisy.
#260 A migration failing with 'column already exists' means an earlier draft of it was already run on that database; rolling back one step and migrating again fixes it.
#261 Stations marked shallow are planned only within 2 hours either side of high water, because the tender cannot get alongside at the outer ledge at low water.
#262 The tender route planner uses the haversine distance function in internal/geo rather than its own copy.
#263 No landing is planned on a day with forecast wave height over 1.2 m; those landing stops are moved to another day rather than just reordered within the day.
#264 The planner test was slow because each case reloaded the whole station fixture, so the fixture is loaded once for all cases.
#265 In the tender route plan, stations with an open lamp fault are scheduled before any routine stop, even if the day gets longer.

Notes from c4:
#289 A buoy's drift alarm is raised after a single GPS fix outside its circle when wind is over 15 m/s, because buoy 3 dragged 40 m in a gale and was reported three hours late. Until 2026-11-12: alarm raised only after three consecutive GPS fixes outside the circle.
#290 A buoy more than 100 m out alarms at once, whatever the weather.
#291 The wind speed used for the buoy drift alarm comes from the forecast feed the planner already reads, taking the value for the nearest grid point.
#292 golangci-lint requires a comment on every exported function.
#293 The fog horn ran all night because the visibility sensor was stuck at zero, giving the same reading for nine hours.
#294 The fog horn starts when visibility is under 2000 m and stops when it is over 2500 m, so that it does not flap.
#295 If the visibility sensor gives the exact same value for 30 minutes it is treated as broken: the fog horn keeps its current state and the duty officer is told.

Notes from c5:
#302 Lights marked as leading or entrance lights call the night crew after a fault of 3 minutes, because 15 minutes is too long for them; other lights keep the 15-minute wait.
#303 The leading-light flag is a column on the station record, filled from the light list import.
#304 Leading and entrance lights also call the night crew for a fault between sunrise and sunset when visibility is low, because they are lit in fog.
#305 The night crew is called again every 20 minutes until somebody acknowledges the call, because one call per fault let Arne sleep through it. Until 2026-11-19: called once per fault until the fault is cleared.
#306 Eirik went out to the tower alone on a Sunday and nobody knew until the Monday, which is why visitors now check in on arrival.
#307 A visitor's check-in records the time they expect to leave, and the duty officer is called 30 minutes after that time if there is no check-out.
#308 The date picker crashed on the old tablet because it used a locale call that the Android version lacks, and the library's own formatter replaced it.
#309 A lone visitor cannot check in for lantern gallery work when wind is over 12 m/s.
#310 Check-out must be done by the visitor themselves from their own device, not by anyone in the office, so that nobody can click it away.

Notes from c6:
#352 Buoy 11's mooring chain snapped although its last measurement of 17 percent loss was under the 20 percent flag line.
#353 Mooring chains at exposed stations are flagged at 15 percent loss, and sheltered stations keep the 20 percent flag line. Until 2026-12-14: flagged at 20 percent loss at every station.
#354 The MooringRec JSON tags use snake case, matching what the app already reads.
#355 A mooring chain is flagged when its link diameter has lost more than 2 mm since the previous year's measure, regardless of its total loss.
#356 When two tablet reports for the same job conflict, both are kept and marked as a conflict for the office to choose between, instead of the newest one overwriting the other, because a tablet with its clock a day off overwrote Karis's report with an empty one.

# masthead

masthead/c1a: which advertisements the front page of the paper may carry
1. (c1) The front page carries at most one advertisement, a strip pinned to the bottom edge.
2. (c1) The advertisement on the front page is never taller than 80 mm.
3. (c1) A political advertisement is never placed on the front page, not even before a vote.

masthead/c2a: keeping competing advertisers apart when ads are placed
1. (c2) Two advertisements with the same trade code never appear on the same spread.
2. (c2) When a clash cannot be avoided, the later booking is moved and the earlier one keeps its spot.
3. (c2) The paper's own house advertisements are exempt from the trade code check.

masthead/c2b: where corrections of earlier mistakes appear in the paper
1. (c2) Corrections always appear at the bottom left of page 2.
2. (c2) On a day without corrections the slot stays, shows how to report an error, and takes no other content.
3. (c2) A correction of something that ran on the front page also gets a small pointer to page 2 on the front.

masthead/c3a: how a long story is continued on another page
1. (c3) A story is continued only once; a continued part never jumps again.
2. (c3) A continuation always goes to a later page, never an earlier one.
3. (c3) At least 8 lines must carry over to the target page, otherwise the story is trimmed to fit.

masthead/c3b: how death notices and their pages are laid out
1. (c1) Death notices are kept together on consecutive pages.
2. (c1) Death notices are ordered alphabetically by the surname of the deceased, not by arrival.
3. (c3) The only advertisements allowed on death notice pages are from funeral directors, florists and stonemasons.

masthead/c4a: how the total number of pages of an issue is settled
1. (c1) The total number of pages is always a multiple of 4.
2. (c4) A total just one page above a multiple of 4 is brought down by cutting the lowest priority editorial page, never an ad page.
3. (c4) When pages are added, Features takes at most two of them and a third goes to World.
A. (c1, replaced) All extra pages added to reach the total go to Features.

masthead/c4b: changing a page after it has gone to the printing plant
1. (c4) A page that has been sent is locked, and only the night editor can reopen it.
2. (c4) No page can be reopened in the last 15 minutes before the press starts.
3. (c4) A page sent again carries R1, R2 and so on in its file name.

masthead/c5a: what happens to the space when a booked advertisement is withdrawn
1. (c5) A cancelled advertisement is replaced automatically by a house advertisement of the same size.
2. (c5) If no house advertisement has that size, none is stretched; the space goes to editorial and the page is flagged.
3. (c5) The same house advertisement is never used twice in one issue.

masthead/c5b: how colour is shared out among the pages of an issue
1. (c2) Colour is switched per sheet, so all pages of a sheet are colour or none are.
2. (c5) An issue has at most 24 colour pages.
3. (c5) The sheet with the front and back pages is always colour, ahead of any advertisement.
4. (c2) Sheets with paid colour advertisements get colour before editorial requests.
A. (c2, replaced) An issue has at most 16 colour pages.

masthead/c5c: two people working on the same page at once
1. (c5) Only one person edits a page at a time, though the chief sub can take it over at once.
2. (c5) The hold on a page is released after 10 minutes without activity.
3. (c5) Unsaved changes at release are kept as a draft and are not saved over the page.

masthead/c6a: which pages the regional editions share and who changes them
1. (c6) Pages 3, 4 and 5 are local to each edition and all other pages are shared.
2. (c2) A change on a shared page goes to all three editions.
3. (c6) Shared pages can be edited only in the North edition and are read only in the others.
A. (c2, replaced) Only pages 4 and 5 are local to each edition.

masthead/c6b: how much of the paper advertising is allowed to take up
1. (c6) Advertisements take at most 60 percent of an editorial page.
2. (c6) Classified pages are exempt and may be filled entirely with advertisements.
3. (c6) Over 45 percent advertising across the whole issue gives a warning but does not block.

Notes from c1:
#71 Page 1 of the paper accepts at most one ad, and it must be a strip at the bottom edge.
#72 Ads on page 1 must never be taller than 80 mm.
#73 Political ads are never placed on the front page, not even in the week before a vote.
#74 The press can only print a book whose total page count is a multiple of 4, because it prints folded sheets.
#76 The lua export warning about a nil master page came from the script asking for a master named 'B-Left' while the template file names it 'B-left'.
#77 Death notices are kept together on consecutive pages and sorted alphabetically by the surname of the deceased, not by when they arrived.

Notes from c2:
#78 Each ad booking carries a trade code.
#79 Two ads with the same trade code must never be placed on the same spread, and a spread counts both of its pages.
#80 When two ads with the same trade code cannot be kept apart, the one booked later is moved and the earlier booking keeps its spot.
#81 House ads are exempt from the trade code check and may sit next to any ad.
#82 The correction slot on page 2 at the bottom left is always reserved for corrections.
#83 When there are no corrections, the correction slot shows the standing line about how to report an error, and nobody may fill it with other content.
#84 A correction about an item that ran on page 1 also goes on page 1 as a small pointer to the correction on page 2.
#85 CI caches the Elixir dependencies keyed on the mix.lock file, because fetching and compiling them on every run made the CI run take 9 minutes.
#86 CI caches node_modules keyed on the package lock file.
#88 Colour is set per sheet, so the four pages of a sheet are either all colour or all black and white.
#89 When colour pages are contested, sheets with a paid colour ad get colour before editorial requests.
#90 The developer wants the import aliases at the top of each file kept sorted.
#92 A change made to a shared page applies to the north, south and harbour editions.

Notes from c3:
#178 A story jump line took its number from the target page before that page was numbered, which caused a continued part to land on 'page 0', so the numbering step now runs before the jump line is set.
#179 A story should only jump once, so a continued part is never continued again, because one story once went from page 1 to 5 to 9.
#180 In the schema, a Story is the text as the desk files it, and an Item is one placed piece of that story on a page.
#181 A story jump always goes forward, so a jump target must be a later page than the page where the story starts.
#182 At least 8 lines of a story must land on the jump target page, because a 2-line tail looks bad, so if fewer would carry over the story is flagged for trimming.
#183 Every page thumbnail in the board re-rendered on any change to the plan, and memoising the thumbnail component by page version fixed most of that cost.
#184 The date library was bundled with every locale, which caused the large-chunk Vite warning, and importing only the locale in use brings the chunk under the limit.
#185 Pages carrying death notices take no ads at all, except from funeral directors, florists and stonemasons.

Notes from c4:
#218 When the total of pages is just one above a multiple of 4, one page is cut instead of rounding up, because rounding up adds three nearly empty pages.
#219 The page cut to reach a multiple of 4 is the lowest priority editorial page, never an ad page, because ad pages are paid for.
#220 Padding pages added to reach a multiple of 4 go to Features up to a maximum of two, and any further padding page goes to World. Until 2026-10-05: all padding pages go to Features.
#221 A page sent to the plant must be locked, and only the night editor role can reopen it, because a headline changed on page 7 after it went to the plant was printed in its old version.
#222 The channel test was flaky on CI because it asserted on a broadcast with a 100 ms timeout, which is too tight on the CI machine, so the timeout was raised to 500 ms.
#223 A page sent again to the plant gets the next R number in its file name (R1, R2 and so on) so the plant can see it is a new version.
#224 Reopening a sent page is refused in the 15 minutes before press start, because there is no time to make a new plate.
#225 The plant FTP folder is set by the export_dir key in config/runtime.exs, which the Lua script reads through an environment variable.

Notes from c5:
#240 When an ad booking is cancelled, its space is filled automatically with a house ad of the same size.
#241 When no house ad matches the size of a cancelled booking, the house ad is not stretched; the space goes to editorial on that page and the page is flagged for the sub.
#242 A house ad is never used twice in one issue, because repeating one would make it look as if nothing is being sold.
#243 The database connection pool is 20 connections, raised from 10 because the nightly export held several connections at once and ran the pool out; the export now reuses one connection.
#244 The press has a new unit with 24 colour pages, so a book may have at most 24 colour pages. Until 2026-10-06: a book may have at most 16 colour pages.
#245 The sheet carrying the front and back page is always colour and is reserved before any ad gets a say.
#246 When colour pages are contested, the outer sheet is reserved first, then sheets with paid colour ads, then editorial requests.
#247 Only one editor may hold a page at a time, because merging layouts will never work, and the chief sub can take a page from anyone straight away.
#248 A page hold is released after 10 minutes with no activity, because editors go for a smoke and leave pages open.
#249 When a page hold expires, the editor's unsaved changes are kept as a draft under that editor, neither thrown away nor saved over the page, which stays as last saved.

Notes from c6:
#296 The north, south and harbour editions share all pages except pages 3, 4 and 5, which are local to each edition. Until 2026-11-17: only pages 4 and 5 were local to each edition.
#297 Shared pages may be edited only in the North edition, which is the main one, because a typo fix on shared page 8 made from the South edition surprised North; the South and Harbour editions see shared pages but cannot edit them.
#298 The Lua export script crashed on headlines containing an ampersand because it wrote headlines into XML tags without escaping them, and it now escapes ampersands and angle brackets.
#299 Ads may take at most 60 percent of an editorial page, and a placement that would take ads over that share is refused.
#300 Classified pages are exempt from the 60 percent ad limit and may be made up of 100 percent ads.
#301 Ads across the whole issue should not exceed 45 percent; going over only produces a warning and never blocks a placement.
